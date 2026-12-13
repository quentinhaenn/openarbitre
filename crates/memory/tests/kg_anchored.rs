//! ST-196 PR 1 red test: the files an active node anchors (RG-196-15). On `SimStore`. Locked: a
//! coder never edits it.

use anvil_core::{Author, DeviceId, SimStore, ready, scope_key};
use anvil_memory::kg::Scope;
use anvil_memory::kg::context::anchored_files;
use anvil_memory::kg::fact::{self, By, Fact, NodeFact, TraceFact, TripleFact};
use anvil_memory::kg::tbox::{Class, Polarity, Rel};

fn p() -> Scope {
    Scope::project("employer", "P")
}

fn readable() -> Vec<String> {
    vec![
        scope_key("employer", None),
        scope_key("employer", Some("P")),
    ]
}

fn node(id: &str, class: Class) -> Fact {
    let polarity = matches!(class, Class::Finding).then_some(Polarity::Negative);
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

fn edge(s: &str, rel: Rel, o: &str) -> Fact {
    let is_ref = |x: &str| anvil_core::ref_class(x).is_some();
    Fact::Triple(TripleFact {
        s: s.into(),
        p: rel,
        o: o.into(),
        scope_s: (!is_ref(s)).then(p),
        scope_o: (!is_ref(o)).then(p),
        revision: Default::default(),
        by: By::Pilot,
    })
}

fn w(st: &SimStore, pt: u64, facts: Vec<Fact>) {
    ready(fact::write(st, pt, &facts, Author::UiUser)).unwrap();
}

fn names(set: std::collections::BTreeSet<String>) -> Vec<String> {
    set.into_iter().collect()
}

#[test]
fn only_files_of_the_repository_that_an_active_node_anchors_count() {
    let st = SimStore::new(DeviceId::from_u128(1));
    w(
        &st,
        1_000,
        vec![
            node("d1", Class::Decision),
            node("f1", Class::Finding),
            node("c1", Class::Convention),
            node("d2", Class::Decision),
            node("d3", Class::Decision),
            node("d4", Class::Decision),
        ],
    );
    w(
        &st,
        2_000,
        vec![
            edge("d1", Rel::Concerns, "file:r:a.rs"),
            // withdrawn below
            edge("f1", Rel::Concerns, "file:r:b.rs"),
            edge("c1", Rel::AppliesTo, "file:r:c.rs"),
            // d2 is superseded by d3: only d3's file counts
            edge("d2", Rel::Concerns, "file:r:d.rs"),
            edge("d3", Rel::Concerns, "file:r:e.rs"),
            // another repository, and a symbol
            edge("d4", Rel::Concerns, "file:other:z.rs"),
            edge("d4", Rel::Concerns, "sym:r:rust:x::f"),
        ],
    );
    w(&st, 3_000, vec![edge("d3", Rel::Supersedes, "d2")]);
    w(
        &st,
        4_000,
        vec![Fact::Trace(TraceFact {
            id: "t1".into(),
            node: "f1".into(),
            withdrawn: true,
            by: By::Pilot,
        })],
    );
    let got = ready(anchored_files(&st, &readable(), "r")).unwrap();
    assert_eq!(names(got), ["a.rs", "c.rs", "e.rs"]);
    let other = ready(anchored_files(&st, &readable(), "other")).unwrap();
    assert_eq!(names(other), ["z.rs"]);
    // nothing readable, nothing anchored; an unknown repository, nothing
    assert!(ready(anchored_files(&st, &[], "r")).unwrap().is_empty());
    assert!(
        ready(anchored_files(&st, &readable(), "nope"))
            .unwrap()
            .is_empty()
    );
}
