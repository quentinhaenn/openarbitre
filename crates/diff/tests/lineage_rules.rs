//! ST-223 T-2: a rejection is owed until the pilot clears it (RG-8 to 11, 24; AB-05 to 07).

mod review_common;

use anvil_diff::carry::Fate;
use anvil_diff::lineage::{
    Carrier, Objection, Outcome, Outstanding, Resolution, carriers, objections, outstanding, owes,
    resolve,
};
use anvil_diff::model::Decision;
use anvil_diff::review::{Entry, Verdict};
use anvil_diff::verdict;
use review_common::*;

const B1: &str = "src/a.rs#1";
const B2: &str = "src/a.rs#2";

fn on(id: &str, blocks: &[&str]) -> Decision {
    let f: Vec<String> = blocks.iter().map(|b| format!("{b}:new:4")).collect();
    decision(id, &f.iter().map(String::as_str).collect::<Vec<_>>())
}

fn log(of: &[(&str, Verdict)]) -> Vec<Entry> {
    of.iter().map(|(d, v)| entry(d, *v, "r1")).collect()
}

fn live(id: &str) -> Carrier {
    Carrier::Decision(id.into())
}

fn gone(id: &str) -> Carrier {
    Carrier::Withdrawn(id.into())
}

use Verdict::{Accepted, Acknowledged, ClarificationRequested, Rejected};

#[test]
fn st223_only_a_later_verdict_of_the_pilot_clears_a_rejection() {
    let owed = |v: &[Verdict]| {
        let of: Vec<_> = v.iter().map(|v| ("d-a", *v)).collect();
        owes("d-a", &log(&of), &[])
    };
    assert!(!owed(&[]));
    assert!(owed(&[Rejected]));
    assert!(owed(&[Rejected, ClarificationRequested]));
    assert!(!owed(&[Rejected, Accepted]));
    assert!(!owed(&[Rejected, Acknowledged]));
    assert!(owed(&[Accepted, Rejected]));
    assert!(!owed(&[ClarificationRequested]));
}

/// A stale rejection is still owed: the review revision plays no part here.
#[test]
fn st223_a_rejection_survives_a_content_change() {
    let old = [entry("d-a", Rejected, "r0")];
    assert_eq!(carriers(&[on("d-a", &[B1])], &old, &[]), [live("d-a")]);
}

/// Neither live nor in a lineage: something was lost, the rejection was not.
#[test]
fn st223_a_rejection_without_any_trace_of_its_decision_is_still_owed() {
    let v = log(&[("d-lost", Rejected), ("d-ok", Accepted), ("d-b", Rejected)]);
    let got = carriers(&[on("d-b", &[B1])], &v, &[]);
    assert_eq!(got, [live("d-b"), gone("d-lost")]);
}

/// AB-05: rejected, then the change is removed.
#[test]
fn st223_a_removed_change_owes_until_acknowledged() {
    let l = [lineage("d-a", &[], &[(B1, Fate::Gone)])];
    assert_eq!(carriers(&[], &log(&[("d-a", Rejected)]), &l), [gone("d-a")]);
    let cleared = log(&[("d-a", Rejected), ("d-a", Acknowledged)]);
    assert_eq!(carriers(&[], &cleared, &l), []);
    // never rejected: nothing to owe
    assert_eq!(carriers(&[], &log(&[("d-a", Accepted)]), &l), []);
}

/// AB-06: split in two, one accepted.
#[test]
fn st223_each_successor_owes_until_its_own_verdict() {
    let ds = [on("d-b", &[B1]), on("d-c", &[B2])];
    let l = [lineage(
        "d-a",
        &["d-b", "d-c"],
        &[(B1, followed(&[B1])), ("src/a.rs#9", followed(&[B2]))],
    )];
    let mut v = vec![("d-a", Rejected)];
    assert_eq!(carriers(&ds, &log(&v), &l), [live("d-b"), live("d-c")]);
    v.push(("d-b", Accepted));
    assert_eq!(carriers(&ds, &log(&v), &l), [live("d-c")]);
    // the acknowledgement of the withdrawn one clears it alone
    v.push(("d-a", Acknowledged));
    assert_eq!(carriers(&ds, &log(&v), &l), [live("d-c")]);
    v.push(("d-c", Rejected));
    v.push(("d-c", Accepted));
    assert_eq!(carriers(&ds, &log(&v), &l), []);
}

/// RG-9: a former block still changed, or lost, and explained by no successor keeps the rejection.
#[test]
fn st223_a_part_no_successor_explains_is_still_owed_by_the_withdrawn_one() {
    let v = log(&[("d-a", Rejected), ("d-b", Accepted)]);
    let ds = [on("d-b", &[B1]), on("d-x", &[B2])];
    let with = |second: Fate| {
        let l = [lineage(
            "d-a",
            &["d-b"],
            &[(B1, followed(&[B1])), ("src/a.rs#9", second)],
        )];
        carriers(&ds, &v, &l)
    };
    assert_eq!(
        with(followed(&[B2])),
        [gone("d-a")],
        "cited by a stranger only"
    );
    assert_eq!(with(followed(&[B1, B2])), [gone("d-a")], "one place of two");
    assert_eq!(with(Fate::Unmapped), [gone("d-a")]);
    assert_eq!(with(followed(&[B1])), []);
    assert_eq!(with(Fate::Gone), []);
    // a lineage that did not record its blocks proves nothing
    let l = [lineage("d-a", &["d-b"], &[])];
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
}

/// The successor is withdrawn in turn: later reports no longer name it, the rejection goes on.
#[test]
fn st223_a_rejection_goes_through_a_withdrawn_successor() {
    let l = [
        lineage("d-a", &["d-b"], &[(B1, followed(&[B1]))]),
        // next report: `d-a` is written again with its successors of the day
        lineage("d-a", &["d-c"], &[(B1, followed(&[B2]))]),
        lineage("d-b", &["d-c"], &[(B1, followed(&[B2]))]),
    ];
    let ds = [on("d-c", &[B2])];
    let mut v = vec![("d-a", Rejected)];
    assert_eq!(carriers(&ds, &log(&v), &l), [live("d-c")]);
    // only the middle one was accepted: `d-c` still inherits from `d-a`
    v.push(("d-b", Accepted));
    assert_eq!(carriers(&ds, &log(&v), &l), [live("d-c")]);
    // through the chain alone
    let chain = [
        lineage("d-a", &["d-b"], &[(B1, followed(&[B1]))]),
        lineage("d-b", &["d-c"], &[(B1, followed(&[B2]))]),
    ];
    let first = &v[..1];
    assert!(owes("d-c", &log(first), &chain));
    assert!(!owes("d-c", &log(&v), &chain), "accepted in between");
    // an acknowledged middle one does not stop it
    let acked = [("d-a", Rejected), ("d-b", Acknowledged)];
    assert!(owes("d-c", &log(&acked), &chain));
}

/// A successor neither live nor withdrawn on record (a damaged store) is still owed.
#[test]
fn st223_a_successor_without_a_record_of_its_own_still_owes() {
    let l = [lineage("d-a", &["d-b"], &[(B1, followed(&[B1]))])];
    let v = log(&[("d-a", Rejected), ("d-a", Acknowledged)]);
    assert_eq!(carriers(&[], &v, &l), [gone("d-b")]);
}

#[test]
fn st223_records_that_loop_still_answer() {
    let l = [lineage("d-a", &["d-b"], &[]), lineage("d-b", &["d-a"], &[])];
    assert!(!owes("d-a", &[], &l));
    assert!(owes("d-a", &log(&[("d-b", Rejected)]), &l));
}

/// A withdrawn decision that is live again is judged as a live one, once.
#[test]
fn st223_a_decision_that_came_back_is_listed_once() {
    let l = [lineage("d-a", &[], &[(B1, Fate::Unmapped)])];
    let got = carriers(&[on("d-a", &[B1])], &log(&[("d-a", Rejected)]), &l);
    assert_eq!(got, [live("d-a")]);
}

// ---- RG-24: rejections recorded with `diff.review` ----

const PR: &str = "acme/app#33";

fn old(decision: &str, state: verdict::State, at: i64) -> (String, Vec<u8>) {
    let r = verdict::Review {
        decision: decision.into(),
        state,
        reason: (state == verdict::State::Rejected).then(|| "too wide".into()),
        head: "a".repeat(40),
        digest: "d1".into(),
        summary: format!("{decision} summary"),
        at,
    };
    (verdict::key(PR, decision), r.to_body())
}

fn objection(id: &str, at: i64) -> Objection {
    Objection {
        id: id.into(),
        summary: format!("{id} summary"),
        reason: Some("too wide".into()),
        at,
    }
}

fn settled(id: &str, at: i64) -> Resolution {
    Resolution {
        objection: id.into(),
        at,
        outcome: Outcome::Settled,
        reason: "seen again".into(),
    }
}

#[test]
fn st223_every_old_rejection_is_an_objection_until_resolved() {
    use verdict::State::{Accepted, Rejected, ToReview};
    let records = [
        old("api.changed", Rejected, 5),
        old("deps.added", Accepted, 6),
        old("test.removed", ToReview, 7),
        old("zone.touched", Rejected, 8),
    ];
    let both = [objection("api.changed", 5), objection("zone.touched", 8)];
    assert_eq!(objections(&records, &[]), Ok(both.to_vec()));
    let got = objections(&records, &[settled("api.changed", 5)]);
    assert_eq!(got, Ok(vec![both[1].clone()]));
    // rejected again after the resolution
    let got = objections(&records, &[settled("api.changed", 4)]);
    assert_eq!(got, Ok(both.to_vec()));
}

#[test]
fn st223_an_unreadable_old_record_is_unknown_never_silence() {
    let bad = (
        verdict::key(PR, "api.changed"),
        b"{\"state\":\"rej".to_vec(),
    );
    let records = [old("deps.added", verdict::State::Accepted, 1), bad];
    let got = objections(&records, &[]);
    assert!(
        got.as_ref().is_err_and(|e| e.contains("api.changed")),
        "{got:?}"
    );
    let Outstanding::Unknown(why) = outstanding(vec![live("d-a")], got) else {
        panic!("known")
    };
    assert!(why.contains("api.changed"));
}

#[test]
fn st223_outstanding_lists_carriers_then_objections() {
    let got = outstanding(vec![live("d-a")], Ok(vec![objection("api.changed", 5)]));
    let want = [live("d-a"), Carrier::Objection("api.changed".into())];
    assert_eq!(got, Outstanding::Known(want.to_vec()));
    assert_eq!(outstanding(vec![], Ok(vec![])), Outstanding::Known(vec![]));
}

#[test]
fn st223_resolving_an_objection() {
    let open = [objection("api.changed", 5)];
    let go = |id: &str, outcome: Outcome, reason: &str| {
        resolve(&open, id, outcome, reason, |d| d == "d-rejected")
    };
    assert_eq!(
        go("api.changed", Outcome::Settled, "seen again"),
        Ok(settled("api.changed", 5))
    );
    let moved = go(
        "api.changed",
        Outcome::Moved("d-rejected".into()),
        "same one",
    )
    .unwrap();
    assert_eq!(moved.outcome, Outcome::Moved("d-rejected".into()));
    let other = Outcome::Moved("d-accepted".into());
    assert_eq!(
        go("api.changed", other, "x"),
        Err("objection_target_invalid")
    );
    assert_eq!(
        go("nope", Outcome::Settled, "x"),
        Err("objection_not_found")
    );
    let long = "x".repeat(201);
    for bad in ["", "a\nb", &long] {
        let got = go("api.changed", Outcome::Settled, bad);
        assert_eq!(got, Err("review_reason_invalid"), "{bad:?}");
    }
    assert!(go("api.changed", Outcome::Settled, &long[..200]).is_ok());
}
