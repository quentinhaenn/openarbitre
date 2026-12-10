//! ST-121 T-3, T-4 red tests: best-first search, the three automata, `context_for`
//! (`kg-traversal.md` 3 to 5). On `SimStore`. Locked: a coder never edits them.

use std::cell::RefCell;
use std::collections::BTreeMap;

use arbitre_core::{
    Author, Bucket, DeviceId, Dir, EdgeIndex, NodeInfo, Row, SimStore, StoreError, Violation,
    ready, scope_key,
};
use arbitre_memory::kg::Scope;
use arbitre_memory::kg::automata::{self, Automaton, START, Step};
use arbitre_memory::kg::context::{Anchors, ContextPick, Freshness, context_for};
use arbitre_memory::kg::fact::{self, By, Fact, NodeFact, TraceFact, TripleFact};
use arbitre_memory::kg::search::{Pick, search};
use arbitre_memory::kg::tbox::{Class, Polarity, Rel};

fn p() -> Scope {
    Scope::project("employer", "P")
}

fn readable() -> Vec<String> {
    vec![
        scope_key("employer", None),
        scope_key("employer", Some("P")),
    ]
}

fn nodef(id: &str, class: Class) -> Fact {
    let polarity =
        matches!(class, Class::Finding | Class::Hypothesis).then_some(Polarity::Negative);
    Fact::Node(NodeFact {
        id: id.into(),
        class,
        scope: p(),
        statement: format!("statement {id}"),
        polarity,
        name: None,
        by: By::Pilot,
    })
}

fn is_ref(id: &str) -> bool {
    arbitre_core::ref_class(id).is_some()
}

fn triplef(s: &str, rel: Rel, o: &str, revision: &[(&str, &str)]) -> Fact {
    Fact::Triple(TripleFact {
        s: s.into(),
        p: rel,
        o: o.into(),
        scope_s: (!is_ref(s)).then(p),
        scope_o: (!is_ref(o)).then(p),
        revision: revision
            .iter()
            .map(|(a, h)| (a.to_string(), h.to_string()))
            .collect(),
        by: By::Pilot,
    })
}

fn t(s: &str, rel: Rel, o: &str) -> Fact {
    triplef(s, rel, o, &[])
}

fn w(st: &SimStore, pt: u64, facts: Vec<Fact>) {
    ready(fact::write(st, pt, &facts, Author::UiUser)).unwrap();
}

fn store() -> SimStore {
    SimStore::new(DeviceId::from_u128(1))
}

fn ids(picks: &[Pick]) -> Vec<(&str, u32, &str)> {
    picks
        .iter()
        .map(|p| (p.node.as_str(), p.cost, p.reason))
        .collect()
}

/// Counts `next` calls and records the scopes of the buckets opened.
struct Spy<'a> {
    inner: &'a SimStore,
    calls: RefCell<usize>,
    scopes: RefCell<Vec<String>>,
}

impl EdgeIndex for Spy<'_> {
    async fn next(&self, b: &Bucket<'_>, after: Option<&Row>) -> Result<Option<Row>, StoreError> {
        *self.calls.borrow_mut() += 1;
        self.scopes.borrow_mut().push(b.scope.to_string());
        self.inner.next(b, after).await
    }
    async fn node_info(&self, id: &str) -> Result<Option<NodeInfo>, StoreError> {
        self.inner.node_info(id).await
    }
    async fn violations(&self) -> Result<Vec<Violation>, StoreError> {
        EdgeIndex::violations(self.inner).await
    }
    async fn refs_with_prefix(&self, prefix: &str) -> Result<Vec<String>, StoreError> {
        self.inner.refs_with_prefix(prefix).await
    }
}

fn spy(st: &SimStore) -> Spy<'_> {
    Spy {
        inner: st,
        calls: RefCell::new(0),
        scopes: RefCell::new(vec![]),
    }
}

fn step(from: &'static str, rel: Rel, cost: u32, to: &'static str) -> Step {
    Step {
        from,
        rel,
        dir: Dir::Out,
        classes: vec![Class::Decision],
        cost,
        to,
    }
}

/// `start --derives_from/1--> a`, `start --complements/0--> b`; both accepting.
fn two_ways() -> Automaton {
    Automaton {
        initial: vec![START],
        accepting: vec![("a", "first"), ("b", "second")],
        steps: vec![
            step(START, Rel::DerivesFrom, 1, "a"),
            step(START, Rel::Complements, 3, "b"),
        ],
    }
}

#[test]
fn the_k_cheapest_without_reading_a_large_bucket() {
    let st = store();
    let mut facts = vec![nodef("a", Class::Decision), nodef("z", Class::Decision)];
    for i in 0..1000 {
        facts.push(nodef(&format!("d{i:04}"), Class::Decision));
    }
    w(&st, 1_000, facts);
    let links: Vec<Fact> = (0..1000)
        .map(|i| t("a", Rel::DerivesFrom, &format!("d{i:04}")))
        .collect();
    w(&st, 2_000, links);
    w(&st, 3_000, vec![t("a", Rel::Complements, "z")]);
    let cheap = Automaton {
        initial: vec![START],
        accepting: vec![("x", "near"), ("y", "far")],
        steps: vec![
            step(START, Rel::Complements, 0, "x"),
            step(START, Rel::DerivesFrom, 1, "y"),
        ],
    };
    let s = spy(&st);
    let got = ready(search(&s, &readable(), &cheap, &[("a".into(), START)], 3)).unwrap();
    assert_eq!(
        ids(&got),
        [("z", 0, "near"), ("d0999", 1, "far"), ("d0998", 1, "far")]
    );
    assert!(
        *s.calls.borrow() < 12,
        "read only what the budget needs: {}",
        s.calls.borrow()
    );
}

#[test]
fn unreadable_buckets_are_never_opened() {
    let st = store();
    w(
        &st,
        1_000,
        vec![nodef("a", Class::Decision), nodef("b", Class::Decision)],
    );
    w(&st, 2_000, vec![t("a", Rel::DerivesFrom, "b")]);
    let s = spy(&st);
    let env_only = vec![scope_key("employer", None)];
    let got = ready(search(
        &s,
        &env_only,
        &two_ways(),
        &[("a".into(), START)],
        10,
    ))
    .unwrap();
    assert!(got.is_empty());
    let p_key = scope_key("employer", Some("P"));
    assert!(
        s.scopes.borrow().iter().all(|k| *k != p_key),
        "{:?}",
        s.scopes.borrow()
    );
}

#[test]
fn a_node_is_reported_once_at_its_cheapest_state() {
    let st = store();
    w(
        &st,
        1_000,
        vec![nodef("s", Class::Decision), nodef("x", Class::Decision)],
    );
    w(
        &st,
        2_000,
        vec![t("s", Rel::DerivesFrom, "x"), t("s", Rel::Complements, "x")],
    );
    let got = ready(search(
        &st,
        &readable(),
        &two_ways(),
        &[("s".into(), START)],
        10,
    ))
    .unwrap();
    assert_eq!(ids(&got), [("x", 1, "first")]);
}

#[test]
fn ties_go_to_the_most_recent_link() {
    let st = store();
    w(
        &st,
        1_000,
        vec![
            nodef("a", Class::Decision),
            nodef("b", Class::Decision),
            nodef("c", Class::Decision),
            nodef("d", Class::Decision),
        ],
    );
    w(&st, 2_000, vec![t("a", Rel::DerivesFrom, "c")]);
    w(&st, 3_000, vec![t("a", Rel::DerivesFrom, "b")]);
    w(&st, 4_000, vec![t("a", Rel::DerivesFrom, "d")]);
    let got = ready(search(
        &st,
        &readable(),
        &two_ways(),
        &[("a".into(), START)],
        10,
    ))
    .unwrap();
    assert_eq!(
        ids(&got),
        [("d", 1, "first"), ("b", 1, "first"), ("c", 1, "first")]
    );
}

#[test]
fn an_old_version_is_reported_as_its_head() {
    let st = store();
    w(
        &st,
        1_000,
        vec![
            nodef("x", Class::Decision),
            nodef("a1", Class::Decision),
            nodef("a2", Class::Decision),
        ],
    );
    w(&st, 2_000, vec![t("x", Rel::DerivesFrom, "a1")]);
    w(&st, 3_000, vec![t("a2", Rel::Supersedes, "a1")]);
    let got = ready(search(
        &st,
        &readable(),
        &two_ways(),
        &[("x".into(), START)],
        10,
    ))
    .unwrap();
    assert_eq!(ids(&got), [("a2", 1, "first")]);
}

#[test]
fn neighbourhood_zero_is_empty_and_lineage_climbs() {
    let st = store();
    w(
        &st,
        1_000,
        vec![
            nodef("d1", Class::Decision),
            nodef("d2", Class::Decision),
            nodef("q1", Class::Question),
            nodef("f", Class::Finding),
        ],
    );
    w(
        &st,
        2_000,
        vec![
            t("d2", Rel::DerivesFrom, "d1"),
            t("d1", Rel::Answers, "q1"),
            t("f", Rel::Concerns, "file:r1:a"),
            t("f", Rel::Motivates, "d1"),
        ],
    );
    let none = ready(search(
        &st,
        &readable(),
        &automata::neighbourhood(0),
        &[("d2".into(), START)],
        10,
    ))
    .unwrap();
    assert!(none.is_empty());
    let one = ready(search(
        &st,
        &readable(),
        &automata::neighbourhood(1),
        &[("d2".into(), START)],
        10,
    ))
    .unwrap();
    assert_eq!(ids(&one), [("d1", 1, "hop1")]);
    let lin = ready(search(
        &st,
        &readable(),
        &automata::lineage(),
        &[("d2".into(), START)],
        10,
    ))
    .unwrap();
    assert_eq!(
        ids(&lin),
        [
            ("d1", 1, "ancestor"),
            ("f", 2, "motive"),
            ("q1", 2, "question")
        ]
    );
}

struct FakeAnchors(BTreeMap<String, String>);

impl Anchors for FakeAnchors {
    fn current_hash(&self, anchor: &str) -> Option<String> {
        self.0.get(anchor).cloned()
    }
}

const SYM: &str = "sym:r1:rust:arbitre_diff::checkout::with_checkout";

/// The worked example of `kg-traversal.md` 3.4, plus a contradicted decision.
fn example() -> SimStore {
    let st = store();
    w(
        &st,
        1_000,
        vec![
            nodef("f1", Class::Finding),
            nodef("d2", Class::Decision),
            nodef("d1", Class::Decision),
            nodef("d3", Class::Decision),
            nodef("d4", Class::Decision),
        ],
    );
    w(
        &st,
        2_000,
        vec![
            triplef("f1", Rel::Concerns, SYM, &[(SYM, "h1")]),
            t("f1", Rel::Motivates, "d2"),
            t("d2", Rel::DerivesFrom, "d1"),
            t("d2", Rel::Contradicts, "d3"),
            t("d3", Rel::DerivesFrom, "d4"),
        ],
    );
    st
}

fn picks(v: &[ContextPick]) -> Vec<(&str, &str)> {
    v.iter().map(|p| (p.node.as_str(), p.reason)).collect()
}

fn anchors(h: Option<&str>) -> FakeAnchors {
    FakeAnchors(
        h.map(|h| BTreeMap::from([(SYM.to_string(), h.to_string())]))
            .unwrap_or_default(),
    )
}

#[test]
fn context_follows_the_worked_example() {
    let st = example();
    let got = ready(context_for(
        &st,
        &readable(),
        &anchors(Some("h1")),
        &[SYM.into()],
        &[],
        &[],
        None,
        20,
    ))
    .unwrap();
    assert_eq!(
        picks(&got),
        [
            ("f1", "symbol"),
            ("d2", "motivated"),
            ("d3", "conflict"),
            ("d1", "ancestor")
        ]
    );
    assert!(
        got.iter().all(|p| p.node != "d4"),
        "a contradicting decision is not expanded"
    );
    assert_eq!(got[0].freshness, Freshness::Fresh);
}

#[test]
fn freshness_follows_the_anchor_hash() {
    let st = example();
    let first = |a: &FakeAnchors| {
        ready(context_for(
            &st,
            &readable(),
            a,
            &[SYM.into()],
            &[],
            &[],
            None,
            1,
        ))
        .unwrap()[0]
            .freshness
    };
    assert_eq!(first(&anchors(Some("h1"))), Freshness::Fresh);
    assert_eq!(first(&anchors(Some("h2"))), Freshness::ToRecheck);
    assert_eq!(first(&anchors(None)), Freshness::Unresolved);
}

#[test]
fn a_directory_seed_matches_its_files_only() {
    let st = store();
    w(
        &st,
        1_000,
        vec![nodef("n2", Class::Decision), nodef("n3", Class::Decision)],
    );
    w(
        &st,
        2_000,
        vec![
            t("n2", Rel::Concerns, "file:r1:src/a.rs"),
            t("n3", Rel::Concerns, "file:r1:srcx.rs"),
        ],
    );
    let got = ready(context_for(
        &st,
        &readable(),
        &anchors(None),
        &[],
        &[],
        &["file:r1:src".into()],
        None,
        20,
    ))
    .unwrap();
    assert_eq!(picks(&got), [("n2", "file")]);
}

#[test]
fn a_withdrawn_node_is_never_picked() {
    let st = example();
    w(
        &st,
        3_000,
        vec![Fact::Trace(TraceFact {
            id: "t1".into(),
            node: "d2".into(),
            withdrawn: true,
            by: By::Pilot,
        })],
    );
    let got = ready(context_for(
        &st,
        &readable(),
        &anchors(Some("h1")),
        &[SYM.into()],
        &[],
        &[],
        None,
        20,
    ))
    .unwrap();
    assert_eq!(picks(&got), [("f1", "symbol")]);
}

#[test]
fn ties_across_buckets_go_to_the_most_recent_link() {
    let st = store();
    w(
        &st,
        1_000,
        vec![
            nodef("s", Class::Decision),
            nodef("m", Class::Decision),
            nodef("z", Class::Decision),
        ],
    );
    w(&st, 2_000, vec![t("s", Rel::Complements, "m")]);
    w(&st, 3_000, vec![t("s", Rel::DerivesFrom, "z")]);
    let equal = Automaton {
        initial: vec![START],
        accepting: vec![("a", "first"), ("b", "second")],
        steps: vec![
            step(START, Rel::DerivesFrom, 1, "a"),
            step(START, Rel::Complements, 1, "b"),
        ],
    };
    let got = ready(search(&st, &readable(), &equal, &[("s".into(), START)], 10)).unwrap();
    assert_eq!(
        ids(&got),
        [("z", 1, "first"), ("m", 1, "second")],
        "newer first, not smaller id"
    );
}

#[test]
fn freshness_reads_the_revision_of_a_triple_written_on_an_older_version() {
    let st = store();
    w(
        &st,
        1_000,
        vec![nodef("d1", Class::Decision), nodef("d2", Class::Decision)],
    );
    w(
        &st,
        2_000,
        vec![triplef("d1", Rel::Concerns, SYM, &[(SYM, "h1")])],
    );
    w(&st, 3_000, vec![t("d2", Rel::Supersedes, "d1")]);
    let first = |a: &FakeAnchors| {
        let got = ready(context_for(
            &st,
            &readable(),
            a,
            &[SYM.into()],
            &[],
            &[],
            None,
            5,
        ))
        .unwrap();
        assert_eq!(got[0].node, "d2", "the head is picked");
        got[0].freshness
    };
    assert_eq!(first(&anchors(Some("h1"))), Freshness::Fresh);
    assert_eq!(first(&anchors(Some("h2"))), Freshness::ToRecheck);
    assert_eq!(first(&anchors(None)), Freshness::Unresolved);
}
