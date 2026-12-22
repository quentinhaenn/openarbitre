//! ST-223 T-1: review revision, state, what changed (RG-1 to 4).

mod review_common;

use std::collections::BTreeMap;

use anvil_core::Value;
use anvil_diff::model::{Decision, Evidence, Qualification, Range, Rationale, Ref, Stmt};
use anvil_diff::review::{State, Verdict, compare, presented, review_revision, snapshot, state};
use review_common::*;

type Edit = (&'static str, fn(&mut Decision));
/// What, verdicts with their revision, answered, state at `r1`.
type Case = (&'static str, Vec<(Verdict, &'static str)>, bool, State);

fn quoted(text: &str, id: &str, quote: &str) -> Stmt {
    let source = [
        ("type", "pr_body"),
        ("id", id),
        ("revision", "r1"),
        ("quote", quote),
    ];
    Stmt {
        source: Some(Value::Object(
            source.map(|(k, v)| (k.to_string(), s(v))).into(),
        )),
        ..stmt(text, "declared")
    }
}

/// `by`: the scope of what vouches for the claim.
fn source(by: &str, claim: &str) -> Evidence {
    Evidence {
        kind: "context".into(),
        reference: Ref {
            ty: "git_blob".into(),
            id: "src/a.rs".into(),
            revision: "h1".into(),
        },
        path: None,
        side: None,
        range: Some(Range { start: 4, end: 4 }),
        symbol: None,
        role: "supports".into(),
        claim: claim.into(),
        support: vec![Qualification {
            kind: "inferred".into(),
            scope: by.into(),
            reference: None,
        }],
    }
}

fn full() -> Decision {
    Decision {
        before: quoted("one lock", "pr-1", "we take one lock"),
        rationale: Rationale::Stmt(quoted("faster", "pr-1", "it is faster")),
        risks: vec![quoted("a race", "pr-1", "may race")],
        questions: vec!["is it safe?".into()],
        alternatives: vec![s("two locks")],
        evidence: vec![source("engine", "line 4 changed"), source("model", "held")],
        ..decision("d-lock", &["src/a.rs#1:new:4"])
    }
}

#[test]
fn st223_each_presented_field_moves_the_review_revision() {
    let base = review_revision(&full(), "ev-1");
    assert_eq!(base.len(), 64);
    let edits: [Edit; 13] = [
        ("category", |d| d.category = "data".into()),
        ("importance", |d| d.importance = "high".into()),
        ("before", |d| d.before.text = "no lock".into()),
        ("after", |d| d.after.text = "none".into()),
        ("basis", |d| d.after.basis = "inferred".into()),
        ("quote", |d| {
            d.before = quoted("one lock", "pr-1", "other words")
        }),
        ("rationale", |d| d.rationale = Rationale::Unknown),
        ("risk", |d| d.risks[0].text = "no race".into()),
        ("risk quote", |d| {
            d.risks[0] = quoted("a race", "pr-1", "never")
        }),
        ("question", |d| d.questions.clear()),
        ("alternative", |d| d.alternatives.push(s("three"))),
        ("role of a source", |d| {
            d.evidence[1].role = "contradicts".into()
        }),
        ("claim of a source", |d| {
            d.evidence[1].claim = "not held".into()
        }),
    ];
    for (what, edit) in edits {
        let mut d = full();
        edit(&mut d);
        assert_ne!(review_revision(&d, "ev-1"), base, "{what}");
    }
    assert_ne!(review_revision(&full(), "ev-2"), base, "evidence");
}

/// A new head or a rebase moves these; the pilot was shown nothing else.
#[test]
fn st223_ids_and_places_do_not_move_the_review_revision() {
    let base = review_revision(&full(), "ev-1");
    let edits: [Edit; 5] = [
        (
            "place of a source, and what Anvil says of the change",
            |d| {
                d.evidence[1].range = None;
                d.evidence[0].claim = "line 9 changed".into();
            },
        ),
        ("source id", |d| {
            d.before = quoted("one lock", "pr-2", "we take one lock")
        }),
        ("fragments", |d| {
            d.fragments = vec!["src/a.rs#1:new:9".into()]
        }),
        ("id", |d| d.id = "d-other".into()),
        ("review", |d| d.review.state = "accepted".into()),
    ];
    for (what, edit) in edits {
        let mut d = full();
        edit(&mut d);
        assert_eq!(review_revision(&d, "ev-1"), base, "{what}");
    }
}

#[test]
fn st223_presented_names_every_field_with_the_quote_text() {
    let p = presented(&full());
    let names: Vec<&str> = p.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "after",
            "alternatives",
            "before",
            "category",
            "claims",
            "importance",
            "questions",
            "rationale",
            "risks"
        ]
    );
    let want = [
        ("text", "one lock"),
        ("basis", "declared"),
        ("quote", "we take one lock"),
    ];
    let want = want.map(|(k, v)| (k.to_string(), s(v)));
    assert_eq!(p["before"], Value::Object(want.into()));
    let after = [("text", "after"), ("basis", "observed")].map(|(k, v)| (k.to_string(), s(v)));
    assert_eq!(p["after"], Value::Object(after.into()));
}

#[test]
fn st223_state_table() {
    use Verdict::*;
    let cases: [Case; 22] = [
        ("none", vec![], false, State::ToReview),
        ("accepted", vec![(Accepted, "r1")], false, State::Accepted),
        ("rejected", vec![(Rejected, "r1")], false, State::Rejected),
        (
            "accepted elsewhere",
            vec![(Accepted, "r0")],
            false,
            State::Stale,
        ),
        (
            "rejected elsewhere",
            vec![(Rejected, "r0")],
            false,
            State::Stale,
        ),
        (
            "asked",
            vec![(ClarificationRequested, "r1")],
            false,
            State::ClarificationRequested,
        ),
        (
            "asked, answered",
            vec![(ClarificationRequested, "r1")],
            true,
            State::ToReview,
        ),
        (
            "asked elsewhere, answered",
            vec![(ClarificationRequested, "r0")],
            true,
            State::Stale,
        ),
        (
            "accepted, answered",
            vec![(Accepted, "r1")],
            true,
            State::Accepted,
        ),
        (
            "acknowledged",
            vec![(Rejected, "r1"), (Acknowledged, "r1")],
            false,
            State::ToReview,
        ),
        (
            "the last one counts",
            vec![(Rejected, "r1"), (Accepted, "r1")],
            false,
            State::Accepted,
        ),
        (
            "back to a former content",
            vec![(Accepted, "r1"), (Rejected, "r0")],
            false,
            State::Stale,
        ),
        (
            "acknowledged, back with another content",
            vec![(Rejected, "r0"), (Acknowledged, "r0")],
            false,
            State::ToReview,
        ),
        // C-5: only an acceptance given after the question, at this content, closes it
        (
            "asked, then accepted",
            vec![(ClarificationRequested, "r1"), (Accepted, "r1")],
            false,
            State::Accepted,
        ),
        (
            "accepted, then asked",
            vec![(Accepted, "r1"), (ClarificationRequested, "r1")],
            false,
            State::ClarificationRequested,
        ),
        (
            "asked, then accepted elsewhere",
            vec![(ClarificationRequested, "r1"), (Accepted, "r0")],
            false,
            State::Stale,
        ),
        (
            "asked, then acknowledged",
            vec![
                (Rejected, "r1"),
                (ClarificationRequested, "r1"),
                (Acknowledged, "r1"),
            ],
            false,
            State::ClarificationRequested,
        ),
        // what was said of another content closes nothing here
        (
            "asked, accepted elsewhere, then acknowledged",
            vec![
                (ClarificationRequested, "r1"),
                (Accepted, "r0"),
                (Rejected, "r0"),
                (Acknowledged, "r0"),
            ],
            false,
            State::ClarificationRequested,
        ),
        (
            "asked, asked elsewhere, then acknowledged",
            vec![
                (ClarificationRequested, "r1"),
                (ClarificationRequested, "r0"),
                (Acknowledged, "r0"),
            ],
            false,
            State::ClarificationRequested,
        ),
        (
            "asked elsewhere, then acknowledged",
            vec![(ClarificationRequested, "r0"), (Acknowledged, "r1")],
            false,
            State::ToReview,
        ),
        (
            "asked, answered, then acknowledged",
            vec![(ClarificationRequested, "r1"), (Acknowledged, "r1")],
            true,
            State::ToReview,
        ),
        (
            "asked, accepted, then acknowledged",
            vec![
                (ClarificationRequested, "r1"),
                (Accepted, "r1"),
                (Acknowledged, "r1"),
            ],
            false,
            State::ToReview,
        ),
    ];
    for (what, log, answered, want) in cases {
        let mut log: Vec<_> = log.into_iter().map(|(v, r)| entry("d-a", v, r)).collect();
        log.push(entry("d-b", Rejected, "r1")); // another decision never counts
        assert_eq!(state("d-a", "r1", &log, answered), want, "{what}");
    }
}

#[test]
fn st223_compare_names_what_holds_and_both_values_of_what_differs() {
    let parts = |callers: &str| vec![("callers", s(callers)), ("floor", Value::Bool(false))];
    let was = snapshot(&full(), parts("f"));
    assert_eq!(was["evidence.callers"], s("f"));
    let mut d = full();
    d.importance = "high".into();
    let mut now = snapshot(&d, parts("f, g"));
    let (held, changed) = compare(&was, &now);
    let got: Vec<_> = changed
        .iter()
        .map(|c| (c.field.as_str(), c.was.clone(), c.now.clone()))
        .collect();
    assert_eq!(
        got,
        [
            ("evidence.callers", Some(s("f")), Some(s("f, g"))),
            ("importance", Some(s("normal")), Some(s("high"))),
        ]
    );
    assert_eq!(
        held,
        [
            "after",
            "alternatives",
            "before",
            "category",
            "claims",
            "evidence.floor",
            "questions",
            "rationale",
            "risks"
        ]
    );
    // a part that one side cannot give never holds
    now.remove("evidence.floor");
    let (held, changed) = compare(&was, &now);
    assert!(!held.contains(&"evidence.floor".to_string()));
    let lost = changed
        .iter()
        .find(|c| c.field == "evidence.floor")
        .unwrap();
    assert_eq!((&lost.was, &lost.now), (&Some(Value::Bool(false)), &None));
    let (held, changed) = compare(&BTreeMap::new(), &BTreeMap::new());
    assert!(held.is_empty() && changed.is_empty());
}
