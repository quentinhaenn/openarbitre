//! ST-216 T-12 (RG-216-19, D-6, DA-1, DA-8): `agents.session.declare-ended`. F-STORE launcher,
//! SimStore, pinned clock; no real tool. Red until phase 7.

use std::rc::Rc;

use anvil_agents::launcher::ReadError;
use anvil_agents::session::EndedAs;
use anvil_core::{Principal, check_principal};

use super::*;

const DECLARE: &str = "agents.session.declare-ended";
const DECIDE_N: &str = "agents.chantier.decide";

/// A lost session with no reference at attempt 1.
const LOST: &[(&str, &str)] = &[("lost", "1"), ("lost_why", "no_reference")];

/// `declare-ended {id, confirm}` as the pilot; `confirm` absent when `None`.
fn declare(f: &Fx, id: &str, confirm: Option<bool>) -> Result<Value, ActionError> {
    let mut input = vec![("id", Value::Str(id.into()))];
    input.extend(confirm.map(|b| ("confirm", Value::Bool(b))));
    let ctx = f.ctx(None);
    block_on(f.agents.execute(DECLARE, object(input), &ctx)).expect("ready")
}

fn ended(f: &Fx, id: &str) -> Value {
    declare(f, id, Some(true)).expect("declared ended")
}

fn flag(out: &Value, k: &str) -> bool {
    cell(out, k) == "true"
}

fn resume(f: &Fx) -> Result<Value, ActionError> {
    f.run(DECIDE_N, &[("chantier", C), ("option", "resume")], &[])
}

// ---- the four outcomes of the list ----

#[test]
fn listed_lost_is_stopped_once_with_its_reference_found_yes() {
    let (f, _) = world("de-listed", &[]);
    let tool_ref = tool_knows(&f, "s-7");
    plant(&f, "s-7", 1, LOST);
    let out = ended(&f, "s-7");
    assert_eq!(
        f.sim.stopped(),
        vec![tool_ref.clone()],
        "stopped once, by reference"
    );
    assert_eq!(
        [
            cell(&out, "id"),
            cell(&out, "lifecycle"),
            cell(&out, "ended_as")
        ],
        ["s-7", "ended", "stopped"]
    );
    assert_eq!(
        [
            flag(&out, "stopped") as u8,
            (cell(&out, "found") == "yes") as u8
        ],
        [1, 1]
    );
    assert_eq!(cell(&out, "reconcile"), "none");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::Stopped));
    assert_eq!(field(&f, "s-7", "tool_ref"), tool_ref);
    assert_eq!(field(&f, "s-7", "stopped_by"), "pilot");
    assert_eq!(field(&f, "s-7", "lost"), "");
}

#[test]
fn not_listed_is_ended_not_found_stop_not_called_found_no() {
    let (f, _) = world("de-absent", &[]);
    plant(&f, "s-7", 1, LOST);
    let out = ended(&f, "s-7");
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(cell(&out, "ended_as"), "not_found");
    assert_eq!(cell(&out, "found"), "no");
    assert!(!flag(&out, "stopped"));
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::NotFound));
    assert_eq!(f.sim.reads(), 1, "one list read");
}

#[test]
fn read_unavailable_is_ended_not_found_found_unknown() {
    let (f, _) = world("de-unreadable", &[]);
    f.sim.set_read_error(Some(ReadError::Timeout));
    plant(&f, "s-7", 1, LOST);
    let out = ended(&f, "s-7");
    assert_eq!(cell(&out, "found"), "unknown");
    assert_eq!(cell(&out, "ended_as"), "not_found");
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::NotFound));
}

#[test]
fn stop_err_is_stop_failed_and_still_lost() {
    let (f, faulty) = world("de-stop-err", &[Fault::StopErr { times: 1 }]);
    tool_knows(&f, "s-7");
    plant(&f, "s-7", 1, LOST);
    let e = declare(&f, "s-7", Some(true)).expect_err("the tool refused the stop");
    assert_eq!(e.id(), "stop_failed");
    assert_eq!(faulty.calls().stop, 1);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
    assert_eq!(
        field(&f, "s-7", "state"),
        "",
        "nothing written before the result"
    );
    assert_eq!(field(&f, "s-7", "ended_by_pilot"), "");
    assert_eq!(field(&f, "s-7", "lost"), "1");
}

// ---- who and what ----

#[test]
fn running_is_session_not_lost() {
    let (f, _) = world("de-running", &[]);
    plant(&f, "s-7", 1, RUNNING);
    plant(&f, "s-8", 1, ENDED);
    plant(&f, "s-9", 1, &[]); // reserved
    let before = snapshot(&f);
    for id in ["s-7", "s-8", "s-9"] {
        let e = declare(&f, id, Some(true)).expect_err(id);
        assert_eq!(e.id(), "session_not_lost", "{id}");
    }
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(snapshot(&f), before, "nothing written");
}

#[test]
fn confirm_absent_or_false_is_confirmation_required_nothing_written() {
    let (f, _) = world("de-confirm", &[]);
    tool_knows(&f, "s-7");
    plant(&f, "s-7", 1, LOST);
    let before = snapshot(&f);
    for confirm in [None, Some(false)] {
        let e = declare(&f, "s-7", confirm).expect_err("not confirmed");
        assert_eq!(e.id(), "confirmation_required", "{confirm:?}");
    }
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(f.sim.reads(), 0, "refused before the list is read");
    assert_eq!(snapshot(&f), before);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
}

#[test]
fn session_token_is_pilot_only() {
    let (f, _) = world("de-pilot", &[]);
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == DECLARE).expect("declared");
    assert!(a.pilot_only && a.mutating);
    let session = Principal::Agent {
        session: Some("s-1".into()),
    };
    assert_eq!(check_principal(a, &session).unwrap_err().id(), "pilot_only");
    assert!(check_principal(a, &Principal::Pilot).is_ok());
    assert_eq!(
        anvil_core::check_pilot(a, Author::CliUser)
            .unwrap_err()
            .id(),
        "pilot_only"
    );
}

#[test]
fn rev_and_history_unchanged() {
    let (f, _) = world("de-history", &[]);
    tool_knows(&f, "s-7");
    plant(&f, "s-7", 1, LOST);
    let before = f.get(C);
    ended(&f, "s-7");
    assert_eq!(f.get(C), before, "no entry");
    assert_eq!(f.get(C).rev(), before.rev());
}

// ---- the way forward (F-3, DA-1) ----

#[test]
fn same_attempt_lost_declared_ended_reconcile_none_then_resume_accepted_and_launches() {
    let (f, _) = world("de-same", &[]);
    plant(&f, "s-7", 1, LOST);
    assert_eq!(refused(resume(&f)), "session_lost");
    let out = ended(&f, "s-7");
    assert_eq!(
        cell(&out, "reconcile"),
        "none",
        "an ended record holds its attempt"
    );
    assert_eq!(launched(&reconcile(&f, By::System)), vec![]);
    resume(&f).expect("every session of the attempt has ended");
    assert_eq!(f.get(C).attempt(), 2);
    assert_eq!(f.sim.launched().len(), 1, "the resume launches attempt 2");
    assert_eq!(field(&f, &only_at(&f, 2), "attempt"), "2");
}

/// The id of the record of attempt `n`.
fn only_at(f: &Fx, n: u32) -> String {
    let at = n.to_string();
    let hit: Vec<String> = ids(f)
        .into_iter()
        .filter(|id| field(f, id, "attempt") == at)
        .collect();
    assert_eq!(hit.len(), 1, "one record at attempt {n}: {hit:?}");
    hit[0].clone()
}

#[test]
fn older_attempt_lost_declared_ended_reconcile_due_and_next_reconcile_launches() {
    let (f, _) = world("de-older", &[]);
    plant(&f, "s-7", 1, LOST);
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    f.put(C, &rec);
    // stored first: the owed attempt 2 is refused session_lost and kept
    let first = reconcile(&f, By::System);
    assert_eq!(launched(&first), vec![]);
    assert_eq!(
        refused_rows(&first),
        vec![(
            C.into(),
            "2".into(),
            "session_lost".into(),
            "terminal".into()
        )]
    );
    assert_eq!(
        f.stored(C).launch_refused.expect("stored").id,
        "session_lost"
    );
    let out = ended(&f, "s-7");
    assert_eq!(cell(&out, "reconcile"), "due");
    let next = reconcile(&f, By::System);
    assert_eq!(launched(&next), vec![pair(C, "2")]);
    assert_eq!(f.sim.launched().len(), 1);
    assert_eq!(launched(&reconcile(&f, By::System)), vec![], "once");
}

// ---- no reference (DA-8, D-6) ----

#[test]
fn adopted_without_reference_never_listed_can_be_declared_ended() {
    let (f, _) = world("de-adopted", &[]);
    plant(&f, "s-7", 1, &[("adopted", "1")]);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
    let out = ended(&f, "s-7");
    assert_eq!(cell(&out, "found"), "no");
    assert_eq!(cell(&out, "ended_as"), "not_found");
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::NotFound));
}

#[test]
fn lost_without_reference_declared_ended_is_ended() {
    let (f, _) = world("de-d6", &[]);
    plant(&f, "s-7", 1, LOST);
    ended(&f, "s-7");
    assert_eq!(field(&f, "s-7", "ended_by_pilot"), "1");
    assert_eq!(field(&f, "s-7", "state"), "not_found");
    assert_eq!(field(&f, "s-7", "tool_ref"), "", "none to invent");
    assert_eq!(field(&f, "s-7", "lost"), "");
    let l = lifecycle(&f, "s-7");
    assert_eq!(l, Lifecycle::Ended(EndedAs::NotFound));
    assert!(!l.counts_toward_cap(), "it frees its slot");
}

// ---- phase 8 fixes (B-1, S-3) ----

#[test]
fn adopted_before_the_locked_read_is_not_ended() {
    let (f, _) = world("de-race", &[]);
    plant(&f, "s-7", 1, LOST);
    let f = Rc::new(f);
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "locked" {
            // the reconciler adopts it by name before the declaration reads the record
            g.put_field("session", "s-7", "tool_ref", "sim-1");
            g.put_field("session", "s-7", "lost", "");
        }
    });
    let e = declare(&f, "s-7", Some(true)).expect_err("adopted meanwhile");
    assert_eq!(e.id(), "session_not_lost");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
    assert_eq!(field(&f, "s-7", "ended_by_pilot"), "");
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
}

#[test]
fn adopted_without_reference_that_the_tool_lists_is_session_not_lost() {
    let (f, _) = world("de-adopted-listed", &[]);
    tool_knows(&f, "s-7");
    plant(&f, "s-7", 1, &[("adopted", "1")]);
    let e = declare(&f, "s-7", Some(true)).expect_err("the tool shows it");
    assert_eq!(e.id(), "session_not_lost");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
}

#[test]
fn resume_whose_launch_ends_unconfirmed_stores_no_session_lost() {
    let fault = Fault::LaunchErrStarted {
        times: 1,
        listed_after_reads: 2,
    };
    let (f, _) = world("de-n1", &[fault]);
    plant(&f, "s-7", 1, ENDED);
    let out = resume(&f).expect("decided");
    assert_eq!(cell(&out, "launch_refused"), "session_lost");
    assert!(
        f.stored(C).launch_refused.is_none(),
        "the lost record speaks for itself"
    );
}
