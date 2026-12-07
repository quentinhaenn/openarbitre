//! The snapshot of an incremental reconcile (ST-62): the neighbours of what a write touches,
//! read through `RecordIndex` and keyed reads, instead of the whole store.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{FACETS, Facet, RecordIndex, Store, StoreError};

use crate::contradict::Motif;
use crate::ops::{Pile, knowledge};
use crate::reconcile::{Snap, tail, text_of};
use crate::record::{
    self, Attestation, Ev, Knowledge, MemEdge, QKind, decode_attestation, decode_compatible,
    decode_edge, decode_knowledge,
};
use crate::tbox::{Sort, Tbox, normal_form, well_formed};

/// What an incremental reconcile is restricted to: the snapshot holds the neighbours of what the
/// write touches, not the store.
pub struct Part {
    /// Promotion names (normal form) whose usages the snapshot holds in full.
    pub(crate) names: BTreeSet<String>,
    /// Knowledge and edge ids whose alert may change.
    pub(crate) alert_ids: BTreeSet<String>,
    pub(crate) alerts_before: usize,
    pub(crate) stored_alerts: usize,
    pub(crate) open_before: usize,
}

const FROM: Facet = FACETS[0];
const TO: Facet = FACETS[1];
const TO_NORMAL: Facet = FACETS[2];
const NAME_NORMAL: Facet = FACETS[3];
const OF_KNOWLEDGE: Facet = FACETS[4];
const KINDS_NORMAL: Facet = FACETS[5];

/// Records read for the snapshot, each asked once.
struct Load<'a, S> {
    store: &'a S,
    know: BTreeMap<String, Knowledge>,
    titles: BTreeMap<String, String>,
    edges: BTreeMap<String, MemEdge>,
    atts: BTreeMap<String, Attestation>,
    asked: BTreeSet<(u8, String)>,
}

impl<S: Store + RecordIndex> Load<'_, S> {
    /// True the first time `(kind, id)` is asked.
    fn first(&mut self, kind: u8, id: &str) -> bool {
        self.asked.insert((kind, id.into()))
    }

    async fn knowledge(&mut self, id: &str) -> Result<Option<Knowledge>, StoreError> {
        if self.first(0, id)
            && let Some(k) = knowledge(self.store, id).await?
        {
            let st = self.store.state(&record::record("item", id)).await?;
            if let Some(t) = st.and_then(|s| text_of(&s, "title")) {
                self.titles.insert(id.into(), t);
            }
            self.know.insert(id.into(), k);
        }
        Ok(self.know.get(id).cloned())
    }

    async fn edge(&mut self, id: &str) -> Result<Option<MemEdge>, StoreError> {
        if self.first(1, id) {
            let st = self.store.state(&record::record(record::EDGE, id)).await?;
            if let Some(e) = st.and_then(|s| decode_edge(id, &s).ok()) {
                self.edges.insert(id.into(), e);
            }
        }
        Ok(self.edges.get(id).cloned())
    }

    async fn edges_by(&mut self, facet: &Facet, key: &str) -> Result<Vec<MemEdge>, StoreError> {
        let found: Vec<MemEdge> = self
            .store
            .lookup(facet, key)
            .await?
            .iter()
            .filter_map(|(r, s)| decode_edge(&r.id, s).ok())
            .collect();
        for e in &found {
            self.asked.insert((1, e.id.clone()));
            self.edges.insert(e.id.clone(), e.clone());
        }
        Ok(found)
    }

    async fn attestations_of(&mut self, id: &str) -> Result<(), StoreError> {
        if self.first(2, id) {
            for (r, s) in self.store.lookup(&OF_KNOWLEDGE, id).await? {
                if let Ok(a) = decode_attestation(&r.id, &s) {
                    self.atts.insert(a.id.clone(), a);
                }
            }
        }
        Ok(())
    }

    async fn attestation(&mut self, id: &str) -> Result<(), StoreError> {
        if self.first(3, id) {
            let st = self
                .store
                .state(&record::record(record::ATTESTATION, id))
                .await?;
            if let Some(a) = st.and_then(|s| decode_attestation(id, &s).ok()) {
                self.atts.insert(id.into(), a);
            }
        }
        Ok(())
    }

    /// `id`, its edges and their targets.
    async fn neighbourhood(&mut self, id: &str) -> Result<Vec<MemEdge>, StoreError> {
        self.knowledge(id).await?;
        let edges = if self.first(4, id) {
            self.edges_by(&FROM, id).await?
        } else {
            self.edges
                .values()
                .filter(|e| e.from == id)
                .cloned()
                .collect()
        };
        for e in &edges {
            self.knowledge(&e.to).await?;
        }
        Ok(edges)
    }

    /// Every usage of the promotion name `name`, and what `proposed` reads about it.
    async fn usage(&mut self, name: &str) -> Result<(), StoreError> {
        let mut edges = self.edges_by(&NAME_NORMAL, name).await?;
        let kind_of = self.edges_by(&TO_NORMAL, name).await?;
        edges.extend(kind_of.into_iter().filter(|e| e.name == "kind_of"));
        for (r, s) in self.store.lookup(&KINDS_NORMAL, name).await? {
            if decode_knowledge(&r.id, &s).is_ok() {
                self.knowledge(&r.id).await?;
                self.attestations_of(&r.id).await?;
            }
        }
        for e in edges {
            self.attestation(&e.attestation).await?;
            self.neighbourhood(&e.from).await?;
            self.neighbourhood(&e.to).await?;
        }
        Ok(())
    }
}

/// What the events of a write touch.
#[derive(Default)]
struct Seeds {
    /// Knowledge written, traced or attested.
    touched: BTreeSet<String>,
    /// Knowledge whose edges are read: touched ones, sources of touched edges, and more.
    subjects: BTreeSet<String>,
    /// Knowledge and edges whose alert may change.
    alert_ids: BTreeSet<String>,
    /// Names used by what is touched, before the promotion filter.
    raw_names: BTreeSet<String>,
}

impl Seeds {
    fn edge_names(&mut self, e: &MemEdge) {
        self.raw_names.insert(e.name.clone());
        if e.name == "kind_of" {
            self.raw_names.insert(e.to.clone());
        }
    }
}

impl<S: Store + RecordIndex> Load<'_, S> {
    async fn seeds(&mut self, events: &[Ev]) -> Result<Seeds, StoreError> {
        let mut seeds = Seeds::default();
        for ev in events {
            match ev {
                Ev::Knowledge { id, kinds, .. } => {
                    seeds.touched.insert(id.clone());
                    seeds.raw_names.extend(kinds.iter().cloned());
                }
                Ev::Trace { id, .. } => {
                    seeds.touched.insert(id.clone());
                }
                Ev::Attestation(a) => {
                    seeds.touched.insert(a.knowledge_id.clone());
                }
                Ev::Edge(e) => {
                    // The target's own edges give its classes to `proposed`.
                    seeds.subjects.extend([e.from.clone(), e.to.clone()]);
                    seeds.alert_ids.insert(e.id.clone());
                    seeds.edge_names(e);
                    self.edge(&e.id).await?;
                    self.knowledge(&e.to).await?;
                }
                Ev::Retire { id, .. } => {
                    seeds.alert_ids.insert(id.clone());
                    if let Some(e) = self.edge(id).await? {
                        seeds.subjects.insert(e.from.clone());
                        seeds.edge_names(&e);
                    }
                }
                Ev::Seen { id, .. } => {
                    seeds.alert_ids.insert(id.clone());
                }
                Ev::Version(_) | Ev::Compatible(_) | Ev::Question(_) => {}
            }
        }
        seeds.alert_ids.extend(seeds.touched.iter().cloned());
        seeds.subjects.extend(seeds.touched.iter().cloned());
        Ok(seeds)
    }

    /// Adds the subjects the pairs of the write depend on, and reads every subject's edges.
    async fn widen(
        &mut self,
        seeds: &mut Seeds,
        pile: &Pile,
        tbox: &Tbox,
    ) -> Result<(), StoreError> {
        // Edges into a touched knowledge that can make a pair: their sources are subjects too.
        let mut pairing: BTreeSet<String> = tbox
            .entries()
            .filter(|r| r.sort == Sort::Relation && r.single_valued)
            .map(|r| r.name.clone())
            .collect();
        pairing.insert("contradicts".into());
        for id in &seeds.touched {
            for e in self.edges_by(&TO, id).await? {
                if pairing.contains(&normal_form(&e.name)) {
                    seeds.subjects.insert(e.from);
                }
            }
        }
        // The open questions are re-checked against the same universe.
        let open = pile
            .questions
            .iter()
            .filter(|q| q.kind == QKind::Contradiction && q.is_open());
        for p in open.filter_map(|q| q.pair.as_ref()) {
            for id in [&p.a, &p.b] {
                if p.motif == Motif::Explicit {
                    seeds.subjects.insert(id.clone());
                } else if let Some(e) = self.edge(id).await? {
                    seeds.subjects.insert(e.from);
                }
            }
        }
        for s in seeds.subjects.clone() {
            let edges = self.neighbourhood(&s).await?;
            if seeds.touched.contains(&s) {
                edges.iter().for_each(|e| seeds.edge_names(e));
                let kinds = self.knowledge(&s).await?.map(|k| k.kinds);
                seeds.raw_names.extend(kinds.unwrap_or_default());
            }
        }
        Ok(())
    }

    /// Knowledge, attestations and edges needed to count the alerts of `ids`.
    async fn alerts(&mut self, ids: &BTreeSet<String>) -> Result<(), StoreError> {
        for id in ids {
            if self.knowledge(id).await?.is_some() {
                self.attestations_of(id).await?;
            }
            if let Some(e) = self.edge(id).await? {
                self.attestation(&e.attestation).await?;
            }
        }
        Ok(())
    }
}

/// Promotion names to reconcile: usable candidates among `raw`, and those with an open question.
fn promotion_names(pile: &Pile, tbox: &Tbox, raw: &BTreeSet<String>) -> BTreeSet<String> {
    let open = pile
        .questions
        .iter()
        .filter(|q| q.kind == QKind::Promotion && q.is_open());
    let mut names: BTreeSet<String> = open.map(|q| q.key.clone()).collect();
    names.extend(
        raw.iter()
            .filter_map(|n| well_formed(n))
            .filter(|n| tbox.entry(n).is_none() && !tbox.is_refused(n)),
    );
    names
}

impl Snap {
    /// The snapshot for the incremental reconcile of `events`, or `None` when only the full pass
    /// is right: no event, a vocabulary, compatibility or question change, or a group record that
    /// predates the alert count.
    pub async fn load_part<S: Store + RecordIndex>(
        store: &S,
        events: &[Ev],
    ) -> Result<Option<(Self, Part)>, StoreError> {
        let eligible = |e: &Ev| !matches!(e, Ev::Version(_) | Ev::Compatible(_) | Ev::Question(_));
        if events.is_empty() || !events.iter().all(eligible) {
            return Ok(None);
        }
        let mut pile = Pile::small(store).await?;
        if pile.group.is_some() && pile.group_alerts.is_none() {
            return Ok(None);
        }
        let tbox = pile.tbox();
        let compatible = store
            .records(record::MODULE, record::COMPATIBLE)
            .await?
            .iter()
            .filter_map(|(_, s)| decode_compatible(s).ok())
            .collect();
        let mut ld = Load {
            store,
            know: BTreeMap::new(),
            titles: BTreeMap::new(),
            edges: BTreeMap::new(),
            atts: BTreeMap::new(),
            asked: BTreeSet::new(),
        };
        let mut seeds = ld.seeds(events).await?;
        ld.widen(&mut seeds, &pile, &tbox).await?;
        let names = promotion_names(&pile, &tbox, &seeds.raw_names);
        // ponytail: a name used by many pieces and not yet promoted loads all its usages; small
        // categories are read whole (docs/decisions/ST-42-memory-vocabulary.md, ST-62 ceilings).
        for n in &names {
            ld.usage(n).await?;
        }
        ld.alerts(&seeds.alert_ids).await?;

        pile.attestations = ld.atts.into_values().collect();
        pile.attestations
            .sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        pile.edges = ld.edges.into_values().collect();
        let (group_item, n) = tail(store, &pile).await?;
        let open_before = pile.questions.iter().filter(|q| q.is_open()).count();
        let stored_alerts = usize::try_from(pile.group_alerts.unwrap_or(0)).unwrap_or(0);
        let snap = Self::from_parts(pile, ld.know, ld.titles, compatible, group_item, n);
        let alert_ids = seeds.alert_ids;
        let alerts_before = snap.alerts_of(&alert_ids);
        let part = Part {
            names,
            alert_ids,
            alerts_before,
            stored_alerts,
            open_before,
        };
        Ok(Some((snap, part)))
    }
}
