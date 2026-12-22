//! ST-216 T-8 (RG-216-6, 10 wiring, 22 report): a driver's refusal is stored on the work item as
//! `launch_refused_*` fields, never by a hand launch; served by `show` and `list` while valid.
//! `null` is an absent key (the output has no null). Red until phase 7.

use anvil_agents::launcher::Mode;

use super::*;

const KEY: &str = "st-9";

fn stored(f: &Fx, k: &str) -> String {
    f.field("chantier", KEY, &format!("launch_refused_{k}"))
}

/// The post-decision driver once more, on the work item as stored.
fn drive(f: &Fx) -> Value {
    let (next, mut out) = (f.get(KEY), object([]));
    let ctx = f.ctx(None);
    block_on(f.agents.launch_next(&ctx, KEY, &f.root(), &next, &mut out)).unwrap();
    out
}

/// `launch_refused` of `show`, `None` when the key is absent.
fn served(f: &Fx) -> Option<std::collections::BTreeMap<String, Value>> {
    match f.run(SHOW, &[("chantier", KEY)], &[]).unwrap() {
        Value::Object(o) => match o.get("launch_refused") {
            Some(Value::Object(m)) => Some(m.clone()),
            Some(other) => panic!("an object or nothing: {other:?}"),
            None => None,
        },
        other => panic!("{other:?}"),
    }
}

fn int(m: &std::collections::BTreeMap<String, Value>, k: &str) -> i64 {
    match m.get(k) {
        Some(Value::Int(n)) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

fn word(m: &std::collections::BTreeMap<String, Value>, k: &str) -> String {
    match m.get(k) {
        Some(Value::Str(s)) => s.clone(),
        other => panic!("{k}: {other:?}"),
    }
}

/// `st-9` with its sheet validated while the tool refuses: the driver stores `launch_refused`.
fn refused_by_tool(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sim.set_mode(Mode::Refuse("no".into()));
    let out = f.validated(STD_X, "full");
    assert_eq!(txt(&out, "launch_refused"), "launch_refused", "{out:?}");
    f
}

/// The stored fields of `st-9` as the driver writes them, for a test that serves them.
fn plant(f: &Fx, id: &str, attempt: u32, tries: u32, not_before: &str, cause: &str) {
    for (k, v) in [
        ("id", id.to_string()),
        ("message", "st-9 is after st-8 (open)".into()),
        ("at", "5000".into()),
        ("attempt", attempt.to_string()),
        ("tries", tries.to_string()),
        ("not_before", not_before.into()),
        ("cause", cause.into()),
    ] {
        f.put_field("chantier", KEY, &format!("launch_refused_{k}"), &v);
    }
}

#[test]
fn refused_driver_launch_leaves_rev_and_history_unchanged() {
    let f = fx_builtin("rf-rev");
    f.sim.set_mode(Mode::Refuse("no".into()));
    let out = f.validated(STD_X, "full");
    assert_eq!(txt(&out, "launch_refused"), "launch_refused", "{out:?}");
    let rec = f.get(KEY);
    assert_eq!(rec.rev() as i64, int_of(&out, "rev"), "the decision's rev");
    assert_eq!(stored(&f, "id"), "launch_refused");
    assert_eq!(stored(&f, "message"), txt(&out, "launch_refused_message"));
    assert_eq!(stored(&f, "attempt"), rec.attempt().to_string());
    assert_eq!(stored(&f, "tries"), "1");
    // a second refusal rewrites the fields and nothing else
    let before = rec.fields();
    drive(&f);
    assert_eq!(stored(&f, "tries"), "2");
    assert_eq!(f.get(KEY).fields(), before);
}

fn int_of(v: &Value, k: &str) -> i64 {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Int(n)) => *n,
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn transient_cap_stores_tries_1_not_before_at_plus_10000() {
    // scenario 11: N_SESSIONS = 1 and one running session holds the cap
    let f = fx_builtin("rf-cap");
    f.sheeted(STD_X);
    let kv = object([("n_sessions", Value::Int(1))]);
    f.run_as(None, "agents.settings.session-limit", kv).unwrap();
    f.keyed("r-1", KEY, "planner", "sheet", 1);
    f.put_field("session", "r-1", "state", "active");
    let d = [("sheet_digest", DIGEST), ("cycle", "full"), ("size", "S")];
    let out = f.validate_sheet(&d).unwrap();
    assert_eq!(txt(&out, "launch_refused"), "session_cap_reached");
    assert_eq!(stored(&f, "id"), "session_cap_reached");
    assert_eq!(stored(&f, "tries"), "1");
    let at: u64 = stored(&f, "at").parse().expect("the time of the refusal");
    assert_eq!(stored(&f, "not_before"), (at + 10_000).to_string());
    assert_eq!(f.sim.launched().len(), 0);
}

#[test]
fn terminal_escalation_exhausted_stored_without_not_before() {
    let f = fx_builtin("rf-exhausted");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    f.fail(4, 5);
    drive(&f);
    assert_eq!(stored(&f, "id"), "escalation_exhausted");
    assert_eq!(stored(&f, "tries"), "1");
    assert_eq!(stored(&f, "not_before"), "");
    assert_eq!(stored(&f, "attempt"), f.get(KEY).attempt().to_string());
    let shown = served(&f).expect("valid: no record holds the attempt");
    assert_eq!(word(&shown, "class"), "terminal");
    assert!(!shown.contains_key("not_before"));
}

#[test]
fn launch_refused_is_null_when_attempt_moved_or_a_record_holds_it() {
    // a record of the current attempt holds it
    let f = refused_by_tool("rf-held");
    assert!(served(&f).is_some(), "stored for the current attempt");
    f.sim.set_mode(Mode::Accept);
    f.keyed("h-1", KEY, "devil-advocate", "da", 1);
    f.put_field(
        "session",
        "h-1",
        "attempt",
        &f.get(KEY).attempt().to_string(),
    );
    assert_eq!(served(&f), None);
    assert_eq!(stored(&f, "id"), "launch_refused", "nothing was cleared");
    // a new attempt
    let f = refused_by_tool("rf-moved");
    assert!(served(&f).is_some());
    let mut rec = f.get(KEY);
    rec.history.push(entry("resumed", "da", "pilot"));
    f.put(KEY, &rec);
    assert_eq!(served(&f), None);
    assert_eq!(stored(&f, "id"), "launch_refused", "nothing was cleared");
}

#[test]
fn same_id_tries_increment_other_id_resets() {
    let f = refused_by_tool("rf-tries");
    drive(&f);
    drive(&f);
    assert_eq!(stored(&f, "tries"), "3");
    f.sim.set_mode(Mode::Untrusted);
    drive(&f);
    assert_eq!(stored(&f, "id"), "repo_not_trusted");
    assert_eq!(stored(&f, "tries"), "1");
    assert_eq!(stored(&f, "not_before"), "", "terminal");
    f.sim.set_mode(Mode::Refuse("no".into()));
    drive(&f);
    assert_eq!(stored(&f, "id"), "launch_refused");
    assert_eq!(stored(&f, "tries"), "1");
}

#[test]
fn hand_launch_does_not_store() {
    let f = fx_builtin("rf-hand");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    f.fail(4, 5);
    let e = f.launch_as(None, "codeur").expect_err("exhausted");
    assert_eq!(e.id(), "escalation_exhausted");
    assert_eq!(stored(&f, "id"), "");
    assert_eq!(served(&f), None);
}

#[test]
fn stored_cause_is_served() {
    let f = fx_builtin("rf-served");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    let attempt = f.get(KEY).attempt();
    plant(&f, "story_blocked", attempt, 2, "", "prerequisite_open");
    let m = served(&f).expect("valid");
    assert_eq!(word(&m, "id"), "story_blocked");
    assert_eq!(word(&m, "class"), "terminal");
    assert_eq!(word(&m, "message"), "st-9 is after st-8 (open)");
    assert_eq!(word(&m, "cause"), "prerequisite_open");
    assert_eq!(
        (int(&m, "at"), int(&m, "attempt"), int(&m, "tries")),
        (5000, i64::from(attempt), 2)
    );
    assert!(!m.contains_key("not_before"), "terminal: omitted");
    // the list row carries the same object
    let Value::Object(o) = f.run(LIST, &[], &[]).unwrap() else {
        panic!("an object")
    };
    let Some(Value::List(rows)) = o.get("chantiers") else {
        panic!("rows")
    };
    let Some(Value::Object(row)) = rows.iter().find(|r| txt(r, "chantier") == KEY) else {
        panic!("the row")
    };
    assert_eq!(row.get("launch_refused"), Some(&Value::Object(m)));
    // a transient one with no cause: `not_before` shown, `cause` omitted
    plant(&f, "copy_failed", attempt, 3, "45000", "");
    let m = served(&f).expect("valid");
    assert_eq!(word(&m, "class"), "transient");
    assert_eq!(int(&m, "not_before"), 45_000);
    assert!(!m.contains_key("cause"));
}

#[test]
fn stored_session_lost_is_null_once_the_lost_record_is_ended() {
    // DA-1: valid only while a non-released record of the item is `Lost`
    let f = fx_builtin("rf-lost");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    let mut rec = f.get(KEY);
    rec.history.push(entry("resumed", "code", "pilot"));
    f.put(KEY, &rec);
    let attempt = f.get(KEY).attempt();
    plant(&f, "session_lost", attempt, 1, "", "");
    // a lost record of an older attempt, no reference
    f.keyed("s-7", KEY, "codeur", "code", 1);
    f.put_field("session", "s-7", "tool_ref", "");
    f.put_field("session", "s-7", "lost", "1");
    f.put_field("session", "s-7", "attempt", &(attempt - 1).to_string());
    assert!(served(&f).is_some(), "the lost record still counts");
    // the pilot declared it ended
    f.put_field("session", "s-7", "ended_by_pilot", "1");
    assert_eq!(served(&f), None);
    assert_eq!(stored(&f, "id"), "session_lost", "no write cleared it");
}

// CTDD: ST-217 "Rows PR B adds": a refusal with every optional field is an answer callers can read
#[test]
fn a_stored_refusal_is_declared_by_show_and_list() {
    let f = fx_builtin("rf-declared");
    f.coded(GEN_X, true, true, &ROOT_FILES);
    let attempt = f.get(KEY).attempt();
    plant(&f, "session_cap_reached", attempt, 3, "45000", "why");
    f.put_field("chantier", KEY, "launch_refused_after", "st-8");
    // `run` checks both answers against their declared output
    let m = served(&f).expect("served by show");
    let mut keys: Vec<&str> = m.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "after",
            "at",
            "attempt",
            "cause",
            "class",
            "id",
            "message",
            "not_before",
            "tries"
        ]
    );
    let Value::Object(o) = f.run(LIST, &[], &[]).expect("list") else {
        panic!("an object")
    };
    let Some(Value::List(rows)) = o.get("chantiers") else {
        panic!("rows")
    };
    let row = rows.iter().find(|r| txt(r, "chantier") == KEY);
    let Some(Value::Object(row)) = row else {
        panic!("the row")
    };
    assert_eq!(row.get("launch_refused"), Some(&Value::Object(m)));
}
