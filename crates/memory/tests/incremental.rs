//! ST-62: the incremental reconcile of a write gives the stored state of the full one.
//! Two stores take the same random writes, one reconciling the neighbours of each write, one the
//! whole store; their questions, items and group record must be equal after every step.

use std::cell::Cell;
use std::collections::BTreeMap;

use arbitre_core::{Author, DeviceId, SimClock, SimStore, Store, ready};
use arbitre_memory::answer;
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::{Attest, Project, QKind};
use arbitre_memory::tbox::Entry;
use proptest::prelude::*;

struct Side {
    store: SimStore,
    clock: SimClock,
    n: Cell<u32>,
    full: bool,
}

impl Side {
    fn new(full: bool) -> Self {
        Self {
            store: SimStore::new(DeviceId::from_u128(1)),
            clock: SimClock::new(1_000),
            n: Cell::new(0),
            full,
        }
    }

    fn ctx(&self) -> Ctx<'_> {
        self.clock.advance(1);
        self.n.set(self.n.get() + 1);
        let seed: &'static str = Box::leak(format!("seed-{}", self.n.get()).into_boxed_str());
        let c = Ctx::new(&self.clock, Author::CliUser, seed);
        if self.full { c.full() } else { c }
    }

    /// Text fields of every question, item and the group record, by record.
    fn dump(&self) -> BTreeMap<String, BTreeMap<String, String>> {
        let mut out = BTreeMap::new();
        for category in ["memory-question", "item"] {
            for (r, st) in ready(self.store.records("arbitre", category)).unwrap() {
                let fields = st
                    .fields
                    .keys()
                    .filter_map(|f| st.text(&f.0).map(|t| (f.0.clone(), t)))
                    .collect();
                out.insert(format!("{category}/{}", r.id), fields);
            }
        }
        out
    }
}

fn project() -> Project {
    Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec!["r1".into()],
    }
}

const KINDS: [&str; 5] = ["finding", "debt", "Debt", "trap", "DEBT "];
const AUTHORS: [(&str, bool); 5] = [
    ("user", true),
    ("s-0", true),
    ("s-1", true),
    ("s-2", true),
    ("s-3", false),
];
const LINKS: [&str; 3] = ["contradicts", "depends_on", "derived_from"];
const CLASSES: [&str; 3] = ["deprecated", "maintained", "widget"];

#[derive(Debug, Clone)]
enum Step {
    Say(usize, usize, Option<(usize, usize)>),
    Classify(usize, usize, usize),
    Withdraw(usize, bool),
    WithdrawEdge(usize),
    Confirm(usize, usize),
    Seen(usize),
    Relation(bool),
    Disjoint,
    Reconcile,
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        4 => (0..KINDS.len(), 0..AUTHORS.len(), proptest::option::of((0..LINKS.len(), 0..16usize)))
            .prop_map(|(k, a, l)| Step::Say(k, a, l)),
        3 => (0..2usize, 0..CLASSES.len(), 0..AUTHORS.len()).prop_map(|(f, c, a)| Step::Classify(f, c, a)),
        3 => (0..16usize, any::<bool>()).prop_map(|(i, on)| Step::Withdraw(i, on)),
        1 => (0..16usize).prop_map(Step::WithdrawEdge),
        1 => (0..16usize, 0..AUTHORS.len()).prop_map(|(i, a)| Step::Confirm(i, a)),
        1 => (0..16usize).prop_map(Step::Seen),
        1 => any::<bool>().prop_map(Step::Relation),
        1 => Just(Step::Disjoint),
        1 => Just(Step::Reconcile),
    ];
    proptest::collection::vec(step, 1..24)
}

fn attest(a: usize) -> Attest {
    let (author, verified) = AUTHORS[a];
    Attest {
        author: author.into(),
        verified,
        tool: None,
        revision: None,
        fingerprints: None,
    }
}

/// One step on one side; the error ids of refused writes are part of the result.
fn run(side: &Side, ids: &mut Vec<String>, edges: &mut Vec<String>, step: &Step) -> String {
    let p = project();
    let pick = |v: &[String], i: usize| v.get(i % v.len().max(1)).cloned();
    let res: Result<String, String> = match step {
        Step::Say(k, a, link) => {
            let links = link
                .and_then(|(n, t)| pick(ids, t).map(|t| (LINKS[n].to_string(), t)))
                .into_iter()
                .collect();
            let req = AssertReq {
                kinds: vec![KINDS[*k].into()],
                statement: format!("claim {}", ids.len()),
                concerns: vec![],
                links,
                attest: attest(*a),
            };
            ready(ops::assert(&side.store, &side.ctx(), &p, &req))
                .inspect(|id| ids.push(id.clone()))
                .map_err(|e| format!("{e:?}"))
        }
        Step::Classify(f, c, a) => {
            let loc = Locator::parse(&format!("r1:src/f{f}"), &p.repos).unwrap();
            let r = ready(ops::classify(
                &side.store,
                &side.ctx(),
                &p,
                &loc,
                CLASSES[*c],
                &attest(*a),
            ));
            r.map(|(id, _)| {
                if !ids.contains(&id) {
                    ids.push(id.clone());
                }
                id
            })
            .map_err(|e| format!("{e:?}"))
        }
        Step::Withdraw(i, on) => pick(ids, *i).map_or(Ok(String::new()), |id| {
            ready(ops::withdraw(&side.store, &side.ctx(), &id, "s-0", *on))
                .map(|()| id)
                .map_err(|e| format!("{e:?}"))
        }),
        Step::WithdrawEdge(i) => pick(edges, *i).map_or(Ok(String::new()), |id| {
            ready(ops::withdraw_edge(&side.store, &side.ctx(), &id, "s-0"))
                .map(|()| id)
                .map_err(|e| format!("{e:?}"))
        }),
        Step::Confirm(i, a) => pick(ids, *i).map_or(Ok(String::new()), |id| {
            ready(ops::confirm(
                &side.store,
                &side.ctx(),
                &p.scope(),
                &id,
                &attest(*a),
            ))
            .map(|()| id)
            .map_err(|e| format!("{e:?}"))
        }),
        Step::Seen(i) => pick(ids, *i).map_or(Ok(String::new()), |id| {
            ready(ops::seen(&side.store, &side.ctx(), &id))
                .map(|()| id)
                .map_err(|e| format!("{e:?}"))
        }),
        Step::Relation(sv) => {
            let e = Entry::relation("depends_on", &[], &[], *sv);
            ready(answer::set_entry(&side.store, &side.ctx(), e))
                .map(|n| n.to_string())
                .map_err(|e| format!("{e:?}"))
        }
        Step::Disjoint => {
            let mut e = Entry::class("maintained");
            e.disjoint_with = vec!["deprecated".into()];
            let _ = ready(answer::set_entry(
                &side.store,
                &side.ctx(),
                Entry::class("deprecated"),
            ));
            ready(answer::set_entry(&side.store, &side.ctx(), e))
                .map(|n| n.to_string())
                .map_err(|e| format!("{e:?}"))
        }
        Step::Reconcile => ready(ops::reconcile(&side.store, &side.ctx(), "user"))
            .map(|()| String::new())
            .map_err(|e| format!("{e:?}")),
    };
    // Edges of the new knowledge, for the retire steps.
    if let Some(id) = ids.last()
        && matches!(step, Step::Say(..) | Step::Classify(..))
        && let Ok(v) = ready(ops::read(&side.store, &p.scope(), id))
    {
        for e in v.edges {
            if !edges.contains(&e.edge.id) {
                edges.push(e.edge.id.clone());
            }
        }
    }
    format!("{res:?}")
}

fn open_questions(side: &Side) -> usize {
    ready(answer::questions(&side.store))
        .unwrap()
        .iter()
        .filter(|q| q.is_open() && matches!(q.kind, QKind::Contradiction | QKind::Promotion))
        .count()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn incremental_reconcile_equals_the_full_one(plan in steps()) {
        let (inc, full) = (Side::new(false), Side::new(true));
        let (mut ids_i, mut edges_i, mut ids_f, mut edges_f) = (vec![], vec![], vec![], vec![]);
        for step in &plan {
            let a = run(&inc, &mut ids_i, &mut edges_i, step);
            let b = run(&full, &mut ids_f, &mut edges_f, step);
            prop_assert_eq!(a, b, "result of {:?}", step);
            prop_assert_eq!(inc.dump(), full.dump(), "state after {:?}", step);
            prop_assert_eq!(open_questions(&inc), open_questions(&full));
        }
    }
}

/// The scenario the property is for, written out: contradictions, a promotion and an alert,
/// then the full pass finds nothing left to write.
#[test]
fn a_full_pass_after_incremental_writes_changes_nothing() {
    let (inc, full) = (Side::new(false), Side::new(true));
    let p = project();
    let say = |s: &Side, kinds: &[&str], by: usize, links: Vec<(String, String)>| {
        let req = AssertReq {
            kinds: kinds.iter().map(|k| (*k).into()).collect(),
            statement: format!("claim {}", s.n.get()),
            concerns: vec![],
            links,
            attest: attest(by),
        };
        ready(ops::assert(&s.store, &s.ctx(), &p, &req)).unwrap()
    };
    for s in [&inc, &full] {
        let a = say(s, &["finding"], 0, vec![]);
        say(s, &["finding"], 1, vec![("contradicts".into(), a.clone())]);
        for who in 1..4 {
            say(s, &["debt"], who, vec![]);
        }
        ready(ops::withdraw(&s.store, &s.ctx(), &a, "s-0", true)).unwrap();
        ready(ops::withdraw(&s.store, &s.ctx(), &a, "s-0", false)).unwrap();
    }
    assert_eq!(inc.dump(), full.dump());
    let before = inc.dump();
    ready(ops::reconcile(&inc.store, &inc.ctx(), "user")).unwrap();
    assert_eq!(inc.dump(), before, "the full pass has nothing left to do");
    assert!(
        before.keys().any(|k| k.starts_with("memory-question/")),
        "the scenario raised questions"
    );
}

/// Counterexample of #285: found by the property, replayed here step by step.
#[test]
fn issue_285_plan_keeps_both_sides_equal() {
    use Step::*;
    let plan = [
        Say(0, 0, None),
        Classify(0, 0, 0),
        Say(0, 0, None),
        Disjoint,
        Say(0, 0, None),
        Say(0, 0, None),
        Say(0, 0, None),
        Say(1, 3, Some((1, 2))),
        Say(0, 0, Some((1, 6))),
        Say(0, 1, Some((1, 9))),
    ];
    let (inc, full) = (Side::new(false), Side::new(true));
    let (mut ids_i, mut edges_i, mut ids_f, mut edges_f) = (vec![], vec![], vec![], vec![]);
    for (n, step) in plan.iter().enumerate() {
        let a = run(&inc, &mut ids_i, &mut edges_i, step);
        let b = run(&full, &mut ids_f, &mut edges_f, step);
        assert_eq!(a, b, "result of step {n}");
        assert_eq!(inc.dump(), full.dump(), "state after step {n}: {step:?}");
    }
}
