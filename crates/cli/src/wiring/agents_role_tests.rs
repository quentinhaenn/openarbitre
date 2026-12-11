//! Store-level tests of the role declarations (ST-38b T-4; matrix rows 1 to 5). Launch with a
//! role is in `crates/cli/tests/agents_session.rs` (a real binary and a fake `claude`).

use super::super::chantier::tests::{fx, refused, txt};
use super::*;
use crate::store::block_on;

fn roles(f: &super::super::chantier::tests::Fx) -> Vec<Value> {
    match f.run(LIST, &[], &[]).unwrap() {
        Value::Object(mut o) => match o.remove("roles") {
            Some(Value::List(l)) => l,
            other => panic!("roles: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn set(
    f: &super::super::chantier::tests::Fx,
    role: &str,
    model: &str,
    effort: &str,
) -> Result<Value, ActionError> {
    f.run(
        SET,
        &[("role", role), ("model", model), ("effort", effort)],
        &[],
    )
}

#[test]
fn a_declaration_is_stored_replaced_and_listed_oldest_first() {
    // rows 1, 2
    let f = fx("role-set");
    set(&f, "reviewer", "sonnet", "high").unwrap();
    set(&f, "planner", "opus", "").unwrap();
    let rows = roles(&f);
    let got: Vec<_> = rows
        .iter()
        .map(|r| (txt(r, "role"), txt(r, "model"), txt(r, "effort")))
        .collect();
    assert_eq!(
        got,
        [
            ("reviewer".into(), "sonnet".into(), "high".into()),
            ("planner".into(), "opus".into(), "".into()),
        ]
    );
    set(&f, "reviewer", "haiku", "").unwrap();
    let rows = roles(&f);
    assert_eq!(rows.len(), 2);
    let again = rows.iter().find(|r| txt(r, "role") == "reviewer").unwrap();
    assert_eq!(
        (txt(again, "model"), txt(again, "effort")),
        ("haiku".into(), "".into())
    );
    assert!(rows.iter().all(|r| txt(r, "problem").is_empty()));
    // the replaced one is now the newest
    assert_eq!(txt(&rows[1], "role"), "reviewer");
}

#[test]
fn a_bad_role_model_or_effort_is_refused_and_nothing_is_written() {
    // rows 3, 4
    let f = fx("role-bad");
    assert_eq!(refused(set(&f, "Reviewer", "sonnet", "")), "role_invalid");
    assert_eq!(refused(set(&f, "reviewer", "-x", "")), "model_invalid");
    assert_eq!(
        refused(set(&f, "reviewer", "sonnet", "huge")),
        "effort_invalid"
    );
    assert_eq!(
        refused(set(&f, "reviewer", &"m".repeat(65), "")),
        "model_invalid"
    );
    assert!(roles(&f).is_empty());
    set(&f, "reviewer", &"m".repeat(64), "").unwrap();
    assert_eq!(roles(&f).len(), 1);
}

#[test]
fn an_unreadable_stored_declaration_reads_as_absent_and_is_listed_as_a_problem() {
    let f = fx("role-invalid");
    set(&f, "good", "sonnet", "low").unwrap();
    let ctx = f.ctx(None);
    let w = record(
        "role",
        "bad",
        vec![("model", "--evil".into()), ("set_at", "1".into())],
    );
    block_on(ctx.store.apply(&w)).unwrap().unwrap();
    let rows = roles(&f);
    let bad_row = rows.iter().find(|r| txt(r, "role") == "bad").unwrap();
    assert_eq!(txt(bad_row, "problem"), "invalid");
    let good_row = rows.iter().find(|r| txt(r, "role") == "good").unwrap();
    assert_eq!(txt(good_row, "problem"), "");
    let ctx = f.ctx(None);
    let read = |role: &str| block_on(declaration(&ctx.store, role)).unwrap().unwrap();
    assert_eq!(read("bad"), None);
    assert_eq!(read("absent"), None);
    assert_eq!(read("good").unwrap().model, "sonnet");
}

#[test]
fn only_the_pilot_may_declare() {
    // row 5: the descriptor is what the sessions' catalogue filters on
    let d = descriptors();
    let by = |n: &str| d.iter().find(|a| a.name == n).unwrap();
    assert!(by(SET).pilot_only);
    assert!(!by(LIST).pilot_only);
}

fn unset(f: &super::super::chantier::tests::Fx, role: &str) -> Result<Value, ActionError> {
    f.run(UNSET, &[("role", role)], &[])
}

#[test]
fn unset_removes_the_pin_and_list_forgets_it() {
    let f = fx("role-unset");
    set(&f, "codeur", "opus", "high").unwrap();
    set(&f, "planner", "sonnet", "").unwrap();
    unset(&f, "codeur").unwrap();
    let ctx = f.ctx(None);
    assert_eq!(
        block_on(declaration(&ctx.store, "codeur"))
            .unwrap()
            .unwrap(),
        None
    );
    let names: Vec<_> = roles(&f).iter().map(|r| txt(r, "role")).collect();
    assert_eq!(names, ["planner"]);
}

#[test]
fn unset_of_an_absent_role_is_ok_and_changes_nothing() {
    let f = fx("role-unset-absent");
    set(&f, "planner", "sonnet", "").unwrap();
    unset(&f, "codeur").unwrap();
    assert_eq!(roles(&f).len(), 1);
}

#[test]
fn unset_is_pilot_only() {
    let d = descriptors();
    assert!(d.iter().find(|a| a.name == UNSET).unwrap().pilot_only);
    // a declaration is deleted by the pilot only: the call by an agent leaves it in place
    let f = fx("role-unset-agent");
    set(&f, "codeur", "opus", "").unwrap();
    let a = d.iter().find(|a| a.name == UNSET).unwrap();
    for who in [
        arbitre_core::Author::CliUser,
        arbitre_core::Author::Assistant,
    ] {
        assert_eq!(
            arbitre_core::check_pilot(a, who).unwrap_err().id(),
            "pilot_only"
        );
    }
    assert_eq!(roles(&f).len(), 1);
    unset(&f, "codeur").unwrap();
    assert!(roles(&f).is_empty());
}

#[test]
fn unset_with_a_bad_role_word_is_refused() {
    let f = fx("role-unset-bad");
    assert_eq!(refused(unset(&f, "Bad Role")), "role_invalid");
}
