//! ST-149 T-3: `Summary::reviewed`, the summary with each decision's review resolved
//! (RG-149-5, INV-149-1, CASE-149-1, CASE-149-2).

use anvil_core::{Value, conforms};
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::output_schema;
use anvil_diff::summary::{Summary, SummaryDecision};
use anvil_diff::verdict::{Review, State, Unreadable};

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
        analysis: None,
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
    let out = summary().reviewed(&[rejected], &[]);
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
    let out = summary().reviewed(&[review(DEP, State::Accepted, &digest_of(DEP), None)], &[]);
    let d = &decisions(&out)[1];
    assert_eq!(s(d, "review"), Some("accepted"));
    assert!(get(d, "reason").is_none());
}

#[test]
fn a_review_with_an_old_digest_is_stale_not_applied() {
    // CASE-149-2.
    let old = review(API, State::Rejected, "0000000000000000", Some("too wide"));
    let out = summary().reviewed(&[old], &[]);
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
    let out = summary().reviewed(&[gone], &[]);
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
    let out = base.reviewed(&[], &[]);
    for k in ["verdict", "head", "base", "rules", "zones", "zones_lowered"] {
        assert_eq!(get(&out, k), get(&base.to_value(), k), "{k}");
    }
}

// ---- a rejection the new analysis no longer matches (ST-225, docs/contract/ST-118.md)

const V1: Option<&str> = Some("1+extractor-1");
const V2: Option<&str> = Some("1+extractor-2");

/// A summary made by `analysis`, whose decision list is `ds`.
fn made_by(analysis: Option<&str>, ds: Option<Vec<SummaryDecision>>) -> Summary {
    Summary {
        analysis: analysis.map(Into::into),
        decisions: ds,
        ..summary()
    }
}

fn api(id: &str, text: &str) -> SummaryDecision {
    decision(id, Category::PublicApi, text, "src/a.rs")
}

/// The rejection of `API`, given as "New endpoint" at `head` on the summary made by `analysis`.
fn rejection(head: &str, analysis: Option<&str>) -> Review {
    Review {
        head: head.into(),
        summary: "New endpoint".into(),
        analysis: analysis.map(Into::into),
        ..review(API, State::Rejected, &digest_of(API), Some("too wide"))
    }
}

fn stale(v: &Value) -> Vec<Value> {
    match get(v, "stale_reviews") {
        Some(Value::List(l)) => l.clone(),
        None => vec![],
        other => panic!("{other:?}"),
    }
}

fn blocks(v: &Value) -> bool {
    match get(v, "blocks") {
        Some(Value::Bool(b)) => *b,
        None => false,
        other => panic!("{other:?}"),
    }
}

/// Whether the rejection of `API` still blocks in the summary `s`, which it does not match.
fn held(s: &Summary, r: Review) -> bool {
    let out = s.reviewed(&[r], &[]);
    assert_eq!(conforms(&output_schema(), &out), Ok(()));
    let rows = stale(&out);
    assert_eq!(rows.len(), 1);
    blocks(&rows[0])
}

#[test]
fn a_rejection_that_another_analysis_rewords_still_blocks_with_its_own_words() {
    let reworded = made_by(V2, Some(vec![api(API, "Adds an endpoint")]));
    let out = reworded.reviewed(&[rejection(OLD_HEAD, V1)], &[]);
    assert_eq!(s(&decisions(&out)[0], "review"), Some("to_review"));
    let rows = stale(&out);
    assert_eq!(rows.len(), 1);
    assert!(blocks(&rows[0]));
    for (k, want) in [
        ("decision", API),
        ("state", "rejected"),
        ("summary", "New endpoint"),
        ("reason", "too wide"),
        ("head", OLD_HEAD),
        ("digest", digest_of(API).as_str()),
    ] {
        assert_eq!(s(&rows[0], k), Some(want), "{k}");
    }
}

#[test]
fn a_rejection_that_another_analysis_splits_or_drops_still_blocks() {
    let split = vec![
        api("public_api:src/a.rs:one", "Adds one"),
        api("public_api:src/a.rs:two", "Adds two"),
    ];
    assert!(held(&made_by(V2, Some(split)), rejection(OLD_HEAD, V1)));
    assert!(held(&made_by(V2, Some(vec![])), rejection(OLD_HEAD, V1)));
}

#[test]
fn a_rejection_blocks_when_what_changed_cannot_be_told() {
    let other = || Some(vec![api(API, "Adds an endpoint")]);
    // neither side says which analysis made it
    assert!(held(&made_by(None, other()), rejection(OLD_HEAD, None)));
    assert!(held(&made_by(V1, other()), rejection(OLD_HEAD, None)));
    assert!(held(&made_by(None, other()), rejection(OLD_HEAD, V1)));
    // nothing was pushed
    assert!(held(&made_by(V1, other()), rejection(HEAD, V1)));
    // the decisions could not be listed
    assert!(held(&made_by(V1, None), rejection(OLD_HEAD, V1)));
}

#[test]
fn a_push_read_by_the_same_analysis_keeps_the_rule_of_st_27() {
    let pushed = made_by(V1, Some(vec![api(API, "Adds an endpoint")]));
    assert!(!held(&pushed, rejection(OLD_HEAD, V1)));
}

#[test]
fn only_a_rejection_is_held() {
    for state in [State::Accepted, State::ToReview] {
        let r = Review {
            state,
            reason: None,
            ..rejection(OLD_HEAD, V1)
        };
        assert!(!held(&made_by(V2, Some(vec![])), r));
    }
    // it still applies: it blocks as the review of its decision, not apart
    let same = made_by(V2, summary().decisions);
    let out = same.reviewed(&[rejection(OLD_HEAD, V1)], &[]);
    assert_eq!(s(&decisions(&out)[0], "review"), Some("rejected"));
    assert_eq!(stale(&out), vec![]);
}

#[test]
fn a_review_that_cannot_be_read_is_never_no_rejection() {
    let bad = Unreadable {
        decision: API.into(),
        digest: "abcdabcdabcdabcd".into(),
    };
    let gone = review(
        "config:gone.toml",
        State::Accepted,
        "0000000000000000",
        None,
    );
    let out = summary().reviewed(&[gone], &[bad]);
    assert_eq!(conforms(&output_schema(), &out), Ok(()));
    let rows = stale(&out);
    assert_eq!(rows.len(), 2);
    assert_eq!(s(&rows[0], "decision"), Some("config:gone.toml"));
    assert!(!blocks(&rows[0]));
    assert_eq!(s(&rows[1], "decision"), Some(API));
    assert_eq!(s(&rows[1], "state"), Some("unreadable"));
    assert_eq!(s(&rows[1], "digest"), Some("abcdabcdabcdabcd"));
    assert!(blocks(&rows[1]) && get(&rows[1], "head").is_none());
}
