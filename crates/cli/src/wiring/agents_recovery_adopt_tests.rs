//! ST-216 T-11 (RG-216-15 acting, 21, F-8): adoption by acting before the fence, fenced sessions
//! stopped at idle, `stopped_by system`. F-STORE launcher, SimStore, pinned clock, real lease
//! files in a scratch data dir; no real tool. Red until phase 7.

use anvil_agents::delegation::Class;
use anvil_agents::session::{EndedAs, State};

use super::*;

/// `submit` of session `id` on `c` (the session's record as stored, as the action reads it).
fn submit(f: &Fx, id: &str) -> Result<Value, ActionError> {
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    let by = all.into_iter().find(|r| r.id == id).expect("a record");
    block_on(f.agents.submit_by(&by, C, &ctx)).expect("ready")
}

/// A decision lands: attempt 1 is superseded, attempt 2 is current.
fn supersede(f: &Fx) {
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    f.put(C, &rec);
    assert_eq!(f.get(C).attempt(), 2);
}

const LOST: &[(&str, &str)] = &[("lost", "1"), ("lost_why", "no_reference")];

// ---- adoption by acting ----

#[test]
fn lost_current_attempt_submit_accepted_and_session_running_adopted() {
    let (f, _) = world("ad-current", &[]);
    plant(&f, "s-7", 1, LOST);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
    submit(&f, "s-7").expect("acting proves liveness: the fence is passed");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
    assert_eq!(field(&f, "s-7", "adopted"), "1");
    assert_eq!(field(&f, "s-7", "lost"), "", "lost cleared");
    assert_eq!(field(&f, "s-7", "tool_ref"), "", "no reference invented");
    assert_eq!(f.get(C).history.len(), 2, "the submit itself is the entry");
}

#[test]
fn reserved_with_free_lease_submit_is_adopted() {
    let (f, _) = world("ad-reserved", &[]);
    plant(&f, "s-7", 1, &[]);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Reserved);
    submit(&f, "s-7").expect("accepted");
    assert_eq!(field(&f, "s-7", "adopted"), "1");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
}

#[test]
fn reserved_with_held_lease_is_a_live_launcher_nothing_to_adopt() {
    let (f, _) = world("ad-held", &[]);
    plant(&f, "s-7", 1, &[]);
    let _held = lease::take(&lease_path(&f, "s-7")).expect("the launcher holds it");
    submit(&f, "s-7").expect("accepted");
    assert_eq!(
        field(&f, "s-7", "adopted"),
        "",
        "Busy lease: launcher alive"
    );
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Reserved);
}

#[test]
fn lost_at_older_attempt_submit_is_session_fenced_and_session_running_fenced() {
    let (f, _) = world("ad-older", &[]);
    plant(&f, "s-7", 1, LOST);
    supersede(&f);
    let before = f.get(C).history.len();
    assert_eq!(refused(submit(&f, "s-7")), "session_fenced");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running, "adopted first");
    assert_eq!(field(&f, "s-7", "adopted"), "1");
    assert_eq!(field(&f, "s-7", "lost"), "");
    assert_eq!(f.get(C).history.len(), before, "a refusal writes no entry");
}

#[test]
fn ended_or_released_submit_is_session_fenced_and_stays_as_it_was() {
    let (f, _) = world("ad-ended", &[]);
    plant(
        &f,
        "s-7",
        1,
        &[("state", "not_found"), ("ended_by_pilot", "1")],
    );
    plant(&f, "s-8", 1, &[("lost", "1"), ("released", "1")]);
    supersede(&f);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::NotFound));
    assert_eq!(refused(submit(&f, "s-7")), "session_fenced");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::NotFound));
    assert_eq!(
        field(&f, "s-7", "adopted"),
        "",
        "an ended record is not adopted"
    );
    assert_eq!(refused(submit(&f, "s-8")), "session_fenced");
    assert_eq!(lifecycle(&f, "s-8"), Lifecycle::Released);
    assert_eq!(field(&f, "s-8", "adopted"), "", "a released one neither");
    assert_eq!(field(&f, "s-8", "lost"), "1");
    // Ended at the CURRENT attempt (no supersede for this row): fenced all the same
    plant(
        &f,
        "s-9",
        2,
        &[("state", "not_found"), ("ended_by_pilot", "1")],
    );
    assert_eq!(refused(submit(&f, "s-9")), "session_fenced");
    assert_eq!(lifecycle(&f, "s-9"), Lifecycle::Ended(EndedAs::NotFound));
}

#[test]
fn same_named_items_of_two_projects_are_fenced_apart() {
    let (mut f, _) = world("ad-two-projects", &[]);
    let project = |n: &str, r: &str| anvil_core::ProjectRef {
        name: n.into(),
        repos: vec![r.into()],
    };
    f.projects = vec![project("p", "/r"), project("q", "/q")];
    for (p, extra) in [("p", 2), ("q", 4)] {
        let mut rec = f.get(C);
        for _ in 0..extra {
            rec.history.push(entry("resumed", "sheet", "pilot"));
        }
        let ctx = f.ctx(None);
        let w = writes(
            &anvil_agents::key::scoped(p, "st-5"),
            &rec,
            vec![("project", p.into())],
        );
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }
    for (id, name, repo, attempt) in [("s-p3", "st-5", "/r", 3), ("s-q5", "st-5", "/q", 5)] {
        let tool_ref = tool_knows(&f, id);
        for (k, v) in [("chantier", name), ("repo", repo), ("role", "planner")] {
            f.put_field("session", id, k, v);
        }
        f.put_field("session", id, "attempt", &attempt.to_string());
        f.put_field("session", id, "tool_ref", &tool_ref);
        f.put_field("session", id, "state", "active");
        let (idle, why) = if id == "s-p3" {
            (40_000, "done")
        } else {
            (u64::MAX, "")
        };
        f.sim.script(&format!("an-{id}"), 0, "busy", "blocked", "");
        f.sim.script(&format!("an-{id}"), idle, "idle", why, "");
    }
    plant(&f, "s-c", 1, &[("adopted", "1")]);
    let out = tick(&f, By::System, 40_000);
    assert_eq!(
        names(&out, "stopped"),
        Vec::<String>::new(),
        "P is at attempt 3"
    );
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-p3"), Lifecycle::Running);
}

// ---- fenced sessions stopped at their next idle ----

/// `s-7` of attempt 1 with a tool reference, fenced by a decision; `s-8` holds attempt 2 so no
/// launch is owed. The tool shows `an-s-7` busy until 40 000 ms, idle from then. Returns its ref.
fn fenced_world(tag: &str) -> (Fx, String) {
    fenced_world_with(tag, ("idle", "done", ""))
}

/// The same, the words from 40 000 ms being `late`.
fn fenced_world_with(tag: &str, late: (&str, &str, &str)) -> (Fx, String) {
    let (f, _) = world(tag, &[]);
    let tool_ref = tool_knows(&f, "s-7");
    f.sim.script("an-s-7", 0, "busy", "blocked", "");
    f.sim.script("an-s-7", 40_000, late.0, late.1, late.2);
    plant(
        &f,
        "s-7",
        1,
        &[("tool_ref", &tool_ref), ("state", "active")],
    );
    plant(&f, "s-8", 2, &[("adopted", "1")]);
    supersede(&f);
    (f, tool_ref)
}

/// The poll then a reconcile at `t` ms.
fn tick(f: &Fx, by: By, t: u64) -> Value {
    f.sim.set_now(t);
    f.clock.set(t - 3);
    f.run("agents.session.refresh", &[], &[]).expect("a poll");
    reconcile_at(f, by, t).expect("a report")
}

#[test]
fn fenced_stopped_only_at_inactive() {
    let (f, tool_ref) = fenced_world("ad-stop");
    let busy = tick(&f, By::System, 30_000);
    assert_eq!(field(&f, "s-7", "state"), "active", "the poll saw it busy");
    assert_eq!(names(&busy, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    let idle = tick(&f, By::System, 40_000);
    assert_eq!(field(&f, "s-7", "state"), "stopped");
    assert_eq!(names(&idle, "stopped"), s(&["s-7"]));
    assert_eq!(f.sim.stopped(), vec![tool_ref]);
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Ended(EndedAs::Stopped));
    let again = tick(&f, By::System, 50_000);
    assert_eq!(names(&again, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped().len(), 1, "once");
}

#[test]
fn fenced_waiting_for_the_pilot_is_never_stopped() {
    let (f, _) = fenced_world_with("ad-waiting", ("waiting", "blocked", "permission prompt"));
    let out = tick(&f, By::System, 40_000);
    assert_eq!(names(&out, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
}

#[test]
fn unfenced_inactive_is_never_stopped() {
    let (f, _) = world("ad-unfenced", &[]);
    let tool_ref = tool_knows(&f, "s-7");
    f.sim.script("an-s-7", 0, "idle", "done", "");
    plant(
        &f,
        "s-7",
        1,
        &[("tool_ref", &tool_ref), ("state", "active")],
    );
    let out = tick(&f, By::System, 40_000);
    assert_eq!(
        field(&f, "s-7", "state"),
        "inactive",
        "idle, as the poll saw it"
    );
    assert_eq!(names(&out, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
}

#[test]
fn copy_in_use_skips_stop() {
    let (f, _) = fenced_world("ad-copy");
    f.put_field("session", "s-7", "copy", "/c-7");
    f.put_field("gesture", "g-1", "copy", "/c-7");
    f.put_field("gesture", "g-1", "authorized", "x");
    let op = anvil_core::ItemOp::Create {
        id: Some("g-1".into()),
        kind: anvil_core::ItemType::Gesture,
        title: "g".into(),
        recipient: anvil_core::Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    let ctx = f.ctx(None);
    block_on(ctx.store.apply_items(&[], &[op]))
        .unwrap()
        .unwrap();
    let out = tick(&f, By::System, 40_000);
    assert_eq!(names(&out, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(
        field(&f, "s-7", "state"),
        "inactive",
        "left for the next tick"
    );
}

#[test]
fn system_stopped_fenced_session_is_not_a_failed_pass() {
    let (f, _) = fenced_world("ad-pass");
    f.put_field("session", "s-7", "phase", "code");
    tick(&f, By::System, 40_000);
    assert_eq!(field(&f, "s-7", "stopped_by"), "system");
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    let rec = all.iter().find(|r| r.id == "s-7").expect("a record");
    let passes = passes_of([(rec, State::Stopped)].into_iter());
    assert_eq!(failed_passes_of(&[], &passes), 0, "a superseded session");
    // the same session stopped by nobody known counts by its kept class (RG-253-12): a
    // failed reasoning does, a record without a class does not
    let mut other = rec.clone();
    other.stopped_by = String::new();
    for (class, failed) in [(Class::Reasoning, 1), (Class::Unknown, 0)] {
        other.class = class;
        let passes = passes_of([(&other, State::Stopped)].into_iter());
        assert_eq!(failed_passes_of(&[], &passes), failed, "{class:?}");
    }
}

#[test]
fn pilot_reconcile_stop_writes_stopped_by_pilot() {
    let (f, _) = fenced_world("ad-pilot");
    let out = tick(&f, By::Pilot, 40_000);
    assert_eq!(names(&out, "stopped"), s(&["s-7"]));
    assert_eq!(field(&f, "s-7", "stopped_by"), "pilot");
    assert_eq!(field(&f, "s-7", "state"), "stopped");
}

#[test]
fn history_and_rev_equal_after_stop_fenced_and_adopt_by_acting() {
    let (f, _) = fenced_world("ad-history");
    plant(&f, "s-9", 1, LOST);
    let before = f.get(C);
    assert_eq!(refused(submit(&f, "s-9")), "session_fenced");
    assert_eq!(field(&f, "s-9", "adopted"), "1");
    let out = tick(&f, By::System, 40_000);
    assert_eq!(names(&out, "stopped"), s(&["s-7"]));
    let after = f.get(C);
    assert_eq!(after, before, "no entry, rev unchanged");
    assert_eq!(after.rev(), before.rev());
}
