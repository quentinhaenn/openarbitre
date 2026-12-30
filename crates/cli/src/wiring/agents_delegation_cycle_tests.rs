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

use std::panic::{AssertUnwindSafe, catch_unwind};

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::chantier::{Actor, Entry, State};
use anvil_agents::delegation::continue_key;
use anvil_agents::launcher::{LaunchSpec, Launcher};
use anvil_agents::provider::{RunEnd, RunReport};
use anvil_core::{
    Author, Clock, ItemOp, ItemType, LocalBoxFuture, Module, ModuleStore, Principal, Recipient,
    SimRepo, Status, StoredStatus,
};

use super::super::chantier::tests::{Fx, Shared, fx_builtin, txt, val};
use super::super::chantier::{LIST, SHOW, SUBMIT};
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
fn plant(
    f: &Fx,
    id: &str,
    c: &str,
    role: &str,
    tool: &str,
    words: (&str, &str, &str),
    state: &str,
) -> String {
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
    let Value::Object(o) = &out else {
        panic!("{out:?}")
    };
    let Some(Value::List(rows)) = o.get("chantiers") else {
        panic!("{out:?}")
    };
    rows.iter()
        .find(|r| txt(r, "chantier") == c)
        .expect("a row")
        .clone()
}

/// `(chantier, session, attempt)` of every launched row of a reconcile report.
fn launched(out: &Value) -> Vec<(String, String, String)> {
    let Value::Object(o) = out else {
        panic!("{out:?}")
    };
    let Some(Value::List(rows)) = o.get("launched") else {
        panic!("{out:?}")
    };
    rows.iter()
        .map(|r| (cell(r, "chantier"), cell(r, "session"), cell(r, "attempt")))
        .collect()
}

/// The open decision items (RG-252-3: when the system decides, no item is opened).
fn open_decisions(f: &Fx) -> usize {
    f.items()
        .iter()
        .filter(|i| i.kind == ItemType::PendingDecision && i.stored == StoredStatus::Active)
        .count()
}

/// The System reconciliation starts the session of attempt `n` of `c`; returns its id.
fn started(f: &Fx, n: u32) -> String {
    let out = reconcile(f);
    let rows = launched(&out);
    assert_eq!(rows.len(), 1, "one launch per reconciliation: {rows:?}");
    assert_eq!(
        (rows[0].0.as_str(), rows[0].2.as_str()),
        (C, n.to_string().as_str())
    );
    rows[0].1.clone()
}

/// The session `sid` hands the current phase of `c` over with `extra` inputs (verdict, note): its
/// copy is cleared (no git in it, so the prechecks that read a copy do not run), it proves itself
/// by the process token, submits, and ends (a session ends by itself after a hand-over).
fn hand_over(f: &Fx, sid: &str, c: &str, extra: &[(&str, &str)]) -> Value {
    f.put_field("session", sid, "copy", "");
    prove(f, sid);
    let mut kv = vec![("chantier", c)];
    kv.extend(extra.iter().copied());
    let out = f
        .run_as(Some(sid), SUBMIT, val(&kv, &[]))
        .expect("the hand-over is accepted");
    f.put_field("session", sid, "state", "stopped");
    out
}

/// The pilot's one validation of the sheet, written through the domain: the `decide` action
/// refuses the sheet of an item that names no story, and the fixture item is not story-named so
/// that no document precheck reads a copy. The decision item the hand-over opened is closed as
/// the action's own write would close it.
fn pilot_validates_sheet(f: &Fx, c: &str) {
    let decision = f.field("chantier", c, "decision");
    let step = f
        .get(c)
        .decide("validate", f.clock.now())
        .expect("validated");
    f.put(c, &step.next);
    if !decision.is_empty() {
        f.put_field("chantier", c, "decision", "");
        let ctx = f.ctx(None);
        let op = ItemOp::SetStatus {
            id: decision,
            to: StoredStatus::Done,
        };
        block_on(ctx.store.apply_items(&[], &[op]))
            .expect("ready")
            .expect("applied");
    }
}

// ---- RG-252-8: a session that ends without handing over ----

// CTDD: RG-252-8
#[test]
fn an_ended_run_is_continued_once_per_run_then_held() {
    let f = world("cont-once");
    f.up_to(C, 3); // code in progress, attempt 4
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
    assert_eq!(
        pushes(&f, "s-1").len(),
        1,
        "the delegated twin is continued"
    );
}

// CTDD: RG-252-8
#[test]
fn a_claude_session_without_a_report_is_left_as_today() {
    let f = world("cont-claude");
    f.up_to(C, 3);
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "claude",
        ("", "stopped", ""),
        "stopped",
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("busy", "blocked", ""),
        "active",
    );
    f.sim.set_report("an-s-1", report(RunEnd::Quota, 1));
    let shown = show(&f, C);
    assert_eq!(bool_of(&shown, "delegated"), Some(true));
    assert_eq!(txt(&shown, "hold"), "quota");
    let (cond, owner, detail) = blocking(&shown);
    assert_eq!(
        (cond.as_str(), owner.as_str()),
        ("no_live_session", "pilot")
    );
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
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    let shown = show(&f, C);
    assert_eq!(txt(&shown, "hold"), "", "a due continuation is not a hold");
    let (cond, owner, detail) = blocking(&shown);
    assert_eq!(
        (cond.as_str(), owner.as_str()),
        ("launch_pending", "system")
    );
    assert!(!detail.iter().any(|c| c == "no_live_session"), "{detail:?}");
}

// CTDD: RG-252-8
#[test]
fn a_continue_push_for_a_run_already_past_is_skipped_and_starts_nothing() {
    let f = world("cont-stale");
    f.up_to(C, 3);
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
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
fn a_continue_push_whose_session_the_pilot_stopped_since_is_skipped_and_starts_nothing() {
    let f = world("cont-stopped-since");
    f.up_to(C, 3);
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
    // a working copy, so the delivery would go through but for the rule under test
    let copy = f
        .dir
        .join("copy")
        .join("s-1")
        .to_string_lossy()
        .into_owned();
    f.put_field("session", "s-1", "copy", &copy);
    f.sim.set_report("an-s-1", report(RunEnd::Finished, 1));
    reconcile(&f);
    assert_eq!(
        pushes(&f, "s-1").len(),
        1,
        "the run-1 continuation is queued"
    );
    // the pilot stopped the session since the push was queued; the run number is unchanged
    f.put_field("session", "s-1", "stopped_by", "pilot");
    let launched_before = f.sim.launched().len();
    f.run(REFRESH, &[], &[]).expect("refresh");
    assert_eq!(
        pushes(&f, "s-1"),
        vec![(
            continue_key("s-1", 1),
            "continue".to_string(),
            "skipped".to_string()
        )],
        "a session the pilot stopped since is not continued"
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
fn a_continue_push_whose_report_is_unread_stays_pending_and_starts_nothing() {
    let f = world("cont-unread");
    f.up_to(C, 3);
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "codeur",
        "vibe",
        ("", "stopped", ""),
        "stopped",
    );
    // a working copy, so the delivery would go through but for the rule under test
    let copy = f
        .dir
        .join("copy")
        .join("s-1")
        .to_string_lossy()
        .into_owned();
    f.put_field("session", "s-1", "copy", &copy);
    // a pending continuation of a session whose report the tool cannot read: the run number
    // cannot be confirmed, so the push waits (red today: it is delivered)
    let key = continue_key("s-1", 1);
    for (k, v) in [
        ("session", "s-1"),
        ("origin", "system"),
        ("kind", "continue"),
        ("text", "continue the run"),
        ("state", "pending"),
        ("attempts", "0"),
        ("created_at", "1000"),
    ] {
        f.put_field("push", &key, k, v);
    }
    let launched_before = f.sim.launched().len();
    f.run(REFRESH, &[], &[]).expect("refresh");
    assert_eq!(
        pushes(&f, "s-1"),
        vec![(key, "continue".to_string(), "pending".to_string())],
        "an unread report never confirms the run: the push waits"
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

// ---- RG-252-3: the whole cycle under a delegation ----

// CTDD: RG-252-3
#[test]
fn a_delegated_item_runs_its_whole_cycle_without_the_pilot() {
    let f = world("full-cycle");
    for role in [
        "planner",
        "devil-advocate",
        "skeleton",
        "codeur",
        "reviewer",
    ] {
        f.run(
            "agents.role.set",
            &[("role", role), ("model", "mistral-large-2"), ("effort", "")],
            &[],
        )
        .expect("declared");
    }
    f.open(C, "planner").expect("opened");
    grant(&f, C);

    // attempt 1, the sheet: started by the System reconciliation, handed over by its session
    let s1 = started(&f, 1);
    let out = hand_over(&f, &s1, C, &[]);
    assert_eq!(
        txt(&out, "state"),
        "to_validate",
        "the sheet is the pilot's"
    );
    assert_eq!(open_decisions(&f), 1, "the sheet waits for the pilot");
    pilot_validates_sheet(&f, C);

    // da, skeleton, code: each handed over with `validate`, decided by the system in the same write.
    // An attempt is the 1-based position of the entry that opened it (RG-208), so with the
    // `delegated` entry second the attempts are 1, 4, 6, 8, 10.
    let mut sessions = vec![s1];
    for (attempt, phase) in [(4u32, "da"), (6, "skeleton"), (8, "code")] {
        let sid = started(&f, attempt);
        let out = hand_over(&f, &sid, C, &[("verdict", "validate")]);
        assert_eq!(txt(&out, "phase"), phase);
        assert_eq!(
            txt(&out, "state"),
            "validated",
            "{phase} is decided by the system in the same write"
        );
        assert_eq!(
            open_decisions(&f),
            0,
            "no decision item on the way ({phase})"
        );
        sessions.push(sid);
    }

    // review, the last phase: the system leaves it to the pilot
    let s5 = started(&f, 10);
    let out = hand_over(&f, &s5, C, &[("verdict", "validate")]);
    assert_eq!(txt(&out, "state"), "to_validate");
    sessions.push(s5);

    // the whole history: kind, phase, by; no pilot action after the sheet's validation
    let rec = f.get(C);
    let history: Vec<(String, String, String)> = rec
        .history
        .iter()
        .map(|e| (e.kind.clone(), e.phase.clone(), e.by.clone()))
        .collect();
    let word = |k: &str, p: &str, by: &str| (k.to_string(), p.to_string(), by.to_string());
    let expected = vec![
        word("created", "", "system"),
        word("delegated", "", "pilot"),
        word("submitted", "sheet", &sessions[0]),
        word("validated", "sheet", "pilot"),
        word("submitted", "da", &sessions[1]),
        word("validated", "da", "system"),
        word("submitted", "skeleton", &sessions[2]),
        word("validated", "skeleton", "system"),
        word("submitted", "code", &sessions[3]),
        word("validated", "code", "system"),
        word("submitted", "review", &sessions[4]),
    ];
    assert_eq!(history, expected);

    // one session per attempt, each distinct
    let mut seen = std::collections::BTreeSet::new();
    for (sid, want) in sessions.iter().zip(["1", "4", "6", "8", "10"]) {
        assert!(seen.insert(sid.clone()), "each session is distinct");
        assert_eq!(f.field("session", sid, "attempt"), want);
    }
    assert_eq!(f.session_ids().len(), 5, "one session per attempt");

    // the last state: review to validate, one open decision item
    let last = rec.phases.last().expect("a phase");
    assert_eq!(last.name, "review");
    assert_eq!(last.state, State::ToValidate);
    assert_eq!(open_decisions(&f), 1, "only the review waits for the pilot");
}

// CTDD: RG-252-3
#[test]
fn a_review_sent_back_to_code_starts_code_again_with_the_note_in_its_prompt() {
    let f = world("back-code");
    f.up_to(C, 4); // review in progress, attempt 9
    grant(&f, C);
    plant(
        &f,
        "s-r",
        C,
        "reviewer",
        "vibe",
        ("busy", "blocked", ""),
        "active",
    );
    prove(&f, "s-r");
    const NOTE: &str = "fix the edge case";
    f.run_as(
        Some("s-r"),
        SUBMIT,
        val(
            &[("chantier", C), ("verdict", "back-code"), ("note", NOTE)],
            &[],
        ),
    )
    .expect("the hand-over is accepted");
    let rec = f.get(C);
    let last = rec.history.last().expect("an entry");
    assert_eq!(
        (last.kind.as_str(), last.phase.as_str(), last.by.as_str()),
        ("reopened", "code", "system"),
        "the system reopens code in the same write"
    );
    assert_eq!(
        last.note, NOTE,
        "the reopened entry carries the verdict's note"
    );
    let submitted = &rec.history[rec.history.len() - 2];
    assert_eq!(submitted.kind, "submitted");
    assert_eq!(submitted.verdict, "back-code");
    assert_eq!(submitted.note, NOTE);
    assert_eq!(
        open_decisions(&f),
        0,
        "the system decides: no decision item"
    );
    // code starts again on the owed launch of the next reconciliation, the note in its prompt
    let out = reconcile(&f);
    let rows = launched(&out);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0].0.as_str(), rows[0].2.as_str()), (C, "12"));
    let spec = f.sim.launched().pop().expect("a launch");
    let prompt = spec.prompt.expect("a prompt");
    assert!(prompt.contains(NOTE), "{prompt}");
    assert!(
        !prompt.contains("Pilot's note"),
        "a system note is never announced as the pilot's: {prompt}"
    );
}

// ---- RG-252-13: interruption ----

/// The crash the tests inject: a server killed at a seam.
struct Crash;

fn crash_at(f: &Fx, label: &'static str) {
    f.agents.set_seam(move |at| {
        if at == label {
            std::panic::panic_any(Crash);
        }
    });
}

fn no_seam(f: &Fx) {
    f.agents.set_seam(|_| {});
}

// CTDD: RG-252-13
#[test]
fn a_crash_right_after_a_submits_write_loses_nothing_and_repeats_nothing() {
    let f = world("crash-submit");
    f.up_to(C, 1); // da in progress, attempt 3
    grant(&f, C);
    plant(
        &f,
        "s-1",
        C,
        "devil-advocate",
        "vibe",
        ("busy", "blocked", ""),
        "active",
    );
    prove(&f, "s-1");
    let launched_before = f.sim.launched().len();
    // seam `submitted` (to be added with RG-252-13): in `submit_by`, after the step's write
    crash_at(&f, "submitted");
    let caught = catch_unwind(AssertUnwindSafe(|| {
        let _ = f.run_as(
            Some("s-1"),
            SUBMIT,
            val(&[("chantier", C), ("verdict", "validate")], &[]),
        );
    }));
    assert!(caught.is_err(), "the server died right after the write");
    no_seam(&f);
    // the decision is in the submit's write; no session holds the new attempt yet
    let rec = f.get(C);
    let last = rec.history.last().expect("an entry");
    assert_eq!(
        (last.kind.as_str(), last.phase.as_str(), last.by.as_str()),
        ("validated", "da", "system")
    );
    assert_eq!(
        open_decisions(&f),
        0,
        "the system decides: no decision item"
    );
    assert_eq!(
        f.session_ids().len(),
        1,
        "no session of the new attempt yet"
    );
    // the launch is owed: the next reconciliation starts exactly one session, two start one
    let first = reconcile(&f);
    assert_eq!(launched(&first).len(), 1, "{first:?}");
    let second = reconcile(&f);
    assert_eq!(
        launched(&second),
        Vec::<(String, String, String)>::new(),
        "nothing is repeated"
    );
    assert_eq!(
        f.sim.launched().len(),
        launched_before + 1,
        "the tool was reached once"
    );
    assert_eq!(f.session_ids().len(), 2);
}

// CTDD: RG-252-12
#[test]
fn an_accepted_hand_over_queues_no_push_for_a_vibe_session_and_one_for_a_claude_one() {
    let f = world("handover-push");
    f.up_to(C, 3);
    f.up_to("d", 3);
    plant(
        &f,
        "s-v",
        C,
        "codeur",
        "vibe",
        ("busy", "blocked", ""),
        "active",
    );
    plant(
        &f,
        "s-c",
        "d",
        "codeur",
        "claude",
        ("busy", "blocked", ""),
        "active",
    );
    prove(&f, "s-v");
    prove(&f, "s-c");
    let out = f
        .run_as(Some("s-v"), SUBMIT, val(&[("chantier", C)], &[]))
        .expect("accepted");
    assert_eq!(txt(&out, "state"), "to_validate");
    let out = f
        .run_as(Some("s-c"), SUBMIT, val(&[("chantier", "d")], &[]))
        .expect("accepted");
    assert_eq!(txt(&out, "state"), "to_validate");
    assert_eq!(
        pushes(&f, "s-v"),
        Vec::<(String, String, String)>::new(),
        "a Vibe session ends by itself: no closing push"
    );
    let pc = pushes(&f, "s-c");
    assert_eq!(pc.len(), 1, "a Claude session is told to stop");
    assert_eq!(pc[0].1, "handover");
    assert_eq!(pc[0].2, "pending");
}
