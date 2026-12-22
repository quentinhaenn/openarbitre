//! ST-149 T-3: `Summary::reviewed`, the summary with each decision's review resolved
//! (RG-149-5, INV-149-1, CASE-149-1, CASE-149-2).

use anvil_core::Value;
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::{Summary, SummaryDecision};
use anvil_diff::verdict::{Review, State};

const HEAD: &str = "2222222222222222222222222222222222222222";
const OLD_HEAD: &str = "3333333333333333333333333333333333333333";
const BASE: &str = "1111111111111111111111111111111111111111";
const API: &str = "public_api:src/a.rs";
const DEP: &str = "dependency:Cargo.toml:serde";

fn decision(id: &str, category: Category, summary: &str, file: &str) -> SummaryDecision {
    SummaryDecision {
        id: id.into(),
        category,
        summary: summary.into(),
        files: vec![file.into()],
        locations: vec![(file.into(), 1)],
        risk: Risk::High,
        coverage: Coverage::Violates,
    }
}

fn summary() -> Summary {
    Summary {
        head: HEAD.into(),
        base: BASE.into(),
        rules: vec![],
        zones: vec![],
        zones_lowered: vec![],
        decisions: Some(vec![
            decision(API, Category::PublicApi, "New endpoint", "src/a.rs"),
            decision(
                DEP,
                Category::Dependency,
                "adds dependency \"serde\" to Cargo.toml",
                "Cargo.toml",
            ),
        ]),
        decisions_error: None,
        impact: None,
        base_refused: Some(false),
        analysis: None,
    }
}

fn review(decision: &str, state: State, digest: &str, reason: Option<&str>) -> Review {
    Review {
        decision: decision.into(),
        state,
        reason: reason.map(String::from),
        head: OLD_HEAD.into(),
        digest: digest.into(),
        summary: "s".into(),
        at: 7,
    }
}

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(k),
        _ => None,
    }
}

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    match get(v, k) {
        Some(Value::Str(x)) => Some(x),
        _ => None,
    }
}

fn decisions(v: &Value) -> &Vec<Value> {
    match get(v, "decisions") {
        Some(Value::List(l)) => l,
        other => panic!("decisions: {other:?}"),
    }
}

fn digest_of(id: &str) -> String {
    let all = summary();
    let d = all.decisions.unwrap();
    d.iter().find(|d| d.id == id).unwrap().digest()
}

#[test]
fn each_decision_carries_its_digest_and_its_review() {
    let rejected = review(API, State::Rejected, &digest_of(API), Some("too wide"));
    let out = summary().reviewed(&[rejected]);
    let ds = decisions(&out);
    assert_eq!(s(&ds[0], "id"), Some(API));
    assert_eq!(s(&ds[0], "digest"), Some(digest_of(API).as_str()));
    assert_eq!(s(&ds[0], "review"), Some("rejected"));
    assert_eq!(s(&ds[0], "reason"), Some("too wide"));
    assert_eq!(s(&ds[0], "reviewed_head"), Some(OLD_HEAD));
    assert_eq!(s(&ds[1], "id"), Some(DEP));
    assert_eq!(s(&ds[1], "digest"), Some(digest_of(DEP).as_str()));
    assert_eq!(s(&ds[1], "review"), Some("to_review"));
    assert!(get(&ds[1], "reason").is_none() && get(&ds[1], "reviewed_head").is_none());
    assert!(get(&out, "stale_reviews").is_none());
}

#[test]
fn an_accepted_review_has_no_reason() {
    let out = summary().reviewed(&[review(DEP, State::Accepted, &digest_of(DEP), None)]);
    let d = &decisions(&out)[1];
    assert_eq!(s(d, "review"), Some("accepted"));
    assert!(get(d, "reason").is_none());
}

#[test]
fn a_review_with_an_old_digest_is_stale_not_applied() {
    // CASE-149-2.
    let old = review(API, State::Rejected, "0000000000000000", Some("too wide"));
    let out = summary().reviewed(&[old]);
    assert_eq!(s(&decisions(&out)[0], "review"), Some("to_review"));
    let Some(Value::List(stale)) = get(&out, "stale_reviews") else {
        panic!("stale_reviews")
    };
    assert_eq!(stale.len(), 1);
    assert_eq!(s(&stale[0], "decision"), Some(API));
    assert_eq!(s(&stale[0], "digest"), Some("0000000000000000"));
    assert_eq!(s(&stale[0], "state"), Some("rejected"));
}

#[test]
fn a_review_of_a_removed_decision_is_listed_apart() {
    let gone = review(
        "config:gone.toml",
        State::Accepted,
        "abcdabcdabcdabcd",
        None,
    );
    let out = summary().reviewed(&[gone]);
    let Some(Value::List(stale)) = get(&out, "stale_reviews") else {
        panic!("stale_reviews")
    };
    assert_eq!(s(&stale[0], "decision"), Some("config:gone.toml"));
    assert!(
        decisions(&out)
            .iter()
            .all(|d| s(d, "review") == Some("to_review"))
    );
}

#[test]
fn the_rest_of_the_summary_is_unchanged() {
    let base = summary();
    let out = base.reviewed(&[]);
    for k in ["verdict", "head", "base", "rules", "zones", "zones_lowered"] {
        assert_eq!(get(&out, k), get(&base.to_value(), k), "{k}");
    }
}
