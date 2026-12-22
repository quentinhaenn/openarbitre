//! The review record and `resolve` (ST-27 RG-ST27-1 to 3, cases 1 to 5, 18 to 30, 34 to 36).

use anvil_diff::verdict::{Review, State, key, parse_key, prefix, resolve, valid_reason};
use proptest::prelude::*;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const D1: &str = "dependency:Cargo.toml:serde";
const D2: &str = "public_api:src/lib.rs";
const D3: &str = "module:rust:app::x";
const S1: &str = "adds dependency \"serde\" to Cargo.toml";
const S2: &str = "changes the public API of src/lib.rs: adds 1, removes 0, changes 0";

fn review(decision: &str, state: State, digest: &str, summary: &str, head: &str) -> Review {
    Review {
        decision: decision.into(),
        state,
        reason: None,
        head: head.into(),
        digest: digest.into(),
        summary: summary.into(),
        at: 7,
        analysis: None,
    }
}

fn id(decision: &str) -> String {
    key("acme/app#7", decision)
}

#[test]
fn case_1_accepted_body_is_canonical() {
    let r = review(D1, State::Accepted, "1:ab", S1, A);
    assert_eq!(
        String::from_utf8(r.to_body()).unwrap(),
        format!(
            r#"{{"at":7,"digest":"1:ab","head":"{A}","state":"accepted","summary":"adds dependency \"serde\" to Cargo.toml"}}"#
        )
    );
}

#[test]
fn case_2_rejected_carries_reason() {
    let mut r = review(D2, State::Rejected, "1:cd", S2, A);
    r.reason = Some("breaks the contract".into());
    let body = String::from_utf8(r.to_body()).unwrap();
    assert!(body.contains(r#""reason":"breaks the contract""#));
    assert!(body.contains(r#""state":"rejected""#));
}

#[test]
fn case_5_reset_has_no_reason_key_and_a_reason_is_refused() {
    let r = review(D1, State::ToReview, "1:ab", S1, A);
    assert!(!String::from_utf8(r.to_body()).unwrap().contains("reason"));
    let body = format!(
        r#"{{"at":7,"digest":"1:ab","head":"{A}","reason":"x","state":"to_review","summary":"s"}}"#
    );
    assert_eq!(Review::from_body(&id(D1), body.as_bytes()), None);
}

#[test]
fn round_trip_both_ways_with_awkward_ids() {
    for d in [D1, D2, D3, "config:.github/workflows/ci.yml#x"] {
        let mut r = review(d, State::Rejected, "1:ab", "s \u{e9} \"q\"", A);
        r.reason = Some("why".into());
        let key = id(d);
        let back = Review::from_body(&key, &r.to_body()).unwrap();
        assert_eq!(back, r);
        assert_eq!(back.to_body(), r.to_body());
    }
}

#[test]
fn case_18_reason_boundary() {
    assert!(valid_reason(&"x".repeat(200)));
    assert!(!valid_reason(&"x".repeat(201)));
    assert!(valid_reason(&"\u{e9}".repeat(200)));
}

#[test]
fn case_19_reason_control_and_empty() {
    assert!(!valid_reason("a\u{7}b"));
    assert!(!valid_reason("a\u{7f}b"));
    assert!(!valid_reason("a\nb"));
    assert!(!valid_reason(""));
    assert!(valid_reason(" padded "));
}

#[test]
fn case_21_key_is_lower_cased_and_decision_verbatim() {
    assert_eq!(
        key("Acme/App#7", "config:.github/ci.yml#x"),
        "acme/app#7/config:.github/ci.yml#x"
    );
    assert_eq!(
        parse_key("acme/app#7/config:.github/ci.yml#x"),
        Some(("acme/app#7", "config:.github/ci.yml#x"))
    );
}

#[test]
fn case_23_prefix_keeps_the_trailing_slash() {
    assert_eq!(prefix("Acme/App#1"), "acme/app#1/");
    assert!(!key("acme/app#12", D1).starts_with(&prefix("acme/app#1")));
    assert!(key("acme/app#1", D1).starts_with(&prefix("acme/app#1")));
}

#[test]
fn parse_key_refuses_ids_without_a_decision_part() {
    for bad in [
        "acme/app#7",
        "acme/app#7/",
        "acme/app#07/x",
        "acme/app#/x",
        "acme/app#7x/y",
        "acmeapp#7/x",
        "/app#7/x",
        "acme/#7/x",
        "x",
    ] {
        assert_eq!(parse_key(bad), None, "{bad}");
    }
}

fn good() -> String {
    format!(r#"{{"at":7,"digest":"1:ab","head":"{A}","state":"accepted","summary":"s"}}"#)
}

#[test]
fn case_30_from_body_rejects_each_damage() {
    let k = id(D1);
    assert!(Review::from_body(&k, good().as_bytes()).is_some());
    let h39 = &A[..39];
    let h41 = format!("{A}a");
    let upper = A.to_uppercase();
    let damaged = [
        r#"{"state":"ok"}"#.to_string(),
        good().replace(r#""at":7,"#, ""),
        good().replace(r#""digest":"1:ab","#, ""),
        good().replace(r#""summary":"s""#, r#""summary":"s","extra":"x""#),
        good().replace("accepted", "maybe"),
        good().replace(A, h39),
        good().replace(A, &h41),
        good().replace(A, &upper),
        good().replace(r#""at":7"#, r#""at":-1"#),
        good().replace(r#""at":7"#, r#""at":"7""#),
        good().replace(r#""state""#, r#""reason":"","state""#),
        good().replace(
            r#""state""#,
            &format!(r#""reason":"{}","state""#, "x".repeat(201)),
        ),
        "[]".to_string(),
        "not json".to_string(),
    ];
    for body in &damaged {
        assert_eq!(Review::from_body(&k, body.as_bytes()), None, "{body}");
    }
    assert_eq!(Review::from_body("acme/app#7", good().as_bytes()), None);
    assert_eq!(Review::from_body(&k, &[0xff, 0xfe]), None);
}

fn fixture() -> Vec<Review> {
    let mut r2 = review(D2, State::Rejected, "d2", S2, A);
    r2.reason = Some("breaks the contract".into());
    vec![review(D1, State::Accepted, "d1", S1, A), r2]
}

fn states(r: &anvil_diff::verdict::Resolved) -> Vec<(&str, State)> {
    r.decisions
        .iter()
        .map(|j| (j.decision.as_str(), j.state))
        .collect()
}

const HEAD_A: [(&str, &str, &str); 3] = [
    (D1, "d1", S1),
    (D2, "d2", S2),
    (D3, "d3", "creates module rust:app::x"),
];

#[test]
fn case_24_judged_and_unjudged() {
    let r = resolve(&HEAD_A, &fixture());
    assert_eq!(
        states(&r),
        [
            (D1, State::Accepted),
            (D2, State::Rejected),
            (D3, State::ToReview)
        ]
    );
    assert_eq!(
        r.decisions[1].reason.as_deref(),
        Some("breaks the contract")
    );
    assert_eq!(r.decisions[0].reviewed_head.as_deref(), Some(A));
    assert_eq!(r.decisions[2].reviewed_head, None);
    assert_eq!(r.decisions[2].summary, "creates module rust:app::x");
    assert!(r.stale.is_empty());
}

#[test]
fn case_26_changed_digest_makes_to_review_and_stale() {
    let head_c = [(D1, "d1", S1), (D2, "d2-new", "changes ...: adds 2")];
    let r = resolve(&head_c, &fixture());
    assert_eq!(states(&r), [(D1, State::Accepted), (D2, State::ToReview)]);
    assert_eq!(r.decisions[1].reason, None);
    assert_eq!(r.stale.len(), 1);
    assert_eq!(r.stale[0].decision, D2);
    assert_eq!(r.stale[0].state, State::Rejected);
    assert_eq!(r.stale[0].summary, S2);
    assert_eq!(r.stale[0].head, A);
}

#[test]
fn case_27_removed_decision_is_stale() {
    let r = resolve(&[(D2, "d2", S2)], &fixture());
    assert_eq!(r.stale.len(), 1);
    assert_eq!(r.stale[0].decision, D1);
}

#[test]
fn case_28_comes_back() {
    let gone = resolve(&[], &fixture());
    assert_eq!(gone.stale.len(), 2);
    let back = resolve(&[(D1, "d1", S1)], &fixture());
    assert_eq!(states(&back), [(D1, State::Accepted)]);
    assert_eq!(back.stale.len(), 1);
    assert_eq!(back.stale[0].decision, D2);
}

#[test]
fn case_29_stale_sorted_by_id_all_states() {
    let reviews = vec![
        review("b", State::Rejected, "x", "s", C),
        review("c", State::ToReview, "x", "s", C),
        review("a", State::Accepted, "x", "s", C),
    ];
    let r = resolve(&[], &reviews);
    let ids: Vec<_> = r.stale.iter().map(|s| s.decision.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert_eq!(r.stale[2].state, State::ToReview);
}

#[test]
fn case_35_digest_not_summary_decides() {
    let r = resolve(&[(D1, "d1-bumped", S1)], &fixture());
    assert_eq!(states(&r), [(D1, State::ToReview)]);
    assert_eq!(r.stale.iter().filter(|s| s.decision == D1).count(), 1);
}

#[test]
fn case_36_summary_change_alone_keeps_the_review() {
    let r = resolve(
        &[(D1, "d1", "adds dependency \"serde\" (reworded)")],
        &fixture(),
    );
    assert_eq!(states(&r), [(D1, State::Accepted)]);
    assert!(r.stale.iter().all(|s| s.decision != D1));
}

#[test]
fn same_digest_other_id_does_not_apply() {
    let r = resolve(&[("other", "d1", S1)], &fixture());
    assert_eq!(states(&r), [("other", State::ToReview)]);
    assert_eq!(r.stale.len(), 2);
}

#[test]
fn a_to_review_verdict_applies_like_any_other() {
    let reviews = vec![review(D1, State::ToReview, "d1", S1, A)];
    let r = resolve(&[(D1, "d1", S1)], &reviews);
    assert_eq!(r.decisions[0].reviewed_head.as_deref(), Some(A));
    assert!(r.stale.is_empty());
}

fn state_of(n: u8) -> State {
    [State::Accepted, State::Rejected, State::ToReview][usize::from(n % 3)]
}

proptest! {
    #[test]
    fn case_34_nothing_is_dropped_and_stale_is_sorted(
        decisions in proptest::collection::btree_map("[a-c/#:]{1,3}", "[0-2]", 0..6),
        reviews in proptest::collection::vec(("[a-c/#:]{1,3}", "[0-2]", 0u8..3), 0..8),
    ) {
        let ds: Vec<(&str, &str, &str)> =
            decisions.iter().map(|(i, d)| (i.as_str(), d.as_str(), "s")).collect();
        let rs: Vec<Review> = reviews
            .iter()
            .map(|(i, d, s)| review(i, state_of(*s), d, "s", A))
            .collect();
        let out = resolve(&ds, &rs);
        let applied = out.decisions.iter().filter(|j| j.reviewed_head.is_some()).count();
        prop_assert_eq!(applied + out.stale.len(), rs.len());
        prop_assert_eq!(out.decisions.len(), ds.len());
        prop_assert!(out.stale.windows(2).all(|w| w[0].decision <= w[1].decision));
    }
}

#[test]
fn st225_a_review_names_the_analysis_it_was_given_on() {
    let r = Review {
        analysis: Some("1+extractor-4".into()),
        ..review(D1, State::Accepted, "1:ab", S1, A)
    };
    let body = String::from_utf8(r.to_body()).unwrap();
    assert!(
        body.starts_with(r#"{"analysis":"1+extractor-4","at":7,"#),
        "{body}"
    );
    assert_eq!(Review::from_body(&id(D1), body.as_bytes()), Some(r));
    let bad = body.replace(r#""1+extractor-4""#, "4");
    assert_eq!(Review::from_body(&id(D1), bad.as_bytes()), None);
}
