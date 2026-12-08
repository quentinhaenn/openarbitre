//! Store operations of the memory: assert, classify, withdraw, confirm, correct, read, search,
//! projects. Each write is one `apply_items` with its own records and the question ops of the
//! reconcile step: all or nothing (INV-ST41-1, `reconcile::commit`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use core::cell::Cell;

use arbitre_core::{
    ActionError, Author, Clock, Hit, ItemApplyError, ItemOp, ItemType, Recipient, RecordIndex,
    Store, StoreError, TextIndex, TextQuery, edge_id, item_id,
};

use crate::fresh::{Alert, Freshness, State, alert, alert_edge, confirmed, split_key, unseen};
use crate::key::{Locator, key_id, neighbour_terms, path_matches};
use crate::page::{PAGE, decode_cursor, encode_cursor};
use crate::reconcile::{commit, commit_full};
use crate::record::{
    ALERT_SEEN, ATTESTATION, Attest, Attestation, EDGE, ENVIRONMENTS, GROUP, Group, KNOWLEDGE,
    Knowledge, MemEdge, Out, PROJECT, Project, QKind, QUESTION, Question, Scope, Trace,
    decode_attestation, decode_edge, decode_group, decode_group_alerts, decode_knowledge,
    decode_project, decode_question, decode_seen, record, trace_from_text,
};
use crate::tbox::{Tbox, Version};
use crate::validate;
use crate::vocab::EdgeEnds;

pub type Failure = ItemApplyError;

fn refuse(id: &str, message: impl Into<String>) -> Failure {
    ActionError::refusal(id, message).into()
}

/// What every write needs: time, author of the write, and a seed unique to the call.
pub struct Ctx<'a> {
    pub clock: &'a dyn Clock,
    pub author: Author,
    pub seed: &'a str,
    /// Set by a write whose question ops could not be written (`reconcile: pending`, D-4).
    pub pending: Cell<bool>,
    /// Reconcile the whole store on every write (the equivalence test's reference).
    pub full: bool,
}

impl<'a> Ctx<'a> {
    pub fn new(clock: &'a dyn Clock, author: Author, seed: &'a str) -> Self {
        Self {
            clock,
            author,
            seed,
            pending: Cell::new(false),
            full: false,
        }
    }

    /// The same context, reconciling in full.
    pub fn full(mut self) -> Self {
        self.full = true;
        self
    }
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
    if name.trim().is_empty() || name.contains(':') || name == crate::record::GLOBAL {
        return Err(bad("the project name is empty, has a `:` or is `global`"));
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

/// Removes the project record only: notes, epics and setup state stay and come back if the name is declared again.
pub async fn remove_project<S: Store>(store: &S, ctx: &Ctx<'_>, name: &str) -> Result<(), Failure> {
    if project(store, name).await?.is_none() {
        return Err(refuse(
            "memory_project_unknown",
            format!("no project named {name:?}"),
        ));
    }
    let change = arbitre_core::LocalChange {
        record: record(PROJECT, name),
        change: arbitre_core::Change::Delete,
        author: ctx.author,
    };
    store.apply_local(ctx.clock.now(), &[change]).await?;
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
pub async fn assert<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    req: &AssertReq,
) -> Result<String, Failure> {
    let once = || async {
        let (id, out, ops) = build_assert(store, ctx, project, req).await?;
        commit(store, ctx, &req.attest.author, out, ops).await?;
        Ok(id)
    };
    taken_retry(once().await, once).await
}

/// A keyed individual created by two writers at once: the second is refused `item_invalid`
/// (id taken); it replans once on a fresh read and finds the individual there.
async fn taken_retry<T, F: Future<Output = Result<T, Failure>>>(
    first: Result<T, Failure>,
    again: impl FnOnce() -> F,
) -> Result<T, Failure> {
    match first {
        Err(Failure::Refused(e)) if e.id() == "item_invalid" => again().await,
        r => r,
    }
}

async fn build_assert<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    req: &AssertReq,
) -> Result<(String, Out, Vec<ItemOp>), Failure> {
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
    Ok((id, out, ops))
}

/// Gives a keyed individual a class: `kind_of(individual, class)` with its own attestation.
/// Returns the individual's id and whether anything was written.
pub async fn classify<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    loc: &Locator,
    class: &str,
    attest: &Attest,
) -> Result<(String, bool), Failure> {
    let once = || classify_once(store, ctx, project, loc, class, attest);
    taken_retry(once().await, once).await
}

async fn classify_once<S: Store + RecordIndex>(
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
    commit(store, ctx, &attest.author, out, ops).await?;
    Ok((id, changed))
}

/// Withdraws (`on`) or restores a knowledge; traced, never erased (RG-ST41-3.1).
pub async fn withdraw<S: Store + RecordIndex>(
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
    commit(store, ctx, by, out, Vec::new()).await
}

/// Refuses a knowledge, or an edge leaving one, that is not in `scope`; a withdrawn one passes.
pub async fn in_scope<S: Store>(
    store: &S,
    scope: &Scope,
    id: &str,
    edge: bool,
) -> Result<(), Failure> {
    let owner = if edge {
        let e = state_of(store, EDGE, id)
            .await?
            .and_then(|s| decode_edge(id, &s).ok());
        match e {
            Some(e) => e.from,
            None => return Err(refuse("memory_not_found", format!("no edge {id}"))),
        }
    } else {
        String::from(id)
    };
    match knowledge(store, &owner).await? {
        Some(k) if &k.scope == scope => Ok(()),
        _ => Err(refuse(
            "memory_not_found",
            format!("no knowledge {owner} in this project"),
        )),
    }
}

/// Retires a typed edge; its attestation stays (RG-ST41-3.1).
pub async fn withdraw_edge<S: Store + RecordIndex>(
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
            commit(store, ctx, by, out, Vec::new()).await
        }
    }
}

/// Adds an attestation to a knowledge: the confirmer's fingerprints, read by the wiring at the
/// confirmer's copy (RG-ST42-3.2). Refuses a withdrawn knowledge and another scope's.
pub async fn confirm<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    scope: &Scope,
    id: &str,
    attest: &Attest,
) -> Result<(), Failure> {
    let k = live(store, scope, id).await?;
    let mut out = Out::new(ctx.author);
    out.attestation(&item_id(ctx.seed, 0), &k.id, attest, ctx.clock.now());
    commit(store, ctx, &attest.author, out, Vec::new()).await
}

/// A knowledge of `scope` that is not withdrawn.
async fn live<S: Store>(store: &S, scope: &Scope, id: &str) -> Result<Knowledge, Failure> {
    let k = knowledge(store, id)
        .await?
        .filter(|k| &k.scope == scope)
        .ok_or_else(|| {
            refuse(
                "memory_not_found",
                format!("no knowledge {id} in this project"),
            )
        })?;
    if k.is_withdrawn() {
        return Err(refuse("memory_withdrawn", format!("{id} is withdrawn")));
    }
    Ok(k)
}

/// Locators the knowledge `id` is about: the keys of its active `concerns` targets.
pub async fn concerns<S: Store>(
    store: &S,
    scope: &Scope,
    id: &str,
) -> Result<Vec<String>, Failure> {
    live(store, scope, id).await?;
    let pile = Pile::load(store).await?;
    let mut keys = Vec::new();
    for e in pile.edges_from(id).filter(|e| e.name == "concerns") {
        keys.extend(knowledge(store, &e.to).await?.and_then(|t| t.key));
    }
    Ok(keys)
}

/// Replaces a knowledge by a corrected one, in one batch: the new knowledge with the same kinds
/// and `concerns`, `derived_from(new, old)`, the old one withdrawn by the caller (RG-ST42-3.3).
/// Returns the new id. A file or a session is not corrected.
pub async fn correct<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    project: &Project,
    id: &str,
    statement: &str,
    attest: &Attest,
) -> Result<String, Failure> {
    let scope = project.scope();
    let old = live(store, &scope, id).await?;
    if old.key.is_some() {
        return Err(refuse(
            "memory_invalid",
            "a file or a session is not corrected",
        ));
    }
    let concerns = concerns(store, &scope, id)
        .await?
        .iter()
        .filter_map(|t| Locator::parse(t, &project.repos).ok())
        .collect();
    let req = AssertReq {
        kinds: old.kinds,
        statement: validate::statement(statement)?,
        concerns,
        links: alloc::vec![("derived_from".into(), id.into())],
        attest: attest.clone(),
    };
    let (new_id, mut out, ops) = build_assert(store, ctx, project, &req).await?;
    let gone = Trace {
        withdrawn: true,
        by: attest.author.clone(),
        at: ctx.clock.now(),
    };
    out.trace(id, &gone);
    commit(store, ctx, &attest.author, out, ops).await?;
    Ok(new_id)
}

/// The pilot marks the standing alert on a knowledge or an edge seen (RG-ST42-3.6): one record, in
/// the batch of the reconcile step so the grouped title follows N. Idempotent.
pub async fn seen<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    id: &str,
) -> Result<(), Failure> {
    let pile = Pile::load(store).await?;
    let at = match knowledge(store, id).await? {
        Some(k) => pile
            .knowledge_alert(&k)
            .map(|_| k.trace.as_ref().map_or(0, |t| t.at)),
        None => pile
            .edges
            .iter()
            .find(|e| e.id == id)
            .and_then(|e| pile.edge_alert(e))
            .map(|_| 0),
    };
    let at = at.ok_or_else(|| refuse("memory_no_alert", format!("no alert on {id}")))?;
    let mut out = Out::new(ctx.author);
    out.seen(id, at);
    commit(store, ctx, "user", out, Vec::new()).await
}

/// Reconciles the questions of the whole store (RG-ST42-2.2, D-4): idempotent.
pub async fn reconcile<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    by: &str,
) -> Result<(), Failure> {
    commit_full(store, ctx, by, Out::new(ctx.author), Vec::new()).await
}

/// The attestations and edges of the store, read once for a whole page of results, with the
/// vocabulary versions and the questions.
pub struct Pile {
    pub(crate) attestations: Vec<Attestation>,
    pub(crate) edges: Vec<MemEdge>,
    pub versions: Vec<Version>,
    pub questions: Vec<Question>,
    pub group: Option<Group>,
    pub group_alerts: Option<u64>,
    /// Alerts the pilot marked seen: id and the `at` acknowledged.
    pub seen: BTreeMap<String, u64>,
}

impl Pile {
    // ponytail: rereads these categories on every read and search; a derived projection once the
    // measured threshold is crossed (docs/decisions/ST-41-memory.md).
    pub async fn load<S: Store>(store: &S) -> Result<Self, StoreError> {
        let m = crate::record::MODULE;
        let mut pile = Self::small(store).await?;
        pile.attestations = store
            .records(m, ATTESTATION)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_attestation(&r.id, s).ok())
            .collect();
        pile.attestations
            .sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        pile.edges = store
            .records(m, EDGE)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_edge(&r.id, s).ok())
            .collect();
        Ok(pile)
    }

    /// The categories that stay small whatever the number of pieces (no attestation, no edge):
    /// versions, questions, group, seen.
    pub(crate) async fn small<S: Store>(store: &S) -> Result<Self, StoreError> {
        let m = crate::record::MODULE;
        let versions = crate::answer::versions(store).await?;
        let mut questions = Vec::new();
        let mut group = None;
        let mut group_alerts = None;
        for (r, s) in store.records(m, QUESTION).await? {
            if r.id == GROUP {
                group = decode_group(&s);
                group_alerts = decode_group_alerts(&s);
            } else if let Ok(q) = decode_question(&r.id, &s) {
                questions.push(q);
            }
        }
        let seen = store
            .records(m, ALERT_SEEN)
            .await?
            .iter()
            .filter_map(|(r, s)| Some((r.id.clone(), decode_seen(s)?)))
            .collect();
        Ok(Self {
            attestations: Vec::new(),
            edges: Vec::new(),
            versions,
            questions,
            group,
            group_alerts,
            seen,
        })
    }

    /// The alert on knowledge `k` (RG-ST42-3.4) and whether it counts in N (RG-ST42-3.6).
    pub(crate) fn knowledge_alert(&self, k: &Knowledge) -> Option<(Alert, bool)> {
        let authors: Vec<&str> = self
            .attestations_of(&k.id)
            .map(|a| a.attest.author.as_str())
            .collect();
        let trace: Vec<Trace> = k.trace.iter().cloned().collect();
        let derived = self
            .edges
            .iter()
            .any(|e| !e.retired && e.name == "derived_from" && e.to == k.id);
        let a = alert(&trace, &authors, derived)?;
        let at = k.trace.as_ref().map_or(0, |t| t.at);
        Some((a, unseen(at, self.seen.get(&k.id).copied())))
    }

    /// The alert on edge `e` and whether it counts: an edge is retired once, `at` is 0.
    pub(crate) fn edge_alert(&self, e: &MemEdge) -> Option<(Alert, bool)> {
        let by = self
            .attestations
            .iter()
            .find(|a| a.id == e.attestation)
            .map(|a| a.attest.author.as_str())?;
        let a = alert_edge(e.retired_by.as_deref(), by)?;
        Some((a, unseen(0, self.seen.get(&e.id).copied())))
    }

    pub fn question(&self, id: &str) -> Option<&Question> {
        self.questions.iter().find(|q| q.id == id)
    }

    /// The current vocabulary.
    pub fn tbox(&self) -> Tbox {
        Tbox::fold(&self.versions)
    }

    /// Knowledge in a pair of an open contradiction question, with the question id (the first by id).
    pub fn contradicted(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let open = self
            .questions
            .iter()
            .filter(|q| q.kind == QKind::Contradiction && q.is_open());
        for q in open {
            let Some(pair) = &q.pair else { continue };
            let ends = [&pair.a, &pair.b].into_iter().flat_map(|id| {
                match self.edges.iter().find(|e| e.id == *id) {
                    Some(e) => alloc::vec![e.from.clone(), e.to.clone()],
                    None => alloc::vec![id.clone()],
                }
            });
            for k in ends {
                out.entry(k).or_insert_with(|| q.id.clone());
            }
        }
        out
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
    /// `repo:path` of the files it is about; empty means no path.
    pub paths: Vec<String>,
    /// `None` until the reader's fingerprints were compared (`Fresh`).
    pub freshness: Option<Freshness>,
    pub contradicted: bool,
    /// The open question it is part of.
    pub question: Option<String>,
    pub confirmed: bool,
    pub alert: Option<Alert>,
    /// The pilot marked the alert seen: it no longer counts in N.
    pub alert_seen: bool,
}

/// Compares the fingerprints of a batch of results with the reader's: one answer per summary.
pub type Fresh<'a> = &'a dyn Fn(&[&Summary]) -> Vec<Freshness>;

fn no_freshness(_: &[&Summary]) -> Vec<Freshness> {
    Vec::new()
}

fn stamp(batch: &mut [Summary], fresh: Fresh<'_>) {
    let marks = fresh(&batch.iter().collect::<Vec<_>>());
    for (s, f) in batch.iter_mut().zip(marks) {
        s.freshness = Some(f);
    }
}

async fn summary<S: Store>(
    store: &S,
    pile: &Pile,
    tbox: &Tbox,
    marks: &BTreeMap<String, String>,
    k: &Knowledge,
) -> Result<Summary, StoreError> {
    let classes = pile.classes(k);
    let mut targets = BTreeMap::new();
    let mut paths = Vec::new();
    for e in pile.edges_from(&k.id) {
        if let Some(t) = knowledge(store, &e.to).await? {
            targets.insert(e.to.clone(), pile.classes(&t));
            let key = t.key.as_deref().filter(|key| Locator::has_path(key));
            if e.name == "concerns" && key.and_then(split_key).is_some() {
                paths.extend(key.map(String::from));
            }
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
    let given: Vec<(&str, bool)> = pile
        .attestations_of(&k.id)
        .map(|a| (a.attest.author.as_str(), a.attest.verified))
        .collect();
    let alert = pile.knowledge_alert(k);
    Ok(Summary {
        id: k.id.clone(),
        statement: title(store, &k.id).await?,
        kinds: classes.clone(),
        last: pile.attestations_of(&k.id).last().map(|a| a.attest.clone()),
        untyped: tbox.untyped(&classes, &ends),
        withdrawn: k.is_withdrawn(),
        paths,
        freshness: None,
        contradicted: marks.contains_key(&k.id),
        question: marks.get(&k.id).cloned(),
        confirmed: confirmed(&given),
        alert: alert.map(|(a, _)| a),
        alert_seen: alert.is_some_and(|(_, counts)| !counts),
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
}

/// Reads `id` of `scope`; another scope's knowledge is not found (RG-ST41-2.4).
pub async fn read<S: Store>(store: &S, scope: &Scope, id: &str) -> Result<View, Failure> {
    read_with(store, scope, id, &no_freshness).await
}

/// `read` with the freshness of the reader.
pub async fn read_with<S: Store>(
    store: &S,
    scope: &Scope,
    id: &str,
    fresh: Fresh<'_>,
) -> Result<View, Failure> {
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
    let mut summary = [summary(store, &pile, &pile.tbox(), &pile.contradicted(), &k).await?];
    stamp(&mut summary, fresh);
    let [summary] = summary;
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
    Ok(View {
        summary,
        scope: k.scope,
        attestations,
        edges,
        trace,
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
    /// Every listed state must hold.
    pub states: Vec<State>,
    pub page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub results: Vec<Summary>,
    pub next: Option<String>,
}

/// Hits fetched from the index per round.
const ROUND: usize = PAGE * 2;

fn stamp_round(round: &mut [(Summary, Hit)], fresh: Fresh<'_>) {
    let marked = {
        let refs: Vec<&Summary> = round.iter().map(|(s, _)| s).collect();
        fresh(&refs)
    };
    for ((s, _), f) in round.iter_mut().zip(marked) {
        s.freshness = Some(f);
    }
}

fn holds(s: &Summary, state: State) -> bool {
    match state {
        State::Untyped => s.untyped,
        State::Contradicted => s.contradicted,
        State::ToRecheck => matches!(s.freshness, Some(Freshness::ToRecheck(_))),
        State::Confirmed => s.confirmed,
        State::Alerted => s.alert.is_some(),
    }
}

/// At most `PAGE` results, best first, and a cursor when there are more. Kind, path and state
/// filters run here while pages are filled, so a page is never short of results that exist
/// (PROP-ST41-3, RG-ST42-3.5).
pub async fn search<S: Store + TextIndex>(
    store: &S,
    scope: &Scope,
    q: &Search,
) -> Result<Found, Failure> {
    search_with(store, scope, q, &no_freshness).await
}

/// `search` with the freshness of the reader: one call of `fresh` per round when `to_recheck`
/// filters, otherwise one for the page.
pub async fn search_with<S: Store + TextIndex>(
    store: &S,
    scope: &Scope,
    q: &Search,
    fresh: Fresh<'_>,
) -> Result<Found, Failure> {
    let part = scope.partition();
    let mut after = q.page.as_deref().map(decode_cursor).transpose()?;
    let pile = Pile::load(store).await?;
    let (tbox, marks) = (pile.tbox(), pile.contradicted());
    let early = q.states.contains(&State::ToRecheck);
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
        let mut round: Vec<(Summary, Hit)> = Vec::new();
        for h in &hits {
            // Defence in depth: the index is filtered by partition, the record decides (INV-ST41-2).
            let Some(k) = knowledge(store, &h.id).await?.filter(|k| &k.scope == scope) else {
                continue;
            };
            if matches(store, &pile, &k, q).await? {
                round.push((summary(store, &pile, &tbox, &marks, &k).await?, h.clone()));
            }
        }
        if early {
            stamp_round(&mut round, fresh);
        }
        for (s, h) in round {
            if q.states.iter().all(|st| holds(&s, *st)) {
                kept.push((s, h));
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
    let mut results: Vec<Summary> = kept.into_iter().map(|(s, _)| s).collect();
    if !early {
        stamp(&mut results, fresh);
    }
    Ok(Found { results, next })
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
