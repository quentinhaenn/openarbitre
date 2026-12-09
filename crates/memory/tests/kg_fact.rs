//! ST-120 T-2 red tests: facts as store records, `by`, one batch all or none (`kg-model.md` 2, 5).
//! Locked: a coder never edits them.

use std::collections::BTreeMap;

use arbitre_core::{Author, DeviceId, Principal, SimStore, Status, Store, ready};
use arbitre_memory::kg::Scope;
use arbitre_memory::kg::fact::{
    self, By, Fact, NodeFact, TraceFact, TripleFact, decode_node, decode_trace, decode_triple,
    record, triple_id,
};
use arbitre_memory::kg::tbox::{Class, Polarity, Rel};

fn store() -> SimStore {
    SimStore::new(DeviceId::from_u128(1))
}

fn p() -> Scope {
    Scope::project("employer", "P")
}

fn finding() -> NodeFact {
    NodeFact {
        id: "f1".into(),
        class: Class::Finding,
        scope: p(),
        statement: "with_checkout leaves temporary worktrees".into(),
        polarity: Some(Polarity::Negative),
        name: None,
        by: By::Agent("s1".into()),
    }
}

fn concerns() -> TripleFact {
    TripleFact {
        s: "f1".into(),
        p: Rel::Concerns,
        o: "sym:r1:rust:arbitre_diff::checkout::with_checkout".into(),
        scope_s: Some(p()),
        scope_o: None,
        revision: BTreeMap::from([(
            "sym:r1:rust:arbitre_diff::checkout::with_checkout".to_string(),
            "ab12".to_string(),
        )]),
        by: By::Agent("s1".into()),
    }
}

fn motivates() -> TripleFact {
    TripleFact {
        s: "f1".into(),
        p: Rel::Motivates,
        o: "d2".into(),
        scope_s: Some(p()),
        scope_o: Some(Scope::env("employer")),
        revision: BTreeMap::new(),
        by: By::Pilot,
    }
}

#[test]
fn a_batch_decodes_back_equal() {
    let s = store();
    let d2 = NodeFact {
        id: "d2".into(),
        class: Class::Decision,
        scope: Scope::env("employer"),
        statement: "read git trees in memory".into(),
        polarity: None,
        name: None,
        by: By::Pilot,
    };
    let trace = TraceFact {
        id: "t1".into(),
        node: "d2".into(),
        withdrawn: true,
        by: By::Cli,
    };
    let facts = [
        Fact::Node(finding()),
        Fact::Node(d2.clone()),
        Fact::Triple(concerns()),
        Fact::Triple(motivates()),
        Fact::Trace(trace.clone()),
    ];
    ready(fact::write(&s, 1_000, &facts, Author::Assistant)).unwrap();

    let state = |cat: &str, id: &str| ready(s.state(&record(cat, id))).unwrap().unwrap();
    assert_eq!(decode_node("f1", &state(fact::NODE, "f1")), Some(finding()));
    assert_eq!(decode_node("d2", &state(fact::NODE, "d2")), Some(d2));
    let tid = triple_id(
        "f1",
        Rel::Concerns,
        "sym:r1:rust:arbitre_diff::checkout::with_checkout",
    );
    assert_eq!(decode_triple(&state(fact::TRIPLE, &tid)), Some(concerns()));
    let mid = triple_id("f1", Rel::Motivates, "d2");
    assert_eq!(decode_triple(&state(fact::TRIPLE, &mid)), Some(motivates()));
    assert_eq!(decode_trace("t1", &state(fact::TRACE, "t1")), Some(trace));
}

#[test]
fn the_triple_id_is_the_canonical_key() {
    assert_eq!(
        triple_id("a", Rel::Concerns, "file:r1:x"),
        r#"["a","concerns","file:r1:x"]"#
    );
    assert_eq!(
        triple_id("a", Rel::DerivesFrom, "b"),
        r#"["a","derives_from","b"]"#
    );
}

#[test]
fn unlink_deletes_the_triple_record() {
    let s = store();
    ready(fact::write(
        &s,
        1_000,
        &[Fact::Node(finding()), Fact::Triple(concerns())],
        Author::Assistant,
    ))
    .unwrap();
    let o = "sym:r1:rust:arbitre_diff::checkout::with_checkout";
    let unlink = Fact::Unlink {
        s: "f1".into(),
        p: Rel::Concerns,
        o: o.into(),
    };
    ready(fact::write(&s, 2_000, &[unlink], Author::Assistant)).unwrap();
    let st = ready(s.state(&record(fact::TRIPLE, &triple_id("f1", Rel::Concerns, o))))
        .unwrap()
        .unwrap();
    assert!(matches!(st.status, Status::Deleted(_)), "{:?}", st.status);
}

#[test]
fn a_failing_batch_writes_nothing() {
    let s = store();
    s.full_after(2);
    let facts = [
        Fact::Node(finding()),
        Fact::Triple(concerns()),
        Fact::Triple(motivates()),
    ];
    assert!(ready(fact::write(&s, 1_000, &facts, Author::Assistant)).is_err());
    assert_eq!(ready(s.state(&record(fact::NODE, "f1"))).unwrap(), None);
    let tid = triple_id("f1", Rel::Motivates, "d2");
    assert_eq!(ready(s.state(&record(fact::TRIPLE, &tid))).unwrap(), None);
}

#[test]
fn by_of_each_principal() {
    let cases = [
        (Principal::Pilot, Some(By::Pilot), Some("pilot")),
        (Principal::LocalCli, Some(By::Cli), Some("cli")),
        (
            Principal::Agent {
                session: Some("s1".into()),
            },
            Some(By::Agent("s1".into())),
            Some("agent:s1"),
        ),
        (Principal::Agent { session: None }, None, None),
        (Principal::UntrustedClient, None, None),
    ];
    for (principal, by, text) in cases {
        assert_eq!(By::of(&principal), by, "{principal:?}");
        assert_eq!(by.as_ref().map(By::text).as_deref(), text);
        if let (Some(b), Some(t)) = (by, text) {
            assert_eq!(By::parse(t), Some(b));
        }
    }
    assert_eq!(By::System.text(), "system");
    assert_eq!(By::parse("agent:"), None);
    assert_eq!(By::parse("user"), None);
}
