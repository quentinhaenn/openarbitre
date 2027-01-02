//! ST-254 T-7, T-8, T-9: the red tests of the reconciliation wiring (RG-254-4..7): the orphan
//! sweep, the store opened once per run, the quiet tick and its outside facts. Red until the
//! coder writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly above
//! `#[test]`. Throwaway processes and folders only; the openings of the store are counted
//! through the seam of `crate::store::openings`, not the time (da A8). The outside facts may
//! overlap (an open work item is also an owed launch); each test plants its own fact on an
//! otherwise quiet store.

use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anvil_agents::adapters::docker::SimDocker;
use anvil_core::{Author, Clock, Module, ModuleStore, SimRepo, Value};

use super::super::super::reconcile::sweep_orphans;
use super::super::session::recs;
use super::recovery_reconcile_tests::{By, ENDED, cell, plant, reconcile, reconcile_at};
use super::*;
use crate::store::{block_on, openings};

/// The store of the fixture as ANVIL_STORE, so the wiring reads this store and no other.
fn own_store(f: &Fx) {
    // nextest runs each test in its own process
    unsafe { std::env::set_var("ANVIL_STORE", f.store.path()) };
}

/// A world with the repository `/r` and the work item `c` open (attempt 1, owed), no reader
/// of Review injected: the wiring reads the records of the store.
fn world(tag: &str) -> Fx {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    f.open("c", "planner").unwrap();
    f
}

/// A pull request known to Review: a `current` record of the `diff` module.
fn plant_pr(f: &Fx, pr: &str) {
    let view = ModuleStore::new(&f.store, "diff", Author::UiUser, &f.clock);
    let w = record("current", pr, vec![("head", "h1".to_string())]);
    block_on(view.apply(&w)).unwrap().unwrap();
}

/// Whether `pid` is a live process: `ps` prints nothing for a gone one and `Z` for a zombie.
fn alive(pid: i64) -> bool {
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let stat = String::from_utf8_lossy(&out.stdout);
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

/// Kills the throwaway process group whatever the test did, so nothing is left running.
struct Reaper(i64);
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", self.0)])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
    }
}

/// A throwaway `sleep` in its own process group, working in `cwd`.
fn sleep_in(cwd: &std::path::Path) -> (std::process::Child, i64, Reaper) {
    let child = Command::new("sleep")
        .arg("30")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("sleep runs");
    let pid = i64::from(child.id());
    (child, pid, Reaper(pid))
}

/// An ended session record `s-1` whose adapter state records the group `pgid` and the copy
/// `copy` (da A2: the group lives in `state.json`, the lease is the `run.log` one).
fn ended_session(f: &Fx, pgid: i64, copy: &std::path::Path) {
    plant(f, "s-1", 1, ENDED);
    f.put_field("session", "s-1", "copy", &copy.display().to_string());
    let vibe = f.dir.join("sessions").join("s-1").join("vibe");
    std::fs::create_dir_all(&vibe).unwrap();
    let state = serde_json::json!({
        "name": "an-s-1",
        "session_id": "u-1",
        "group": pgid,
        "copy": copy.display().to_string(),
        "run": 1,
    });
    std::fs::write(vibe.join("state.json"), state.to_string()).unwrap();
    // the run is over: the lease of run.log is free
    std::fs::write(vibe.join("run.log"), "").unwrap();
}

// CTDD: RG-254-7
#[test]
fn a_quiet_tick_opens_no_store() {
    let f = fx_builtin("st254-quiet");
    own_store(&f);
    openings::reset();
    let out = reconcile(&f, By::System);
    // red against the stub: deliver_questions opens the store once per run
    assert_eq!(openings::read(), 0, "{out:?}");
}

// CTDD: RG-254-7
#[test]
fn an_ended_work_item_does_not_wake_the_tick() {
    let f = world("st254-ended-item");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    let mut rec = f.get("c");
    rec.end = anvil_agents::chantier::End::Ended;
    f.put("c", &rec);
    openings::reset();
    let out = reconcile(&f, By::System);
    // a used store always holds finished items: they owe nothing
    assert_eq!(openings::read(), 0, "{out:?}");
}

// CTDD: RG-254-6 RG-254-7
#[test]
fn one_open_store_for_the_whole_run() {
    let f = world("st254-once");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    plant_pr(&f, "acme/app#8");
    openings::reset();
    let out = reconcile(&f, By::System);
    // red against the stub: the store is opened once per pull request (3 openings), and an
    // owed launch keeps the tick working (RG-254-7)
    assert_eq!(openings::read(), 1, "{out:?}");
}

// CTDD: RG-254-7
#[test]
fn an_open_pull_request_keeps_the_tick_working() {
    let f = world("st254-pr");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    plant_pr(&f, "acme/app#8");
    // a live work item with a review: the store fact of an open pull request (da A8)
    let mut rec = f.get("c");
    rec.review = "acme/app#7".into();
    f.put("c", &rec);
    openings::reset();
    let out = reconcile(&f, By::Pilot);
    // red against the stub: the store is opened once per pull request
    assert_eq!(openings::read(), 1, "{out:?}");
}

// CTDD: RG-254-7
#[test]
fn a_pending_push_keeps_the_tick_working() {
    let f = fx_builtin("st254-push");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    plant_pr(&f, "acme/app#8");
    f.put_field("push", "k-1", "state", "pending");
    f.put_field("push", "k-1", "session", "s-1");
    f.put_field("push", "k-1", "created_at", &f.clock.now().to_string());
    openings::reset();
    let out = reconcile(&f, By::System);
    // red against the stub: the store is opened once per pull request
    assert_eq!(openings::read(), 1, "{out:?}");
}

// CTDD: RG-254-7
#[test]
fn a_late_alert_keeps_the_tick_working() {
    let f = fx_builtin("st254-alert");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    plant_pr(&f, "acme/app#8");
    // a pending push older than D_PUSH_MS, never alerted: its alert is due
    f.put_field("push", "k-1", "state", "pending");
    f.put_field("push", "k-1", "session", "s-1");
    f.put_field("push", "k-1", "created_at", "0");
    openings::reset();
    let out = reconcile_at(&f, By::System, 1_000_000);
    // red against the stub: the store is opened once per pull request
    assert_eq!(openings::read(), 1, "{out:?}");
}

// CTDD: RG-254-7
#[test]
fn a_timer_still_armed_keeps_the_tick_working() {
    let f = fx_builtin("st254-timer");
    own_store(&f);
    plant_pr(&f, "acme/app#7");
    plant_pr(&f, "acme/app#8");
    // an ended session whose resume timer is still armed (within RESUMING_MS)
    plant(&f, "s-1", 1, ENDED);
    f.put_field("session", "s-1", "resuming", &f.clock.now().to_string());
    openings::reset();
    let out = reconcile(&f, By::System);
    // red against the stub: the store is opened once per pull request
    assert_eq!(openings::read(), 1, "{out:?}");
}

// CTDD: RG-254-4
#[test]
fn an_orphan_of_an_ended_session_is_stopped_and_reported() {
    let f = fx_builtin("st254-orphan");
    let copy = f.dir.join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    let (mut child, pgid, _reaper) = sleep_in(&copy);
    ended_session(&f, pgid, &copy);
    let all = block_on(recs(&f.ctx(None).store)).unwrap().unwrap();
    let rows = sweep_orphans(&f.dir, &all);
    // red against the stub: no row is reported, nothing is stopped
    let row = rows
        .iter()
        .find(|r| cell(r, "verdict") == "orphan")
        .expect("the orphan is reported");
    assert_eq!(cell(row, "session"), "s-1");
    // stopped, one pid at a time (da A1)
    let t0 = Instant::now();
    while alive(pgid) {
        assert!(
            t0.elapsed() < Duration::from_secs(10),
            "the orphan is stopped"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = child.wait();
}

// CTDD: RG-254-4
#[test]
fn the_sweep_reads_the_process_again_before_each_signal() {
    let f = fx_builtin("st254-reread");
    let copy = f.dir.join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    let copy = std::fs::canonicalize(&copy).unwrap();
    std::fs::write(copy.join("log"), "").unwrap();
    // only the command line names the copy: the working folder is elsewhere
    let mut child = std::process::Command::new("/usr/bin/tail")
        .arg("-f")
        .arg(copy.join("log"))
        .current_dir("/")
        .process_group(0)
        .spawn()
        .unwrap();
    ended_session(&f, i64::from(child.id()), &copy);
    let reaper = std::thread::spawn(move || child.wait());
    let all = block_on(recs(&f.ctx(None).store)).unwrap().unwrap();
    let t0 = Instant::now();
    let rows = sweep_orphans(&f.dir, &all);
    let took = t0.elapsed();
    assert_eq!(cell(&rows[0], "verdict"), "orphan");
    assert_eq!(cell(&rows[0], "outcome"), "stopped");
    // gone at the TERM: judged on the line kept from before, it would look alive for the whole
    // grace (5 s) and its number, maybe another program's by then, would get a KILL
    assert!(took < Duration::from_secs(4), "{took:?}");
    reaper.join().unwrap().unwrap();
}

// CTDD: RG-254-5
#[test]
fn a_process_meeting_one_condition_is_reported_and_never_signalled() {
    let f = fx_builtin("st254-report");
    let copy = f.dir.join("copy");
    let outside = f.dir.join("outside");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    // the group matches the record, the working folder does not
    let (mut child_b, pgid_b, _reaper_b) = sleep_in(&outside);
    ended_session(&f, pgid_b, &copy);
    // the working folder matches, the group matches no record
    let (_child_d, pgid_d, _reaper_d) = sleep_in(&copy);
    let all = block_on(recs(&f.ctx(None).store)).unwrap().unwrap();
    let rows = sweep_orphans(&f.dir, &all);
    // red against the stub: no row is reported
    let row = rows
        .iter()
        .find(|r| cell(r, "verdict") == "report_only")
        .expect("the report-only process is reported");
    assert_eq!(cell(row, "session"), "s-1");
    // never signalled, and a process whose group matches no record is never touched
    assert!(alive(pgid_b), "report-only is never signalled");
    assert!(alive(pgid_d), "no recorded group is never touched");
    let _ = child_b.kill();
    let _ = child_b.wait();
}

// CTDD: RG-254-4
#[test]
fn the_report_carries_the_orphans_of_the_run() {
    let f = world("st254-orphans-field");
    own_store(&f);
    let out = reconcile(&f, By::System);
    // red against the stub: the report has no orphans field
    let orphans = match &out {
        Value::Object(o) => o.get("orphans"),
        other => panic!("{other:?}"),
    };
    assert_eq!(orphans, Some(&Value::List(vec![])), "{out:?}");
}

// CTDD: RG-254-1
#[test]
fn the_turn_lanes_action_is_pilot_only_and_stores_the_setting() {
    let f = fx_builtin("st254-lanes");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all
        .iter()
        .find(|a| a.name == "agents.settings.turn-lanes")
        .expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(a.pilot_only && a.mutating, "{a:?}");
    // red against the stub: the call writes nothing and reads back the default
    let out = f
        .run_as(
            None,
            "agents.settings.turn-lanes",
            object([("turn_lanes", Value::Int(3))]),
        )
        .expect("the pilot sets the turn lanes");
    let stored = match &out {
        Value::Object(o) => o.get("turn_lanes"),
        other => panic!("{other:?}"),
    };
    assert_eq!(stored, Some(&Value::Int(3)), "{out:?}");
    assert_eq!(f.field("settings", "pilot", "turn_lanes"), "3");
}

// CTDD: RG-254-1
#[test]
fn a_launch_carries_the_shim_folder() {
    let f = world("st254-shim");
    own_store(&f);
    let out = reconcile(&f, By::System);
    let launched = f.sim.launched();
    assert!(!launched.is_empty(), "the owed launch ran: {out:?}");
    // red against the stub: the spec carries no shim folder
    assert_eq!(
        launched.last().unwrap().turn_shim_dir.as_deref(),
        f.dir.join("turn").to_str()
    );
}

/// A launch writes the shim the PATH of the session names: private, executable, naming this
/// anvil and this store.
#[test]
fn a_launch_writes_the_shim() {
    use std::os::unix::fs::PermissionsExt;
    let f = world("st254-shim-file");
    own_store(&f);
    reconcile(&f, By::System);
    let shim = f.dir.join("turn").join("cargo");
    let text = std::fs::read_to_string(&shim).expect("the shim is written");
    let me = std::env::current_exe().unwrap();
    assert!(text.contains(me.to_str().unwrap()), "{text}");
    assert!(text.contains(f.store.path().to_str().unwrap()), "{text}");
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&shim), 0o700);
    assert_eq!(mode(shim.parent().unwrap()), 0o700);
}
