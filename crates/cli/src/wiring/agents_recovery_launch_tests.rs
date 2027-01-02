//! ST-216 T-6a, T-6b (RG-216-1, 13, 14, 16, 30): the launch path with a lease, the outcome table,
//! the cap and the `session_lost` gate, on the F-STORE launcher and real lease files in a scratch
//! data dir. Seams order the crashes; no thread, no real tool. Red until phase 7.

use std::os::unix::fs::PermissionsExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::launcher::{Mode, SimLauncher};
use anvil_agents::lease;
use anvil_agents::session::{EndedAs, Lifecycle};
use anvil_core::{PortError, Repo as _, SimRepo};

use super::super::chantier::tests::{Fx, Shared, fx_builtin};
use super::*;
use crate::store::block_on;

#[path = "../../../agents/tests/common/mvp_fault_launcher.rs"]
mod faulty;
use faulty::{Fault, FaultyLauncher, SimCrash};

// ---- helpers ----

/// `fx_builtin` with the repository `/r` and the F-STORE launcher over its simulator.
fn world(tag: &str, faults: &[Fault]) -> (Fx, FaultyLauncher<SimLauncher>) {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    let mut faulty = FaultyLauncher::new(f.sim.clone());
    for x in faults {
        faulty = faulty.with(x.clone());
    }
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(faulty.clone())
        .with_data(f.dir.clone());
    f.open("c", "planner").unwrap();
    (f, faulty)
}

/// The machine's launch of attempt `n` of work item `c`.
fn launch(f: &Fx, n: u32) -> Result<Value, ActionError> {
    let ctx = f.ctx(None);
    let run = f
        .agents
        .launch_machine("c", "/r", "planner", "", "go", Some(n), &ctx, None);
    block_on(run).expect("ready")
}

/// `launch` with the crash caught: `true` when the seam or the fault panicked `SimCrash`.
fn crashing_launch(f: &Fx, n: u32) -> bool {
    let caught = catch_unwind(AssertUnwindSafe(|| launch(f, n)));
    match caught {
        Ok(r) => panic!("expected a crash, got {r:?}"),
        Err(p) => p.downcast_ref::<SimCrash>().is_some(),
    }
}

fn crash_at(f: &Fx, label: &'static str) {
    f.agents.set_seam(move |at| {
        if at == label {
            std::panic::panic_any(SimCrash);
        }
    });
}

fn ids(f: &Fx) -> Vec<String> {
    let ctx = f.ctx(None);
    let rows = block_on(ctx.store.records("session")).unwrap().unwrap();
    let mut out: Vec<String> = rows
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter(|(_, st)| st.text("chantier").as_deref() == Some("c"))
        .map(|(id, _)| id)
        .collect();
    out.sort();
    out
}

fn only(f: &Fx) -> String {
    let all = ids(f);
    assert_eq!(all.len(), 1, "one session record: {all:?}");
    all[0].clone()
}

fn rec(f: &Fx, id: &str) -> Rec {
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    all.into_iter().find(|r| r.id == id).expect("a record")
}

fn lease_path(f: &Fx, id: &str) -> PathBuf {
    f.dir.join("sessions").join(format!("{id}.lease"))
}

/// Every `*.lease` file of the data dir, sorted.
fn lease_files(f: &Fx) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(f.dir.join("sessions"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".lease"))
        .collect();
    out.sort();
    out
}

/// The lease file exists and nobody holds it.
fn lease_is_free(f: &Fx, id: &str) -> bool {
    let p = lease_path(f, id);
    p.exists() && lease::take(&p).is_ok()
}

fn copies(f: &Fx) -> Vec<String> {
    block_on(f.agents.repo.worktree_list("/r"))
        .unwrap()
        .unwrap()
}

fn private_dir(f: &Fx, id: &str) -> PathBuf {
    f.dir.join("sessions").join(id)
}

fn field(f: &Fx, id: &str, k: &str) -> String {
    f.field("session", id, k)
}

/// A session record of `c` planted with `fields` (attempt 90: it holds no attempt of the item).
fn plant(f: &Fx, id: &str, fields: &[(&str, &str)]) {
    for (k, v) in [
        ("chantier", "c"),
        ("repo", "/r"),
        ("role", "planner"),
        ("attempt", "90"),
    ] {
        f.put_field("session", id, k, v);
    }
    for (k, v) in fields {
        f.put_field("session", id, k, v);
    }
}

fn data_text(v: &Value, k: &str) -> String {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(s)) => s.clone(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("object: {other:?}"),
    }
}

// ---- T-6a: the lease in `reserve`, the marker, `undo` order, the cap ----

#[test]
fn launch_err_nothing_deletes_record_and_key_is_free() {
    let (f, faulty) = world("rl-nothing", &[Fault::LaunchErrNothing { times: 1 }]);
    let e = launch(&f, 1).expect_err("the tool refused");
    assert_eq!((e.id(), e.message()), ("launch_refused", "sim: exits 1"));
    assert_eq!(ids(&f), Vec::<String>::new(), "no record");
    assert_eq!(lease_files(&f), Vec::<String>::new(), "no lease file left");
    assert_eq!(f.sim.launched().len(), 0);
    // the key (work item, attempt 1) is free: the next launch starts a session
    let out = launch(&f, 1).expect("second launch");
    assert_eq!(data_text(&out, "result"), "started");
    assert_eq!(faulty.calls().launch, 2);
    assert_eq!(f.sim.launched().len(), 1);
}

#[test]
fn launch_ok_listed_late_is_running_at_once() {
    let (f, _) = world("rl-late", &[Fault::LaunchOkListedLate { reads: 3 }]);
    let out = launch(&f, 1).expect("started");
    assert_eq!(data_text(&out, "result"), "started");
    assert_eq!(data_text(&out, "tool_ref"), "sim-1");
    let id = only(&f);
    assert_eq!(field(&f, &id, "tool_ref"), "sim-1");
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Running);
    // the lease was taken for the launch and is free again, its file left (RG-216-13)
    assert!(lease_is_free(&f, &id), "free lease file of {id}");
}

#[test]
fn launch_refused_by_tool_deletes_and_returns_launch_refused() {
    let (f, _) = world("rl-refused", &[]);
    f.sim.set_mode(Mode::Refuse("nope".into()));
    let e = launch(&f, 1).expect_err("refused");
    assert_eq!((e.id(), e.message()), ("launch_refused", "nope"));
    assert_eq!(ids(&f), Vec::<String>::new());
    assert_eq!(lease_files(&f), Vec::<String>::new());
    assert_eq!(copies(&f), Vec::<String>::new(), "the copy goes with it");
    f.sim.set_mode(Mode::Untrusted);
    assert_eq!(
        launch(&f, 1).expect_err("untrusted").id(),
        "repo_not_trusted"
    );
    assert_eq!(ids(&f), Vec::<String>::new());
    assert_eq!(lease_files(&f), Vec::<String>::new());
}

#[test]
fn copy_failed_undoes_and_leaves_no_lease_file() {
    let (f, faulty) = world("rl-copyfail", &[]);
    f.agents
        .repo
        .fail_next("worktree_add_at", PortError::Failed("boom".into()));
    let e = launch(&f, 1).expect_err("no copy");
    assert_eq!(e.id(), "copy_failed");
    assert_eq!(ids(&f), Vec::<String>::new());
    assert_eq!(lease_files(&f), Vec::<String>::new());
    assert_eq!(faulty.calls().launch, 0, "the tool was never called");
}

#[test]
fn undo_deletes_the_record_first_then_the_copy_files_and_lease() {
    let (f, _) = world("rl-undo-order", &[Fault::LaunchErrNothing { times: 1 }]);
    crash_at(&f, "undone");
    assert!(crashing_launch(&f, 1), "the seam after the record delete");
    // a crash between the delete and the rest leaves an inert orphan, never a record
    assert_eq!(ids(&f), Vec::<String>::new(), "record deleted first");
    assert_eq!(copies(&f).len(), 1, "the copy is still there");
    let dirs: Vec<_> = std::fs::read_dir(f.dir.join("sessions"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
        .collect();
    assert_eq!(dirs.len(), 1, "the private files are still there");
}

#[test]
fn crash_before_marker_leaves_reserved_without_marker() {
    let (f, faulty) = world("rl-pre-marker", &[]);
    crash_at(&f, "marker");
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    assert_eq!(
        field(&f, &id, "launching"),
        "0",
        "reserved, marker not written"
    );
    assert_eq!(field(&f, &id, "tool_ref"), "");
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Reserved);
    assert!(lease_is_free(&f, &id), "the kernel freed the lease");
    assert_eq!(faulty.calls().launch, 0);
    assert_eq!(f.sim.launched().len(), 0);
}

#[test]
fn crash_before_launch_leaves_reserved_with_marker_and_free_lease() {
    let (f, faulty) = world("rl-pre-launch", &[Fault::CrashBeforeLaunch]);
    assert!(crashing_launch(&f, 1));
    assert!(faulty.crashed());
    let id = only(&f);
    assert_eq!(field(&f, &id, "launching"), "1", "a launch was possible");
    assert_eq!(field(&f, &id, "tool_ref"), "");
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Reserved);
    assert!(lease_is_free(&f, &id));
    assert_eq!(f.sim.launched().len(), 0);
}

#[test]
fn crash_after_launch_leaves_reserved_with_marker_and_a_running_session() {
    let (f, _) = world("rl-post-launch", &[]);
    crash_at(&f, "launched");
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    assert_eq!(field(&f, &id, "launching"), "1");
    assert_eq!(
        field(&f, &id, "tool_ref"),
        "",
        "the answer was never recorded"
    );
    assert!(lease_is_free(&f, &id));
    assert_eq!(f.sim.launched().len(), 1, "the session runs");
}

#[test]
fn marker_write_failure_does_not_call_the_launcher_and_undoes() {
    let (f, faulty) = world("rl-marker-fail", &[]);
    f.agents.fail_at("marker");
    let e = launch(&f, 1).expect_err("the marker write failed");
    assert_eq!(e.id(), "launch_failed");
    assert_eq!(faulty.calls().launch, 0, "the launcher is not called");
    assert_eq!(f.sim.launched(), vec![]);
    assert_eq!(ids(&f), Vec::<String>::new(), "undone");
    assert_eq!(lease_files(&f), Vec::<String>::new());
    assert_eq!(copies(&f), Vec::<String>::new());
}

#[test]
fn cap_counts_lost_and_reserved_not_ended_released() {
    let (f, _) = world("rl-cap-count", &[]);
    let running = |id: &str| plant(&f, id, &[("tool_ref", "t"), ("state", "active")]);
    running("s-1");
    running("s-2");
    // a lost record that carries a stale stopped state and no reference is not an observation
    plant(&f, "s-3", &[("lost", "1"), ("state", "stopped")]);
    plant(&f, "s-4", &[]);
    let ctx = f.ctx(None);
    let reg = scope::Registry(ctx.projects);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    assert_eq!(cap_count(&all, &reg, "c", "/r"), 4);
    // `[running, running, ended, released]` counts two
    plant(
        &f,
        "s-3",
        &[("tool_ref", "t3"), ("lost", ""), ("state", "stopped")],
    );
    plant(&f, "s-4", &[("released", "1")]);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    assert_eq!(cap_count(&all, &reg, "c", "/r"), 2);
}

#[test]
fn the_cap_refuses_at_four_counted_and_accepts_below() {
    let (f, _) = world("rl-cap-launch", &[]);
    plant(&f, "s-1", &[("tool_ref", "t1"), ("state", "active")]);
    plant(&f, "s-2", &[("tool_ref", "t2"), ("state", "active")]);
    plant(&f, "s-3", &[]);
    plant(&f, "s-4", &[]);
    let e = launch(&f, 1).expect_err("four live: the cap");
    assert_eq!(e.id(), "session_cap_reached");
    assert_eq!(ids(&f).len(), 4, "nothing written");
    assert_eq!(lease_files(&f), Vec::<String>::new());
    plant(&f, "s-3", &[("tool_ref", "t3"), ("state", "stopped")]);
    plant(&f, "s-4", &[("released", "1")]);
    let out = launch(&f, 1).expect("two counted: accepted");
    assert_eq!(data_text(&out, "result"), "started");
}

#[test]
fn lease_file_removed_with_the_record_and_not_created_on_a_refusal_before_reserve() {
    let (f, _) = world("rl-lease-file", &[]);
    launch(&f, 1).expect("started");
    let id = only(&f);
    assert_eq!(
        lease_files(&f),
        vec![format!("{id}.lease")],
        "one lease file"
    );
    // attempt 1 already has a session: refused at the gate, before any lease is taken
    let e = launch(&f, 1).expect_err("same attempt");
    assert_eq!(e.id(), "launch_exists");
    assert_eq!(lease_files(&f), vec![format!("{id}.lease")], "none created");
}

#[test]
fn lease_take_failure_is_launch_failed_nothing_written() {
    let (f, faulty) = world("rl-lease-fail", &[]);
    let dir = f.dir.join("sessions");
    std::fs::create_dir_all(&dir).unwrap();
    let mode = |m| std::fs::Permissions::from_mode(m);
    std::fs::set_permissions(&dir, mode(0o500)).unwrap();
    let got = launch(&f, 1);
    std::fs::set_permissions(&dir, mode(0o700)).unwrap();
    let e = got.expect_err("no lease");
    assert_eq!(e.id(), "launch_failed");
    assert!(
        e.message().starts_with("the launch lease cannot be taken:"),
        "{}",
        e.message()
    );
    assert_eq!(ids(&f), Vec::<String>::new(), "nothing written");
    assert_eq!(copies(&f), Vec::<String>::new());
    assert_eq!(faulty.calls().launch, 0);
}

// ---- T-6b: `Unconfirmed`, `lost`, the `session_lost` gate, the listing grace ----

#[test]
fn launch_err_started_gives_session_lost_record_lost_copy_kept() {
    let fault = Fault::LaunchErrStarted {
        times: 1,
        listed_after_reads: 2,
    };
    let (f, _) = world("rl-unconfirmed", &[fault]);
    let e = launch(&f, 1).expect_err("unconfirmed");
    assert_eq!(e.id(), "session_lost");
    let id = only(&f);
    assert!(e.message().contains(&id), "{}", e.message());
    assert!(e.message().contains("may be running"), "{}", e.message());
    let started: u64 = field(&f, &id, "started_at").parse().unwrap();
    let lost_at: u64 = field(&f, &id, "lost_at").parse().unwrap();
    assert_eq!(field(&f, &id, "lost"), "1");
    assert_eq!(field(&f, &id, "lost_why"), "no_reference");
    assert!(
        (started..started + 1_000).contains(&lost_at),
        "{started} {lost_at}"
    );
    assert_eq!(field(&f, &id, "tool_ref"), "");
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Lost);
    assert!(copies(&f).contains(&rec(&f, &id).copy), "copy kept");
    assert!(private_dir(&f, &id).is_dir(), "session files kept");
    assert!(lease_is_free(&f, &id), "lease dropped, file left");
    assert_eq!(f.sim.launched().len(), 1);
    // the lost record holds the attempt: no second session
    assert_eq!(launch(&f, 1).expect_err("held").id(), "launch_exists");
    assert_eq!(f.sim.launched().len(), 1, "one session only");
    assert_eq!(ids(&f).len(), 1);
}

#[test]
fn launch_gate_session_lost_for_any_attempt_after_launch_exists() {
    let (f, _) = world("rl-gate", &[]);
    let gate = || {
        let ctx = f.ctx(None);
        block_on(f.agents.launch_gate(&ctx, "c", "/r", "planner", None)).expect("ready")
    };
    // a lost record of another attempt blocks the item
    plant(&f, "s-3", &[("attempt", "3"), ("lost", "1")]);
    let e = gate().err().expect("session_lost");
    assert_eq!(e.id(), "session_lost");
    assert!(
        e.message()
            .contains("s-3 may still be running: declare it ended first"),
        "{}",
        e.message()
    );
    // released, it no longer blocks
    plant(&f, "s-3", &[("released", "1")]);
    assert_eq!(gate().expect("free").attempt, 1);
    // `launch_exists` wins when a lost record holds the current attempt
    plant(&f, "s-4", &[("attempt", "1"), ("lost", "1")]);
    assert_eq!(gate().err().expect("held").id(), "launch_exists");
}

#[test]
fn a_lost_record_gives_session_lost_before_the_cap() {
    let (f, _) = world("rl-gate-order", &[]);
    for id in ["s-1", "s-2", "s-3"] {
        plant(&f, id, &[("tool_ref", id), ("state", "active")]);
    }
    plant(&f, "s-4", &[("lost", "1")]);
    let e = launch(&f, 1).expect_err("lost and four counted");
    assert_eq!(e.id(), "session_lost", "checked before the cap");
}

#[test]
fn release_removes_the_lease_file() {
    let (f, _) = world("rl-release", &[]);
    launch(&f, 1).expect("started");
    let id = only(&f);
    assert!(lease_path(&f, &id).exists(), "left after the launch");
    let ctx = f.ctx(None);
    block_on(super::end::release_session(&f.dir, &ctx.store, &id, None))
        .unwrap()
        .expect("released");
    assert!(!lease_path(&f, &id).exists());
    assert_eq!(field(&f, &id, "released"), "1");
}

#[test]
fn poll_right_after_ok_with_name_absent_keeps_running_then_not_found_after_grace() {
    let (f, _) = world("rl-grace", &[Fault::LaunchOkListedLate { reads: 20 }]);
    launch(&f, 1).expect("started");
    let id = only(&f);
    let started: u64 = field(&f, &id, "started_at").parse().unwrap();
    let poll_at = |ms: u64| {
        // `ctx` moves the clock on by one
        f.clock.set(ms - 1);
        let ctx = f.ctx(None);
        assert_eq!(ctx.clock.now(), ms);
        block_on(f.agents.poll_once(&ctx)).unwrap().unwrap();
    };
    poll_at(started + 5_000);
    assert_ne!(
        field(&f, &id, "state"),
        "not_found",
        "first poll, name absent"
    );
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Running);
    poll_at(started + 59_999);
    assert_ne!(field(&f, &id, "state"), "not_found", "grace not over");
    assert_eq!(rec(&f, &id).lifecycle(), Lifecycle::Running);
    poll_at(started + 60_000);
    assert_eq!(field(&f, &id, "state"), "not_found");
    assert_eq!(
        rec(&f, &id).lifecycle(),
        Lifecycle::Ended(EndedAs::NotFound)
    );
}
