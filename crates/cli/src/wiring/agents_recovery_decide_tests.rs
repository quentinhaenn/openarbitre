//! ST-216 T-9 (RG-216-23, 10 resume part): `decide resume` reads `Held` from the work item's
//! non-released records; no record at all is accepted; a lost one gives `session_lost`.
//! Red until phase 7. Scenarios 1 and 2 are in `agents_recovery_exit_tests.rs` (W world).

use anvil_agents::chantier::fenced;

use super::*;

const C: &str = "c";

/// `c` in progress on its first phase, attempt 1.
fn world(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.open(C, "planner").unwrap();
    f
}

/// Moves `c` to attempt 2 (a `resumed` entry), as an earlier resume did.
fn second_attempt(f: &Fx) {
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    f.put(C, &rec);
    assert_eq!(f.get(C).attempt(), 2);
}

/// A session record of `c` at `attempt` with the lifecycle given by `fields`.
fn plant(f: &Fx, id: &str, attempt: u32, fields: &[(&str, &str)]) {
    for (k, v) in [("chantier", C), ("repo", "/r"), ("role", "planner")] {
        f.put_field("session", id, k, v);
    }
    f.put_field("session", id, "attempt", &attempt.to_string());
    for (k, v) in fields {
        f.put_field("session", id, k, v);
    }
}

const RUNNING: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "active")];
const ENDED: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "stopped")];
const LOST: &[(&str, &str)] = &[("lost", "1"), ("state", "stopped")];

fn resume(f: &Fx) -> Result<Value, ActionError> {
    f.run(DECIDE, &[("chantier", C), ("option", "resume")], &[])
}

#[test]
fn resume_with_no_session_ever_run_is_accepted() {
    let f = world("rd-none");
    let out = resume(&f).expect("S-A1's at-least-one-record rule is gone");
    assert_eq!(txt(&out, "current"), "sheet");
    let rec = f.get(C);
    assert_eq!(rec.history.last().unwrap().kind, "resumed");
    assert_eq!((rec.rev(), rec.attempt()), (2, 2));
    assert_eq!(rec.phases[0].round, 1);
}

#[test]
fn resume_with_running_current_is_refused() {
    let f = world("rd-live");
    plant(&f, "s-1", 1, RUNNING);
    let before = f.get(C).fields();
    let e = resume(&f).expect_err("a live session of the attempt");
    assert_eq!(e.id(), "phase_transition_refused");
    assert!(
        e.message().contains("resume needs every session ended"),
        "{}",
        e.message()
    );
    assert_eq!(f.get(C).fields(), before);
}

#[test]
fn resume_with_lost_of_older_attempt_is_session_lost() {
    let f = world("rd-lost-old");
    second_attempt(&f);
    plant(&f, "s-7", 1, LOST);
    let before = f.get(C).fields();
    let e = resume(&f).expect_err("a lost record of any attempt");
    assert_eq!(e.id(), "session_lost");
    assert!(e.message().contains("s-7"), "{}", e.message());
    assert_eq!(f.get(C).fields(), before, "nothing written");
}

#[test]
fn resume_after_ended_current_is_accepted_and_old_is_fenced() {
    let f = world("rd-ended");
    second_attempt(&f);
    plant(&f, "s-1", 1, ENDED);
    plant(&f, "s-2", 2, ENDED);
    resume(&f).expect("every session of the attempt has ended");
    let rec = f.get(C);
    assert_eq!((rec.rev(), rec.attempt()), (3, 3));
    for old in [1, 2] {
        let e = fenced(&rec, Some(old), false).expect_err("fenced");
        assert_eq!(e.id, "session_fenced", "attempt {old}");
    }
}

#[test]
fn resume_on_to_validate_accepted_unless_lost() {
    let waiting = |tag: &str| {
        let f = world(tag);
        let step = f.get(C).submit("planner", "s-1", 5).unwrap();
        f.put(C, &step.next);
        f
    };
    // a live session of the attempt does not stop a resume of a waiting phase
    let f = waiting("rd-tv-live");
    plant(&f, "s-1", 1, RUNNING);
    resume(&f).expect("to_validate accepts resume");
    assert_eq!(f.get(C).history.last().unwrap().kind, "resumed");
    // a lost one does
    let f = waiting("rd-tv-lost");
    plant(&f, "s-7", 1, LOST);
    let before = f.get(C).fields();
    let e = resume(&f).expect_err("lost");
    assert_eq!(e.id(), "session_lost");
    assert_eq!(f.get(C).fields(), before);
}

#[test]
fn escalation_exhausted_resume_extend_cap_attempt_is_rev_old_fenced_launch_refused_null() {
    // scenario 13, first half (the reconcile that launches is T-10b's, DA-2)
    let f = fx_builtin("rd-13");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    f.fail(4, 5);
    let (next, mut out) = (f.get("st-9"), object([]));
    let ctx = f.ctx(None);
    block_on(
        f.agents
            .launch_next(&ctx, "st-9", &f.root(), &next, &mut out),
    )
    .unwrap();
    assert_eq!(txt(&out, "launch_refused"), "escalation_exhausted");
    let kv = [
        ("chantier", "st-9"),
        ("option", "resume"),
        ("extend_cap", "true"),
    ];
    f.run(DECIDE, &kv, &[])
        .expect("no record holds the attempt");
    let rec = f.get("st-9");
    assert_eq!(rec.attempt() as u64, rec.rev());
    // the five failed passes keyed to old attempts are fenced
    let e = fenced(&rec, Some(1005), false).expect_err("fenced");
    assert_eq!(e.id, "session_fenced");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let Value::Object(o) = shown else { panic!() };
    assert_eq!(o.get("launch_refused"), None, "a new attempt: null");
    assert_eq!(
        f.field("chantier", "st-9", "launch_refused_id"),
        "escalation_exhausted",
        "validity is derived, nothing was cleared"
    );
}
