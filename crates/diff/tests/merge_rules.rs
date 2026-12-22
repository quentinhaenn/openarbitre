//! ST-223 T-4: the merge table and the override (RG-19, 21; AB-07, AB-12).

use anvil_diff::lineage::{Carrier, Outstanding};
use anvil_diff::merge::*;
use anvil_diff::review::State;

/// Everything read, everything good, every check with a passing source.
fn good() -> Facts {
    let passed = || {
        vec![Check {
            name: "c".into(),
            outcome: Ran::Passed,
        }]
    };
    Facts {
        cycle: Ok(Cycle::Item {
            refusals: vec![],
            checks_absent: false,
        }),
        outdated: Ok(vec![]),
        rejections: Outstanding::Known(vec![]),
        invariants: Ok((vec![], vec![])),
        laws: Ok(passed()),
        tests: Ok(passed()),
        analysis: Ok(Analysis::Complete),
        review: Ok((vec![judged("high", State::Accepted)], 0)),
        residuals: Ok((0, 0)),
    }
}

fn judged(importance: &str, state: State) -> Reviewed {
    Reviewed {
        id: "d-a".into(),
        importance: importance.into(),
        state,
    }
}

fn check(outcome: Ran) -> Read<Vec<Check>> {
    Ok(vec![Check {
        name: "expiry".into(),
        outcome,
    }])
}

/// The rows that say something: `(dimension, state, codes, override allowed for every refusal)`.
fn said(f: &Facts) -> Vec<(&'static str, Level, Vec<String>, bool)> {
    let of = |r: Row| {
        let state = r.state();
        let refused = |x: &&Reason| x.level == Level::Refused;
        let free = r.reasons.iter().filter(refused).all(|x| x.override_allowed);
        let codes: Vec<String> = r.reasons.into_iter().map(|x| x.code).collect();
        (r.dimension, state, codes, free)
    };
    let rows = merge_verdict(f).into_iter().map(of);
    rows.filter(|r| r.1 != Level::Ok || !r.2.is_empty())
        .collect()
}

type Edit = fn(&mut Facts);
/// What, edit, then the only row that speaks: dimension, state, codes, override allowed.
type Case = (
    &'static str,
    Edit,
    &'static str,
    Level,
    &'static [&'static str],
    bool,
);

const NO: bool = false;
const YES: bool = true;

#[test]
fn st223_all_good_merges_with_nine_ok_rows_in_the_order_of_the_matrix() {
    let rows = merge_verdict(&good());
    let names: Vec<_> = rows.iter().map(|r| r.dimension).collect();
    assert_eq!(
        names,
        [
            "cycle",
            "freshness",
            "rejections",
            "invariants",
            "laws",
            "tests",
            "analysis",
            "review",
            "residuals"
        ]
    );
    assert!(rows.iter().all(|r| r.state() == Level::Ok), "{rows:?}");
    assert!(merges(&rows));
}

/// RG-19, one fact at a time.
#[test]
fn st223_the_matrix() {
    use Level::{Refused, Warning};
    let cases: Vec<Case> = vec![
        (
            "no work item",
            |f| f.cycle = Ok(Cycle::NoWorkItem),
            "cycle",
            Warning,
            &["no_work_item"],
            YES,
        ),
        (
            "checks absent",
            |f| {
                f.cycle = Ok(Cycle::Item {
                    refusals: vec![],
                    checks_absent: true,
                })
            },
            "cycle",
            Warning,
            &["checks_absent"],
            YES,
        ),
        (
            "cycle refuses",
            |f| {
                f.cycle = Ok(Cycle::Item {
                    refusals: vec!["code is in_progress".into()],
                    checks_absent: false,
                })
            },
            "cycle",
            Refused,
            &["cycle_refused"],
            NO,
        ),
        (
            "outdated",
            |f| f.outdated = Ok(vec!["the base moved".into()]),
            "freshness",
            Refused,
            &["report_out_of_date"],
            NO,
        ),
        (
            "rejected",
            |f| f.rejections = Outstanding::Known(vec![Carrier::Decision("d-a".into())]),
            "rejections",
            Refused,
            &["rejection_outstanding"],
            NO,
        ),
        (
            "withdrawn",
            |f| f.rejections = Outstanding::Known(vec![Carrier::Withdrawn("d-a".into())]),
            "rejections",
            Refused,
            &["rejection_outstanding"],
            NO,
        ),
        (
            "old objection",
            |f| f.rejections = Outstanding::Known(vec![Carrier::Objection("api".into())]),
            "rejections",
            Refused,
            &["objection_open"],
            NO,
        ),
        (
            "unknown",
            |f| f.rejections = Outstanding::Unknown("log".into()),
            "rejections",
            Refused,
            &["rejections_unknown"],
            NO,
        ),
        (
            "violated",
            |f| f.invariants = Ok((vec!["core".into()], vec![])),
            "invariants",
            Refused,
            &["invariant_violated"],
            YES,
        ),
        (
            "weakened",
            |f| f.invariants = Ok((vec![], vec!["core".into()])),
            "invariants",
            Warning,
            &["invariant_weakened"],
            YES,
        ),
        (
            "no law",
            |f| f.laws = Ok(vec![]),
            "laws",
            Warning,
            &["laws_absent"],
            YES,
        ),
        (
            "law not run",
            |f| f.laws = check(Ran::NotRun),
            "laws",
            Refused,
            &["law_not_run"],
            YES,
        ),
        (
            "law fails",
            |f| f.laws = check(Ran::Failed("vacuous".into())),
            "laws",
            Refused,
            &["law_failed"],
            YES,
        ),
        (
            "no test",
            |f| f.tests = Ok(vec![]),
            "tests",
            Warning,
            &["tests_absent"],
            YES,
        ),
        (
            "test not run",
            |f| f.tests = check(Ran::NotRun),
            "tests",
            Warning,
            &["test_not_run"],
            YES,
        ),
        (
            "test fails",
            |f| f.tests = check(Ran::Failed("red".into())),
            "tests",
            Refused,
            &["test_failed"],
            YES,
        ),
        (
            "partial",
            |f| f.analysis = Ok(Analysis::Partial("no model".into())),
            "analysis",
            Refused,
            &["analysis_partial"],
            YES,
        ),
        (
            "stale",
            |f| f.review = Ok((vec![judged("low", State::Stale)], 0)),
            "review",
            Refused,
            &["decision_stale"],
            YES,
        ),
        (
            "asked",
            |f| f.review = Ok((vec![judged("low", State::ClarificationRequested)], 0)),
            "review",
            Refused,
            &["clarification_open"],
            YES,
        ),
        (
            "high to review",
            |f| f.review = Ok((vec![judged("high", State::ToReview)], 0)),
            "review",
            Refused,
            &["high_not_accepted"],
            YES,
        ),
        (
            "normal to review",
            |f| f.review = Ok((vec![judged("normal", State::ToReview)], 0)),
            "review",
            Warning,
            &["to_review"],
            YES,
        ),
        (
            "open request",
            |f| f.review = Ok((vec![], 1)),
            "review",
            Refused,
            &["request_open"],
            YES,
        ),
        (
            "full zone",
            |f| f.residuals = Ok((3, 0)),
            "residuals",
            Refused,
            &["unexplained_full_zone"],
            YES,
        ),
        (
            "elsewhere",
            |f| f.residuals = Ok((0, 3)),
            "residuals",
            Warning,
            &["unexplained"],
            YES,
        ),
    ];
    for (what, edit, row, state, codes, free) in cases {
        let mut f = good();
        edit(&mut f);
        let codes: Vec<String> = codes.iter().map(|c| c.to_string()).collect();
        assert_eq!(said(&f), [(row, state, codes, free)], "{what}");
        let rows = merge_verdict(&f);
        assert_eq!(merges(&rows), state != Refused, "{what}");
        // nothing to override in a warning
        let mut all = rows.iter().flat_map(|r| &r.reasons);
        assert!(
            all.all(|r| r.level == Refused || !r.override_allowed),
            "{what}"
        );
    }
}

/// The rejections row answers for a rejected decision, so that no override can reach it.
#[test]
fn st223_a_rejected_decision_is_left_to_the_rejections_row() {
    let mut f = good();
    f.review = Ok((vec![judged("high", State::Rejected)], 0));
    assert_eq!(said(&f), []);
}

#[test]
fn st223_a_fact_that_cannot_be_read_refuses_without_override() {
    let cases: [(&str, Edit); 8] = [
        ("cycle", |f| f.cycle = Err("lock".into())),
        ("freshness", |f| f.outdated = Err("forge".into())),
        ("invariants", |f| f.invariants = Err("rules".into())),
        ("laws", |f| f.laws = Err("x".into())),
        ("tests", |f| f.tests = Err("x".into())),
        ("analysis", |f| f.analysis = Err("store".into())),
        ("review", |f| f.review = Err("log".into())),
        ("residuals", |f| f.residuals = Err("zones".into())),
    ];
    for (row, edit) in cases {
        let mut f = good();
        edit(&mut f);
        let code = format!("{row}_unreadable");
        assert_eq!(said(&f), [(row, Level::Refused, vec![code], NO)]);
    }
}

/// Without analysis, only the analysis row refuses; a rejection stays owed beside it (AB-07).
#[test]
fn st223_an_unavailable_report_refuses_once() {
    let mut f = good();
    f.analysis = Ok(Analysis::Unavailable("change_too_large".into()));
    f.review = Ok((vec![judged("high", State::ToReview)], 2));
    f.residuals = Err("no accounting".into());
    let not = |row| (row, Level::Warning, vec!["not_analysed".to_string()], YES);
    let refused = (
        "analysis",
        Level::Refused,
        vec!["analysis_unavailable".into()],
        YES,
    );
    assert_eq!(said(&f), [refused, not("review"), not("residuals")]);
}

#[test]
fn st223_every_reason_of_a_row_is_given() {
    let mut f = good();
    f.review = Ok((
        vec![
            judged("high", State::ToReview),
            judged("low", State::ToReview),
            judged("low", State::Stale),
        ],
        1,
    ));
    f.residuals = Ok((1, 2));
    let rows = said(&f);
    let codes = |n: usize| rows[n].2.iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(
        codes(0),
        [
            "high_not_accepted",
            "to_review",
            "decision_stale",
            "request_open"
        ]
    );
    assert_eq!(codes(1), ["unexplained_full_zone", "unexplained"]);
}

// ---- RG-21 ----

fn at(head: &str, report: &str, version: i64) -> Bound {
    Bound {
        head: head.into(),
        report: report.into(),
        version,
    }
}

fn over(codes: &[&str]) -> Override {
    Override {
        bound: at("h1", "rep-1", 4),
        codes: codes.iter().map(|c| c.to_string()).collect(),
        reason: "reviewed by hand".into(),
    }
}

/// An override of every code at once, tried on every fact that refuses.
#[test]
fn st223_an_override_lifts_only_what_allows_it() {
    let now = at("h1", "rep-1", 4);
    let edits: [(&str, bool, Edit); 8] = [
        ("cycle_refused", NO, |f| {
            f.cycle = Ok(Cycle::Item {
                refusals: vec!["x".into()],
                checks_absent: false,
            })
        }),
        ("report_out_of_date", NO, |f| {
            f.outdated = Ok(vec!["x".into()])
        }),
        ("rejection_outstanding", NO, |f| {
            f.rejections = Outstanding::Known(vec![Carrier::Decision("d-a".into())])
        }),
        ("objection_open", NO, |f| {
            f.rejections = Outstanding::Known(vec![Carrier::Objection("a".into())])
        }),
        ("rejections_unknown", NO, |f| {
            f.rejections = Outstanding::Unknown("x".into())
        }),
        ("review_unreadable", NO, |f| f.review = Err("x".into())),
        ("analysis_partial", YES, |f| {
            f.analysis = Ok(Analysis::Partial("x".into()))
        }),
        ("high_not_accepted", YES, |f| {
            f.review = Ok((vec![judged("high", State::ToReview)], 0))
        }),
    ];
    for (code, allowed, edit) in edits {
        let mut f = good();
        edit(&mut f);
        let rows = merge_verdict(&f);
        assert_eq!(
            override_allowed(&rows, &[code.to_string()]),
            allowed,
            "{code}"
        );
        let lifted = lift(rows, Some(&over(&[code])), &now);
        assert_eq!(merges(&lifted), allowed, "{code}");
        // it stays visible
        assert!(
            lifted
                .iter()
                .flat_map(|r| &r.reasons)
                .any(|r| r.code == code),
            "{code}"
        );
    }
}

#[test]
fn st223_an_override_names_refusals_that_are_there() {
    let mut f = good();
    f.analysis = Ok(Analysis::Partial("x".into()));
    f.residuals = Ok((1, 1));
    let rows = merge_verdict(&f);
    let ok = |codes: &[&str]| override_allowed(&rows, &over(codes).codes);
    assert!(ok(&["analysis_partial"]));
    assert!(ok(&["analysis_partial", "unexplained_full_zone"]));
    assert!(!ok(&[]));
    assert!(!ok(&["analysis_partial", "law_failed"]), "not refused");
    assert!(!ok(&["unexplained"]), "a warning needs none");
    // one of two refusals lifted: still refused
    let now = at("h1", "rep-1", 4);
    let one = lift(rows.clone(), Some(&over(&["analysis_partial"])), &now);
    assert!(!merges(&one));
    let both = over(&["analysis_partial", "unexplained_full_zone"]);
    assert!(merges(&lift(rows, Some(&both), &now)));
}

#[test]
fn st223_an_override_is_void_as_soon_as_its_report_head_or_version_differs() {
    let mut f = good();
    f.analysis = Ok(Analysis::Partial("x".into()));
    let rows = merge_verdict(&f);
    let o = over(&["analysis_partial"]);
    for (now, holds) in [
        (at("h1", "rep-1", 4), true),
        (at("h2", "rep-1", 4), false),
        (at("h1", "rep-2", 4), false),
        (at("h1", "rep-1", 5), false),
    ] {
        let got = lift(rows.clone(), Some(&o), &now);
        assert_eq!(merges(&got), holds, "{now:?}");
        if !holds {
            assert_eq!(got, rows);
        }
    }
    assert_eq!(lift(rows.clone(), None, &o.bound), rows);
}

/// D-10: the missing analysis and the rejection are two gestures.
#[test]
fn st223_a_rejection_on_an_unavailable_head_takes_both_gestures() {
    let mut f = good();
    f.analysis = Ok(Analysis::Unavailable("change_too_large".into()));
    let o = over(&["analysis_unavailable"]);
    let merged =
        |f: &Facts, o: Option<&Override>| merges(&lift(merge_verdict(f), o, &over(&[]).bound));
    assert!(!merged(&f, None), "acknowledged, not overridden");
    assert!(merged(&f, Some(&o)), "both");
    f.rejections = Outstanding::Known(vec![Carrier::Withdrawn("d-a".into())]);
    assert!(!merged(&f, Some(&o)), "overridden, not acknowledged");
}

#[test]
fn st223_absent_checks_are_said_beside_a_refusal_of_the_cycle() {
    let mut f = good();
    f.cycle = Ok(Cycle::Item {
        refusals: vec!["code is in_progress".into()],
        checks_absent: true,
    });
    let codes = vec!["cycle_refused".to_string(), "checks_absent".into()];
    assert_eq!(said(&f), [("cycle", Level::Refused, codes, NO)]);
}

#[test]
fn st223_a_lifted_refusal_is_not_offered_for_override_again() {
    let mut f = good();
    f.analysis = Ok(Analysis::Partial("x".into()));
    let o = over(&["analysis_partial"]);
    let lifted = lift(merge_verdict(&f), Some(&o), &o.bound);
    assert!(!override_allowed(&lifted, &o.codes));
    assert!(
        lifted
            .iter()
            .flat_map(|r| &r.reasons)
            .all(|r| !r.override_allowed)
    );
}

/// Each sentence names the decision, and says "acknowledge" only where that is the way out.
#[test]
fn st223_the_texts_of_a_rejection_name_it_and_its_way_out() {
    let mut f = good();
    f.rejections = Outstanding::Known(vec![
        Carrier::Decision("d-live".into()),
        Carrier::Withdrawn("d-gone".into()),
        Carrier::Objection("api.old".into()),
    ]);
    let rows = merge_verdict(&f);
    let texts: Vec<&str> = rows[2].reasons.iter().map(|r| r.text.as_str()).collect();
    let says = |n: usize, id: &str, way: bool| {
        texts[n].contains(id) && texts[n].contains("acknowledge") == way
    };
    assert!(says(0, "d-live", false), "{texts:?}");
    assert!(says(1, "d-gone", true), "{texts:?}");
    assert!(says(2, "api.old", false), "{texts:?}");
}
