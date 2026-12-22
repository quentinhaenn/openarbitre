//! ST-216 T-15, T-16 (RG-216-17, 18, 24, 25): observation unavailable, `declare-lost`, the
//! `session.list` lifecycle fields, `other_actions` and the shared `resume_guard`. F-STORE
//! launcher, SimStore, pinned clock; no real tool, no model. Red until phase 7.

use std::collections::BTreeMap;

use anvil_agents::launcher::ReadError;
use anvil_core::{Principal, check_principal};

use super::super::super::session::{other_actions, read_at, recs, write_read_at};
use super::*;

#[path = "../../tests/support/mvp_store_snapshot.rs"]
#[allow(clippy::duplicate_mod)]
mod fixture;

const LIST: &str = "agents.session.list";
const REFRESH: &str = "agents.session.refresh";
const DECLARE: &str = "agents.session.declare-lost";
const DECIDE_N: &str = "agents.chantier.decide";
const LOST_REC: &[(&str, &str)] = &[
    ("lost", "1"),
    ("lost_why", "no_reference"),
    ("lost_at", "5000"),
];

// ---- helpers ----

/// `name` as the pilot with the pinned clock reading `at` ms.
fn call(f: &Fx, name: &str, input: Value, at: u64) -> Result<Value, ActionError> {
    f.clock.set(at - 1);
    let ctx = f.ctx(None);
    let out = block_on(f.agents.execute(name, input, &ctx)).expect("ready");
    super::super::super::chantier::tests::as_declared(&f.agents, name, out)
}

fn declare(f: &Fx, id: &str, confirm: Option<bool>, at: u64) -> Result<Value, ActionError> {
    let mut input = vec![("id", Value::Str(id.into()))];
    input.extend(confirm.map(|b| ("confirm", Value::Bool(b))));
    call(f, DECLARE, object(input), at)
}

/// A good read of the tool at `at` (the poll writes `read-at`).
fn good_read(f: &Fx, at: u64) {
    call(f, REFRESH, object([]), at).expect("a good poll");
    assert_eq!(read_at(&f.dir), Some(at), "the poll stamps the read");
}

/// A running `id` the tool lists as `an-<id>`, active, with its start time when given.
fn running(f: &Fx, id: &str, attempt: u32, started: Option<u64>) -> String {
    let tool_ref = tool_knows(f, id);
    f.sim.script(&format!("an-{id}"), 0, "busy", "working", "");
    let mut fields = vec![("tool_ref", tool_ref.as_str()), ("state", "active")];
    let at = started.map(|t| t.to_string());
    if let Some(t) = &at {
        fields.push(("started_at", t));
    }
    plant(f, id, attempt, &fields);
    tool_ref
}

fn list(f: &Fx, at: u64) -> Value {
    call(f, LIST, object([]), at).expect("the list")
}

fn row(out: &Value, id: &str) -> Value {
    rows(out, "sessions")
        .into_iter()
        .find(|r| cell(r, "id") == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn opt<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(k),
        other => panic!("{other:?}"),
    }
}

fn has(v: &Value, k: &str) -> bool {
    opt(v, k).is_some()
}

/// `(action, enabled, reason)` of every `other_actions` entry.
fn acts(row: &Value) -> Vec<(String, bool, String)> {
    rows(row, "other_actions")
        .iter()
        .map(|a| {
            (
                cell(a, "action"),
                cell(a, "enabled") == "true",
                cell(a, "reason"),
            )
        })
        .collect()
}

fn act(name: &str, on: bool, why: &str) -> (String, bool, String) {
    (name.into(), on, why.into())
}

fn s4(tag: &str) -> Fx {
    let mut f = fx_builtin(tag);
    f.projects = one_named("p", vec![fixture::REPO.into()]).to_vec();
    f.agents.repo.add(fixture::REPO, "main", "h0");
    fixture::plant(&f.store, "p", "s4");
    fixture::plant_sim(&f.sim, "s4");
    f
}

fn by_item(out: &Value, item: &str) -> Value {
    rows(out, "sessions")
        .into_iter()
        .find(|r| cell(r, "chantier") == item)
        .unwrap_or_else(|| panic!("no row of {item}"))
}

// ---- declare-lost (RG-216-18) ----

#[test]
fn reads_failing_300001_ms_declare_lost_accepted_rev_unchanged() {
    let (f, _) = world("ob-accept", &[]);
    running(&f, "s-7", 1, Some(500_000));
    f.sim.set_read_error(Some(ReadError::Timeout));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let (before, alerts) = (f.get(C), field(&f, "s-7", "alerts"));
    let out = declare(&f, "s-7", Some(true), 1_300_001).expect("declared lost");
    assert_eq!(
        [
            cell(&out, "id"),
            cell(&out, "lifecycle"),
            cell(&out, "since")
        ],
        ["s-7", "lost", "1300001"]
    );
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
    assert_eq!(field(&f, "s-7", "lost"), "1");
    assert_eq!(field(&f, "s-7", "lost_at"), "1300001");
    assert_eq!(field(&f, "s-7", "lost_why"), "declared");
    assert_eq!(f.get(C), before, "no history entry");
    assert_eq!(f.get(C).rev(), before.rev());
    assert_eq!(
        field(&f, "s-7", "state"),
        "active",
        "the poll's word is untouched"
    );
    assert_eq!(field(&f, "s-7", "alerts"), alerts);
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
}

#[test]
fn at_exactly_300000_is_observation_available() {
    let (f, _) = world("ob-edge", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let before = snapshot(&f);
    let e = declare(&f, "s-7", Some(true), 1_300_000).expect_err("still observed");
    assert_eq!(e.id(), "observation_available");
    assert_eq!(snapshot(&f), before, "nothing written");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
}

#[test]
fn confirm_false_is_confirmation_required() {
    let (f, _) = world("ob-confirm", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let before = snapshot(&f);
    for confirm in [None, Some(false)] {
        let e = declare(&f, "s-7", confirm, 1_300_001).expect_err("not confirmed");
        assert_eq!(e.id(), "confirmation_required", "{confirm:?}");
    }
    assert_eq!(snapshot(&f), before);
}

#[test]
fn healthy_reads_is_observation_available() {
    let (f, _) = world("ob-healthy", &[]);
    running(&f, "s-7", 1, Some(500_000));
    good_read(&f, 1_290_000);
    let e = declare(&f, "s-7", Some(true), 1_300_001).expect_err("the list is readable");
    assert_eq!(e.id(), "observation_available");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
}

#[test]
fn ended_is_session_not_live() {
    let (f, _) = world("ob-ended", &[]);
    plant(&f, "s-8", 1, ENDED);
    plant(&f, "s-9", 1, LOST_REC);
    write_read_at(&f.dir, 1_000_000).unwrap();
    for id in ["s-8", "s-9", "s-unknown"] {
        let e = declare(&f, id, Some(true), 1_300_001).expect_err(id);
        assert_eq!(e.id(), "session_not_live", "{id}");
    }
}

#[test]
fn session_token_is_pilot_only() {
    let (f, _) = world("ob-pilot", &[]);
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == DECLARE).expect("declared");
    assert!(a.pilot_only && a.mutating);
    let session = Principal::Agent {
        session: Some("s-1".into()),
    };
    assert_eq!(check_principal(a, &session).unwrap_err().id(), "pilot_only");
    assert!(check_principal(a, &Principal::Pilot).is_ok());
}

#[test]
fn history_and_rev_equal_after_declare_lost() {
    // DA-17: a stored session fact never reaches W; byte-equal chantier record before and after.
    let (f, _) = world("ob-history", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let chantier = |f: &Fx| format!("{:?}", f.field("chantier", C, "history"));
    f.sim.set_read_error(Some(ReadError::Timeout));
    let (hist, rev) = (chantier(&f), f.get(C).rev());
    declare(&f, "s-7", Some(true), 1_300_001).expect("declared lost");
    assert_eq!(chantier(&f), hist);
    assert_eq!(f.get(C).rev(), rev);
    assert_eq!(f.get(C).attempt(), 1);
}

#[test]
fn thirty_days_unavailable_does_not_lose_the_session() {
    let (f, _) = world("ob-30d", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    f.sim.set_read_error(Some(ReadError::Timeout));
    let (before, day) = (f.get(C), 86_400_000u64);
    let now = 1_000_000 + 30 * day;
    call(&f, REFRESH, object([]), now).expect_err("the poll cannot read");
    for by in [By::System, By::Pilot] {
        reconcile_at(&f, by, now + 10).expect("a report");
    }
    assert_eq!(
        lifecycle(&f, "s-7"),
        Lifecycle::Running,
        "no timeout decides"
    );
    assert_eq!(field(&f, "s-7", "lost"), "");
    assert_eq!(f.get(C), before);
    assert_eq!(
        read_at(&f.dir),
        Some(1_000_000),
        "a failed poll stamps nothing"
    );
}

// ---- reconcile report ----

fn observation(out: &Value) -> (bool, Option<String>) {
    let Some(Value::Object(o)) = opt(out, "observation") else {
        panic!("observation: {out:?}")
    };
    let since = o.get("since").map(|v| match v {
        Value::Int(n) => n.to_string(),
        other => panic!("{other:?}"),
    });
    (o["available"] == Value::Bool(true), since)
}

#[test]
fn reconcile_report_observation_unavailable_since_the_last_good_read() {
    let (f, _) = world("ob-report", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let edge = reconcile_at(&f, By::System, 1_300_000).unwrap();
    assert_eq!(observation(&edge), (true, None));
    let out = reconcile_at(&f, By::Pilot, 1_300_001).unwrap();
    assert_eq!(observation(&out), (false, Some("1000000".into())));
    let before = snapshot(&f);
    let again = reconcile_at(&f, By::System, 1_300_002).unwrap();
    assert_eq!(observation(&again), (false, Some("1000000".into())));
    assert_eq!(snapshot(&f), before, "the reconciler changes nothing in W");
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
}

#[test]
fn reconcile_report_with_no_running_record_is_observed() {
    let (f, _) = world("ob-report-none", &[]);
    plant(&f, "s-8", 1, ENDED);
    write_read_at(&f.dir, 1_000_000).unwrap();
    let out = reconcile_at(&f, By::System, 9_000_000).unwrap();
    assert_eq!(observation(&out), (true, None));
}

// ---- session.list rows (RG-216-24) ----

#[test]
fn list_row_unavailable_since_last_good_read_then_cleared_by_a_good_read_at_400000() {
    let (f, _) = world("ob-row", &[]);
    running(&f, "s-7", 1, Some(500_000));
    good_read(&f, 1_000_000);
    let fresh = row(&list(&f, 1_010_000), "s-7");
    assert_eq!(cell(&fresh, "observation"), "active");
    assert!(!has(&fresh, "observation_since"), "absent, never zero");
    let quiet = row(&list(&f, 1_300_001), "s-7");
    assert_eq!(cell(&quiet, "lifecycle"), "running");
    assert_eq!(cell(&quiet, "observation"), "unavailable");
    assert_eq!(cell(&quiet, "observation_since"), "1000000");
    good_read(&f, 1_400_000);
    let back = row(&list(&f, 1_400_001), "s-7");
    assert_eq!(cell(&back, "observation"), "active");
    assert!(!has(&back, "observation_since"));
}

#[test]
fn s4_plant_rows_running_active_fenced_false_attempts_per_item() {
    let f = s4("ob-s4");
    let now = 1_768_485_900_000u64;
    write_read_at(&f.dir, now - 1_000).unwrap();
    let out = list(&f, now);
    let want = [("at-10", 7), ("at-11", 7), ("at-12", 1)];
    for (item, attempt) in want {
        let r = by_item(&out, item);
        assert_eq!(cell(&r, "lifecycle"), "running", "{item}");
        assert_eq!(cell(&r, "observation"), "active", "{item}");
        assert_eq!(cell(&r, "fenced"), "false", "{item}");
        assert_eq!(cell(&r, "attempt"), attempt.to_string(), "{item}");
        assert_eq!(cell(&r, "ended_as"), "", "{item}");
        assert_eq!(cell(&r, "lost_why"), "", "{item}");
        assert!(!has(&r, "lost_since"), "{item}");
        assert!(!has(&r, "observation_since"), "{item}");
    }
}

#[test]
fn resume_of_at_10_makes_the_old_row_fenced_with_its_attempt() {
    let f = s4("ob-s4-resume");
    let now = 1_768_485_900_000u64;
    write_read_at(&f.dir, now - 1_000).unwrap();
    let old = cell(&by_item(&list(&f, now), "at-10"), "attempt");
    f.put_field("session", "s-7", "state", "stopped"); // resume needs every session ended
    let kv = [
        ("chantier", "at-10"),
        ("option", "resume"),
        ("project", "p"),
    ];
    f.run(DECIDE_N, &kv, &[]).expect("resume accepted");
    let out = list(&f, now + 5);
    let olds: Vec<Value> = rows(&out, "sessions")
        .into_iter()
        .filter(|r| cell(r, "chantier") == "at-10" && cell(r, "attempt") == old)
        .collect();
    assert_eq!(olds.len(), 1, "the old record keeps its attempt");
    assert_eq!(cell(&olds[0], "fenced"), "true");
    assert_eq!(cell(&olds[0], "lifecycle"), "ended");
    assert_eq!(cell(&olds[0], "ended_as"), "stopped");
    assert!(f.get("at-10").attempt() > old.parse::<u32>().unwrap());
}

#[test]
fn lost_row_lifecycle_lost_observation_empty_lost_since() {
    let (f, _) = world("ob-lost-row", &[]);
    plant(&f, "s-7", 1, LOST_REC);
    write_read_at(&f.dir, 1_000_000).unwrap();
    let r = row(&list(&f, 1_000_100), "s-7");
    assert_eq!(cell(&r, "lifecycle"), "lost");
    assert_eq!(cell(&r, "observation"), "");
    assert_eq!(cell(&r, "lost_since"), "5000");
    assert_eq!(cell(&r, "lost_why"), "no_reference");
    assert_eq!(cell(&r, "ended_as"), "");
    assert_eq!(cell(&r, "fenced"), "false");
    assert_eq!(cell(&r, "attempt"), "1");
    assert!(!has(&r, "observation_since"));
}

#[test]
fn ended_row_says_how_it_ended_and_reserved_released_are_words() {
    let (f, _) = world("ob-ended-row", &[]);
    plant(&f, "s-1", 1, ENDED);
    plant(&f, "s-2", 1, &[("tool_ref", "t"), ("state", "not_found")]);
    plant(&f, "s-3", 1, &[]);
    plant(&f, "s-4", 1, &[("released", "1")]);
    let out = list(&f, 2_000_000);
    let got: Vec<(String, String, String)> = ["s-1", "s-2", "s-3", "s-4"]
        .iter()
        .map(|id| {
            let r = row(&out, id);
            (
                cell(&r, "lifecycle"),
                cell(&r, "ended_as"),
                cell(&r, "observation"),
            )
        })
        .collect();
    let want = [
        ("ended", "stopped", ""),
        ("ended", "not_found", ""),
        ("reserved", "", ""),
        ("released", "", ""),
    ];
    for (g, w) in got.iter().zip(want) {
        assert_eq!((g.0.as_str(), g.1.as_str(), g.2.as_str()), w);
    }
}

#[test]
fn old_record_has_attempt_null_fenced_true() {
    let (f, _) = world("ob-old", &[]);
    plant_no_attempt(&f, "s-7", RUNNING);
    let r = row(&list(&f, 2_000_000), "s-7");
    assert!(!has(&r, "attempt"), "no attempt: absent, never 0");
    assert_eq!(cell(&r, "fenced"), "true");
    assert_eq!(cell(&r, "lifecycle"), "running");
}

#[test]
fn quiet_running_session_is_never_lifecycle_silent() {
    let (f, _) = world("ob-silent", &[]);
    let tool_ref = running(&f, "s-7", 1, Some(500_000));
    let seen = f.sim.read(Duration::from_secs(1)).expect("a read");
    let tool_session = seen
        .iter()
        .find(|o| o.tool_ref == tool_ref)
        .and_then(|o| o.session_id.clone())
        .expect("the tool names a conversation");
    f.put_field("session", "s-7", "tool_session", &tool_session);
    f.sim.set_last_sign("an-s-7", 1);
    write_read_at(&f.dir, 3_000_000).unwrap();
    let r = row(&list(&f, 3_000_001), "s-7");
    assert_eq!(cell(&r, "shown"), "silent", "the set-up is quiet");
    assert!(has(&r, "silent_secs"));
    assert_eq!(cell(&r, "lifecycle"), "running");
    assert_eq!(cell(&r, "observation"), "active");
    assert_eq!(cell(&r, "state"), "active", "the poll's word is unchanged");
}

// ---- list is a read (S-1, S-2, S-3) ----

fn project(name: &str, repo: &str) -> anvil_core::ProjectRef {
    anvil_core::ProjectRef {
        name: name.into(),
        repos: vec![repo.into()],
    }
}

#[test]
fn list_with_a_legacy_item_returns_every_row_and_writes_nothing() {
    // one project: the item would be adopted by a write; two: a write refuses it
    for (n, projects) in [
        vec![project("p", "/r"), project("q", "/q")],
        vec![project("p", "/r")],
    ]
    .into_iter()
    .enumerate()
    {
        let (mut f, _) = world(&format!("ob-list-legacy-{n}"), &[]);
        running(&f, "s-7", 1, Some(500_000));
        plant(&f, "s-8", 1, ENDED);
        f.put_field("session", "s-8", "chantier", "old");
        f.put_field("session", "s-8", "repo", "/z"); // no project owns it
        let legacy = anvil_agents::chantier::builtin_full();
        f.put(
            "old",
            &anvil_agents::chantier::Chantier::create(&legacy, "system", 1),
        );
        f.projects = projects;
        let before = snapshot(&f);
        let out = list(&f, 900_000);
        assert_eq!(rows(&out, "sessions").len(), 2, "{n}");
        assert_eq!(
            acts(&row(&out, "s-8"))[4],
            act("resume", false, "no_work_item"),
            "{n}: a legacy item is no work item"
        );
        assert_eq!(snapshot(&f), before, "{n}: a list writes nothing");
    }
}

#[test]
fn lost_why_is_served_only_while_lost() {
    let (f, _) = world("ob-lost-why", &[]);
    plant(&f, "s-1", 1, LOST_REC);
    plant(&f, "s-2", 1, ENDED);
    plant(
        &f,
        "s-3",
        1,
        &[
            ("tool_ref", "t"),
            ("state", "active"),
            ("lost_why", "no_reference"),
        ],
    );
    plant(
        &f,
        "s-4",
        1,
        &[
            ("state", "not_found"),
            ("ended_by_pilot", "1"),
            ("lost_why", "declared"),
        ],
    );
    let out = list(&f, 900_000);
    assert_eq!(cell(&row(&out, "s-1"), "lost_why"), "no_reference");
    for id in ["s-2", "s-3", "s-4"] {
        assert_eq!(cell(&row(&out, id), "lost_why"), "", "{id}");
    }
}

#[test]
fn reconcile_adoption_clears_lost_why() {
    let (f, _) = world("ob-adopt-why", &[]);
    let r = tool_knows(&f, "s-7");
    f.sim.script("an-s-7", 0, "busy", "working", "");
    plant(&f, "s-7", 1, LOST_REC);
    reconcile_at(&f, By::Pilot, 1_000_000).unwrap();
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running, "{r}");
    assert_eq!(field(&f, "s-7", "lost_why"), "");
}

#[test]
fn reconcile_whose_own_read_succeeds_reports_the_observation_available() {
    let (f, _) = world("ob-own-read", &[]);
    running(&f, "s-7", 1, Some(500_000));
    // a record that needs the list read, no poll ever ran
    plant(&f, "s-8", 1, LOST_REC);
    let out = reconcile_at(&f, By::Pilot, 1_300_001).unwrap();
    assert_eq!(observation(&out), (true, None));
    assert_eq!(read_at(&f.dir), Some(1_300_001), "the good read is stamped");
}

#[test]
fn declare_lost_refused_when_its_own_read_succeeds() {
    let (f, _) = world("ob-declare-read", &[]);
    running(&f, "s-7", 1, Some(500_000));
    // no poll ran, yet the list is readable now
    let before = snapshot(&f);
    let e = declare(&f, "s-7", Some(true), 1_300_001).expect_err("the list is readable");
    assert_eq!(e.id(), "observation_available");
    assert_eq!(snapshot(&f), before);
}

// ---- observed apart from declared (pilot requirement) ----

#[test]
fn observed_at_is_the_read_time_never_the_declared_progress() {
    let (f, _) = world("ob-observed-at", &[]);
    running(&f, "s-7", 1, Some(500_000));
    let never = row(&list(&f, 900_000), "s-7");
    assert!(!has(&never, "observed_at"), "never read: absent, not 0");
    assert!(!has(&never, "declared"), "nothing declared: absent");
    good_read(&f, 1_000_000);
    f.put_field("session", "s-7", "doing", "writing the tests");
    f.put_field("session", "s-7", "doing_at", "1900000");
    let r = row(&list(&f, 2_000_000), "s-7");
    assert_eq!(
        cell(&r, "observed_at"),
        "1000000",
        "the read time, not now, not doing_at"
    );
    let Some(declared) = opt(&r, "declared") else {
        panic!("declared: {r:?}")
    };
    assert_eq!(cell(declared, "doing"), "writing the tests");
    assert_eq!(cell(declared, "doing_at"), "1900000");
    assert!(!has(&r, "doing"), "declared words stay under `declared`");
    assert!(!has(declared, "observed_at"));
}

#[test]
fn declared_without_a_time_has_no_time_key() {
    let (f, _) = world("ob-declared", &[]);
    running(&f, "s-7", 1, Some(500_000));
    f.put_field("session", "s-7", "doing", "reading");
    let r = row(&list(&f, 900_000), "s-7");
    let Some(declared) = opt(&r, "declared") else {
        panic!("declared: {r:?}")
    };
    assert_eq!(cell(declared, "doing"), "reading");
    assert!(!has(declared, "doing_at"), "a missing time is absent");
}

// ---- other_actions (RG-216-25) ----

const ORDER: [&str; 5] = [
    "stop",
    "declare_lost",
    "declare_ended",
    "reconcile_now",
    "resume",
];

#[test]
fn five_entries_in_fixed_order_always() {
    let (f, _) = world("oa-five", &[]);
    plant(&f, "s-1", 1, &[("tool_ref", "t"), ("state", "active")]);
    plant(&f, "s-2", 1, LOST_REC);
    plant(&f, "s-3", 1, ENDED);
    plant(&f, "s-4", 1, &[]);
    plant(&f, "s-5", 1, &[("released", "1")]);
    plant_no_attempt(&f, "s-6", RUNNING);
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    assert_eq!(all.len(), 6);
    for r in &all {
        for (unavailable, resume) in [(false, Ok(())), (true, Err("session_lost"))] {
            let Value::List(l) = other_actions(r, unavailable, resume) else {
                panic!("a list")
            };
            let names: Vec<String> = l.iter().map(|a| cell(a, "action")).collect();
            assert_eq!(names, ORDER, "{}", r.id);
            let labels: Vec<String> = l.iter().map(|a| cell(a, "label")).collect();
            assert_eq!(
                labels,
                [
                    "Stop",
                    "Declare lost",
                    "Declare ended",
                    "Reconcile now",
                    "Resume"
                ]
            );
            let reconcile = &l[3];
            assert_eq!(cell(reconcile, "enabled"), "true", "never disabled");
            assert_eq!(cell(reconcile, "reason"), "");
            for a in &l {
                if cell(a, "enabled") == "true" {
                    assert_eq!(cell(a, "reason"), "", "an enabled entry has no reason");
                }
            }
        }
    }
}

#[test]
fn transcript_is_not_an_entry() {
    // DA-20: the set is closed at five; a transcript link is stream C's own.
    let (f, _) = world("oa-transcript", &[]);
    running(&f, "s-7", 1, Some(500_000));
    f.put_field("session", "s-7", "tool_session", "conv-1");
    let r = row(&list(&f, 900_000), "s-7");
    let names: Vec<String> = acts(&r).into_iter().map(|a| a.0).collect();
    assert_eq!(names, ORDER);
    assert!(names.iter().all(|n| !n.contains("transcript")));
}

#[test]
fn running_readable_row() {
    let (f, _) = world("oa-running", &[]);
    running(&f, "s-7", 1, Some(500_000));
    good_read(&f, 1_000_000);
    let r = row(&list(&f, 1_010_000), "s-7");
    assert_eq!(
        acts(&r),
        [
            act("stop", true, ""),
            act("declare_lost", false, "observation_available"),
            act("declare_ended", false, "not_lost"),
            act("reconcile_now", true, ""),
            act("resume", false, "session_live"),
        ]
    );
}

#[test]
fn running_unavailable_row_offers_declare_lost() {
    let (f, _) = world("oa-unavailable", &[]);
    running(&f, "s-7", 1, Some(500_000));
    write_read_at(&f.dir, 1_000_000).unwrap();
    let r = row(&list(&f, 1_300_001), "s-7");
    assert_eq!(
        acts(&r)[..3],
        [
            act("stop", true, ""),
            act("declare_lost", true, ""),
            act("declare_ended", false, "not_lost"),
        ]
    );
}

#[test]
fn lost_row() {
    let (f, _) = world("oa-lost", &[]);
    plant(&f, "s-7", 1, LOST_REC);
    let r = row(&list(&f, 900_000), "s-7");
    assert_eq!(
        acts(&r),
        [
            act("stop", false, "not_running"),
            act("declare_lost", false, "not_running"),
            act("declare_ended", true, ""),
            act("reconcile_now", true, ""),
            act("resume", false, "session_lost"),
        ]
    );
}

#[test]
fn expects_literal_shapes() {
    let (f, _) = world("oa-expects", &[]);
    plant(&f, "s-7", 1, ENDED);
    plant(&f, "s-8", 1, LOST_REC);
    let rev = f.get(C).rev().to_string();
    let out = list(&f, 900_000);
    let expect = |row: &Value, name: &str| -> (String, BTreeMap<String, String>) {
        let a = rows(row, "other_actions")
            .into_iter()
            .find(|a| cell(a, "action") == name)
            .unwrap();
        let Some(Value::Object(e)) = opt(&a, "expects") else {
            panic!("expects: {a:?}")
        };
        let Some(Value::Object(i)) = e.get("input") else {
            panic!("input: {e:?}")
        };
        let flat = i
            .iter()
            .map(|(k, v)| (k.clone(), cell(&object([("v", v.clone())]), "v")));
        (cell(&Value::Object(e.clone()), "action"), flat.collect())
    };
    let map = |kv: &[(&str, &str)]| -> BTreeMap<String, String> {
        kv.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let lost = row(&out, "s-8");
    assert_eq!(
        expect(&lost, "stop"),
        ("agents.session.stop".into(), map(&[("id", "s-8")]))
    );
    assert_eq!(
        expect(&lost, "declare_lost"),
        (
            "agents.session.declare-lost".into(),
            map(&[("id", "s-8"), ("confirm", "true")])
        )
    );
    assert_eq!(
        expect(&lost, "declare_ended"),
        (
            "agents.session.declare-ended".into(),
            map(&[("id", "s-8"), ("confirm", "true")])
        )
    );
    assert_eq!(
        expect(&lost, "reconcile_now"),
        ("agents.reconcile".into(), map(&[("chantier", C)]))
    );
    let ended = row(&out, "s-7");
    assert_eq!(
        expect(&ended, "resume"),
        (
            "agents.chantier.decide".into(),
            map(&[("chantier", C), ("option", "resume"), ("rev", &rev)])
        )
    );
}

#[test]
fn ended_current_in_progress_resume_enabled() {
    let (f, _) = world("oa-ended", &[]);
    plant(&f, "s-7", 1, ENDED);
    let r = row(&list(&f, 900_000), "s-7");
    assert_eq!(
        acts(&r),
        [
            act("stop", false, "not_running"),
            act("declare_lost", false, "not_running"),
            act("declare_ended", false, "not_lost"),
            act("reconcile_now", true, ""),
            act("resume", true, ""),
        ]
    );
}

#[test]
fn item_ended_resume_work_item_final() {
    let (f, _) = world("oa-final", &[]);
    plant(&f, "s-7", 1, ENDED);
    let done = f
        .get(C)
        .finish(anvil_agents::chantier::End::Ended, "pilot", 5);
    f.put(C, &done);
    let r = row(&list(&f, 900_000), "s-7");
    assert_eq!(acts(&r)[4], act("resume", false, "work_item_final"));
}

#[test]
fn orchestrator_session_resume_no_work_item() {
    let (f, _) = world("oa-orch", &[]);
    plant(&f, "s-7", 1, RUNNING);
    f.put_field("session", "s-7", "chantier", "orchestrator-x");
    let r = row(&list(&f, 900_000), "s-7");
    assert_eq!(acts(&r)[4], act("resume", false, "no_work_item"));
}

// ---- the guard is the real decide (DA-10) ----

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    InProgress,
    ToValidate,
    Validated,
    Abandoned,
}

type Rows<'a> = &'a [(&'a [(&'a str, &'a str)], Option<u32>)];

/// `(phase, records, expected)`: `Ok(())` or the closed reason.
fn table<'a>() -> Vec<(Phase, Rows<'a>, Result<(), &'static str>)> {
    vec![
        (
            Phase::InProgress,
            &[(RUNNING, Some(1))],
            Err("session_live"),
        ),
        (Phase::InProgress, &[(ENDED, Some(1))], Ok(())),
        (
            Phase::InProgress,
            &[(LOST_REC, Some(1))],
            Err("session_lost"),
        ),
        (Phase::InProgress, &[(RUNNING, None)], Ok(())),
        // an older attempt holds nothing; a Reserved record is live
        (Phase::InProgress, &[(RUNNING, Some(0))], Ok(())),
        (Phase::InProgress, &[(&[], Some(1))], Err("session_live")),
        // every phase validated: the phase is the reason, live record or not
        (
            Phase::Validated,
            &[(RUNNING, Some(1))],
            Err("phase_not_resumable"),
        ),
        (
            Phase::Validated,
            &[(&[], Some(1))],
            Err("phase_not_resumable"),
        ),
        (
            Phase::InProgress,
            &[(ENDED, Some(1)), (LOST_REC, Some(1))],
            Err("session_lost"),
        ),
        (
            Phase::InProgress,
            &[(ENDED, Some(1)), (RUNNING, Some(1))],
            Err("session_live"),
        ),
        (Phase::ToValidate, &[(RUNNING, Some(1))], Ok(())),
        (
            Phase::ToValidate,
            &[(LOST_REC, Some(1))],
            Err("session_lost"),
        ),
        (
            Phase::Abandoned,
            &[(ENDED, Some(1))],
            Err("work_item_final"),
        ),
    ]
}

/// The reason the real `decide resume` refusal stands for.
fn reason_of(e: &ActionError) -> &'static str {
    match e.id() {
        "session_lost" => "session_lost",
        "chantier_ended" => "work_item_final",
        "phase_transition_refused" if e.message().contains("resume needs every session ended") => {
            "session_live"
        }
        "phase_transition_refused" => "phase_not_resumable",
        other => panic!("an id the guard does not map: {other}"),
    }
}

#[test]
fn resume_enabled_equals_real_decide_resume_accepts() {
    for (n, (phase, records, want)) in table().into_iter().enumerate() {
        let tag = format!("oa-prop-{n}");
        let (f, _) = world(&tag, &[]);
        match phase {
            Phase::InProgress => {}
            Phase::ToValidate => {
                f.hand_over(C, "planner");
            }
            Phase::Validated => {
                let mut c = f.get(C);
                while let Some(i) = c.current() {
                    let role = c.phases[i].roles[0].clone();
                    c = c.submit(&role, "s", 5).unwrap().next;
                    c = c.decide("validate", 6).unwrap().next;
                }
                f.put(C, &c);
            }
            Phase::Abandoned => {
                let rec = f
                    .get(C)
                    .finish(anvil_agents::chantier::End::Abandoned, "pilot", 5);
                f.put(C, &rec);
            }
        }
        for (i, (fields, attempt)) in records.iter().enumerate() {
            let id = format!("s-{i}");
            match attempt {
                Some(a) => plant(&f, &id, *a, fields),
                None => plant_no_attempt(&f, &id, fields),
            }
        }
        let out = list(&f, 900_000);
        let listed = acts(&row(&out, "s-0"))[4].clone();
        let expect = match want {
            Ok(()) => act("resume", true, ""),
            Err(why) => act("resume", false, why),
        };
        assert_eq!(listed, expect, "{phase:?} {records:?}: the session row");
        // the same table row through the real decide
        let real = f.run(DECIDE_N, &[("chantier", C), ("option", "resume")], &[]);
        match (&real, want) {
            (Ok(_), Ok(())) => {}
            (Err(e), Err(why)) => assert_eq!(reason_of(e), why, "{phase:?} {records:?}"),
            (got, want) => panic!("{phase:?} {records:?}: decide {got:?}, guard {want:?}"),
        }
    }
}
