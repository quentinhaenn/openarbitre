//! ST-118 T-5: `prs.merge` through the gate recomputes the summary, reads its decisions and impact.
//! The dispatcher is a spy: `diff.summary` answers the STORED summary, `diff.summarize` the RECOMPUTED one.
//! "wrong case" = the mutation that must fail it; "PIN" = already true with the stubs.

use std::cell::RefCell;

use anvil_core::{ActionDescriptor, Principal, Schema, decode};
use anvil_sqlite::{Options, SqliteStore};

use super::*;
use crate::modules;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

thread_local! {
    static STORED: RefCell<Option<Value>> = const { RefCell::new(None) };
    static FRESH: RefCell<Option<Value>> = const { RefCell::new(None) };
    static CALLS: RefCell<Vec<(String, Value)>> = const { RefCell::new(Vec::new()) };
}

fn spy(a: &ActionDescriptor, input: Value, _: Principal, _: &Modules, _: &SqliteStore) -> Outcome {
    CALLS.with(|c| c.borrow_mut().push((a.name.clone(), input)));
    let slot = match a.name.as_str() {
        "diff.summary" => &STORED,
        "diff.summarize" => &FRESH,
        other => panic!("the gate called {other}"),
    };
    Ok(slot
        .with(|s| s.borrow().clone())
        .expect("an answer was set"))
}

fn summary(extra: &str, verdict: &str, rules: &str) -> Value {
    let json = format!(
        r#"{{"base":"{HEAD}","head":"{HEAD}","rules":[{rules}],"verdict":"{verdict}","zones":[],"zones_lowered":[]{extra}}}"#
    );
    decode(&json).expect("summary json")
}

const PASS: &str = "pass";
const VIOLATED: &str = r#"{"name":"r","state":"violated","violations":1}"#;

fn decision(id: &str, review: Option<&str>) -> String {
    let review = review.map_or(String::new(), |r| format!(r#","review":"{r}""#));
    format!(
        r#"{{"category":"public_api","coverage":"respects","files":["a.rs"],"id":"{id}","locations":[],"risk":"low","summary":"s"{review}}}"#
    )
}

fn rejected(id: &str, reason: &str) -> String {
    let extra = format!(
        r#","reason":{}"#,
        anvil_core::encode(&Value::Str(reason.into()))
    );
    decision(id, Some("rejected")).replace(
        r#","review":"rejected""#,
        &format!(r#","review":"rejected"{extra}"#),
    )
}

/// What the gate hands `prs.merge` when the stored summary says `stored` and the recomputed one `fresh`.
fn gate(stored: Value, fresh: Value, sent: &[(&str, &str)]) -> (Value, Vec<(String, Value)>) {
    STORED.with(|s| *s.borrow_mut() = Some(stored));
    FRESH.with(|s| *s.borrow_mut() = Some(fresh));
    CALLS.with(|c| c.borrow_mut().clear());
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("anvil-st118-gate-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = SqliteStore::open(&dir.join("a.db"), &Options::default()).unwrap();
    let mods = modules::all();
    let catalog = modules::catalog(&mods, |m| m == "diff" || m == "prs").unwrap();
    let run = Run {
        catalog: &catalog,
        modules: &mods,
        store: &store,
        call: spy,
    };
    let mut input: Vec<(String, Value)> = vec![
        ("locator".into(), Value::Str("a/b#1".into())),
        ("head".into(), Value::Str(HEAD.into())),
    ];
    input.extend(
        sent.iter()
            .map(|(k, v)| (k.to_string(), Value::Str((*v).into()))),
    );
    let out = with_decision(&run, Value::Object(input.into_iter().collect()));
    (out, CALLS.with(|c| c.borrow().clone()))
}

fn state(v: &Value) -> Option<&str> {
    text(v, "decision_state")
}

#[test]
fn merge_recomputes_the_summary() {
    // wrong case: trust the stored summary (call `diff.summary`); the stored pass would win
    let stored = summary("", PASS, "");
    let fresh = summary("", "fail", VIOLATED);
    let (out, calls) = gate(stored, fresh, &[("decision_state", "pass")]);
    assert_eq!(state(&out), Some("fail"));
    assert_eq!(text(&out, "decision_rules"), Some("r"));
    let names: Vec<&str> = calls.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["diff.summarize"]);
    assert_eq!(text(&calls[0].1, "pr"), Some("a/b#1"));
    assert_eq!(text(&calls[0].1, "head"), Some(HEAD));
}

#[test]
fn a_recomputed_pass_beats_a_stored_fail() {
    // wrong case: the stored summary decides in either direction
    let stored = summary("", "fail", VIOLATED);
    let fresh = summary("", PASS, "");
    let (out, _) = gate(stored, fresh, &[]);
    assert_eq!(state(&out), Some("pass"));
}

#[test]
fn merge_reads_decisions_and_impact() {
    // wrong case: the impact never reaches the input, or a client value survives
    let impact = r#","impact":{"tests":["rust:fx::b::runs"],"untouched_callers":[{"file":"b.rs","symbol":"rust:fx::b::run"},{"file":"c.rs","symbol":"rust:fx::c::go"}]}"#;
    let decisions = format!(r#","decisions":[{}]"#, decision("public_api:f", None));
    let fresh = summary(&format!("{decisions}{impact}"), PASS, "");
    let (out, _) = gate(
        summary("", PASS, ""),
        fresh,
        &[("decision_impact", "untouched_callers=9 tests=9")],
    );
    assert_eq!(state(&out), Some("pass"));
    assert_eq!(
        text(&out, "decision_impact"),
        Some("untouched_callers=2 tests=1")
    );
}

#[test]
fn no_impact_leaves_no_client_value() {
    // wrong case: a client-sent `decision_impact` is kept when the summary has none
    let (out, _) = gate(
        summary("", PASS, ""),
        summary("", PASS, ""),
        &[("decision_impact", "untouched_callers=9 tests=9")],
    );
    assert_eq!(text(&out, "decision_impact"), None);
}

#[test]
fn rejected_decision_fails_the_merge() {
    // wrong case: decisions are read but `review` is ignored
    let ds = format!(
        r#","decisions":[{},{},{}]"#,
        decision("public_api:ok", Some("accepted")),
        decision("public_api:f", Some("rejected")),
        decision("config:c", Some("to_review"))
    );
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("fail"));
    assert_eq!(text(&out, "decision_rules"), Some("decision public_api:f"));
}

#[test]
fn rejected_decision_and_violated_rule_are_both_named() {
    // wrong case: the decision replaces the rules, or the other way round
    let ds = format!(
        r#","decisions":[{}]"#,
        decision("public_api:f", Some("rejected"))
    );
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, "fail", VIOLATED), &[]);
    assert_eq!(state(&out), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("r\ndecision public_api:f")
    );
}

#[test]
fn undecided_or_failed_decisions_do_not_fail_the_merge() {
    // PIN: decisions inform; only a rejected one fails (an error key and a missing review are not rejections)
    let ds = format!(r#","decisions":[{}]"#, decision("public_api:f", None));
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("pass"));
    let err = r#","decisions_error":"change_too_large""#;
    let (out, _) = gate(summary("", PASS, ""), summary(err, PASS, ""), &[]);
    assert_eq!(state(&out), Some("pass"));
}

#[test]
fn an_unknown_review_is_unreadable() {
    // wrong case: an unknown review word passes (fail closed, like an unknown rule state)
    let ds = format!(
        r#","decisions":[{}]"#,
        decision("public_api:f", Some("maybe"))
    );
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("unreadable"));
}

#[test]
fn the_merge_input_lists_decision_impact() {
    // wrong case: the key is absent from the schema, so the dispatcher refuses it, or it is required
    let mods = modules::all();
    let catalog = modules::catalog(&mods, |m| m == "prs").unwrap();
    let merge = catalog
        .actions()
        .iter()
        .find(|a| a.name == "prs.merge")
        .expect("prs.merge");
    let Schema::Object(props) = &merge.input else {
        panic!("the input is an object");
    };
    let p = props.iter().find(|p| p.name == "decision_impact");
    assert!(p.is_some_and(|p| !p.required));
}

#[test]
fn failed_extraction_passes_with_a_visible_warning() {
    // Pilot (2026-12-09): decision-diff reduces the review surface, it does not review. When the
    // decisions could not be extracted, the merge passes and says so: the pilot reviews the full diff.
    // wrong case: the error blocks the merge, or passes silently, or a client-sent warning survives.
    let err = r#","decisions_error":"change_too_large""#;
    let (out, _) = gate(
        summary("", PASS, ""),
        summary(err, PASS, ""),
        &[("decision_warning", "forged")],
    );
    assert_eq!(state(&out), Some("pass"));
    assert_eq!(
        text(&out, "decision_warning"),
        Some("decisions not extracted (change_too_large): review the full diff")
    );
    let (out, _) = gate(
        summary("", PASS, ""),
        summary("", PASS, ""),
        &[("decision_warning", "forged")],
    );
    assert_eq!(text(&out, "decision_warning"), None);
}

#[test]
fn a_rejected_decision_names_its_reason() {
    // ST-149 T-4: `decision <id>: <reason>`. Wrong case: the reason is dropped.
    let ds = format!(r#","decisions":[{}]"#, rejected("public_api:f", "too wide"));
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision public_api:f: too wide")
    );
}

#[test]
fn an_empty_reason_names_only_the_id() {
    let ds = format!(r#","decisions":[{}]"#, rejected("public_api:f", ""));
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("fail"));
    assert_eq!(text(&out, "decision_rules"), Some("decision public_api:f"));
}

#[test]
fn a_reason_cannot_add_a_rule_line() {
    // The rules are newline-joined: a line break in a reason would forge a second rule.
    let ds = format!(r#","decisions":[{}]"#, rejected("public_api:f", "a\nb"));
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision public_api:f: a b")
    );
}

#[test]
fn a_reason_on_an_accepted_decision_is_not_a_rule() {
    let accepted = decision("public_api:f", Some("accepted")).replace(
        r#","review":"accepted""#,
        r#","review":"accepted","reason":"fine""#,
    );
    let ds = format!(r#","decisions":[{accepted}]"#);
    let (out, _) = gate(summary("", PASS, ""), summary(&ds, PASS, ""), &[]);
    assert_eq!(state(&out), Some("pass"));
    assert_eq!(text(&out, "decision_rules"), None);
}

#[test]
fn a_rejection_from_an_earlier_analysis_fails_the_merge() {
    // ST-225: wrong case: only the reviews that match a decision are read.
    let row = |extra: &str| {
        format!(
            r#","decisions":[],"stale_reviews":[{{"decision":"d1","digest":"0","state":"rejected"{extra}}}]"#
        )
    };
    let of = |extra: &str| {
        let s = summary(&row(extra), PASS, "");
        gate(s.clone(), s, &[]).0
    };
    let out = of(r#","blocks":true,"head":"h","reason":"too\nwide""#);
    assert_eq!(text(&out, "decision_state"), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision d1, refused before this analysis: too wide")
    );
    let out = of(r#","blocks":true,"head":"h""#);
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision d1, refused before this analysis")
    );
    let out = of(r#","blocks":false,"head":"h""#);
    assert_eq!(text(&out, "decision_state"), Some("pass"));
    let out = of(r#","head":"h","reason":"too wide""#);
    assert_eq!(text(&out, "decision_state"), Some("pass"));
    let out = of(r#","blocks":"yes","head":"h""#);
    assert_eq!(text(&out, "decision_state"), Some("unreadable"));
}

#[test]
fn a_recorded_review_that_cannot_be_read_fails_the_merge() {
    let s = summary(
        r#","decisions":[],"stale_reviews":[{"blocks":true,"decision":"d1","digest":"0","state":"unreadable"}]"#,
        PASS,
        "",
    );
    let out = gate(s.clone(), s, &[]).0;
    assert_eq!(text(&out, "decision_state"), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision d1: its recorded review cannot be read")
    );
    let s = summary(r#","decisions":[],"stale_reviews":"none""#, PASS, "");
    let out = gate(s.clone(), s, &[]).0;
    assert_eq!(text(&out, "decision_state"), Some("unreadable"));
}
