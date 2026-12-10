//! ST-121 T-1, T-2 red tests: the adjacency index and its constraints, on the SQLite store and on
//! `SimStore` alike (`kg-traversal.md` 2, 7). Locked: a coder never edits them.
#[path = "support/common.rs"]
mod common;

use arbitre_core::{
    ApplyError, Author, Bucket, ConstraintKind, DeviceId, Dir, EdgeIndex, LocalChange, Position,
    RecordId, Row, SimStore, Store, Value, Violation, encode, kg, ready,
};
use arbitre_sqlite::SqliteStore;
use common::{fresh_dir, open};

const P: &str = r#"["employer","P"]"#;
const ENV: &str = r#"["employer"]"#;

fn rec(category: &str, id: &str) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    }
}

fn put(out: &mut Vec<LocalChange>, r: &RecordId, field: &str, v: Value) {
    out.push(LocalChange {
        record: r.clone(),
        change: arbitre_core::Change::field(field, encode(&v).as_bytes()),
        author: Author::System,
    });
}

fn s(v: &str) -> Value {
    Value::Str(v.into())
}

fn scope(json: &str) -> Value {
    arbitre_core::decode(json).unwrap()
}

fn node(id: &str, class: &str, sc: &str) -> Vec<LocalChange> {
    let r = rec(kg::NODE, id);
    let mut out = vec![];
    put(&mut out, &r, kg::CLASS, s(class));
    put(&mut out, &r, kg::SCOPE, scope(sc));
    out
}

fn tid(a: &str, p: &str, b: &str) -> String {
    encode(&Value::List(vec![s(a), s(p), s(b)]))
}

/// A triple; `sc_a` / `sc_b` are `None` for a referenced end.
fn triple(a: &str, p: &str, b: &str, sc_a: Option<&str>, sc_b: Option<&str>) -> Vec<LocalChange> {
    let r = rec(kg::TRIPLE, &tid(a, p, b));
    let mut out = vec![];
    put(&mut out, &r, kg::S, s(a));
    put(&mut out, &r, kg::P, s(p));
    put(&mut out, &r, kg::O, s(b));
    if let Some(x) = sc_a {
        put(&mut out, &r, kg::SCOPE_S, scope(x));
    }
    if let Some(x) = sc_b {
        put(&mut out, &r, kg::SCOPE_O, scope(x));
    }
    out
}

fn tp(a: &str, p: &str, b: &str) -> Vec<LocalChange> {
    triple(a, p, b, Some(P), Some(P))
}

fn unlink(a: &str, p: &str, b: &str) -> Vec<LocalChange> {
    vec![LocalChange {
        record: rec(kg::TRIPLE, &tid(a, p, b)),
        change: arbitre_core::Change::Delete,
        author: Author::System,
    }]
}

fn trace(id: &str, nodeid: &str, withdrawn: bool) -> Vec<LocalChange> {
    let r = rec(kg::TRACE, id);
    let mut out = vec![];
    put(&mut out, &r, kg::NODE_OF, s(nodeid));
    put(&mut out, &r, kg::WITHDRAWN, Value::Bool(withdrawn));
    out
}

/// Runs `f` on a fresh `SimStore` and a fresh SQLite store.
fn both(tag: &str, f: impl Fn(&dyn Fx)) {
    f(&SimStore::new(DeviceId::from_u128(1)));
    f(&open(&fresh_dir(tag).join("store.db")));
}

/// Object-safe wrapper over the two stores (`ready` drives their futures).
trait Fx {
    fn w(&self, pt: u64, changes: Vec<LocalChange>) -> Result<(), ApplyError>;
    fn rows(&self, b: Bucket<'_>) -> Vec<String>;
    fn row(&self, b: Bucket<'_>, after: Option<&Row>) -> Option<Row>;
    fn head(&self, id: &str) -> String;
    fn violations(&self) -> Vec<Violation>;
    fn writes(&self) -> Vec<arbitre_core::Write>;
    fn merge(&self, w: &[arbitre_core::Write]);
}

impl<S: Store + EdgeIndex> Fx for S {
    fn w(&self, pt: u64, changes: Vec<LocalChange>) -> Result<(), ApplyError> {
        ready(self.apply_local(pt, &changes)).map(|_| ())
    }
    fn rows(&self, b: Bucket<'_>) -> Vec<String> {
        let mut out = vec![];
        let mut last: Option<Row> = None;
        while let Some(r) = self.row(b, last.as_ref()) {
            out.push(r.other.clone());
            last = Some(r);
            assert!(out.len() < 100, "runaway bucket");
        }
        out
    }
    fn row(&self, b: Bucket<'_>, after: Option<&Row>) -> Option<Row> {
        ready(self.next(&b, after)).unwrap()
    }
    fn head(&self, id: &str) -> String {
        ready(self.node_info(id)).unwrap().expect("a node").head
    }
    fn violations(&self) -> Vec<Violation> {
        ready(EdgeIndex::violations(self)).unwrap()
    }
    fn writes(&self) -> Vec<arbitre_core::Write> {
        ready(self.writes_since(Position(0)))
            .unwrap()
            .into_iter()
            .map(|(_, w)| w)
            .collect()
    }
    fn merge(&self, w: &[arbitre_core::Write]) {
        ready(self.apply(w)).unwrap();
    }
}

fn b<'a>(node: &'a str, sc: &'a str, rel: &'a str, dir: Dir, class: &'a str) -> Bucket<'a> {
    Bucket {
        node,
        scope: sc,
        rel,
        dir,
        class,
    }
}

fn cat(parts: &[Vec<LocalChange>]) -> Vec<LocalChange> {
    parts.concat()
}

fn decisions(f: &dyn Fx, ids: &[&str]) {
    let parts: Vec<_> = ids.iter().map(|i| node(i, "decision", P)).collect();
    f.w(1_000, cat(&parts)).unwrap();
}

#[test]
fn helpers_match_the_stored_forms() {
    assert_eq!(arbitre_core::scope_key("employer", Some("P")), P);
    assert_eq!(arbitre_core::scope_key("employer", None), ENV);
    for (id, class) in [
        ("sym:r1:rust:c::f", Some("symbol")),
        ("file:r1:src", Some("file")),
        ("repo:r1", Some("repository")),
        ("slot:ST-1", Some("slot")),
        ("spec:INV-1", Some("spec_item")),
        ("project:P", Some("project")),
        ("d1", None),
    ] {
        assert_eq!(arbitre_core::ref_class(id), class, "{id}");
    }
}

#[test]
fn a_triple_is_found_from_both_ends() {
    both("edge-ends", |f| {
        decisions(f, &["a", "b"]);
        f.w(2_000, tp("a", "complements", "b")).unwrap();
        assert_eq!(
            f.rows(b("a", P, "complements", Dir::Out, "decision")),
            ["b"]
        );
        assert_eq!(f.rows(b("b", P, "complements", Dir::In, "decision")), ["a"]);
        let row = f
            .row(b("a", P, "complements", Dir::Out, "decision"), None)
            .unwrap();
        assert_eq!(
            row.record,
            tid("a", "complements", "b"),
            "the triple's record"
        );
        assert!(
            f.rows(b("b", P, "complements", Dir::Out, "decision"))
                .is_empty()
        );
        assert!(
            f.rows(b("a", ENV, "complements", Dir::Out, "decision"))
                .is_empty(),
            "scope"
        );
        assert!(
            f.rows(b("a", P, "complements", Dir::Out, "finding"))
                .is_empty(),
            "class"
        );
    });
}

#[test]
fn a_referenced_end_lives_at_environment_level() {
    both("edge-ref", |f| {
        decisions(f, &["a"]);
        f.w(
            2_000,
            triple("a", "concerns", "sym:r1:rust:c::f", Some(P), None),
        )
        .unwrap();
        assert_eq!(
            f.rows(b("a", ENV, "concerns", Dir::Out, "symbol")),
            ["sym:r1:rust:c::f"]
        );
        assert_eq!(
            f.rows(b("sym:r1:rust:c::f", P, "concerns", Dir::In, "decision")),
            ["a"]
        );
    });
}

#[test]
fn newest_triple_first() {
    both("edge-recency", |f| {
        decisions(f, &["a", "b", "c", "d"]);
        f.w(2_000, tp("a", "derives_from", "c")).unwrap();
        f.w(3_000, tp("a", "derives_from", "b")).unwrap();
        f.w(4_000, tp("a", "derives_from", "d")).unwrap();
        assert_eq!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision")),
            ["d", "b", "c"]
        );
    });
}

#[test]
fn unlink_removes_both_rows() {
    both("edge-unlink", |f| {
        decisions(f, &["a", "b"]);
        f.w(2_000, tp("a", "derives_from", "b")).unwrap();
        f.w(3_000, unlink("a", "derives_from", "b")).unwrap();
        assert!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision"))
                .is_empty()
        );
        assert!(
            f.rows(b("b", P, "derives_from", Dir::In, "decision"))
                .is_empty()
        );
    });
}

#[test]
fn a_withdrawn_node_has_no_rows_until_restored() {
    both("edge-withdraw", |f| {
        decisions(f, &["a", "b"]);
        f.w(2_000, tp("a", "derives_from", "b")).unwrap();
        f.w(3_000, trace("t1", "b", true)).unwrap();
        assert!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision"))
                .is_empty()
        );
        assert!(
            f.rows(b("b", P, "derives_from", Dir::In, "decision"))
                .is_empty()
        );
        f.w(4_000, trace("t2", "b", false)).unwrap();
        assert_eq!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision")),
            ["b"]
        );
    });
}

#[test]
fn rows_of_a_chain_are_keyed_under_its_head() {
    both("edge-heads", |f| {
        decisions(f, &["a1", "a2", "a3", "a4", "x"]);
        f.w(2_000, tp("x", "derives_from", "a1")).unwrap();
        f.w(3_000, tp("a2", "supersedes", "a1")).unwrap();
        f.w(4_000, tp("a3", "supersedes", "a2")).unwrap();
        assert_eq!(f.head("a1"), "a3");
        assert_eq!(f.head("a3"), "a3");
        assert_eq!(
            f.rows(b("a3", P, "derives_from", Dir::In, "decision")),
            ["x"]
        );
        assert!(
            f.rows(b("a1", P, "derives_from", Dir::In, "decision"))
                .is_empty()
        );
        assert_eq!(
            f.rows(b("a2", P, "supersedes", Dir::Out, "decision")),
            ["a1"],
            "real ends"
        );
        f.w(5_000, tp("a4", "supersedes", "a3")).unwrap();
        assert_eq!(f.head("a1"), "a4");
        assert_eq!(
            f.rows(b("a4", P, "derives_from", Dir::In, "decision")),
            ["x"]
        );
        assert!(
            f.rows(b("a3", P, "derives_from", Dir::In, "decision"))
                .is_empty()
        );
    });
}

#[test]
fn a_triple_merged_before_its_node_is_indexed_when_the_node_arrives() {
    let src = SimStore::new(DeviceId::from_u128(7));
    Fx::w(
        &src,
        1_000,
        cat(&[node("a", "decision", P), node("b", "decision", P)]),
    )
    .unwrap();
    Fx::w(&src, 2_000, tp("a", "derives_from", "b")).unwrap();
    let all = Fx::writes(&src);
    let (nodes, triples): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|w| w.record.category == kg::NODE);
    both("edge-merge-order", |f| {
        f.merge(&triples);
        f.merge(&nodes);
        assert_eq!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision")),
            ["b"]
        );
    });
}

#[test]
fn the_sqlite_index_rebuilds_to_the_same_rows() {
    let path = fresh_dir("edge-rebuild").join("store.db");
    let st: SqliteStore = open(&path);
    Fx::w(
        &st,
        1_000,
        cat(&[node("a", "decision", P), node("b", "decision", P)]),
    )
    .unwrap();
    Fx::w(&st, 2_000, tp("a", "derives_from", "b")).unwrap();
    Fx::w(
        &st,
        3_000,
        triple("a", "concerns", "file:r1:src", Some(P), None),
    )
    .unwrap();
    let before = st.edge_rows().unwrap();
    assert_eq!(before.len(), 4, "two rows per triple: {before:?}");
    st.rebuild_edges().unwrap();
    assert_eq!(st.edge_rows().unwrap(), before);
}

// --- T-2: constraints in the write's transaction ---

fn violated(r: Result<(), ApplyError>) -> Vec<Violation> {
    match r {
        Err(ApplyError::Violated(v)) => v,
        other => panic!("expected Violated, got {other:?}"),
    }
}

#[test]
fn a_local_cycle_is_refused_whole() {
    both("edge-cycle", |f| {
        decisions(f, &["a", "b", "c"]);
        f.w(
            2_000,
            cat(&[tp("a", "derives_from", "b"), tp("b", "derives_from", "c")]),
        )
        .unwrap();
        let v = violated(f.w(
            3_000,
            cat(&[tp("c", "derives_from", "a"), tp("c", "complements", "a")]),
        ));
        assert_eq!(
            (v[0].rel.as_str(), v[0].kind),
            ("derives_from", ConstraintKind::Acyclic)
        );
        assert!(
            f.rows(b("c", P, "derives_from", Dir::Out, "decision"))
                .is_empty()
        );
        assert!(
            f.rows(b("c", P, "complements", Dir::Out, "decision"))
                .is_empty(),
            "all or none"
        );
    });
}

#[test]
fn a_diamond_is_not_a_cycle() {
    both("edge-diamond", |f| {
        decisions(f, &["a", "b", "c", "d"]);
        let edges = [("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")];
        let parts: Vec<_> = edges
            .iter()
            .map(|(x, y)| tp(x, "derives_from", y))
            .collect();
        f.w(2_000, cat(&parts)).unwrap();
        assert_eq!(
            f.rows(b("d", P, "derives_from", Dir::In, "decision")).len(),
            2
        );
    });
}

#[test]
fn one_active_answer_per_question() {
    both("edge-answers", |f| {
        let q = node("q", "question", P);
        f.w(
            1_000,
            cat(&[q, node("d1", "decision", P), node("d2", "decision", P)]),
        )
        .unwrap();
        f.w(2_000, tp("d1", "answers", "q")).unwrap();
        let v = violated(f.w(3_000, tp("d2", "answers", "q")));
        assert_eq!(
            (v[0].rel.as_str(), v[0].kind),
            ("answers", ConstraintKind::OneActiveIn)
        );
        f.w(4_000, trace("t1", "d1", true)).unwrap();
        f.w(5_000, tp("d2", "answers", "q")).unwrap();
    });
}

#[test]
fn supersedes_is_functional_both_ways() {
    both("edge-supersedes", |f| {
        decisions(f, &["a0", "a1", "a2", "a3"]);
        f.w(2_000, tp("a2", "supersedes", "a1")).unwrap();
        let v = violated(f.w(3_000, tp("a2", "supersedes", "a0")));
        assert_eq!(v[0].kind, ConstraintKind::Functional);
        let v = violated(f.w(4_000, tp("a3", "supersedes", "a1")));
        assert_eq!(v[0].kind, ConstraintKind::InverseFunctional);
    });
}

#[test]
fn a_merged_cycle_is_kept_and_listed() {
    let a = SimStore::new(DeviceId::from_u128(7));
    Fx::w(
        &a,
        1_000,
        cat(&[node("a", "decision", P), node("b", "decision", P)]),
    )
    .unwrap();
    Fx::w(&a, 2_000, tp("a", "derives_from", "b")).unwrap();
    let from_a = Fx::writes(&a);
    both("edge-merged-cycle", |f| {
        let nodes: Vec<_> = from_a
            .iter()
            .filter(|w| w.record.category == kg::NODE)
            .cloned()
            .collect();
        f.merge(&nodes);
        f.w(3_000, tp("b", "derives_from", "a")).unwrap();
        assert!(f.violations().is_empty());
        f.merge(&from_a);
        let mut want = vec![tid("a", "derives_from", "b"), tid("b", "derives_from", "a")];
        want.sort();
        assert_eq!(
            f.violations(),
            [Violation {
                rel: "derives_from".into(),
                kind: ConstraintKind::Acyclic,
                triples: want
            }]
        );
        assert_eq!(
            f.rows(b("a", P, "derives_from", Dir::Out, "decision")),
            ["b"],
            "kept"
        );
    });
}

// --- upkeep is incremental (`kg-traversal.md` 2.1, 2.3): a write costs what it changes ---

#[test]
fn upkeep_touches_only_what_the_write_changes() {
    let st: SqliteStore = open(&fresh_dir("edge-incremental").join("store.db"));
    let mut big: Vec<LocalChange> = vec![];
    for i in 0..300 {
        big.extend(node(&format!("n{i}"), "decision", P));
    }
    Fx::w(&st, 1_000, big).unwrap();
    let mut links: Vec<LocalChange> = vec![];
    for i in 0..300 {
        links.extend(triple(
            &format!("n{i}"),
            "concerns",
            &format!("file:r1:f{i}"),
            Some(P),
            None,
        ));
    }
    Fx::w(&st, 2_000, links).unwrap();

    Fx::w(
        &st,
        3_000,
        cat(&[
            node("x", "decision", P),
            triple("x", "concerns", "file:r1:z", Some(P), None),
        ]),
    )
    .unwrap();
    assert_eq!(st.edge_upkeep_rows(), 2, "one new triple: its two rows");

    let mut hub = node("h", "decision", P);
    for i in 0..10 {
        hub.extend(tp(&format!("n{i}"), "derives_from", "h"));
    }
    Fx::w(&st, 4_000, hub).unwrap();
    Fx::w(
        &st,
        5_000,
        cat(&[node("h2", "decision", P), tp("h2", "supersedes", "h")]),
    )
    .unwrap();
    let n = st.edge_upkeep_rows();
    assert!(
        n > 0 && n <= 22,
        "re-keying ten rows of the chain plus the supersedes rows: {n}"
    );

    Fx::w(&st, 6_000, trace("t1", "n20", true)).unwrap();
    assert!(
        st.edge_upkeep_rows() <= 2,
        "withdrawing a node with one triple"
    );
}

#[test]
fn a_merged_cycle_can_be_resolved_by_a_local_write() {
    let a = SimStore::new(DeviceId::from_u128(7));
    Fx::w(
        &a,
        1_000,
        cat(&[node("a", "decision", P), node("b", "decision", P)]),
    )
    .unwrap();
    Fx::w(&a, 2_000, tp("a", "derives_from", "b")).unwrap();
    let from_a = Fx::writes(&a);
    both("edge-resolve", |f| {
        let nodes: Vec<_> = from_a
            .iter()
            .filter(|w| w.record.category == kg::NODE)
            .cloned()
            .collect();
        f.merge(&nodes);
        f.w(3_000, tp("b", "derives_from", "a")).unwrap();
        f.merge(&from_a);
        assert_eq!(f.violations().len(), 1);
        f.w(4_000, node("c", "decision", P)).unwrap();
        f.w(5_000, trace("t1", "b", true))
            .expect("withdrawing a node of the cycle resolves it");
        assert!(f.violations().is_empty());
    });
}

/// A store where `d2 answers q` was written locally and `d1 answers q` merged after it: one
/// `answers` violation on the chain of `q`.
fn merged_answers(f: &dyn Fx, from_a: &[arbitre_core::Write]) {
    let nodes: Vec<_> = from_a
        .iter()
        .filter(|w| w.record.category == kg::NODE)
        .cloned()
        .collect();
    f.merge(&nodes);
    f.w(3_000, tp("d2", "answers", "q")).unwrap();
    f.merge(from_a);
    assert_eq!(f.violations().len(), 1);
}

fn answered_on_a() -> Vec<arbitre_core::Write> {
    let a = SimStore::new(DeviceId::from_u128(7));
    Fx::w(
        &a,
        1_000,
        cat(&[
            node("q", "question", P),
            node("d1", "decision", P),
            node("d2", "decision", P),
        ]),
    )
    .unwrap();
    Fx::w(&a, 2_000, tp("d1", "answers", "q")).unwrap();
    Fx::writes(&a)
}

#[test]
fn supersedes_is_accepted_on_a_chain_in_a_merged_violation() {
    let from_a = answered_on_a();
    both("edge-supersede-violated", |f| {
        merged_answers(f, &from_a);
        f.w(
            4_000,
            cat(&[node("q2", "question", P), tp("q2", "supersedes", "q")]),
        )
        .expect("the violation exists before the write: it is not new");
        assert_eq!(f.head("q"), "q2");
        let v = f.violations();
        assert_eq!(v.len(), 1, "still listed: {v:?}");
        assert_eq!(v[0].kind, ConstraintKind::OneActiveIn);
    });
}

#[test]
fn a_supersedes_that_creates_a_violation_is_still_refused() {
    both("edge-supersede-new", |f| {
        f.w(
            1_000,
            cat(&[
                node("qa", "question", P),
                node("qb", "question", P),
                node("da", "decision", P),
                node("db", "decision", P),
            ]),
        )
        .unwrap();
        f.w(
            2_000,
            cat(&[tp("da", "answers", "qa"), tp("db", "answers", "qb")]),
        )
        .unwrap();
        let v = violated(f.w(3_000, tp("qb", "supersedes", "qa")));
        assert_eq!(
            (v[0].rel.as_str(), v[0].kind),
            ("answers", ConstraintKind::OneActiveIn)
        );
        assert!(f.violations().is_empty());
    });
}
