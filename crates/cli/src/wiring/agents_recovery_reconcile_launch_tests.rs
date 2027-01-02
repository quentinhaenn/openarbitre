//! ST-216 T-10b (RG-216-8 step 5 launch, 9, 10, 12 wiring): the `Launch` executor, one per run,
//! backoff, terminal refusals and the pilot's retry, the `decided` seam. Doubles only. Red until
//! phase 7. Seams: `decided` (in `decide`, between the write and the driver), `reserved` (in
//! `reserve`, under the lock), `planned` (in `reconcile`).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::launcher::{Capability, Mode, SimLauncher};
use anvil_core::{Author, ModuleStore, SimClock, SimForge, SimRepo};

use super::faulty::{Fault, SimCrash};
use super::*;

const DECIDE_N: &str = "agents.chantier.decide";

fn resume(f: &Fx) -> Result<Value, ActionError> {
    f.run(DECIDE_N, &[("chantier", C), ("option", "resume")], &[])
}

/// The stored refusal of `name`: `(id, attempt, tries, at, not_before)`.
fn stored(f: &Fx, name: &str) -> (String, u32, u32, u64, Option<u64>) {
    let r = f.stored(name).launch_refused.expect("a stored refusal");
    (r.id, r.attempt, r.tries, r.at, r.not_before)
}

fn plant_refusal(f: &Fx, id: &str, attempt: u32, tries: u32, at: u64, not_before: u64) {
    for (k, v) in [
        ("id", id.to_string()),
        ("message", "planted".into()),
        ("at", at.to_string()),
        ("attempt", attempt.to_string()),
        ("tries", tries.to_string()),
        ("not_before", not_before.to_string()),
        ("cause", String::new()),
    ] {
        f.put_field("chantier", C, &format!("launch_refused_{k}"), &v);
    }
}

// ---- ST-2541 RG-254-23: nobody starves ----

// CTDD: RG-254-23
#[test]
fn owed_launches_are_tried_longest_waiting_first_whatever_the_name() {
    let (f, _faulty) = world("rl-wait-order", &[]);
    // world() opens "c" owed and older than anything this test opens; hand it over so only
    // "b" and "a" owe a launch (c waits for the pilot, as in the thirty-days test)
    f.hand_over(C, "planner");
    // two owed items: "b" started its attempt long before "a", though its name sorts after
    f.open("b", "planner").unwrap();
    f.clock.advance(10_000);
    f.open("a", "planner").unwrap();
    let out = reconcile(&f, By::System);
    // red against the stub: the name order launches "a" first; da A1 pins owed_since to the
    // `at` of the entry that started the current attempt, so "b" has waited longest.
    assert_eq!(launched(&out), vec![pair("b", "1")]);
    // the slot is spent by the launch that reached the tool: "a" waits for the next tick
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![pair("a", "1")]);
}

// ---- once: the decision seam and the two drivers ----

#[test]
fn restart_between_decision_and_launch_launches_once() {
    let (f, faulty) = world("rl-decided", &[]);
    crash_at(&f, "decided");
    let caught = catch_unwind(AssertUnwindSafe(|| resume(&f)));
    let crash = caught.expect_err("the process died after the write");
    assert!(crash.downcast_ref::<SimCrash>().is_some());
    no_seam(&f);
    // the decision is committed, no record holds attempt 2
    assert_eq!(f.get(C).attempt(), 2);
    assert_eq!(ids(&f), Vec::<String>::new());
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![pair(C, "2")]);
    let id = only(&f);
    assert_eq!(field(&f, &id, "attempt"), "2");
    assert_eq!(cell(&rows(&out, "launched")[0], "session"), id);
    let again = reconcile(&f, By::System);
    assert_eq!(launched(&again), vec![]);
    assert_eq!((ids(&f).len(), faulty.calls().launch), (1, 1));
}

#[test]
fn second_reconcile_launches_nothing() {
    let (f, faulty) = world("rl-twice", &[]);
    let first = reconcile(&f, By::System);
    assert_eq!(launched(&first), vec![pair(C, "1")]);
    let second = reconcile(&f, By::System);
    assert_eq!(launched(&second), vec![]);
    assert_eq!(refused_rows(&second), vec![]);
    assert_eq!(skipped(&second), vec![]);
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (1, 1));
}

/// One launch of attempt 1 of `c` in its own thread, own store connection and `Agents`, on `dir`;
/// the `reserved` seam holds the first caller until the second arrives (500 ms at most).
fn racing_launch(dir: std::path::PathBuf, arrived: Arc<AtomicUsize>) -> (String, usize) {
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    let clock = SimClock::new(2_000_000);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    let sim = SimLauncher::new()
        .without(Capability::UsageReport)
        .without(Capability::FreshReport);
    let agents = Agents::new(repo, SimForge::default())
        .with_docker(SimDocker::default())
        .with_launcher(sim.clone())
        .with_data(dir);
    agents.set_seam(move |at| {
        if at == "reserved" {
            arrived.fetch_add(1, Ordering::SeqCst);
            let t = Instant::now();
            while arrived.load(Ordering::SeqCst) < 2 && t.elapsed() < Duration::from_millis(500) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    });
    let ctx = Context {
        projects: one_world(vec!["/r".into()]),
        author: Author::UiUser,
        clock: &clock,
        store: ModuleStore::new(&store, "agents", Author::UiUser, &clock),
        ai: None,
        principal: anvil_core::Principal::Pilot,
    };
    let run = agents.launch_machine(C, "/r", "planner", "", "go", Some(1), &ctx, None);
    let got = match block_on(run).expect("ready") {
        Ok(out) => txt(&out, "result"),
        Err(e) => e.id().to_string(),
    };
    (got, sim.launched().len())
}

#[test]
fn two_agents_in_two_threads_on_one_data_dir_give_one_session() {
    let (f, _) = world("rl-threads", &[]);
    let arrived = Arc::new(AtomicUsize::new(0));
    let spawn = || {
        let (dir, a) = (f.dir.clone(), arrived.clone());
        std::thread::spawn(move || racing_launch(dir, a))
    };
    let (a, b) = (spawn(), spawn());
    let (a, b) = (a.join().expect("thread a"), b.join().expect("thread b"));
    let mut got = vec![a.0, b.0];
    got.sort();
    assert_eq!(got, s(&["launch_exists", "started"]));
    assert_eq!(a.1 + b.1, 1, "the tool was reached once");
    assert_eq!(ids(&f).len(), 1, "one record holds (c, 1)");
}

#[test]
fn two_agents_sequential_second_sees_launch_exists() {
    let (f, _) = world("rl-seq", &[]);
    launch(&f, 1).expect("started");
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    let second = Agents::new(repo, SimForge::default())
        .with_docker(SimDocker::default())
        .with_launcher(SimLauncher::new())
        .with_data(f.dir.clone());
    let ctx = f.ctx(None);
    let run = second.launch_machine(C, "/r", "planner", "", "go", Some(1), &ctx, None);
    let e = block_on(run).expect("ready").expect_err("held");
    assert_eq!(e.id(), "launch_exists");
    assert_eq!(ids(&f).len(), 1);
}

#[test]
fn superseded_attempt_3_planned_then_4_gives_phase_changed_nothing_written() {
    let (f, faulty) = world("rl-superseded", &[]);
    let f = Rc::new(f);
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "planned" {
            // a decision lands after the plan: attempt 1 is superseded
            let mut rec = g.get(C);
            rec.history.push(entry("resumed", "sheet", "pilot"));
            g.put(C, &rec);
        }
    });
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(refused_rows(&out), vec![], "phase_changed appears nowhere");
    assert_eq!(skipped(&out), vec![]);
    assert_eq!((ids(&f).len(), faulty.calls().launch), (0, 0));
    assert_eq!(f.stored(C).launch_refused, None, "nothing stored");
    no_seam(&f);
    let next = reconcile(&f, By::System);
    assert_eq!(launched(&next), vec![pair(C, "2")], "attempt 2 only");
    assert_eq!(field(&f, &only(&f), "attempt"), "2");
}

// ---- LaunchErrNothing: hand launch and driver (DA-11) ----

#[test]
fn launch_err_nothing_hand_launch_reconcile_at_same_clock_launches_once() {
    let (f, faulty) = world("rl-nothing-hand", &[Fault::LaunchErrNothing { times: 1 }]);
    assert_eq!(launch(&f, 1).expect_err("refused").id(), "launch_refused");
    assert_eq!(
        f.stored(C).launch_refused,
        None,
        "a hand launch stores nothing"
    );
    assert_eq!(ids(&f), Vec::<String>::new());
    let out = reconcile_at(&f, By::System, f.clock.now()).unwrap();
    assert_eq!(launched(&out), vec![pair(C, "1")]);
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (1, 2));
}

#[test]
fn launch_err_nothing_driver_stores_transient_reconcile_skips_at_9_999_launches_at_10_000() {
    let (f, faulty) = world("rl-nothing-driver", &[Fault::LaunchErrNothing { times: 1 }]);
    let out = resume(&f).expect("the decision stands");
    assert_eq!(txt(&out, "launch_refused"), "launch_refused");
    let (id, attempt, tries, at, not_before) = stored(&f, C);
    assert_eq!((id.as_str(), attempt, tries), ("launch_refused", 2, 1));
    let nb = not_before.expect("transient");
    assert_eq!(nb, at + 10_000);
    let early = reconcile_at(&f, By::System, nb - 1).unwrap();
    assert_eq!(skipped(&early), vec![pair(C, "backoff")]);
    assert_eq!(
        faulty.calls().launch,
        1,
        "no launcher call while backing off"
    );
    let on_time = reconcile_at(&f, By::System, nb).unwrap();
    assert_eq!(launched(&on_time), vec![pair(C, "2")]);
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (1, 2));
}

#[test]
fn cap_transient_skips_before_not_before_and_launches_at_it() {
    let (f, faulty) = world("rl-cap", &[]);
    f.put_field("settings", "pilot", "n_sessions", "1");
    plant(&f, "s-9", 90, RUNNING);
    let first = reconcile(&f, By::System);
    assert_eq!(
        refused_rows(&first),
        vec![(
            C.into(),
            "1".into(),
            "session_cap_reached".into(),
            "transient".into()
        )]
    );
    let (id, _, tries, at, not_before) = stored(&f, C);
    assert_eq!((id.as_str(), tries), ("session_cap_reached", 1));
    let nb = not_before.expect("transient");
    assert_eq!(nb, at + 10_000);
    f.put_field("session", "s-9", "state", "stopped"); // the other session ends
    let early = reconcile_at(&f, By::System, nb - 1).unwrap();
    assert_eq!(skipped(&early), vec![pair(C, "backoff")]);
    assert_eq!(launched(&early), vec![]);
    let on_time = reconcile_at(&f, By::System, nb).unwrap();
    assert_eq!(launched(&on_time), vec![pair(C, "1")]);
    assert_eq!(faulty.calls().launch, 1);
}

// ---- terminal refusals and the pilot's levers ----

#[test]
fn terminal_system_skips_and_calls_no_launcher_pilot_retries_with_tries_2_then_3() {
    let (f, faulty) = world("rl-terminal", &[]);
    f.sim.set_mode(Mode::Untrusted);
    let first = reconcile(&f, By::System);
    assert_eq!(
        refused_rows(&first),
        vec![(
            C.into(),
            "1".into(),
            "repo_not_trusted".into(),
            "terminal".into()
        )]
    );
    assert_eq!((stored(&f, C).2, faulty.calls().launch), (1, 1));
    let second = reconcile(&f, By::System);
    assert_eq!(skipped(&second), vec![pair(C, "terminal")]);
    assert_eq!(faulty.calls().launch, 1, "no launcher call");
    let third = reconcile(&f, By::Pilot);
    assert_eq!(refused_rows(&third).len(), 1);
    assert_eq!((stored(&f, C).2, faulty.calls().launch), (2, 2));
    reconcile(&f, By::Pilot);
    assert_eq!(
        (stored(&f, C).2, faulty.calls().launch),
        (3, 3),
        "one attempt per call"
    );
}

#[test]
fn only_one_launch_per_run() {
    let (f, faulty) = world("rl-one", &[]);
    f.open("d", "planner").unwrap();
    let first = reconcile(&f, By::System);
    assert_eq!(launched(&first), vec![pair(C, "1")], "key order");
    assert_eq!(faulty.calls().launch, 1);
    let second = reconcile(&f, By::System);
    assert_eq!(launched(&second), vec![pair("d", "1")]);
    let third = reconcile(&f, By::System);
    assert_eq!(launched(&third), vec![]);
    assert_eq!(f.sim.launched().len(), 2);
}

#[test]
fn reconcile_output_with_launched_and_refused_rows_conforms_to_its_descriptor() {
    let (f, _) = world("rl-conforms", &[Fault::LaunchErrNothing { times: 1 }]);
    f.open("d", "planner").unwrap();
    let out = reconcile(&f, By::System);
    assert_eq!(refused_rows(&out).len(), 1);
    assert_eq!(launched(&out), vec![pair("d", "1")]);
    let d = crate::modules::agents::reconcile::descriptors()
        .into_iter()
        .find(|d| d.name == "agents.reconcile")
        .expect("reconcile descriptor");
    assert_eq!(anvil_core::conforms(&d.output, &out), Ok(()));
}

#[test]
fn a_refused_first_item_does_not_block_the_second() {
    let (f, _) = world("rl-refused-first", &[Fault::LaunchErrNothing { times: 1 }]);
    f.open("d", "planner").unwrap();
    let out = reconcile(&f, By::System);
    assert_eq!(
        refused_rows(&out),
        vec![(
            C.into(),
            "1".into(),
            "launch_refused".into(),
            "transient".into()
        )]
    );
    assert_eq!(launched(&out), vec![pair("d", "1")]);
}

#[test]
fn launch_exists_first_item_does_not_block_the_second_and_is_reported_blocked_by_session() {
    let (f, _) = world("rl-exists-first", &[]);
    f.open("d", "planner").unwrap();
    plant_no_attempt(&f, "s-1", RUNNING); // a live record that holds no attempt
    let out = reconcile(&f, By::System);
    assert_eq!(skipped(&out), vec![pair(C, "blocked_by_session")]);
    assert_eq!(launched(&out), vec![pair("d", "1")]);
    assert_eq!(refused_rows(&out), vec![]);
    assert_eq!(
        f.stored(C).launch_refused,
        None,
        "read-only: nothing stored"
    );
}

#[test]
fn pilot_retries_two_terminal_items_in_one_call() {
    let (f, faulty) = world("rl-two-terminal", &[]);
    f.open("d", "planner").unwrap();
    f.sim.set_mode(Mode::Untrusted);
    let first = reconcile(&f, By::System);
    assert_eq!(refused_rows(&first).len(), 2, "a refusal frees the slot");
    assert_eq!(faulty.calls().launch, 2);
    let second = reconcile(&f, By::System);
    assert_eq!(
        skipped(&second),
        vec![pair(C, "terminal"), pair("d", "terminal")]
    );
    assert_eq!(faulty.calls().launch, 2);
    let third = reconcile(&f, By::Pilot);
    let ids: Vec<String> = refused_rows(&third).into_iter().map(|r| r.0).collect();
    assert_eq!(ids, s(&[C, "d"]));
    assert_eq!(faulty.calls().launch, 4);
    assert_eq!((stored(&f, C).2, stored(&f, "d").2), (2, 2));
}

#[test]
fn transient_after_ten_tries_waits_for_the_pilot() {
    let (f, faulty) = world("rl-ten", &[Fault::LaunchErrNothing { times: 1 }]);
    plant_refusal(&f, "launch_refused", 1, 9, 1_000, 11_000);
    // tries 9, the delay is over: the system launches, is refused, stores tries 10
    let first = reconcile_at(&f, By::System, 100_000).unwrap();
    assert_eq!(refused_rows(&first).len(), 1);
    assert_eq!((stored(&f, C).2, faulty.calls().launch), (10, 1));
    // tries 10: the system waits for the pilot, whatever the clock says
    let second = reconcile_at(&f, By::System, 1_000_000).unwrap();
    assert_eq!(skipped(&second), vec![pair(C, "tries_exhausted")]);
    assert_eq!(faulty.calls().launch, 1);
    let third = reconcile_at(&f, By::Pilot, 1_000_100).unwrap();
    assert_eq!(launched(&third), vec![pair(C, "1")]);
    assert_eq!(faulty.calls().launch, 2);
}

// ---- scenario 13, scenario 10, the start run ----

const NOTE: &str = "retry with a smaller diff";

/// `st-9` at `code` with the cap exhausted and stored `escalation_exhausted`.
fn exhausted(tag: &str) -> Fx {
    let f = fx_builtin(tag);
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
    f
}

fn extend(f: &Fx) -> Result<Value, ActionError> {
    let kv = [
        ("chantier", "st-9"),
        ("option", "resume"),
        ("extend_cap", "true"),
        ("note", NOTE),
    ];
    f.run(DECIDE_N, &kv, &[])
}

#[test]
fn scenario_13_next_reconcile_launches_with_raised_cap_and_the_note() {
    // the same world, the driver runs: the raised cap lets the launch through
    let twin = exhausted("rl-13-twin");
    extend(&twin).expect("accepted");
    let prompt = twin
        .sim
        .launched()
        .pop()
        .expect("the driver launched")
        .prompt;
    assert!(prompt.unwrap().contains(NOTE));
    // the process dies after the decision: the reconcile does the launch
    let f = exhausted("rl-13");
    crash_at_decided(&f);
    let caught = catch_unwind(AssertUnwindSafe(|| extend(&f)));
    assert!(caught.is_err(), "the seam fired");
    no_seam(&f);
    assert_eq!(f.sim.launched().len(), 0);
    let attempt = f.get("st-9").attempt().to_string();
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![pair("st-9", &attempt)]);
    let prompt = f.sim.launched().pop().expect("launched").prompt;
    assert!(prompt.unwrap().contains(NOTE), "the note rides the launch");
}

fn crash_at_decided(f: &Fx) {
    f.agents.set_seam(|at| {
        if at == "decided" {
            std::panic::panic_any(SimCrash);
        }
    });
}

#[test]
fn thirty_days_later_nothing_but_the_owed_retry() {
    let (f, _) = world("rl-30d", &[]);
    f.hand_over(C, "planner"); // `c` waits for the pilot
    plant(&f, "s-1", 1, RUNNING);
    f.open("d", "planner").unwrap();
    f.put_field("chantier", "d", "launch_refused_id", "launch_failed");
    for (k, v) in [
        ("message", "m"),
        ("at", "1000"),
        ("attempt", "1"),
        ("tries", "1"),
        ("not_before", "11000"),
        ("cause", ""),
    ] {
        f.put_field("chantier", "d", &format!("launch_refused_{k}"), v);
    }
    let history = f.get(C).history.clone();
    let month = 30 * 86_400_000;
    let out = reconcile_at(&f, By::System, 1_000 + month).unwrap();
    assert_eq!(launched(&out), vec![pair("d", "1")], "only the owed retry");
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    assert_eq!(rows(&out, "warnings").len(), 0);
    assert_eq!(f.get(C).history, history, "history byte-equal");
    assert_eq!(lifecycle(&f, "s-1"), Lifecycle::Running);
    assert_eq!(field(&f, "s-1", "state"), "active");
}

#[test]
fn start_with_owed_launch_and_dead_launcher_record_launches_and_marks_lost() {
    let (f, _) = world("rl-start", &[Fault::CrashBeforeLaunch]);
    assert!(crashing_launch(&f, 1));
    let dead = only(&f);
    f.open("d", "planner").unwrap();
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "lost"), vec![dead.clone()]);
    assert_eq!(launched(&out), vec![pair("d", "1")]);
    assert_eq!(lifecycle(&f, &dead), Lifecycle::Lost);
    assert_eq!(f.sim.launched().len(), 1);
}

#[test]
fn lost_record_of_an_older_attempt_refuses_the_owed_launch_session_lost() {
    let (f, faulty) = world("rl-lost-older", &[]);
    plant(
        &f,
        "s-7",
        90,
        &[("lost", "1"), ("lost_why", "no_reference")],
    );
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(
        refused_rows(&out),
        vec![(
            C.into(),
            "1".into(),
            "session_lost".into(),
            "terminal".into()
        )]
    );
    assert_eq!(stored(&f, C).0, "session_lost");
    assert_eq!(faulty.calls().launch, 0);
    let next = reconcile(&f, By::System);
    assert_eq!(skipped(&next), vec![pair(C, "terminal")]);
}
