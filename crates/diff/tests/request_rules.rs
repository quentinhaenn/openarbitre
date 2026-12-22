//! ST-223 T-3: requests, answers, allowed actions (RG-12 to 15; AB-08, 10, 11).

mod review_common;

use std::collections::BTreeMap;

use anvil_diff::carry::Fate;
use anvil_diff::request::*;
use anvil_diff::review::{State, Verdict};
use review_common::*;

const PR: &str = "acme/app#33";

fn about(decision: &str, revision: &str) -> Target {
    Target::Decision {
        decision: decision.into(),
        review_revision: revision.into(),
    }
}

fn lines(block: &str) -> Target {
    Target::Lines {
        report: "rep-1".into(),
        block: block.into(),
        fragments: vec![format!("{block}:new:4")],
    }
}

fn asked(id: &str, target: Target, at: i64) -> Request {
    Request {
        id: id.into(),
        pr: PR.into(),
        target,
        question: "why?".into(),
        at,
    }
}

fn said(request: &str, event: &str, applicable: bool) -> Answer {
    Answer {
        request: request.into(),
        event: event.into(),
        responder: "pilot".into(),
        body: Body::Text("because".into()),
        applicable,
        at: 9,
    }
}

fn map(x: &[(&str, &str)]) -> BTreeMap<String, String> {
    x.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn st223_a_target_applies_while_what_it_names_is_current() {
    let revisions = map(&[("d-a", "r1")]);
    let fates = BTreeMap::from([
        ("b#1".to_string(), followed(&["b#2"])),
        ("b#3".to_string(), Fate::Gone),
        ("b#4".to_string(), Fate::Unmapped),
    ]);
    for (t, want) in [
        (about("d-a", "r1"), true),
        (about("d-a", "r0"), false),
        (about("d-gone", "r1"), false),
        (lines("b#1"), true),
        (lines("b#3"), false),
        // it cannot be told: the question stays
        (lines("b#4"), true),
        (lines("b#5"), true),
    ] {
        assert_eq!(applies(&t, &revisions, &fates), want, "{t:?}");
    }
}

#[test]
fn st223_answered_reads_the_latest_request_of_the_same_content() {
    let asks = [
        asked("q2", about("d-a", "r1"), 5),
        asked("q1", about("d-a", "r1"), 3),
        asked("q3", about("d-a", "r0"), 7),
        asked("q4", about("d-b", "r1"), 8),
    ];
    let is = |a: &[Answer]| answered("d-a", "r1", &asks, a);
    assert!(!is(&[]));
    assert!(is(&[said("q2", "e1", true)]));
    assert!(!is(&[said("q1", "e1", true)]), "an older request");
    assert!(!is(&[said("q2", "e1", false)]), "no longer applied");
    assert!(!is(&[said("q3", "e1", true), said("q4", "e2", true)]));
    assert!(!answered("d-c", "r1", &asks, &[]));
}

#[test]
fn st223_open_requests_still_apply_and_wait() {
    let asks = [
        asked("q1", about("d-a", "r1"), 1),
        asked("q2", about("d-a", "r0"), 2),
        asked("q3", lines("b#1"), 3),
        asked("q4", lines("b#1"), 4),
    ];
    let current = |t: &Target| *t != about("d-a", "r0");
    let ids = |a: &[Answer]| -> Vec<String> {
        let o = open(&asks, a, current);
        o.into_iter().map(|r| r.id.clone()).collect()
    };
    assert_eq!(ids(&[]), ["q1", "q3", "q4"]);
    let a = [said("q1", "e1", true), said("q3", "e2", false)];
    assert_eq!(ids(&a), ["q3", "q4"]);
}

#[test]
fn st223_answer_records_once_and_says_whether_it_applies() {
    let asks = [
        asked("q1", about("d-a", "r1"), 1),
        asked("q2", about("d-a", "r0"), 2),
    ];
    let current = |t: &Target| *t == about("d-a", "r1");
    let go = |pr: &str, before: &[Answer], sent: Answer| answer(&asks, before, pr, sent, current);
    // the sender's own `applicable` is never believed
    let got = go(PR, &[], said("q1", "e1", false));
    assert_eq!(got, Ok(Some(said("q1", "e1", true))));
    let got = go(PR, &[], said("q2", "e1", true));
    assert_eq!(got, Ok(Some(said("q2", "e1", false))));
    let first = [said("q1", "e1", true)];
    assert_eq!(go(PR, &first, said("q1", "e1", true)), Ok(None));
    assert!(matches!(
        go(PR, &first, said("q1", "e2", true)),
        Ok(Some(_))
    ));
    assert!(matches!(
        go(PR, &first, said("q2", "e1", true)),
        Ok(Some(_))
    ));
    assert_eq!(
        go(PR, &[], said("q9", "e1", true)),
        Err("request_not_found")
    );
    let other = go("acme/app#34", &[], said("q1", "e1", true));
    assert_eq!(other, Err("request_other_pr"));
}

fn act(verdict: Verdict) -> Action {
    Action {
        verdict,
        reason_required: verdict == Verdict::Rejected,
        note: "",
    }
}

fn now(state: State) -> Now {
    Now {
        head: "h2".into(),
        analysed: true,
        decisions: BTreeMap::from([("d-a".to_string(), ("r1".to_string(), state))]),
        owed: map(&[("d-w", "r5")]),
        blocks: map(&[
            ("b#1", "unexplained"),
            ("b#2", "partial"),
            ("b#3", "explained"),
            ("b#4", "mechanical"),
        ]),
    }
}

fn point<'a>(decision: &'a str, review_revision: &'a str) -> Pointed<'a> {
    Pointed::Decision {
        decision,
        review_revision,
    }
}

#[test]
fn st223_allowed_actions_per_state() {
    use Verdict::{Accepted, ClarificationRequested, Rejected};
    for (state, want) in [
        (
            State::ToReview,
            vec![Accepted, Rejected, ClarificationRequested],
        ),
        (
            State::Stale,
            vec![Accepted, Rejected, ClarificationRequested],
        ),
        (
            State::ClarificationRequested,
            vec![Accepted, Rejected, ClarificationRequested],
        ),
        (State::Accepted, vec![Rejected, ClarificationRequested]),
        (State::Rejected, vec![Accepted, ClarificationRequested]),
    ] {
        let want: Vec<Action> = want.into_iter().map(act).collect();
        let n = now(state);
        assert_eq!(
            allowed_actions("h2", point("d-a", "r1"), &n),
            want,
            "{state:?}"
        );
        assert_eq!(
            allowed_actions("h1", point("d-a", "r1"), &n),
            [],
            "old head"
        );
        assert_eq!(
            allowed_actions("h2", point("d-a", "r0"), &n),
            [],
            "old content"
        );
    }
    assert_eq!(
        allowed_actions("h2", point("d-z", "r1"), &now(State::ToReview)),
        []
    );
}

/// AC-5: a line carries no verdict.
#[test]
fn st223_only_an_unexplained_line_can_be_asked_about() {
    let n = now(State::ToReview);
    let on = |b| allowed_actions("h2", Pointed::Block(b), &n);
    assert_eq!(on("b#1"), [act(Verdict::ClarificationRequested)]);
    assert_eq!(on("b#2"), [act(Verdict::ClarificationRequested)]);
    for b in ["b#3", "b#4", "b#9"] {
        assert_eq!(on(b), [], "{b}");
    }
    assert_eq!(allowed_actions("h1", Pointed::Block("b#1"), &n), []);
}

#[test]
fn st223_a_withdrawn_carrier_can_only_be_acknowledged() {
    let n = now(State::ToReview);
    let got = allowed_actions("h2", point("d-w", "r5"), &n);
    assert_eq!(got, [act(Verdict::Acknowledged)]);
    assert_eq!(allowed_actions("h2", point("d-w", "r4"), &n), []);
    assert_eq!(allowed_actions("h1", point("d-w", "r5"), &n), []);
}

/// D-10: on a head without analysis a carrier can be cleared, with a reason, and nothing else.
#[test]
fn st223_without_analysis_a_carrier_is_cleared_by_its_own_gesture() {
    let n = Now {
        analysed: false,
        owed: map(&[("d-a", "r1")]),
        ..now(State::Rejected)
    };
    let want = Action {
        verdict: Verdict::Acknowledged,
        reason_required: true,
        note: NOT_ANALYSED,
    };
    assert_eq!(allowed_actions("h2", point("d-a", "r1"), &n), [want]);
    let none = Now {
        owed: BTreeMap::new(),
        ..n.clone()
    };
    assert_eq!(allowed_actions("h2", point("d-a", "r1"), &none), []);
    assert_eq!(allowed_actions("h2", Pointed::Block("b#1"), &n), []);
}
