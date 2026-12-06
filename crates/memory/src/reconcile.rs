//! Reconciliation of the questions inside each write (RG-ST42-2.2, 2.6): the state after the
//! write is the stored state plus the write's typed events; the questions and the grouped item
//! that follow from it ride in the same `apply_items`. Decisions: archi 3, 4, 12.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    Actor, ItemOp, ItemType, LocalChange, Recipient, Store, StoreError, StoredStatus, Value,
    apply_items, decode,
};

use crate::contradict::{Edge, Node, Pair, contradictions};
use crate::fresh::{alert, alert_edge};
use crate::ops::{Ctx, Failure, Pile};
use crate::promote::{Usage, candidate, counting_authors, n_promo, proposal};
use crate::record::{
    self, Ev, Group, Knowledge, MemEdge, Out, QKind, QState, Question, decode_compatible,
    decode_knowledge, group_item_id, question_id,
};
use crate::tbox::{Entry, Sort, Tbox, normal_form, well_formed};

/// The stored state as the reconcile step sees it.
pub struct Snap {
    pub(crate) pile: Pile,
    knowledge: BTreeMap<String, Knowledge>,
    statements: BTreeMap<String, String>,
    compatible: BTreeSet<Pair>,
    /// Active and title of the grouped item.
    group_item: Option<(bool, String)>,
    n: usize,
}

fn text_of(st: &arbitre_core::RecordState, field: &str) -> Option<String> {
    match st.text(field).as_deref().and_then(decode) {
        Some(Value::Str(s)) => Some(s),
        _ => None,
    }
}

impl Snap {
    // ponytail: rereads every knowledge and item record on each write; neighbourhood-only
    // planning or a derived projection once T-9 measures past 100 ms.
    pub async fn load<S: Store>(store: &S) -> Result<Self, StoreError> {
        let m = record::MODULE;
        let pile = Pile::load(store).await?;
        let knowledge: BTreeMap<String, Knowledge> = store
            .records(m, record::KNOWLEDGE)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_knowledge(&r.id, s).ok().map(|k| (r.id.clone(), k)))
            .collect();
        let statements = store
            .records(m, "item")
            .await?
            .iter()
            .filter(|(r, _)| knowledge.contains_key(&r.id))
            .filter_map(|(r, s)| text_of(s, "title").map(|t| (r.id.clone(), t)))
            .collect();
        let compatible = store
            .records(m, record::COMPATIBLE)
            .await?
            .iter()
            .filter_map(|(_, s)| decode_compatible(s).ok())
            .collect();
        let group_item = match &pile.group {
            None => None,
            Some(g) => store
                .state(&record::record("item", &g.item))
                .await?
                .map(|s| {
                    (
                        text_of(&s, "status").as_deref() == Some("active"),
                        text_of(&s, "title").unwrap_or_default(),
                    )
                }),
        };
        let setting = store
            .state(&record::record("settings", "pilot"))
            .await?
            .and_then(
                |s| match s.text("arbitre.memory-n-promo").as_deref().and_then(decode) {
                    Some(Value::Int(n)) => Some(n),
                    _ => None,
                },
            );
        Ok(Self {
            pile,
            knowledge,
            statements,
            compatible,
            group_item,
            n: n_promo(setting),
        })
    }

    /// The state after `events`; `titles` are the statements of the knowledge they create.
    pub fn apply(&mut self, events: &[Ev], titles: &BTreeMap<String, String>) {
        for ev in events {
            match ev {
                Ev::Knowledge {
                    id,
                    scope,
                    kinds,
                    key,
                } => {
                    let k = Knowledge {
                        id: id.clone(),
                        scope: scope.clone(),
                        kinds: kinds.clone(),
                        key: key.clone(),
                        trace: None,
                    };
                    self.knowledge.insert(id.clone(), k);
                    if let Some(t) = titles.get(id) {
                        self.statements.insert(id.clone(), t.clone());
                    }
                }
                Ev::Trace { id, trace } => {
                    if let Some(k) = self.knowledge.get_mut(id) {
                        k.trace = Some(trace.clone());
                    }
                }
                Ev::Attestation(a) => self.pile.attestations.push(a.clone()),
                Ev::Edge(e) => self.pile.edges.push(e.clone()),
                Ev::Retire { id, by } => {
                    for e in self.pile.edges.iter_mut().filter(|e| e.id == *id) {
                        e.retired = true;
                        e.retired_by = Some(by.clone());
                    }
                }
                Ev::Version(v) => {
                    self.pile.versions.push(v.clone());
                    self.pile.versions.sort_by_key(|v| v.n);
                }
                Ev::Compatible(p) => {
                    self.compatible.insert(p.clone());
                }
                Ev::Question(q) => {
                    self.pile.questions.retain(|o| o.id != q.id);
                    self.pile.questions.push(q.clone());
                }
            }
        }
    }

    /// Ids of the active knowledge that use `name` as a kind or as the name of an active edge.
    pub(crate) fn using(&self, name: &str) -> BTreeSet<String> {
        let by_edge = self
            .pile
            .edges
            .iter()
            .filter(|e| {
                !e.retired
                    && (normal_form(&e.name) == name
                        || e.name == "kind_of" && normal_form(&e.to) == name)
            })
            .map(|e| e.from.clone());
        let by_kind = self
            .knowledge
            .values()
            .filter(|k| k.kinds.iter().any(|c| normal_form(c) == name))
            .map(|k| k.id.clone());
        by_edge
            .chain(by_kind)
            .filter(|id| self.active(id).is_some())
            .collect()
    }

    /// Scope and statement of a knowledge.
    pub(crate) fn shown(&self, id: &str) -> Option<(crate::record::Scope, String)> {
        self.knowledge
            .get(id)
            .map(|k| (k.scope.clone(), self.statement(&k.id)))
    }

    fn active(&self, id: &str) -> Option<&Knowledge> {
        self.knowledge.get(id).filter(|k| !k.is_withdrawn())
    }

    fn statement(&self, id: &str) -> String {
        self.statements.get(id).cloned().unwrap_or_default()
    }

    fn author_of(&self, attestation: &str) -> Option<(&str, bool)> {
        self.pile
            .attestations
            .iter()
            .find(|a| a.id == attestation)
            .map(|a| (a.attest.author.as_str(), a.attest.verified))
    }

    /// Active edges leaving an active knowledge, with the partition of that knowledge's scope.
    fn live_edges(&self) -> impl Iterator<Item = (String, &MemEdge)> {
        self.pile
            .edges
            .iter()
            .filter(|e| !e.retired)
            .filter_map(|e| self.active(&e.from).map(|k| (k.scope.partition(), e)))
    }

    /// Classes of a knowledge: its kinds and its active `kind_of` targets, in normal form.
    fn classes(&self, id: &str) -> Vec<String> {
        let own = self
            .knowledge
            .get(id)
            .map(|k| k.kinds.clone())
            .unwrap_or_default();
        let via = self
            .pile
            .edges
            .iter()
            .filter(|e| !e.retired && e.from == id && e.name == "kind_of")
            .map(|e| e.to.clone());
        own.into_iter()
            .chain(via)
            .map(|c| normal_form(&c))
            .collect()
    }

    /// The contradictions of every scope.
    fn pairs(&self, tbox: &Tbox) -> BTreeSet<Pair> {
        let mut nodes: BTreeMap<String, Vec<Node>> = BTreeMap::new();
        for k in self.knowledge.values().filter(|k| !k.is_withdrawn()) {
            nodes.entry(k.scope.partition()).or_default().push(Node {
                id: k.id.clone(),
                key: k.key.clone(),
                statement: self.statement(&k.id),
            });
        }
        let mut edges: BTreeMap<String, Vec<Edge>> = BTreeMap::new();
        for (part, e) in self.live_edges() {
            edges.entry(part).or_default().push(Edge {
                id: e.id.clone(),
                name: e.name.clone(),
                from: e.from.clone(),
                to: e.to.clone(),
            });
        }
        let none = Vec::new();
        nodes
            .iter()
            .flat_map(|(part, ns)| {
                let es = edges.get(part).unwrap_or(&none);
                contradictions(ns, es, tbox, &self.compatible)
            })
            .collect()
    }

    /// Every use of a class or relation name, per scope, by the attestations that stand for it.
    fn usages(&self) -> BTreeMap<String, Vec<Usage>> {
        let mut out: BTreeMap<String, Vec<Usage>> = BTreeMap::new();
        for k in self.knowledge.values().filter(|k| !k.is_withdrawn()) {
            let part = k.scope.partition();
            for a in self
                .pile
                .attestations
                .iter()
                .filter(|a| a.knowledge_id == k.id)
            {
                for kind in &k.kinds {
                    out.entry(part.clone()).or_default().push(Usage {
                        name: kind.clone(),
                        author: a.attest.author.clone(),
                        trusted: a.attest.verified,
                    });
                }
            }
        }
        for (part, e) in self.live_edges() {
            let Some((author, trusted)) = self.author_of(&e.attestation) else {
                continue;
            };
            let names = [Some(&e.name), (e.name == "kind_of").then_some(&e.to)];
            for name in names.into_iter().flatten() {
                out.entry(part.clone()).or_default().push(Usage {
                    name: name.clone(),
                    author: author.into(),
                    trusted,
                });
            }
        }
        out
    }

    /// The definition proposed for `name` (D-3): a relation if an active edge uses it.
    fn proposed(&self, name: &str, tbox: &Tbox) -> Entry {
        let edges: Vec<&MemEdge> = self
            .pile
            .edges
            .iter()
            .filter(|e| {
                !e.retired && normal_form(&e.name) == name && self.active(&e.from).is_some()
            })
            .collect();
        let sort = if edges.is_empty() {
            Sort::Class
        } else {
            Sort::Relation
        };
        let from: Vec<String> = edges.iter().flat_map(|e| self.classes(&e.from)).collect();
        let to: Vec<String> = edges.iter().flat_map(|e| self.classes(&e.to)).collect();
        let mut by_subject: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for e in &edges {
            let value = self
                .knowledge
                .get(&e.to)
                .map(|t| {
                    t.key
                        .clone()
                        .unwrap_or_else(|| normal_form(&self.statement(&e.to)))
                })
                .unwrap_or_else(|| normal_form(&e.to));
            by_subject.entry(&e.from).or_default().push(value);
        }
        let values: Vec<Vec<String>> = by_subject.into_values().collect();
        let (from, to): (Vec<&str>, Vec<&str>) = (
            from.iter().map(String::as_str).collect(),
            to.iter().map(String::as_str).collect(),
        );
        proposal(name, sort, &from, &to, &values, tbox)
    }

    /// Alerts on the pilot's knowledge and edges (RG-ST42-3.4).
    fn alerts(&self) -> usize {
        let knowledge = self.knowledge.values().filter(|k| {
            let authors: Vec<&str> = self
                .pile
                .attestations
                .iter()
                .filter(|a| a.knowledge_id == k.id)
                .map(|a| a.attest.author.as_str())
                .collect();
            let trace: Vec<_> = k.trace.iter().cloned().collect();
            let corrected = self
                .pile
                .edges
                .iter()
                .any(|e| !e.retired && e.name == "derived_from" && e.to == k.id);
            alert(&trace, &authors, corrected).is_some()
        });
        let edges = self.pile.edges.iter().filter(|e| {
            self.author_of(&e.attestation)
                .and_then(|(a, _)| alert_edge(e.retired_by.as_deref(), a))
                .is_some()
        });
        knowledge.count() + edges.count()
    }

    /// The counting authors of each open promotion, before a write: the set a moot records (K-14).
    fn counting(&self) -> Counting {
        let usages = self.usages();
        let open = self
            .pile
            .questions
            .iter()
            .filter(|q| q.kind == QKind::Promotion && q.is_open());
        open.map(|q| {
            let authors = usages.values().flat_map(|u| counting_authors(&q.key, u));
            (q.key.clone(), authors.collect())
        })
        .collect()
    }

    /// The question ops of the state: one record per contradiction and per candidate name, the
    /// grouped item following `N`.
    pub fn plan(&self, by: &str, ctx: &Ctx<'_>, before: &Counting) -> Planned {
        let tbox = Tbox::fold(&self.pile.versions);
        let mut out = Out::new(ctx.author);
        let mut open = 0;

        let pairs = self.pairs(&tbox);
        for pair in &pairs {
            let q = Question::contradiction(pair.clone(), by);
            open += 1;
            match self.pile.question(&q.id) {
                Some(o) if o.is_open() => {}
                Some(o) => out.question(
                    &Question {
                        generation: o.generation + 1,
                        ..q
                    },
                    false,
                ),
                None => out.question(&q, false),
            }
        }
        for o in self
            .pile
            .questions
            .iter()
            .filter(|o| o.kind == QKind::Contradiction && o.is_open())
        {
            if o.pair.as_ref().is_some_and(|p| !pairs.contains(p)) {
                out.question(
                    &Question {
                        state: QState::Lifted,
                        by: by.into(),
                        ..o.clone()
                    },
                    false,
                );
            }
        }

        let usages = self.usages();
        let scopes: Vec<&[Usage]> = usages.values().map(Vec::as_slice).collect();
        let names: BTreeSet<String> = usages
            .values()
            .flatten()
            .filter_map(|u| well_formed(&u.name))
            .collect();
        let mut candidates = BTreeSet::new();
        for name in &names {
            let old = self.pile.question(&question_id(QKind::Promotion, name));
            let moot = old
                .filter(|o| o.state == QState::Moot)
                .map(|o| o.authors_at_moot.iter().cloned().collect());
            if !candidate(name, &tbox, &scopes, self.n, moot.as_ref()) {
                continue;
            }
            candidates.insert(name.clone());
            open += 1;
            match old {
                Some(o) if o.is_open() => {}
                _ => {
                    let q = Question::promotion(name, self.proposed(name, &tbox), by);
                    let generation = old.map_or(1, |o| o.generation + 1);
                    out.question(&Question { generation, ..q }, false);
                }
            }
        }
        for o in self
            .pile
            .questions
            .iter()
            .filter(|o| o.kind == QKind::Promotion && o.is_open())
        {
            if !candidates.contains(&o.key) {
                let authors: BTreeSet<String> = scopes
                    .iter()
                    .flat_map(|u| counting_authors(&o.key, u))
                    .chain(before.get(&o.key).into_iter().flatten().cloned())
                    .collect();
                let q = Question {
                    state: QState::Moot,
                    by: by.into(),
                    authors_at_moot: authors.into_iter().collect(),
                    ..o.clone()
                };
                out.question(&q, false);
            }
        }

        let mut ops = Vec::new();
        let total = open + self.alerts();
        let title = format!("Knowledge to arbitrate ({total})");
        let live = self.group_item.as_ref().filter(|(active, _)| *active);
        match (total > 0, live) {
            (true, None) => {
                let generation = self.pile.group.as_ref().map_or(1, |g| g.generation + 1);
                let item = group_item_id(generation);
                out.group(&Group {
                    generation,
                    item: item.clone(),
                });
                ops.push(ItemOp::Create {
                    id: Some(item),
                    kind: ItemType::PendingDecision,
                    title,
                    recipient: Recipient::Pilot,
                    origin_object: None,
                    parent: None,
                    due: None,
                    on_behalf_of_user: false,
                    options: Vec::new(),
                });
            }
            (true, Some((_, old))) if *old != title => ops.push(ItemOp::Update {
                id: self
                    .pile
                    .group
                    .as_ref()
                    .map(|g| g.item.clone())
                    .unwrap_or_default(),
                title: Some(title),
                kind: None,
                due: None,
            }),
            (false, Some(_)) => ops.push(ItemOp::SetStatus {
                id: self
                    .pile
                    .group
                    .as_ref()
                    .map(|g| g.item.clone())
                    .unwrap_or_default(),
                to: StoredStatus::Done,
            }),
            _ => {}
        }
        Planned {
            changes: out.changes,
            ops,
        }
    }
}

/// Counting authors per promotion name.
type Counting = BTreeMap<String, BTreeSet<String>>;

/// What the reconcile step adds to a batch.
pub struct Planned {
    pub changes: Vec<LocalChange>,
    pub ops: Vec<ItemOp>,
}

/// Applies `out` and `ops` with the question ops that follow from them, in one `apply_items`.
/// A failure of the batch with its question ops (a taken id after a race, no room for the extra
/// records) is retried once on a fresh read; if it still fails, the write goes through without question ops and `ctx.pending`
/// is set, never a refusal for it (INV-ST41-1; `memory reconcile` repairs, D-4).
pub async fn commit<S: Store>(
    store: &S,
    ctx: &Ctx<'_>,
    by: &str,
    out: Out,
    ops: Vec<ItemOp>,
) -> Result<(), Failure> {
    let titles: BTreeMap<String, String> = ops
        .iter()
        .filter_map(|op| match op {
            ItemOp::Create {
                id: Some(id),
                title,
                ..
            } => Some((id.clone(), title.clone())),
            _ => None,
        })
        .collect();
    let apply = |own: Vec<LocalChange>, ops: Vec<ItemOp>| async move {
        apply_items(
            store,
            ctx.clock,
            ctx.author,
            Actor::Foundation,
            own,
            &ops,
            &[],
        )
        .await
    };
    for _ in 0..2 {
        let mut snap = Snap::load(store).await?;
        let before = snap.counting();
        snap.apply(&out.events, &titles);
        let planned = snap.plan(by, ctx, &before);
        let own = out.changes.iter().cloned().chain(planned.changes).collect();
        let all = ops.iter().cloned().chain(planned.ops).collect();
        if apply(own, all).await.is_ok() {
            return Ok(());
        }
    }
    apply(out.changes, ops).await?;
    ctx.pending.set(true);
    Ok(())
}
