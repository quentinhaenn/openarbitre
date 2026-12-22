//! ST-216 T-6a (RG-216-1, DA-15): `reserve_resume` counts the cap through the lifecycle, the same
//! rows as `reserve`. Red until phase 7.

use super::super::chantier::tests::{Fx, fx_builtin, txt};
use super::*;

/// A stopped session `s-9` of `c` to resume, and the others as `fields` rows.
fn world(tag: &str, others: &[&[(&str, &str)]]) -> Fx {
    let f = fx_builtin(tag);
    let put = |id: &str, fields: &[(&str, &str)]| {
        for (k, v) in [("chantier", "c"), ("repo", "/r"), ("role", "planner")] {
            f.put_field("session", id, k, v);
        }
        for (k, v) in fields {
            f.put_field("session", id, k, v);
        }
    };
    // the tool knows `t9`'s conversation as `sim-1`
    let spec = anvil_agents::launcher::LaunchSpec {
        name: "an-s-9".into(),
        copy: "/c".into(),
        ..Default::default()
    };
    anvil_agents::launcher::Launcher::launch(&f.sim, &spec).unwrap();
    let copy = f.dir.display().to_string();
    put(
        "s-9",
        &[("tool_ref", "sim-1"), ("state", "stopped"), ("copy", &copy)],
    );
    for (i, fields) in others.iter().enumerate() {
        put(&format!("s-{}", i + 1), fields);
    }
    f
}

const RUNNING: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "active")];
const ENDED: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "stopped")];
const RELEASED: &[(&str, &str)] = &[("released", "1")];
const RESERVED: &[(&str, &str)] = &[];
// a lost record with a stale stopped state and no reference is not an observation of a session
const LOST: &[(&str, &str)] = &[("lost", "1"), ("state", "stopped")];

fn resume(f: &Fx) -> Result<Value, ActionError> {
    f.run("agents.session.resume", &[("id", "s-9")], &[])
}

#[test]
fn reserve_resume_cap_row_matches_reserve() {
    // `[running, running, lost, reserved]`: four count, the fifth is refused
    let f = world("rr-cap-4", &[RUNNING, RUNNING, LOST, RESERVED]);
    let e = resume(&f).expect_err("four counted");
    assert_eq!(e.id(), "session_cap_reached");
    assert!(
        e.message().starts_with("4 live sessions"),
        "{}",
        e.message()
    );
    // `[running, running, ended, released]`: two count, accepted
    let f = world("rr-cap-2", &[RUNNING, RUNNING, ENDED, RELEASED]);
    let out = resume(&f).expect("two counted");
    assert_eq!(txt(&out, "result"), "resumed");
}

#[test]
fn reserve_resume_counts_a_lost_record_alone() {
    // one boundary row: three running and a lost one is the cap; without the lost one it is not
    let f = world("rr-cap-lost", &[RUNNING, RUNNING, RUNNING, LOST]);
    assert_eq!(
        resume(&f).expect_err("lost counts").id(),
        "session_cap_reached"
    );
    let f = world("rr-cap-no-lost", &[RUNNING, RUNNING, RUNNING, ENDED]);
    resume(&f).expect("an ended one does not count");
}
