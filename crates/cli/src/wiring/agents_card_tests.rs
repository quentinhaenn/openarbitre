//! `agents.card.accept` and `agents.card.list` (ST-192 RG-192-9, 11), on the store, as the pilot.
//! The list through the binary and the gate on calls are in `crates/cli/tests/agents_card.rs`.

use anvil_agents::card::{CARDS, digest};
use anvil_agents::key::scoped;
use anvil_core::{Author, Clock, Module, check_pilot};

use super::chantier::tests::{Fx, fx_builtin, refused, txt};
use super::*;
use crate::store::block_on;

const ROLES: [&str; 12] = [
    "planner",
    "specificateur",
    "architecte",
    "story-writer",
    "devil-advocate",
    "skeleton",
    "codeur",
    "reviewer",
    "orchestrator",
    "my-agent",
    "setup",
    "inbox-triager",
];

fn accept(f: &Fx, project: &str) -> Result<Value, ActionError> {
    f.run("agents.card.accept", &[("project", project)], &[])
}

fn field(f: &Fx, project: &str, role: &str, k: &str) -> Option<String> {
    let ctx = f.ctx(None);
    let st = block_on(ctx.store.state("card", &scoped(project, role)))
        .unwrap()
        .unwrap();
    st.and_then(|s| s.text(k))
}

fn texts(v: &Value, k: &str) -> Vec<String> {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::List(l)) => l
                .iter()
                .map(|x| match x {
                    Value::Str(s) => s.clone(),
                    other => panic!("{other:?}"),
                })
                .collect(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn card_writes(f: &Fx) -> usize {
    let ctx = f.ctx(None);
    block_on(ctx.store.records("card")).unwrap().unwrap().len()
}

// CTDD: RG-192-9
#[test]
fn accept_writes_one_record_per_card_with_its_project_role_digest_and_time() {
    let f = fx_builtin("card-accept");
    let before = card_writes(&f);
    let out = accept(&f, "p").unwrap();
    let at = f.clock.now().to_string(); // the call's own time: reading advances the clock
    assert_eq!(txt(&out, "project"), "p");
    assert_eq!(texts(&out, "accepted"), ROLES);
    assert_eq!(
        card_writes(&f),
        before,
        "the same 12 keys, overwritten, none added"
    );
    for (role, card) in ROLES.iter().zip(CARDS.iter()) {
        assert_eq!(
            field(&f, "p", role, "project").as_deref(),
            Some("p"),
            "{role}"
        );
        assert_eq!(field(&f, "p", role, "role").as_deref(), Some(*role));
        assert_eq!(field(&f, "p", role, "digest"), Some(digest(card)), "{role}");
        assert_eq!(field(&f, "p", role, "at"), Some(at.clone()), "{role}");
    }
}

// CTDD: RG-192-9
#[test]
fn accept_overwrites_a_stale_acceptance_and_touches_no_other_project() {
    let f = fx_builtin("card-accept-stale");
    f.put_field(
        "card",
        &scoped("p", "planner"),
        "digest",
        "0000000000000000",
    );
    f.put_field(
        "card",
        &scoped("unassigned", "planner"),
        "digest",
        "1111111111111111",
    );
    accept(&f, "p").unwrap();
    assert_eq!(field(&f, "p", "planner", "digest"), Some(digest(&CARDS[0])));
    assert_eq!(
        field(&f, "unassigned", "planner", "digest").as_deref(),
        Some("1111111111111111")
    );
}

// CTDD: RG-192-9
#[test]
fn accept_takes_a_known_project_or_unassigned_and_refuses_the_rest_writing_nothing() {
    let mut f = fx_builtin("card-accept-names");
    f.projects = vec![anvil_core::ProjectRef {
        name: "acme".into(),
        repos: vec!["/r".into()],
    }];
    let before = card_writes(&f);
    for bad in ["", "nope", "UNASSIGNED", "p"] {
        assert_eq!(refused(accept(&f, bad)), "project_invalid", "{bad:?}");
    }
    assert_eq!(card_writes(&f), before);
    accept(&f, "acme").unwrap();
    accept(&f, "unassigned").unwrap();
    assert_eq!(
        field(&f, "acme", "codeur", "digest"),
        Some(digest(&CARDS[6]))
    );
    assert_eq!(
        card_writes(&f),
        before + 12,
        "acme is new, unassigned was there"
    );
}

// CTDD: RG-192-9
#[test]
fn accept_is_pilot_only_and_mutating_and_list_is_neither() {
    let f = fx_builtin("card-accept-descr");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let get = |n: &str| all.iter().find(|a| a.name == n).expect(n);
    let (acc, list) = (get("agents.card.accept"), get("agents.card.list"));
    assert!(acc.pilot_only && acc.mutating);
    assert!(!list.pilot_only && !list.mutating);
    for who in [Author::CliUser, Author::Assistant] {
        assert_eq!(check_pilot(acc, who).unwrap_err().id(), "pilot_only");
    }
    assert!(check_pilot(list, Author::Assistant).is_ok());
}

// CTDD: RG-192-18
#[test]
fn a_cycle_or_an_amend_naming_a_role_without_a_card_is_refused_and_stores_nothing() {
    use super::chantier::{AMEND, CYCLE_SET};
    let f = fx_builtin("card-cycle");
    let e = f
        .run(CYCLE_SET, &[], &[("phase", &["a=planner", "b=developer"])])
        .unwrap_err();
    assert_eq!(e.id(), "role_has_no_card");
    assert!(e.message().contains("phases[1].roles"), "{}", e.message());
    assert_eq!(f.field("cycle", "default", "phases"), "");
    f.run(CYCLE_SET, &[], &[("phase", &["a=planner", "b=reviewer"])])
        .unwrap();
    // an amend of the unvalidated part
    let g = super::chantier::tests::fx("card-amend");
    g.up_to("d", 0);
    let before = g.get("d");
    let r = g.run(AMEND, &[("chantier", "d")], &[("phase", &["z=developer"])]);
    assert_eq!(refused(r), "role_has_no_card");
    assert_eq!(g.get("d"), before);
}
