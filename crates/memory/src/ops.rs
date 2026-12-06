//! Store operations of the memory: assert, classify, withdraw, read, search, projects.
//! Each write is one `apply_items` or one `apply_local`: all or nothing (INV-ST41-1).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    ActionError, Actor, Author, Clock, Hit, ItemApplyError, ItemOp, ItemType, Recipient, Store,
    StoreError, TextIndex, TextQuery, apply_items, edge_id, item_id,
};

use crate::key::{Locator, key_id, neighbour_terms, path_matches};
use crate::page::{PAGE, decode_cursor, encode_cursor};
use crate::record::{
    ATTESTATION, Attest, Attestation, EDGE, ENVIRONMENTS, KNOWLEDGE, Knowledge, MemEdge, Out,
    PROJECT, Project, Scope, Trace, decode_attestation, decode_edge, decode_knowledge,
    decode_project, record, trace_from_text,
};
use crate::validate;
use crate::vocab::{EdgeEnds, untyped};

pub type Failure = ItemApplyError;

fn refuse(id: &str, message: impl Into<String>) -> Failure {
    ActionError::refusal(id, message).into()
}

/// What every write needs: time, author of the write, and a seed unique to the call.
pub struct Ctx<'a> {
    pub clock: &'a dyn Clock,
    pub author: Author,
    pub seed: &'a str,
}

async fn state_of<S: Store>(
    store: &S,
    category: &str,
    id: &str,
) -> Result<Option<arbitre_core::RecordState>, StoreError> {
    store.state(&record(category, id)).await
}

pub async fn knowledge<S: Store>(store: &S, id: &str) -> Result<Option<Knowledge>, StoreError> {
    let st = state_of(store, KNOWLEDGE, id).await?;
    Ok(st.and_then(|s| decode_knowledge(id, &s).ok()))
}

async fn title<S: Store>(store: &S, id: &str) -> Result<String, StoreError> {
    let st = state_of(store, "item", id).await?;
    Ok(st
        .and_then(|s| s.text("title"))
        .as_deref()
        .and_then(arbitre_core::decode)
        .and_then(|v| match v {
            arbitre_core::Value::Str(t) => Some(t),
            _ => None,
        })
        .unwrap_or_default())
}

pub async fn project<S: Store>(store: &S, name: &str) -> Result<Option<Project>, StoreError> {
    let st = state_of(store, PROJECT, name).await?;
    Ok(st.and_then(|s| decode_project(name, &s).ok()))
}

/// Declared projects, by name.
pub async fn projects<S: Store>(store: &S) -> Result<Vec<Project>, StoreError> {
    let all = store.records(crate::record::MODULE, PROJECT).await?;
    Ok(all
        .iter()
        .filter_map(|(r, s)| decode_project(&r.id, s).ok())
        .collect())
}

/// Declares or replaces a project; a repository belongs to one project (RG-ST41-4.1).
pub async fn set_project<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    name: &str,
    environment: &str,
    repos: &[String],
) -> Result<(), Failure> {
    let bad = |why: &str| refuse("memory_invalid", why);
    if name.trim().is_empty() || name.contains(':') {
        return Err(bad("the project name is empty or has a `:`"));
    }
    if !ENVIRONMENTS.contains(&environment) {
        return Err(bad("the environment is `employer` or `personal`"));
    }
    if repos.is_empty() || repos.iter().any(|r| r.is_empty() || r.contains(':')) {
        return Err(bad("repositories are non-empty names without `:`"));
    }
    for other in projects(store).await?.iter().filter(|p| p.name != name) {
        if let Some(r) = repos.iter().find(|r| other.repos.contains(r)) {
            return Err(refuse(
                "memory_repo_taken",
                format!("{r:?} already belongs to the project {:?}", other.name),
            ));
        }
    }
    let mut out = Out::new(ctx.author);
    out.project(name, environment, repos);
    store.apply_local(ctx.clock.now(), &out.changes).await?;
    Ok(())
}

/// Creates the keyed individual of `loc`, or restores it when withdrawn; returns its id.
async fn individual<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    scope: &Scope,
    loc: &Locator,
    attest: (&Attest, &str),
    out: &mut Out,
    ops: &mut Vec<ItemOp>,
) -> Result<String, Failure> {
    let id = key_id(&scope.partition(), loc);
    match knowledge(store, &id).await? {
        Some(k) if k.is_withdrawn() => out.trace(
            &id,
            &Trace {
                withdrawn: false,
                by: attest.0.author.clone(),
                at: ctx.clock.now(),
            },
        ),
        Some(_) => {}
        None => {
            ops.push(create(&id, &loc.text()));
            out.knowledge(&id, scope, &[loc.kind().into()], Some(&loc.text()));
            out.attestation(attest.1, &id, attest.0, ctx.clock.now());
        }
    }
    Ok(id)
}

fn create(id: &str, title: &str) -> ItemOp {
    ItemOp::Create {
        id: Some(id.into()),
        kind: ItemType::Knowledge,
        title: title.into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: Vec::new(),
    }
}

/// What an assertion carries, already validated.
pub struct AssertReq {
    pub kinds: Vec<String>,
    pub statement: String,
    pub concerns: Vec<Locator>,
    /// `(edge name, target id)`.
    pub links: Vec<(String, String)>,
    pub attest: Attest,
}

/// Writes knowledge, its keyed individuals, edges and first attestation in one transaction;
/// returns its id. A target of another scope or an unknown one refuses and writes nothing.
pub async fn assert<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    req: &AssertReq,
) -> Result<String, Failure> {
    let scope = project.scope();
    for (name, to) in &req.links {
        validate::edge_name(name)?;
        match knowledge(store, to).await? {
            None => {
                return Err(refuse(
                    "memory_target_unknown",
                    format!("no knowledge {to}"),
                ));
            }
            Some(k) if k.scope != scope => {
                return Err(refuse(
                    "memory_scope_mismatch",
                    format!("{to} belongs to another project"),
                ));
            }
            Some(_) => {}
        }
    }
    let (id, att) = (item_id(ctx.seed, 0), item_id(ctx.seed, 1));
    let mut out = Out::new(ctx.author);
    let mut ops = alloc::vec![create(&id, &req.statement)];
    out.knowledge(&id, &scope, &req.kinds, None);
    out.attestation(&att, &id, &req.attest, ctx.clock.now());
    let mut seen = BTreeSet::new();
    for (n, loc) in req.concerns.iter().enumerate() {
        let spare = item_id(ctx.seed, 2 + n);
        let kid = individual(
            store,
            ctx,
            &scope,
            loc,
            (&req.attest, &spare),
            &mut out,
            &mut ops,
        )
        .await?;
        if seen.insert(kid.clone()) {
            out.edge(&edge_id("concerns", &id, &kid), "concerns", &id, &kid, &att);
        }
    }
    for (name, to) in &req.links {
        out.edge(&edge_id(name, &id, to), name, &id, to, &att);
    }
    apply_items(
        store,
        ctx.clock,
        ctx.author,
        Actor::Foundation,
        out.changes,
        &ops,
        &[],
    )
    .await?;
    Ok(id)
}

/// Gives a keyed individual a class: `kind_of(individual, class)` with its own attestation.
/// Returns the individual's id and whether anything was written.
pub async fn classify<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    loc: &Locator,
    class: &str,
    attest: &Attest,
) -> Result<(String, bool), Failure> {
    let class = class.trim();
    if class.is_empty() {
        return Err(refuse("memory_invalid", "the class is empty"));
    }
    let scope = project.scope();
    let mut out = Out::new(ctx.author);
    let mut ops = Vec::new();
    let (att, spare) = (item_id(ctx.seed, 1), item_id(ctx.seed, 2));
    let id = individual(
        store,
        ctx,
        &scope,
        loc,
        (attest, &spare),
        &mut out,
        &mut ops,
    )
    .await?;
    let eid = edge_id("kind_of", &id, class);
    let active = state_of(store, EDGE, &eid)
        .await?
        .and_then(|s| decode_edge(&eid, &s).ok())
        .is_some_and(|e| !e.retired);
    if !active {
        out.attestation(&att, &id, attest, ctx.clock.now());
        out.edge(&eid, "kind_of", &id, class, &att);
    }
    let changed = !out.changes.is_empty();
    apply_items(
        store,
        ctx.clock,
        ctx.author,
        Actor::Foundation,
        out.changes,
        &ops,
        &[],
    )
    .await?;
    Ok((id, changed))
}

/// Withdraws (`on`) or restores a knowledge; traced, never erased (RG-ST41-3.1).
pub async fn withdraw<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    id: &str,
    by: &str,
    on: bool,
) -> Result<(), Failure> {
    let Some(k) = knowledge(store, id).await? else {
        return Err(refuse("memory_not_found", format!("no knowledge {id}")));
    };
    if k.is_withdrawn() == on {
        return Err(refuse(
            "memory_state_unchanged",
            if on {
                "already withdrawn"
            } else {
                "not withdrawn"
            },
        ));
    }
    let mut out = Out::new(ctx.author);
    out.trace(
        id,
        &Trace {
            withdrawn: on,
            by: by.into(),
            at: ctx.clock.now(),
        },
    );
    store.apply_local(ctx.clock.now(), &out.changes).await?;
    Ok(())
}

/// Retires a typed edge; its attestation stays (RG-ST41-3.1).
pub async fn withdraw_edge<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    id: &str,
    by: &str,
) -> Result<(), Failure> {
    let edge = state_of(store, EDGE, id)
        .await?
        .and_then(|s| decode_edge(id, &s).ok());
    match edge {
        None => Err(refuse("memory_not_found", format!("no edge {id}"))),
        Some(e) if e.retired => Err(refuse("memory_state_unchanged", "already withdrawn")),
        Some(_) => {
            let mut out = Out::new(ctx.author);
            out.retire_edge(id, by);
            store.apply_local(ctx.clock.now(), &out.changes).await?;
            Ok(())
        }
    }
}

/// The attestations and edges of the store, read once for a whole page of results.
pub struct Pile {
    attestations: Vec<Attestation>,
    edges: Vec<MemEdge>,
}

impl Pile {
    // ponytail: rereads both categories on every read and search; a derived projection once the
    // measured threshold is crossed (docs/decisions/ST-41-memory.md).
    pub async fn load<S: Store>(store: &S) -> Result<Self, StoreError> {
        let m = crate::record::MODULE;
        let mut attestations: Vec<_> = store
            .records(m, ATTESTATION)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_attestation(&r.id, s).ok())
            .collect();
        attestations.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        let edges = store
            .records(m, EDGE)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_edge(&r.id, s).ok())
            .collect();
        Ok(Self {
            attestations,
            edges,
        })
    }

    fn attestations_of<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Attestation> {
        self.attestations
            .iter()
            .filter(move |a| a.knowledge_id == id)
    }

    fn edges_from<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a MemEdge> {
        self.edges
            .iter()
            .filter(move |e| e.from == id && !e.retired)
    }

    /// Classes of `k`: its own and those given by active `kind_of` edges.
    fn classes(&self, k: &Knowledge) -> Vec<String> {
        let mut c = k.kinds.clone();
        c.extend(
            self.edges_from(&k.id)
                .filter(|e| e.name == "kind_of")
                .map(|e| e.to.clone()),
        );
        c
    }
}

/// A piece of knowledge as search lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub id: String,
    pub statement: String,
    pub kinds: Vec<String>,
    pub last: Option<Attest>,
    pub untyped: bool,
    pub withdrawn: bool,
}

async fn summary<S: Store>(store: &S, pile: &Pile, k: &Knowledge) -> Result<Summary, StoreError> {
    let classes = pile.classes(k);
    let mut targets = BTreeMap::new();
    for e in pile.edges_from(&k.id) {
        if let Some(t) = knowledge(store, &e.to).await? {
            targets.insert(e.to.clone(), pile.classes(&t));
        }
    }
    let ends: Vec<EdgeEnds<'_>> = pile
        .edges_from(&k.id)
        .map(|e| EdgeEnds {
            name: &e.name,
            from: &classes,
            to: targets.get(&e.to).map_or(&[][..], Vec::as_slice),
        })
        .collect();
    Ok(Summary {
        id: k.id.clone(),
        statement: title(store, &k.id).await?,
        kinds: classes.clone(),
        last: pile.attestations_of(&k.id).last().map(|a| a.attest.clone()),
        untyped: untyped(&classes, &ends),
        withdrawn: k.is_withdrawn(),
    })
}

/// One edge of a reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeView {
    pub edge: MemEdge,
    /// The target is a withdrawn knowledge (D-7).
    pub dangling: bool,
}

/// Everything `read` shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub summary: Summary,
    pub scope: Scope,
    pub attestations: Vec<Attestation>,
    pub edges: Vec<EdgeView>,
    /// Withdrawals and restorations, oldest first.
    pub trace: Vec<Trace>,
    /// A session withdrew something a user attested.
    pub alert: bool,
}

/// Reads `id` of `scope`; another scope's knowledge is not found (RG-ST41-2.4).
pub async fn read<S: Store>(store: &S, scope: &Scope, id: &str) -> Result<View, Failure> {
    let k = knowledge(store, id)
        .await?
        .filter(|k| &k.scope == scope)
        .ok_or_else(|| {
            refuse(
                "memory_not_found",
                format!("no knowledge {id} in this project"),
            )
        })?;
    let pile = Pile::load(store).await?;
    let summary = summary(store, &pile, &k).await?;
    let mut edges = Vec::new();
    for e in pile.edges.iter().filter(|e| e.from == id || e.to == id) {
        let other = if e.from == id { &e.to } else { &e.from };
        let dangling = knowledge(store, other)
            .await?
            .is_some_and(|t| t.is_withdrawn());
        edges.push(EdgeView {
            edge: e.clone(),
            dangling,
        });
    }
    let trace: Vec<Trace> = store
        .writes_of(&record(KNOWLEDGE, id))
        .await?
        .iter()
        .filter_map(|w| match &w.change {
            arbitre_core::Change::Field { name, value } if name.0 == "withdrawn" => {
                core::str::from_utf8(&value.0)
                    .ok()
                    .and_then(trace_from_text)
            }
            _ => None,
        })
        .collect();
    let attestations: Vec<Attestation> = pile.attestations_of(id).cloned().collect();
    let by_session = trace.last().is_some_and(|t| t.withdrawn && t.by != "user");
    let alert = by_session && attestations.iter().any(|a| a.attest.author == "user");
    Ok(View {
        summary,
        scope: k.scope,
        attestations,
        edges,
        trace,
        alert,
    })
}

/// A search of one scope.
#[derive(Debug, Clone, Default)]
pub struct Search {
    pub words: String,
    pub kinds: Vec<String>,
    /// `(repo, path prefix)`: knowledge with an active `concerns` edge below it.
    pub concerns: Option<(String, String)>,
    pub include_withdrawn: bool,
    pub page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub results: Vec<Summary>,
    pub next: Option<String>,
}

/// Hits fetched from the index per round.
const ROUND: usize = PAGE * 2;

/// At most `PAGE` results, best first, and a cursor when there are more. Kind and path filters
/// run here while pages are filled, so a page is never short of results that exist (PROP-ST41-3).
pub async fn search<S: Store + TextIndex>(
    store: &S,
    scope: &Scope,
    q: &Search,
) -> Result<Found, Failure> {
    let part = scope.partition();
    let mut after = q.page.as_deref().map(decode_cursor).transpose()?;
    let pile = Pile::load(store).await?;
    let mut kept: Vec<(Summary, Hit)> = Vec::new();
    'rounds: loop {
        let hits = store
            .search(&TextQuery {
                partition: &part,
                text: &q.words,
                include_withdrawn: q.include_withdrawn,
                limit: ROUND,
                after: after.as_ref(),
            })
            .await?;
        for h in &hits {
            // Defence in depth: the index is filtered by partition, the record decides (INV-ST41-2).
            let Some(k) = knowledge(store, &h.id).await?.filter(|k| &k.scope == scope) else {
                continue;
            };
            if matches(store, &pile, &k, q).await? {
                kept.push((summary(store, &pile, &k).await?, h.clone()));
                if kept.len() > PAGE {
                    break 'rounds;
                }
            }
        }
        match hits.last() {
            Some(last) if hits.len() == ROUND => after = Some(last.clone()),
            _ => break,
        }
    }
    let next = (kept.len() > PAGE).then(|| encode_cursor(&kept[PAGE - 1].1));
    kept.truncate(PAGE);
    Ok(Found {
        results: kept.into_iter().map(|(s, _)| s).collect(),
        next,
    })
}

async fn matches<S: Store>(
    store: &S,
    pile: &Pile,
    k: &Knowledge,
    q: &Search,
) -> Result<bool, StoreError> {
    if !q.kinds.is_empty() {
        let classes = pile.classes(k);
        if !q.kinds.iter().any(|w| classes.contains(w)) {
            return Ok(false);
        }
    }
    let Some((repo, prefix)) = &q.concerns else {
        return Ok(true);
    };
    for e in pile.edges_from(&k.id).filter(|e| e.name == "concerns") {
        let key = knowledge(store, &e.to).await?.and_then(|t| t.key);
        if let Some((r, p)) = key.as_deref().and_then(|t| t.split_once(':'))
            && r == repo
            && path_matches(prefix, p)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The three best other pieces of knowledge of `scope` for `statement` (RG-ST41-2.4); a failure
/// of this read is not a failure of the assertion.
pub async fn neighbours<S: Store + TextIndex>(
    store: &S,
    scope: &Scope,
    statement: &str,
    own_id: &str,
) -> Vec<Summary> {
    let words = neighbour_terms(statement).join(" ");
    if words.is_empty() {
        return Vec::new();
    }
    let q = Search {
        words,
        ..Search::default()
    };
    match search(store, scope, &q).await {
        Ok(f) => f
            .results
            .into_iter()
            .filter(|s| s.id != own_id)
            .take(3)
            .collect(),
        Err(_) => Vec::new(),
    }
}
