//! ST-252 T-5: red tests of the delegation cycle and the continuation (RG-252-3, 8, 9, 11, 12,
//! 13), wiring side. The domain skeleton and its red tests are committed by another author; the
//! actions and the submit proof are tested in `agents_delegation_tests.rs` (another author, not
//! touched here). Red until the coder writes the rules; each test is tagged `// CTDD: RG-252-<n>`.
//!
//! Readings the coder must know:
//! - The fixture item `c` names no story, so no document precheck applies, and its sessions carry
//!   no copy (a machine-launched session's copy is cleared before it submits): the prechecks that
//!   read a copy do not run, as the sheet allows. The pilot's one validation of the sheet is
//!   written through the domain: the `decide` action refuses the sheet of an item that names no
//!   story ("no story sheet for this work item").
//! - The delegation is granted by writing the `delegated` entry through the domain, as the
//!   domain's own red tests do: the `delegate` action answers `not_built` until the coder writes
//!   it, and its own tests live in `agents_delegation_tests.rs`.
//! - Seam `submitted` (to be added with RG-252-13): in `submit_by`, after the step's write, before
//!   the output is returned. Seam `planned` exists: in `reconcile`, after the plan, before the
//!   first action.
//! - "A question of this session waits for an answer" is read as a verified, pending request
//!   (gesture) naming the session, its item active and addressed to the pilot.
//! - A Claude session gives no report (RG-252-8): the report, not the tool word, is the gate.

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::chantier::{Actor, Entry};
use anvil_agents::delegation::continue_key;
use anvil_agents::launcher::{LaunchSpec, Launcher};
use anvil_agents::provider::{RunEnd, RunReport};
use anvil_core::{
    Author, ItemOp, ItemType, LocalBoxFuture, Module, ModuleStore, Principal, Recipient, SimRepo,
    Status,
};

use super::super::chantier::tests::{Fx, Shared, fx_builtin, txt, val};
use super::super::chantier::{LIST, SHOW};
use super::super::reconcile::RECONCILE;
use super::super::session::{REFRESH, token_digest};
use super::super::*;
use crate::store::block_on;

const C: &str = "c";
const TOKEN: &str = "cycle-token";

// ---- world ----

/// A world: the built-in cycle on `/r` (a `SimRepo`), the scripted launcher that plays the tool,
/// every role card accepted. Items are opened by `open`/`up_to`.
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

/// The delegation granted on `c`, written through the domain: one `delegated` entry by the pilot,
/// phases, attempt and alert unmoved (RG-252-1).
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
/// `state`, the tool listing `an-<id>` as `words`; returns its tool reference. No copy field: the
/// prechecks that read a copy do not run.
fn plant(f: &Fx, id: &str, c: &str, role: &str, tool: &str, words: (&str, &str, &str), state: &str) -> String {
    let name = format!("an-{id}");
    let copy = f.dir.join("copy").join(id);
    std::fs::create_dir_all(&copy).unwrap();
    let spec = LaunchSpec {
        name: name.clone(),
        copy: copy.to_string_lossy().into_owned(),
        ..LaunchSpec::default()
    };
    let tool_ref = f.sim.launch(&spec).expect("the tool accepts");
    f.sim.script(&name, 0, words.0, words.1, words.2);
    let attempt = f.get(c).attempt().to_string();
    for (k, v) in [
        ("chantier", c.to_string()),
        ("repo", "/r".to_string()),
        ("role", role.to_string()),
        ("attempt", attempt),
        ("state", state.to_string()),
        ("tool", tool.to_string()),
        ("tool_ref", tool_ref.clone()),
    ] {
        f.put_field("session", id, k, &v);
    }
    tool_ref
}

/// `id` proves itself by the process token (one process per test under nextest).
fn prove(f: &Fx, id: &str) {
    f.put_field("session", id, "digest", &token_digest(TOKEN));
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", TOKEN) };
}

/// A report with only `end` and `runs` set: every absent fact stays absent.
fn report(end: RunEnd, runs: u32) -> RunReport {
    RunReport {
        end,
        detail: String::new(),
        answer: String::new(),
        model: String::new(),
        runs,
        tokens: None,
        cost_usd: None,
        ran_ms: None,
        denied: Vec::new(),
    }
}

/// A verified question of `session` waiting for the pilot's answer: a gesture and its item.
fn question(f: &Fx, id: &str, session: &str) {
    let ctx = f.ctx(None);
    let fields = vec![
        ("form", "decision".to_string()),
        ("session", session.to_string()),
        ("verified", "1".to_string()),
        ("chantier", C.to_string()),
    ];
    block_on(ctx.store.apply(&record("gesture", id, fields)))
        .expect("ready")
        .expect("applied");
    let op = ItemOp::Create {
        id: Some(id.to_string()),
        kind: ItemType::Gesture,
        title: "q".to_string(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    block_on(ctx.store.apply_items(&[], &[op]))
        .expect("ready")
        .expect("applied");
}

// ---- running reconcile and reading the store ----

/// `agents.reconcile` as the System caller.
fn reconcile(f: &Fx) -> Value {
    let mut ctx = f.ctx(None);
    ctx.author = Author::System;
    ctx.principal = Principal::Agent { session: None };
    ctx.store = ModuleStore::new(&f.store, "agents", Author::System, &f.clock);
    let run: LocalBoxFuture<'_, _> = f.agents.execute(RECONCILE, val(&[], &[]), &ctx);
    block_on(run).expect("ready").expect("a report")
}

/// One cell of a row, text or number.
fn cell(r: &Value, k: &str) -> String {
    match r {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(s)) => s.clone(),
            Some(Value::Int(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn str_of(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        other => panic!("{other:?}"),
    }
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

fn show(f: &Fx, c: &str) -> Value {
    f.run(SHOW, &[("chantier", c)], &[]).expect("show")
}

fn bool_of(v: &Value, k: &str) -> Option<bool> {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Bool(b)) => Some(*b),
            _ => None,
        },
        _ => None,
    }
}

/// The leading blocking condition: `(condition, owner, the other raised conditions)`.
fn blocking(v: &Value) -> (String, String, Vec<String>) {
    let Value::Object(o) = v else { panic!("{v:?}") };
    let Some(Value::Object(b)) = o.get("blocking") else {
        panic!("no blocking condition: {v:?}")
    };
    let get = |k: &str| match b.get(k) {
        Some(Value::Str(s)) => s.clone(),
        other => panic!("{k}: {other:?}"),
    };
    let detail = match b.get("detail") {
        Some(Value::List(l)) => l.iter().map(str_of).collect(),
        _ => Vec::new(),
    };
    (get("condition"), get("owner"), detail)
}

/// The `list` row of `c`.
fn list_row(f: &Fx, c: &str) -> Value {
    let out = f.run(LIST, &[], &[]).expect("list");
    let Value::Object(o) = &out else { panic!("{out:?}") };
    let Some(Value::List(rows)) = o.get("chantiers") else {
        panic!("{out:?}")
    };
    rows.iter()
        .find(|r| txt(r, "chantier") == c)
        .expect("a row")
        .clone()
}

// ---- RG-252-8: a session that ends without handing over ----

// CTDD: RG-252-8
#[test]
fn an_ended_run_is_continued_once_per_run_then_held() {
    let f = world("cont-once");
    f.up_to(C, 3); // code in progress, attempt 4
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    let launched_before = f.sim.launched().len();

    // run 1 ended without handing over: exactly one continue push, keyed by session and run
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1"),
        vec![(
            continue_key("s-1", 1),
            "continue".to_string(),
            "pending".to_string()
        )]
    );
    assert_eq!(
        f.sim.launched().len(),
        launched_before,
        "the same session is continued, no new one is started"
    );

    // a second reconciliation queues nothing: the push is still pending
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 1, "one push per run");

    // the push is settled as a delivery settles it; run 2 ends the same way: one more push
    f.put_field("push", &continue_key("s-1", 1), "state", "delivered");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 2));
    reconcile(&f);
    let ps = pushes(&f, "s-1");
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert_eq!(ps[1].0, continue_key("s-1", 2));
    assert_eq!(ps[1].2, "pending");

    // two continuations queued, whatever became of them: the next end holds `runs`
    f.put_field("push", &continue_key("s-1", 2), "state", "delivered");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 3));
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 2, "no third continuation");
    let shown = show(&f, C);
    assert_eq!(txt(&shown, "hold"), "runs");
}

// CTDD: RG-252-8
#[test]
fn a_quota_run_holds_and_show_serves_the_word() {
    let f = world("cont-quota");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Quota, 1));
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1"),
        Vec::<(String, String, String)>::new(),
        "a quota run holds: no push"
    );
    let shown = show(&f, C);
    assert_eq!(txt(&shown, "hold"), "quota");
}

// CTDD: RG-252-8
#[test]
fn a_run_stopped_by_the_pilot_holds() {
    let f = world("cont-stopped");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.put_field("session", "s-1", "stopped_by", "pilot");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1"),
        Vec::<(String, String, String)>::new(),
        "stopped by the pilot: no push"
    );
    let shown = show(&f, C);
    assert_eq!(txt(&shown, "hold"), "stopped");
}

// CTDD: RG-252-8
#[test]
fn a_waiting_question_queues_no_continuation() {
    let f = world("cont-question");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    // control: with nothing waiting, the ended run is continued (red until RG-252-8 is written)
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 1, "the control run is continued");
    // the push is settled, a question of the session waits: run 2 ends and nothing is queued
    f.put_field("push", &continue_key("s-1", 1), "state", "delivered");
    question(&f, "g-1", "s-1");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 2));
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1").len(),
        1,
        "a waiting question holds the continuation"
    );
}

// CTDD: RG-252-8
#[test]
fn an_item_without_a_delegation_is_left_as_today() {
    let f = world("cont-nodeleg");
    f.up_to(C, 3);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1"),
        Vec::<(String, String, String)>::new(),
        "no delegation: nothing is queued"
    );
    // control: once the delegation is granted, the same ended run is continued
    grant(&f, C);
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 1, "the delegated twin is continued");
}

// CTDD: RG-252-8
#[test]
fn a_claude_session_without_a_report_is_left_as_today() {
    let f = world("cont-claude");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "claude", ("", "stopped", ""), "stopped");
    // no report scripted: a Claude session gives none (RG-252-8)
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1"),
        Vec::<(String, String, String)>::new(),
        "no report: nothing is queued"
    );
    // control: the same session with a report is continued
    f.put_field("session", "s-1", "tool", "vibe");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 1, "the reported twin is continued");
}

// ---- RG-252-9: what the pilot sees ----

// CTDD: RG-252-9
#[test]
fn a_hold_raises_no_live_session_even_while_the_record_runs() {
    let f = world("show-hold");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("busy", "blocked", ""), "active");
    f.sim.set_report("an-s-1", report(RunEnd::Quota, 1));
    let shown = show(&f, C);
    assert_eq!(bool_of(&shown, "delegated"), Some(true));
    assert_eq!(txt(&shown, "hold"), "quota");
    let (cond, owner, detail) = blocking(&shown);
    assert_eq!((cond.as_str(), owner.as_str()), ("no_live_session", "pilot"));
    assert!(!detail.iter().any(|c| c == "working"), "{detail:?}");
    // `list` serves the same words
    let row = list_row(&f, C);
    assert_eq!(bool_of(&row, "delegated"), Some(true));
    assert_eq!(txt(&row, "hold"), "quota");
}

// CTDD: RG-252-9
#[test]
fn a_due_continuation_raises_launch_pending_not_no_live_session() {
    let f = world("show-due");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    let shown = show(&f, C);
    assert_eq!(txt(&shown, "hold"), "", "a due continuation is not a hold");
    let (cond, owner, detail) = blocking(&shown);
    assert_eq!((cond.as_str(), owner.as_str()), ("launch_pending", "system"));
    assert!(
        !detail.iter().any(|c| c == "no_live_session"),
        "{detail:?}"
    );
}

// CTDD: RG-252-8
#[test]
fn a_continue_push_for_a_run_already_past_is_skipped_and_starts_nothing() {
    let f = world("cont-stale");
    f.up_to(C, 3);
    grant(&f, C);
    plant(&f, "s-1", C, "codeur", "vibe", ("", "stopped", ""), "stopped");
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    let launched_before = f.sim.launched().len();
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1").len(),
        1,
        "the run-1 continuation is queued (red until RG-252-8 is written)"
    );
    // the server died after the start: the session is already at run 2 when the push is delivered
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 2));
    f.run(REFRESH, &[], &[]).expect("refresh");
    assert_eq!(
        pushes(&f, "s-1"),
        vec![(
            continue_key("s-1", 1),
            "continue".to_string(),
            "skipped".to_string()
        )],
        "a push names its run and is skipped once that run is past"
    );
    assert_eq!(
        f.sim.resumed(),
        Vec::<(String, Option<String>)>::new(),
        "nothing is started"
    );
    assert_eq!(
        f.sim.launched().len(),
        launched_before,
        "no session is launched"
    );
}

// CTDD: RG-252-8
#[test]
fn an_undetermined_run_is_stopped_once_then_continued() {
    let f = world("cont-undetermined");
    f.up_to(C, 3);
    grant(&f, C);
    let r = plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("undetermined", "", ""),
        "active",
    );
    f.sim.set_report("an-s-1", report(RunEnd::Undetermined, 1));
    reconcile(&f);
    assert_eq!(
        f.sim.stopped(),
        vec![r.clone()],
        "the launcher was told to stop it"
    );
    assert_eq!(pushes(&f, "s-1").len(), 1, "and one continuation is queued");
    reconcile(&f);
    assert_eq!(
        f.sim.stopped(),
        vec![r.clone()],
        "once, not on every reconciliation"
    );
    assert_eq!(pushes(&f, "s-1").len(), 1);
}
