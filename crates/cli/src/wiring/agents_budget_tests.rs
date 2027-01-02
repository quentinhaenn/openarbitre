//! ST-253 T-3, T-4, T-5: red tests of the wiring of the run limits, the kept figures, the
//! budget, its gates and the cost read (RG-253-1..6). Red until the coder writes the rules;
//! each test is tagged `// CTDD: RG-253-<n>` directly above `#[test]`.
//!
//! Readings the coder must know (the da's amendments, validated at the da hand-over):
//! - The hand resume `agents.session.resume` is gated too, refused `budget_spent` at
//!   `reserve_resume` (amendment 1).
//! - The hold display follows the after_run order: stopped, quota, budget, runs (amendment 2).
//! - The keep of the figures sits only at the sites that already write (continue_ended,
//!   push_tick, release_session); the session list and `agents.session.result` stay
//!   read-only (amendment 4).
//! - The budget and the figures are planted as record fields (`put_field`), as the domain's
//!   own tests plant entries: the actions that write them are stubs until the coder.

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::chantier::{Actor, Entry};
use anvil_agents::launcher::{LaunchSpec, Launcher};
use anvil_agents::provider::{RunEnd, RunReport, Tokens};
use anvil_agents::settings::RunLimits;
use anvil_core::{Author, Module, ModuleStore, Principal, SimRepo, Status, Value, check_principal};

use super::super::chantier::tests::{Fx, Shared, fx_builtin, txt, val};
use super::super::chantier::{BUDGET, COST, DECIDE, LIST, SHOW};
use super::super::end::END;
use super::super::reconcile::RECONCILE;
use super::super::session::{LAUNCH, REFRESH, RUN_LIMITS};
use super::super::wake::{RESUME, SEND};
use super::super::*;
use crate::store::block_on;

const C: &str = "c";

/// A world: the built-in cycle on `/r` (a `SimRepo`), the scripted launcher that plays the
/// tool, every role card accepted. Items are opened by `open`/`up_to`.
fn world(tag: &str) -> Fx {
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
fn grant(f: &Fx, c: &str) {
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

/// A planted session `id` of `c` at the current attempt, in `role`, on `tool`, its record in
/// `state`, the tool listing `an-<id>` as stopped; returns its tool reference.
fn plant(f: &Fx, id: &str, c: &str, role: &str, tool: &str, state: &str) -> String {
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
fn report(end: RunEnd, runs: u32) -> RunReport {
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

/// `agents.reconcile` as the System caller.
fn reconcile(f: &Fx) -> Value {
    let mut ctx = f.ctx(None);
    ctx.author = Author::System;
    ctx.principal = Principal::Agent { session: None };
    ctx.store = ModuleStore::new(&f.store, "agents", Author::System, &f.clock);
    let run = f.agents.execute(RECONCILE, val(&[], &[]), &ctx);
    block_on(run).expect("ready").expect("a report")
}

fn show(f: &Fx, c: &str) -> Value {
    f.run(SHOW, &[("chantier", c)], &[]).expect("show")
}

/// The present push records of `session`: `(id, kind, state)`, sorted by id.
fn pushes(f: &Fx, session: &str) -> Vec<(String, String, String)> {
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

/// Plants the kept figures of a session (RG-253-2), as the keep writes them.
fn plant_figures(f: &Fx, id: &str, input: &str, cached: &str, output: &str) {
    for (k, v) in [
        ("runs", "1"),
        ("input", input),
        ("cached", cached),
        ("output", output),
        ("cost_usd", "0.5"),
        ("ran_ms", "5000"),
    ] {
        f.put_field("session", id, k, v);
    }
}

// ---- RG-253-1: the run limits ----

// CTDD: RG-253-1
#[test]
fn the_run_limits_action_is_pilot_only_and_stores_the_setting() {
    let f = world("rg253-run-limits-action");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == RUN_LIMITS).expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(a.pilot_only && a.mutating, "{a:?}");
    let out = f
        .run_as(
            None,
            RUN_LIMITS,
            object([
                ("max_tokens", Value::Int(1000)),
                ("time_limit_secs", Value::Int(60)),
            ]),
        )
        .expect("the pilot sets the run limits");
    assert_eq!(get(&out, "max_tokens"), Some(&Value::Int(1000)));
    assert_eq!(get(&out, "time_limit_secs"), Some(&Value::Int(60)));
    assert_eq!(f.field("settings", "pilot", "run_max_tokens"), "1000");
    assert_eq!(f.field("settings", "pilot", "run_time_limit_secs"), "60");
}

// CTDD: RG-253-1
#[test]
fn a_launch_carries_the_run_limits() {
    let f = world("rg253-launch-limits");
    f.put_field("settings", "pilot", "run_max_tokens", "1000");
    f.put_field("settings", "pilot", "run_time_limit_secs", "60");
    f.open(C, "planner").unwrap();
    reconcile(&f);
    let launched = f.sim.launched();
    assert!(!launched.is_empty(), "the owed launch ran");
    let spec = launched.last().unwrap();
    assert_eq!(spec.max_tokens, Some(1000), "{spec:?}");
    assert_eq!(spec.time_limit_secs, Some(60), "{spec:?}");
}

// CTDD: RG-253-1
#[test]
fn a_resume_carries_the_run_limits() {
    let f = world("rg253-resume-limits");
    f.put_field("settings", "pilot", "run_max_tokens", "1000");
    f.put_field("settings", "pilot", "run_time_limit_secs", "60");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    let out = f.run(RESUME, &[("id", "s-1")], &[]);
    assert!(out.is_ok(), "{out:?}");
    assert_eq!(
        f.sim.resumed_limits().last(),
        Some(&RunLimits {
            max_tokens: 1000,
            time_limit_secs: 60,
        })
    );
}

// ---- RG-253-2: the figures kept in the record ----

// CTDD: RG-253-2
#[test]
fn an_ended_run_keeps_its_figures_at_the_continuation() {
    let f = world("rg253-keep");
    f.up_to(C, 3); // code in progress, attempt 4
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    reconcile(&f);
    assert_eq!(f.field("session", "s-1", "runs"), "1");
    assert_eq!(f.field("session", "s-1", "input"), "100");
    assert_eq!(f.field("session", "s-1", "cached"), "60");
    assert_eq!(f.field("session", "s-1", "output"), "20");
    assert_eq!(f.field("session", "s-1", "cost_usd"), "0.5");
    assert_eq!(f.field("session", "s-1", "ran_ms"), "5000");
}

/// Green against the stub: a working run writes nothing (RG-253-2 plumbing).
#[test]
fn a_working_run_keeps_nothing() {
    let f = world("rg253-keep-working");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", "busy");
    f.sim.script("an-s-1", 0, "busy", "blocked", "");
    f.sim.set_report("an-s-1", report(RunEnd::Working, 1));
    reconcile(&f);
    // green against the stub: nothing is written while the run works
    assert_eq!(f.field("session", "s-1", "input"), "");
    assert_eq!(f.field("session", "s-1", "runs"), "");
}

// CTDD: RG-253-2
#[test]
fn a_session_that_handed_over_keeps_the_figures_of_each_run_it_ends() {
    let f = world("rg253-keep-handed");
    f.up_to(C, 1);
    plant(&f, "s-1", C, "story-writer", "vibe", "active");
    // handed over: no pass over the holder of the current attempt reads it any more
    f.put_field("session", "s-1", "attempt", "1");
    for runs in [1, 2] {
        f.sim.script("an-s-1", 0, "busy", "working", "");
        f.sim.set_report("an-s-1", report(RunEnd::Working, runs));
        f.run(REFRESH, &[], &[]).expect("the tick");
        f.sim.script("an-s-1", 0, "", "stopped", "");
        f.sim.set_report("an-s-1", report(RunEnd::Finished, runs));
        f.run(REFRESH, &[], &[]).expect("the tick");
        assert_eq!(f.field("session", "s-1", "state"), "stopped");
        assert_eq!(f.field("session", "s-1", "runs"), runs.to_string());
        assert_eq!(f.field("session", "s-1", "output"), "20");
    }
}

// CTDD: RG-253-2
#[test]
fn a_released_session_keeps_its_figures_before_the_files_go() {
    let f = world("rg253-release-keep");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    // the session's private files, as the adapter wrote them; the run log is free
    let dir = f.dir.join("sessions").join("s-1");
    std::fs::create_dir_all(dir.join("vibe")).unwrap();
    std::fs::write(dir.join("vibe").join("run.log"), "").unwrap();
    let ctx = f.ctx(None);
    let r = block_on(super::super::end::release_session(
        &f.dir,
        &ctx.store,
        "s-1",
        Some(&report(RunEnd::Finished, 1)),
    ))
    .expect("ready");
    assert_eq!(r, Ok(()));
    assert_eq!(f.field("session", "s-1", "input"), "100");
    assert_eq!(f.field("session", "s-1", "output"), "20");
    assert_eq!(f.field("session", "s-1", "released"), "1");
    assert!(!dir.exists(), "the private files are gone");
}

// CTDD: RG-253-2
#[test]
fn the_end_pass_keeps_the_figures_of_a_released_sessions_ended_run() {
    let f = world("rg253-end-keep");
    // an ended item, as the ST-39 end tests build it: every phase validated, the review merged
    f.up_to(C, 5);
    f.run(
        "agents.chantier.review",
        &[("chantier", C), ("locator", "acme/app#7")],
        &[],
    )
    .unwrap();
    f.merged_as_validated(C);
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    // the production caller of release_session is the end pass, not a direct call
    f.run(END, &[("chantier", C)], &[]).expect("the end pass");
    assert_eq!(f.field("session", "s-1", "released"), "1");
    // RG-253-2: the caller reads the ended run's report and keeps its figures before the files go
    assert_eq!(f.field("session", "s-1", "runs"), "1");
    assert_eq!(f.field("session", "s-1", "input"), "100");
    assert_eq!(f.field("session", "s-1", "cached"), "60");
    assert_eq!(f.field("session", "s-1", "output"), "20");
}

// CTDD: RG-253-2
#[test]
fn the_wake_tick_keeps_the_figures_of_the_ended_run_it_reads() {
    let f = world("rg253-tick-keep");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    // a continuation push queued for the run that just ended, as continue_ended writes it
    for (k, v) in [
        ("session", "s-1"),
        ("origin", "system"),
        ("kind", "continue"),
        ("text", "continue"),
        ("state", "pending"),
        ("attempts", "0"),
        ("created_at", "1000"),
    ] {
        f.put_field("push", "continue:s-1:1", k, v);
    }
    f.run(REFRESH, &[], &[]).expect("the tick");
    // RG-253-2: the tick's continue check keeps the read report's figures in the record
    assert_eq!(f.field("session", "s-1", "runs"), "1");
    assert_eq!(f.field("session", "s-1", "input"), "100");
    assert_eq!(f.field("session", "s-1", "output"), "20");
}

// ---- RG-253-3: the budget action ----

// CTDD: RG-253-3
#[test]
fn the_pilot_sets_a_budget_and_show_serves_it() {
    let f = world("rg253-budget-set");
    f.open(C, "planner").unwrap();
    let rev = f.get(C).rev();
    let out = f
        .run_as(
            None,
            BUDGET,
            object([
                ("chantier", Value::Str(C.into())),
                ("rev", Value::Int(rev as i64)),
                ("tokens", Value::Int(500)),
            ]),
        )
        .expect("the pilot sets the budget");
    assert_eq!(get(&out, "budget"), Some(&Value::Int(500)));
    assert_eq!(f.field("chantier", C, "budget"), "500");
    // no history entry, no phase move: rev unchanged
    assert_eq!(f.get(C).rev(), rev);
    // show serves the budget beside the intention
    assert_eq!(get(&show(&f, C), "budget"), Some(&Value::Int(500)));
    // a second call replaces the value
    f.run_as(
        None,
        BUDGET,
        object([
            ("chantier", Value::Str(C.into())),
            ("rev", Value::Int(rev as i64)),
            ("tokens", Value::Int(900)),
        ]),
    )
    .expect("the pilot raises the budget");
    assert_eq!(f.field("chantier", C, "budget"), "900");
    assert_eq!(f.get(C).rev(), rev, "still no history entry");
}

// CTDD: RG-253-3
#[test]
fn the_budget_action_is_pilot_only_and_refuses_a_stale_rev() {
    let f = world("rg253-budget-gate");
    f.open(C, "planner").unwrap();
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == BUDGET).expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(a.pilot_only && a.mutating, "{a:?}");
    let who = Principal::Agent {
        session: Some("s-1".into()),
    };
    assert_eq!(check_principal(a, &who).unwrap_err().id(), "pilot_only");
    let e = f
        .run_as(
            None,
            BUDGET,
            object([
                ("chantier", Value::Str(C.into())),
                ("rev", Value::Int(0)),
                ("tokens", Value::Int(500)),
            ]),
        )
        .expect_err("a stale rev");
    assert_eq!(e.id(), "rev_stale");
    let rev = f.get(C).rev();
    let e = f
        .run_as(
            None,
            BUDGET,
            object([
                ("chantier", Value::Str(C.into())),
                ("rev", Value::Int(rev as i64)),
                ("tokens", Value::Int(0)),
            ]),
        )
        .expect_err("tokens of at least 1");
    assert_eq!(e.id(), "input_invalid");
}

// ---- RG-253-4: the hold word ----

// CTDD: RG-253-4
#[test]
fn a_spent_item_shows_the_budget_hold_and_raising_the_budget_clears_it() {
    let f = world("rg253-hold");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    plant_figures(&f, "s-1", "100", "0", "0"); // spent 100
    f.put_field("chantier", C, "budget", "100");
    assert_eq!(txt(&show(&f, C), "hold"), "budget");
    let listed = f.run(LIST, &[], &[]).expect("list");
    let row = rows(&listed, "chantiers")
        .iter()
        .find(|r| txt(r, "chantier") == C)
        .expect("a row for c");
    assert_eq!(txt(row, "hold"), "budget");
    // the hold is derived: raising the budget above the spend clears it
    f.put_field("chantier", C, "budget", "101");
    assert_eq!(txt(&show(&f, C), "hold"), "");
}

/// Green against the stub: the stopped word precedes the budget (RG-253-4 plumbing,
/// da amendment 2).
#[test]
fn a_pilot_stopped_item_shows_stopped_before_the_budget() {
    // green against the stub; guards the aligned display order (da amendment 2):
    // stopped and quota precede the budget, as the after_run rows do
    let f = world("rg253-hold-order");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", "stopped");
    f.put_field("session", "s-1", "stopped_by", "pilot");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    plant_figures(&f, "s-1", "100", "0", "0");
    f.put_field("chantier", C, "budget", "100");
    assert_eq!(txt(&show(&f, C), "hold"), "stopped");
}

// ---- RG-253-5: no start while the budget is spent ----

// CTDD: RG-253-5
#[test]
fn a_spent_item_queues_no_continuation_and_shows_the_hold() {
    let f = world("rg253-no-continuation");
    f.up_to(C, 3); // code in progress, attempt 4
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    plant_figures(&f, "s-1", "100", "60", "20"); // spent (100 - 60) + 20 = 60
    f.put_field("chantier", C, "budget", "60");
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1"), Vec::new(), "no push while spent");
    assert_eq!(txt(&show(&f, C), "hold"), "budget");
    // raising the budget lets the item go on: the next reconciliation queues the push
    f.put_field("chantier", C, "budget", "61");
    reconcile(&f);
    let ps = pushes(&f, "s-1");
    assert_eq!(ps.len(), 1, "{ps:?}");
    assert_eq!(ps[0].1, "continue");
    assert_eq!(ps[0].2, "pending");
}

// CTDD: RG-253-5
#[test]
fn a_spent_item_refuses_the_hand_launch_and_the_hand_resume() {
    let f = world("rg253-hand-gates");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    // the stopped session holds no current attempt: the hand launch reaches the budget
    // gate, not the launch_exists refusal of a session holding the attempt (RG-208)
    f.put_field("session", "s-1", "attempt", "");
    plant_figures(&f, "s-1", "100", "0", "0");
    f.put_field("chantier", C, "budget", "100");
    let e = f
        .run(
            LAUNCH,
            &[("chantier", C), ("repo", "/r"), ("role", "planner")],
            &[],
        )
        .expect_err("the hand launch is refused");
    assert_eq!(e.id(), "budget_spent");
    // da amendment 1: the hand resume is gated too
    let e = f
        .run(RESUME, &[("id", "s-1")], &[])
        .expect_err("the hand resume is refused");
    assert_eq!(e.id(), "budget_spent");
    // a hand launch stores no refusal
    assert_eq!(f.field("chantier", C, "launch_refused_id"), "");
}

// CTDD: RG-253-5
#[test]
fn the_spend_of_a_namesake_item_elsewhere_closes_no_gate() {
    let mut f = world("rg253-namesake");
    f.projects = [("p", "/r"), ("q", "/elsewhere")]
        .map(|(name, repo)| anvil_core::ProjectRef {
            name: name.into(),
            repos: vec![repo.into()],
        })
        .into();
    f.open(C, "planner").unwrap();
    f.put_field("chantier", C, "budget", "100");
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    f.put_field("session", "s-1", "attempt", "");
    // the item of the same name in another project has spent as much
    plant(&f, "s-9", C, "planner", "vibe", "stopped");
    f.put_field("session", "s-9", "repo", "/elsewhere");
    plant_figures(&f, "s-9", "100", "0", "0");
    // the hold and both gates read the same sessions
    assert_eq!(txt(&show(&f, C), "hold"), "");
    f.run(RESUME, &[("id", "s-1")], &[])
        .expect("the hand resume is not gated by the namesake");
    f.put_field("session", "s-1", "state", "stopped");
    f.run(
        LAUNCH,
        &[("chantier", C), ("repo", "/r"), ("role", "planner")],
        &[],
    )
    .expect("the hand launch is not gated by the namesake");
}

// CTDD: RG-253-5
#[test]
fn a_spent_item_that_owes_no_launch_is_not_reported_as_skipped() {
    let f = world("rg253-not-owed");
    f.open(C, "planner").unwrap();
    // its session holds the attempt: nothing is owed
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    plant_figures(&f, "s-1", "100", "0", "0");
    f.put_field("chantier", C, "budget", "100");
    assert!(rows(&reconcile(&f), "skipped").is_empty());
}

// CTDD: RG-253-5
#[test]
fn a_decision_launch_while_spent_is_refused_and_stores_no_refusal() {
    let f = world("rg253-decision-launch");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    plant_figures(&f, "s-1", "100", "0", "0"); // spent 100
    f.put_field("chantier", C, "budget", "100");
    // the pilot resumes the item: the decision moves the attempt and launch_next owes the launch
    let out = f
        .run(DECIDE, &[("chantier", C), ("option", "resume")], &[])
        .expect("the resume moves the item");
    // RG-253-5: the gate at reserve refuses the launch with budget_spent
    assert_eq!(txt(&out, "launch_refused"), "budget_spent");
    assert_eq!(txt(&out, "launched"), "");
    // budget_spent is never stored, so nothing accumulates against the item
    assert_eq!(f.field("chantier", C, "launch_refused_id"), "");
}

// CTDD: RG-253-5
#[test]
fn a_spent_item_plans_no_owed_launch() {
    let f = world("rg253-owed");
    f.open(C, "planner").unwrap();
    // a released session of the item spent the budget; no live session holds the attempt
    plant(&f, "s-0", C, "planner", "vibe", "stopped");
    f.put_field("session", "s-0", "released", "1");
    // it holds no attempt either: the item is owed its launch (RG-216-3 counts the attempt
    // of every session record, released included)
    f.put_field("session", "s-0", "attempt", "");
    plant_figures(&f, "s-0", "100", "0", "0");
    f.put_field("chantier", C, "budget", "100");
    let out = reconcile(&f);
    assert!(
        rows(&out, "launched").is_empty(),
        "no launch while spent: {out:?}"
    );
    let skipped = rows(&out, "skipped");
    let row = skipped
        .iter()
        .find(|r| txt(r, "chantier") == C)
        .expect("the item is reported in skipped");
    assert_eq!(txt(row, "why"), "budget_spent");
    // raising the budget lets the item go on: the next reconciliation plans the owed launch
    f.put_field("chantier", C, "budget", "101");
    let out = reconcile(&f);
    assert!(
        !rows(&out, "launched").is_empty(),
        "the owed launch runs once the budget is raised: {out:?}"
    );
}

// CTDD: RG-253-5
#[test]
fn a_spent_item_delivers_no_push_and_raises_no_late_alert() {
    let f = world("rg253-no-push");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    plant_figures(&f, "s-1", "100", "0", "0"); // spent 100
    f.put_field("chantier", C, "budget", "100");
    // queuing starts no run: the push is queued while spent (da amendment 6)
    let out = f
        .run(SEND, &[("id", "s-1"), ("text", "hi")], &[])
        .expect("the push is queued");
    let key = txt(&out, "push");
    // the push is late: older than D_PUSH_MS (ten minutes)
    f.clock.advance(700_000);
    f.run(REFRESH, &[], &[]).expect("refresh");
    let ps = pushes(&f, "s-1");
    assert_eq!(ps.len(), 1, "{ps:?}");
    assert_eq!(
        ps[0].2, "pending",
        "the push stays pending while spent: {ps:?}"
    );
    assert!(f.sim.resumed().is_empty(), "no resume while spent");
    assert_eq!(
        f.field("session", "s-1", "alerts"),
        "",
        "no late alert while spent"
    );
    assert_eq!(
        f.field("push", &key, "alerted"),
        "",
        "the push is not marked alerted"
    );
    // raising the budget lets the item go on: a later tick delivers the pending push
    f.put_field("chantier", C, "budget", "101");
    f.run(REFRESH, &[], &[]).expect("refresh");
    let ps = pushes(&f, "s-1");
    assert_eq!(ps[0].2, "delivered", "{ps:?}");
    assert_eq!(
        f.sim.resumed().len(),
        1,
        "the push is delivered once raised"
    );
}

// ---- RG-253-6: the cost read ----

/// Green against the stub: the descriptor is plumbing (RG-253-6).
#[test]
fn the_cost_read_is_open_to_the_same_callers_as_show() {
    let f = world("rg253-cost-gate");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == COST).expect("declared");
    // green against the stub: the descriptor is plumbing
    assert!(!a.pilot_only && !a.mutating, "{a:?}");
}

// CTDD: RG-253-6
#[test]
fn the_cost_read_serves_per_session_per_role_and_in_total() {
    let f = world("rg253-cost");
    f.open(C, "planner").unwrap();
    plant(&f, "s-1", C, "planner", "vibe", "stopped");
    plant(&f, "s-2", C, "planner", "vibe", "stopped");
    plant_figures(&f, "s-1", "100", "60", "20");
    f.put_field("session", "s-2", "runs", "2");
    let out = f.run(COST, &[("chantier", C)], &[]).expect("the cost read");
    let sessions = rows(&out, "sessions");
    assert_eq!(sessions.len(), 2, "{sessions:?}");
    let s1 = sessions
        .iter()
        .find(|r| txt(r, "id") == "s-1")
        .expect("a row for s-1");
    assert_eq!(txt(s1, "role"), "planner");
    assert_eq!(get(s1, "runs"), Some(&Value::Int(1)));
    assert_eq!(get(s1, "input_not_cached"), Some(&Value::Int(40)));
    assert_eq!(get(s1, "input_cached"), Some(&Value::Int(60)));
    assert_eq!(get(s1, "output"), Some(&Value::Int(20)));
    assert_eq!(get(s1, "cost_usd"), Some(&Value::Str("0.5".into())));
    assert_eq!(get(s1, "ran_ms"), Some(&Value::Int(5000)));
    let s2 = sessions
        .iter()
        .find(|r| txt(r, "id") == "s-2")
        .expect("a row for s-2");
    assert_eq!(get(s2, "runs"), Some(&Value::Int(2)));
    assert_eq!(get(s2, "input_not_cached"), None, "absent, never 0");
    // per role and in total: the sums and the lacking counts
    let role_row = rows(&out, "roles")
        .iter()
        .find(|r| txt(r, "role") == "planner")
        .expect("a row for planner");
    let total = get(&out, "total").expect("a total");
    for group in [role_row, total] {
        assert_eq!(get(group, "runs"), Some(&Value::Int(3)), "{group:?}");
        assert_eq!(get(group, "input_not_cached"), Some(&Value::Int(40)));
        assert_eq!(get(group, "input_cached"), Some(&Value::Int(60)));
        assert_eq!(get(group, "output"), Some(&Value::Int(20)));
        assert_eq!(get(group, "cost_usd"), Some(&Value::Str("0.5".into())));
        assert_eq!(get(group, "ran_ms"), Some(&Value::Int(5000)));
        let lacking = get(group, "lacking").expect("the lacking counts");
        assert_eq!(get(lacking, "runs"), Some(&Value::Int(0)));
        assert_eq!(get(lacking, "input_not_cached"), Some(&Value::Int(1)));
        assert_eq!(get(lacking, "input_cached"), Some(&Value::Int(1)));
        assert_eq!(get(lacking, "output"), Some(&Value::Int(1)));
        assert_eq!(get(lacking, "cost_usd"), Some(&Value::Int(1)));
        assert_eq!(get(lacking, "ran_ms"), Some(&Value::Int(1)));
    }
}
