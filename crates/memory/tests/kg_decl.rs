//! ST-121: the foundation's index declaration agrees with the memory's TBox and record format
//! (`arbitre_core::edge_index`; the store never imports the memory). Locked.

use arbitre_core::{Author, Change};
use arbitre_core::{CONSTRAINTS, ConstraintKind, kg, ref_class};
use arbitre_memory::kg::Scope;
use arbitre_memory::kg::fact::{self, By, Fact, NodeFact, TraceFact, TripleFact};
use arbitre_memory::kg::refs::Ref;
use arbitre_memory::kg::tbox::{Class, Rel, signature};

#[test]
fn constraints_are_the_tbox_characteristics() {
    for r in Rel::ALL {
        let s = signature(r);
        let has = |k| CONSTRAINTS.iter().any(|c| c.rel == r.name() && c.kind == k);
        assert_eq!(has(ConstraintKind::Acyclic), s.acyclic, "{r:?}");
        assert_eq!(has(ConstraintKind::Functional), s.functional, "{r:?}");
        assert_eq!(
            has(ConstraintKind::InverseFunctional),
            s.inverse_functional,
            "{r:?}"
        );
        assert_eq!(has(ConstraintKind::OneActiveIn), s.one_active_in, "{r:?}");
    }
    assert!(CONSTRAINTS.iter().all(|c| Rel::parse(c.rel).is_some()));
    assert_eq!(kg::SUPERSEDES, Rel::Supersedes.name());
}

#[test]
fn records_carry_the_declared_categories_and_fields() {
    let fields = |f: Fact| -> Vec<(String, String)> {
        fact::changes(&f, Author::System)
            .into_iter()
            .map(|c| match c.change {
                Change::Field { name, .. } => (c.record.category, name.0),
                Change::Delete => (c.record.category, String::new()),
            })
            .collect()
    };
    let sc = Scope::project("employer", "P");
    let n = fields(Fact::Node(NodeFact {
        id: "a".into(),
        class: Class::Decision,
        scope: sc.clone(),
        statement: "x".into(),
        polarity: None,
        name: None,
        by: By::Pilot,
    }));
    for f in [kg::CLASS, kg::SCOPE] {
        assert!(n.contains(&(kg::NODE.into(), f.into())), "{f}");
    }
    let t = fields(Fact::Triple(TripleFact {
        s: "a".into(),
        p: Rel::DerivesFrom,
        o: "b".into(),
        scope_s: Some(sc.clone()),
        scope_o: Some(sc),
        revision: Default::default(),
        by: By::Pilot,
    }));
    for f in [kg::S, kg::P, kg::O, kg::SCOPE_S, kg::SCOPE_O] {
        assert!(t.contains(&(kg::TRIPLE.into(), f.into())), "{f}");
    }
    let tr = fields(Fact::Trace(TraceFact {
        id: "t".into(),
        node: "a".into(),
        withdrawn: true,
        by: By::Pilot,
    }));
    for f in [kg::NODE_OF, kg::WITHDRAWN] {
        assert!(tr.contains(&(kg::TRACE.into(), f.into())), "{f}");
    }
}

#[test]
fn ref_classes_agree() {
    for text in [
        "sym:r1:rust:c::f",
        "file:r1:a",
        "repo:r1",
        "slot:1",
        "spec:RG-1",
        "project:P",
    ] {
        let r = Ref::parse(text).unwrap();
        assert_eq!(ref_class(text), Some(r.class().name()), "{text}");
    }
    assert_eq!(ref_class("d1"), None);
}
