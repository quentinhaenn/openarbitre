//! ST-2541 T-1..T-6: the red tests of the room rules through the production paths (RG-254-20..25).
//! Red until the coder writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly
//! above `#[test]`. The machine facts are injected through `with_machine` (da A3: in cfg(test)
//! the default is a stub with unknown facts, never the real adapter); the folders are
//! throwaway, never the real machine.

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::chantier::{Actor, Entry};
use anvil_agents::launcher::{LaunchSpec, Launcher};
use anvil_agents::provider::{RunEnd, RunReport, Tokens};
use anvil_agents::room::{MachineFacts, Pressure};
use anvil_core::{Module, SimRepo, Status, Value};

use super::super::super::chantier::{LIST, SHOW};
use super::super::super::machine::{MACHINE_LIMITS_SET, MACHINE_SHOW, StubMachine};
use super::super::super::session::{LAUNCH, REFRESH};
use super::super::super::wake::{RESUME, SEND};
use super::recovery_reconcile_tests::{By, reconcile};
use super::*;
use crate::store::block_on;

const C: &str = "c";

/// The facts of a machine with room to spare: 16 GB, half shared, sessions of 4 GB.
fn roomy() -> MachineFacts {
    MachineFacts {
        total_memory_gb: Some(16),
        disk_free_gb: Some(100),
        load_per_core: Some(0.5),
        pressure: Some(Pressure::Normal),
    }
}

/// The facts of a machine with no room for any session: its disk is full. Every other fact
/// unknown, and unknown never blocks.
fn full() -> MachineFacts {
    MachineFacts {
        disk_free_gb: Some(0),
        ..MachineFacts::default()
    }
}

/// A world: the built-in cycle on `/r`, the scripted launcher, every role card accepted, and
/// the machine facts injected (da A3). The returned stub moves the facts between ticks.
fn machine_world(tag: &str, facts: MachineFacts) -> (Fx, StubMachine) {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    let m = StubMachine::default();
    *m.facts.borrow_mut() = facts;
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone())
        .with_machine(m.clone());
    (f, m)
}

/// A world with no machine injected: the cfg(test) default, a stub with unknown facts (da A3).
fn plain_world(tag: &str) -> Fx {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    f
}

/// The delegation granted on `c`, written through the domain (RG-252-1).
fn grant_delegation(f: &Fx, c: &str) {
    let mut rec = f.get(c);
    let at = rec.history.last().map_or(1, |e| e.at + 1);
    rec.history.push(Entry {
        at,
        kind: "delegated".into(),
        phase: String::new(),
        by: "pilot".into(),
        actor: Actor::Pilot,
        ..Entry::default()
    });
    f.put(c, &rec);
}

/// A planted session `id` of `c` at the current attempt, in `role`, its record in `state`,
/// the tool listing `an-<id>` as stopped; returns its tool reference.
fn plant_session(f: &Fx, id: &str, c: &str, role: &str, tool: &str, state: &str) -> String {
    let name = format!("an-{id}");
    let copy = f.dir.join("copy").join(id);
    std::fs::create_dir_all(&copy).unwrap();
    let spec = LaunchSpec {
        name: name.clone(),
        copy: copy.to_string_lossy().into_owned(),
        ..LaunchSpec::default()
    };
    let tool_ref = f.sim.launch(&spec).expect("the tool accepts");
    f.sim.script(&name, 0, "", "stopped", "");
    let attempt = f.get(c).attempt().to_string();
    for (k, v) in [
        ("chantier", c.to_string()),
        ("repo", "/r".to_string()),
        ("role", role.to_string()),
        ("attempt", attempt),
        ("state", state.to_string()),
        ("tool", tool.to_string()),
        ("tool_ref", tool_ref.clone()),
        // the copy the reserve checks before any resume or wake (RG-ST38b-2.2)
        ("copy", copy.to_string_lossy().into_owned()),
    ] {
        f.put_field("session", id, k, &v);
    }
    tool_ref
}

/// A report with `end`, `runs` and a full consumption.
fn run_report(end: RunEnd, runs: u32) -> RunReport {
    RunReport {
        end,
        detail: String::new(),
        answer: String::new(),
        model: String::new(),
        runs,
        tokens: Some(Tokens {
            input: 100,
            output: 20,
            cached: 60,
        }),
        cost_usd: Some(0.5),
        ran_ms: Some(5000),
        denied: Vec::new(),
    }
}

/// The present push records of `session`: `(id, kind, state)`, sorted by id.
fn pushes_of(f: &Fx, session: &str) -> Vec<(String, String, String)> {
    let ctx = f.ctx(None);
    let rows = block_on(ctx.store.records("push"))
        .expect("ready")
        .expect("loads");
    let mut out: Vec<(String, String, String)> = rows
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter(|(_, st)| st.text("session").as_deref() == Some(session))
        .map(|(id, st)| {
            (
                id,
                st.text("kind").unwrap_or_default(),
                st.text("state").unwrap_or_default(),
            )
        })
        .collect();
    out.sort();
    out
}

/// The cell `k` of a row, if present.
fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(k),
        _ => None,
    }
}

/// The rows of the list `k` of an output.
fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match get(v, k) {
        Some(Value::List(l)) => l,
        other => panic!("{k}: {other:?}"),
    }
}

// ---- RG-254-20: the facts, the adapter and the pilot's limits ----

// CTDD: RG-254-20
#[test]
fn the_machine_limits_action_is_pilot_only_and_stores_the_settings() {
    let (f, _m) = machine_world("rg254-limits-action", MachineFacts::default());
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all
        .iter()
        .find(|a| a.name == MACHINE_LIMITS_SET)
        .expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(a.pilot_only && a.mutating, "{a:?}");
    let out = f
        .run_as(
            None,
            MACHINE_LIMITS_SET,
            object([
                ("memory_share_pct", Value::Int(25)),
                ("session_memory_gb", Value::Int(8)),
                ("disk_free_floor_gb", Value::Int(10)),
                ("load_per_core_max", Value::Str("0.5".into())),
                ("pressure_max", Value::Str("critical".into())),
            ]),
        )
        .expect("the pilot sets the limits");
    // red against the stub: nothing is written and the defaults read back
    assert_eq!(get(&out, "memory_share_pct"), Some(&Value::Int(25)));
    assert_eq!(f.field("settings", "pilot", "memory_share_pct"), "25");
    assert_eq!(f.field("settings", "pilot", "session_memory_gb"), "8");
    assert_eq!(f.field("settings", "pilot", "disk_free_floor_gb"), "10");
    assert_eq!(f.field("settings", "pilot", "load_per_core_max"), "0.5");
    assert_eq!(f.field("settings", "pilot", "pressure_max"), "critical");
}

// Guard, green against the stub and after the coder (da A3, RG-254-20): the
// cfg(test) default is a stub with unknown facts, and unknown never blocks.
#[test]
fn the_default_machine_of_a_test_reads_unknown_facts_and_blocks_nothing() {
    // da A3: in cfg(test) the default is a stub, never the real adapter; a fact unknown never
    // blocks a start. Green against the stub and after the coder: the guard of the seam.
    let f = plain_world("rg254-default-machine");
    f.open(C, "planner").unwrap();
    let out = reconcile(&f, By::System);
    assert!(
        !rows(&out, "launched").is_empty(),
        "the owed launch runs on unknown facts: {out:?}"
    );
}

// ---- RG-254-21: no room, no start ----

// CTDD: RG-254-21
#[test]
fn a_hand_launch_is_refused_machine_full_naming_the_reason() {
    let (f, _m) = machine_world("rg254-hand-launch", full());
    f.open(C, "planner").unwrap();
    let e = f
        .run(
            LAUNCH,
            &[("chantier", C), ("repo", "/r"), ("role", "planner")],
            &[],
        )
        .expect_err("the hand launch is refused");
    // red against the stub: the launch runs
    assert_eq!(e.id(), anvil_agents::room::MACHINE_FULL);
    assert!(e.message().contains("disk"), "{}", e.message());
    // the refusal says where the figures and the limits are
    for name in [MACHINE_SHOW, MACHINE_LIMITS_SET] {
        assert!(e.message().contains(name), "{}", e.message());
    }
    // a hand launch stores no refusal
    assert_eq!(f.field("chantier", C, "launch_refused_id"), "");
}

// CTDD: RG-254-21
#[test]
fn a_hand_resume_is_refused_the_same_way() {
    let (f, _m) = machine_world("rg254-hand-resume", full());
    f.open(C, "planner").unwrap();
    plant_session(&f, "s-1", C, "planner", "vibe", "stopped");
    let e = f
        .run(RESUME, &[("id", "s-1")], &[])
        .expect_err("the hand resume is refused");
    // red against the stub: the resume runs
    assert_eq!(e.id(), anvil_agents::room::MACHINE_FULL);
    assert!(e.message().contains("disk"), "{}", e.message());
}

// CTDD: RG-254-21
#[test]
fn an_owed_launch_waits_for_room_and_starts_by_itself_once_there_is_room() {
    let (f, m) = machine_world("rg254-owed", full());
    f.open(C, "planner").unwrap();
    let out = reconcile(&f, By::System);
    // red against the stub: the owed launch runs
    assert!(
        rows(&out, "launched").is_empty(),
        "no launch while full: {out:?}"
    );
    let row = rows(&out, "skipped")
        .iter()
        .find(|r| txt(r, "chantier") == C)
        .expect("the item is reported in skipped");
    assert_eq!(txt(row, "why"), "machine_full");
    // nothing is stored against the item
    assert_eq!(f.field("chantier", C, "launch_refused_id"), "");
    // once there is room, the next tick plans the owed launch by itself
    *m.facts.borrow_mut() = roomy();
    let out = reconcile(&f, By::System);
    assert!(
        !rows(&out, "launched").is_empty(),
        "the owed launch runs once there is room: {out:?}"
    );
}

// CTDD: RG-254-21 RG-254-22
#[test]
fn an_ended_run_queues_no_continuation_while_the_machine_is_full() {
    let (f, m) = machine_world("rg254-no-continuation", full());
    f.up_to(C, 3); // code in progress, attempt 4
    grant_delegation(&f, C);
    plant_session(&f, "s-1", C, "codeur", "vibe", "stopped");
    f.sim.set_report("an-s-1", run_report(RunEnd::Finished, 1));
    let out = reconcile(&f, By::System);
    // red against the stub: the continuation is queued
    assert_eq!(
        pushes_of(&f, "s-1"),
        Vec::new(),
        "no push while full: {out:?}"
    );
    // the hold reads machine with its reason (RG-254-22)
    let show = f.run(SHOW, &[("chantier", C)], &[]).expect("show");
    assert_eq!(txt(&show, "hold"), "machine");
    assert_eq!(txt(&show, "hold_reason"), "disk");
    // once there is room, the next tick queues the continuation by itself
    *m.facts.borrow_mut() = roomy();
    reconcile(&f, By::System);
    let ps = pushes_of(&f, "s-1");
    assert_eq!(ps.len(), 1, "{ps:?}");
    assert_eq!(ps[0].1, "continue");
    assert_eq!(ps[0].2, "pending");
}

// CTDD: RG-254-21 RG-254-22
#[test]
fn finished_sessions_that_idle_hold_nobody() {
    // 16 GB, half shared, 4 GB each: room for two
    let (f, _m) = machine_world("rg254-idle", roomy());
    f.up_to(C, 3);
    grant_delegation(&f, C);
    plant_session(&f, "s-1", C, "codeur", "vibe", "inactive");
    f.sim.set_report("an-s-1", run_report(RunEnd::Finished, 1));
    // two sessions of other items finished their run and wait for the pilot
    for id in ["s-2", "s-3"] {
        plant_session(&f, id, C, "planner", "vibe", "inactive");
        f.put_field("session", id, "chantier", "other");
    }
    let out = reconcile(&f, By::System);
    let ps = pushes_of(&f, "s-1");
    assert_eq!(ps.len(), 1, "its own end does not hold it: {out:?}");
    assert_eq!(ps[0].1, "continue");
}

// CTDD: RG-254-22 RG-254-25
#[test]
fn the_held_items_are_those_that_show_holds() {
    let (f, _m) = machine_world("rg254-same-hold", full());
    // c: its run ended and may not continue; d: a push waits for a session that works
    f.up_to(C, 3);
    grant_delegation(&f, C);
    plant_session(&f, "s-1", C, "codeur", "vibe", "stopped");
    f.sim.set_report("an-s-1", run_report(RunEnd::Finished, 1));
    f.open("d", "planner").unwrap();
    plant_session(&f, "s-2", "d", "planner", "vibe", "active");
    f.run(SEND, &[("id", "s-2"), ("text", "hi")], &[])
        .expect("the push is queued");
    let hold = |c: &str| {
        let show = f.run(SHOW, &[("chantier", c)], &[]).expect("show");
        txt(&show, "hold")
    };
    assert_eq!(hold(C), "machine");
    assert_eq!(hold("d"), "", "a session that works waits for no room");
    let out = f.run(MACHINE_SHOW, &[], &[]).expect("the read");
    let held: Vec<String> = rows(&out, "held").iter().map(|h| txt(h, "item")).collect();
    assert_eq!(held, [C]);
}

// CTDD: RG-254-21
#[test]
fn a_pending_push_stays_pending_and_raises_no_late_alert_while_the_machine_is_full() {
    let (f, m) = machine_world("rg254-no-late-alert", full());
    f.open(C, "planner").unwrap();
    plant_session(&f, "s-1", C, "planner", "vibe", "stopped");
    // queuing starts no run: the push is queued
    let out = f
        .run(SEND, &[("id", "s-1"), ("text", "hi")], &[])
        .expect("the push is queued");
    let key = txt(&out, "push");
    // the push is late: older than D_PUSH_MS (ten minutes)
    f.clock.advance(700_000);
    f.run(REFRESH, &[], &[]).expect("refresh");
    // red against the stub: the push is delivered
    assert_eq!(
        f.field("session", "s-1", "alerts"),
        "",
        "no late alert while full"
    );
    assert_eq!(f.field("push", &key, "alerted"), "");
    let ps = pushes_of(&f, "s-1");
    assert_eq!(ps[0].2, "pending", "the push stays pending: {ps:?}");
    assert!(f.sim.resumed().is_empty(), "no resume while full");
    // once there is room, a later tick delivers the pending push
    *m.facts.borrow_mut() = roomy();
    f.run(REFRESH, &[], &[]).expect("refresh");
    let ps = pushes_of(&f, "s-1");
    assert_eq!(ps[0].2, "delivered", "{ps:?}");
}

// ---- RG-254-22: the hold word and its reason ----

// CTDD: RG-254-22
#[test]
fn an_item_waiting_for_a_start_reads_hold_machine_with_its_reason() {
    let (f, m) = machine_world("rg254-hold", full());
    f.open(C, "planner").unwrap();
    // the item owes its launch and the gate answers no room: show and list derive the hold
    let show = f.run(SHOW, &[("chantier", C)], &[]).expect("show");
    // red against the stub: no hold is derived
    assert_eq!(txt(&show, "hold"), "machine");
    assert_eq!(txt(&show, "hold_reason"), "disk");
    let list = f.run(LIST, &[], &[]).expect("list");
    let row = rows(&list, "chantiers")
        .iter()
        .find(|r| txt(r, "chantier") == C)
        .expect("the item is listed");
    assert_eq!(txt(row, "hold"), "machine");
    assert_eq!(txt(row, "hold_reason"), "disk");
    // once there is room, the derived hold clears by itself (never stored, da A7)
    *m.facts.borrow_mut() = roomy();
    let show = f.run(SHOW, &[("chantier", C)], &[]).expect("show");
    assert_eq!(txt(&show, "hold"), "");
    assert_eq!(
        f.field("chantier", C, "hold"),
        "",
        "the hold is never stored"
    );
}

// ---- RG-254-25: agents.machine.show ----

// Plumbing, green against the stub: the descriptor (RG-254-25).
#[test]
fn machine_show_is_a_read_open_to_the_same_callers_as_show() {
    let (f, _m) = machine_world("rg254-show-gate", MachineFacts::default());
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all
        .iter()
        .find(|a| a.name == MACHINE_SHOW)
        .expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(!a.pilot_only && !a.mutating, "{a:?}");
}

// CTDD: RG-254-25
#[test]
fn machine_show_serves_the_facts_the_limits_the_verdict_and_the_held_items() {
    let (f, m) = machine_world("rg254-show", full());
    f.open(C, "planner").unwrap();
    let out = f.run(MACHINE_SHOW, &[], &[]).expect("the read");
    // the facts, each unknown marked
    let facts = get(&out, "facts").expect("facts");
    assert_eq!(txt(facts, "total_memory_gb"), "unknown");
    assert_eq!(txt(facts, "disk_free_gb"), "0");
    assert_eq!(txt(facts, "load_per_core"), "unknown");
    assert_eq!(txt(facts, "pressure"), "unknown");
    // the limits
    let limits = get(&out, "limits").expect("limits");
    assert_eq!(get(limits, "memory_share_pct"), Some(&Value::Int(50)));
    assert_eq!(get(limits, "session_memory_gb"), Some(&Value::Int(4)));
    assert_eq!(txt(limits, "pressure_max"), "high");
    // red against the stub: everything fits and no item is held
    assert_eq!(txt(&out, "verdict"), "disk");
    let held = rows(&out, "held");
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(txt(&held[0], "item"), C);
    assert_eq!(txt(&held[0], "hold"), "machine");
    assert_eq!(txt(&held[0], "reason"), "disk");
    // once there is room, the verdict reads fits and nothing is held
    *m.facts.borrow_mut() = roomy();
    let out = f.run(MACHINE_SHOW, &[], &[]).expect("the read");
    assert_eq!(txt(&out, "verdict"), "fits");
    assert_eq!(rows(&out, "held").len(), 0);
}

// ---- RG-254-24: the disk is given back ----

/// The copy of `id` as a git repository that ignores `target/`, with a build folder in it.
fn built_copy(f: &Fx, id: &str) -> std::path::PathBuf {
    let copy = f.dir.join("copy").join(id);
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&copy)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(copy.join(".gitignore"), "target/\n").unwrap();
    git(&["add", ".gitignore"]);
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-q",
        "-m",
        "i",
    ]);
    std::fs::create_dir_all(copy.join("target")).unwrap();
    std::fs::write(copy.join("target").join("built.o"), "o").unwrap();
    copy
}

// CTDD: RG-254-24
#[test]
fn a_stopped_session_that_may_be_continued_keeps_its_build_folder() {
    let (f, _m) = machine_world("rg254-kept", roomy());
    f.up_to(C, 3);
    // s-1 ended on an earlier attempt, s-2 still holds the current one and handed nothing over
    for id in ["s-1", "s-2"] {
        plant_session(&f, id, C, "codeur", "vibe", "stopped");
    }
    f.put_field("session", "s-1", "attempt", "1");
    let (old, held) = (built_copy(&f, "s-1"), built_copy(&f, "s-2"));
    let out = reconcile(&f, By::System);
    assert!(
        !old.join("target").exists(),
        "nothing continues it: {out:?}"
    );
    assert!(held.join("target").exists(), "it may continue: {out:?}");
}

// CTDD: RG-254-24
#[test]
fn a_handed_over_copy_gives_its_folder_back_while_the_next_phase_works() {
    let (f, _m) = machine_world("rg254-next-phase", roomy());
    f.up_to(C, 3);
    plant_session(&f, "s-1", C, "skeleton", "vibe", "stopped");
    f.put_field("session", "s-1", "attempt", "3");
    plant_session(&f, "s-2", C, "codeur", "vibe", "active");
    f.sim.script("an-s-2", 0, "busy", "", "");
    let (old, held) = (built_copy(&f, "s-1"), built_copy(&f, "s-2"));
    let out = reconcile(&f, By::System);
    assert!(!old.join("target").exists(), "its phase is over: {out:?}");
    assert!(held.join("target").exists(), "it works: {out:?}");
}

// CTDD: RG-254-24
#[test]
fn a_session_resumed_during_the_sweep_keeps_its_build_folder() {
    let (f, _m) = machine_world("rg254-sweep-race", roomy());
    let f = std::rc::Rc::new(f);
    f.up_to(C, 3);
    plant_session(&f, "s-1", C, "skeleton", "vibe", "stopped");
    f.put_field("session", "s-1", "attempt", "1");
    plant_session(&f, "s-2", C, "codeur", "vibe", "stopped");
    let copy = built_copy(&f, "s-1");
    // the pilot resumes it between the facts and the deletion
    let seen = std::rc::Rc::new(std::cell::Cell::new(0));
    let (g, count) = (f.clone(), seen.clone());
    f.agents.set_seam(move |at| {
        if at == "freeing" {
            count.set(count.get() + 1);
            g.put_field("session", "s-1", "state", "active");
        }
    });
    let out = reconcile(&f, By::System);
    assert_eq!(seen.get(), 1, "one candidate: {out:?}");
    assert!(copy.join("target").join("built.o").exists(), "{out:?}");
    assert!(rows(&out, "freed").is_empty(), "{out:?}");
}

// CTDD: RG-254-21
#[test]
fn an_item_that_owes_no_launch_is_not_reported_as_waiting_for_room() {
    let (f, _m) = machine_world("rg254-not-owed", full());
    f.open(C, "planner").unwrap();
    plant_session(&f, "s-1", C, "planner", "vibe", "stopped");
    let out = reconcile(&f, By::System);
    assert!(rows(&out, "skipped").is_empty(), "{out:?}");
}

// CTDD: RG-254-24
#[test]
fn a_handed_over_copy_gives_its_target_folder_back_at_the_tick() {
    let (f, _m) = machine_world("rg254-freed", roomy());
    f.up_to(C, 3); // code in progress, attempt 4
    grant_delegation(&f, C);
    plant_session(&f, "s-1", C, "codeur", "vibe", "stopped");
    // the session handed its phase over: a submitted entry of the current phase by it
    let mut rec = f.get(C);
    let at = rec.history.last().map_or(1, |e| e.at + 1);
    let attempt = rec.attempt();
    rec.history.push(Entry {
        at,
        kind: "submitted".into(),
        phase: "code".into(),
        by: "s-1".into(),
        actor: Actor::Session,
        attempt,
        ..Entry::default()
    });
    f.put(C, &rec);
    let copy = built_copy(&f, "s-1");
    let out = reconcile(&f, By::System);
    // red against the stub: nothing is deleted and nothing is reported
    assert!(
        !copy.join("target").exists(),
        "the target folder is given back: {out:?}"
    );
    let freed = rows(&out, "freed");
    assert_eq!(freed.len(), 1, "{freed:?}");
    assert!(txt(&freed[0], "copy").ends_with("s-1"), "{freed:?}");
    // the copy, its branch and every git-known file remain
    assert!(copy.join(".gitignore").exists(), "the copy remains");
    assert!(copy.join(".git").exists(), "the git dir remains");
}
