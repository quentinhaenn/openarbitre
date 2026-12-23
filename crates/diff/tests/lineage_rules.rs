//! ST-223 T-2: a rejection is owed until the pilot clears it (RG-8 to 11, 24; AB-05 to 07).

mod review_common;

use std::collections::BTreeMap;

use anvil_diff::carry::Fate;
use anvil_diff::lineage::{
    self, Carrier, Lineage, Objection, Outstanding, Resolution, Resolved, last_revision,
    objections, outstanding, owes, resolve,
};
use anvil_diff::model::Decision;
use anvil_diff::request::{Now, Pointed, allowed_actions};
use anvil_diff::review::{Entry, State, Verdict};
use anvil_diff::verdict;
use review_common::*;

const B1: &str = "src/a.rs#1";
const B2: &str = "src/a.rs#2";

fn on(id: &str, blocks: &[&str]) -> Decision {
    let f: Vec<String> = blocks.iter().map(|b| format!("{b}:new:4")).collect();
    decision(id, &f.iter().map(String::as_str).collect::<Vec<_>>())
}

fn log(verdicts: &[(&str, Verdict)]) -> Vec<Entry> {
    let at = |(n, (d, v)): (usize, &(&str, Verdict))| Entry {
        at: 10 * (n as i64 + 1),
        ..entry(d, *v, "r1")
    };
    verdicts.iter().enumerate().map(at).collect()
}

/// Every live decision is at the revision `entry` judges.
fn carriers(live: &[Decision], log: &[Entry], lineages: &[Lineage]) -> Vec<Carrier> {
    let now = live.iter().map(|d| (d.id.clone(), "r1".to_string()));
    lineage::carriers(live, &now.collect(), &BTreeMap::new(), log, lineages)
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
    // every block gone: the successors that count must be there all the same
    let all = [lineage("d-a", &["d-b"], &[(B1, Fate::Gone)])];
    assert_eq!(carriers(&ds, &v, &all), []);
    assert_eq!(carriers(&ds, &v[..1], &all), [live("d-b")]);
    let stranger = [lineage("d-a", &["d-z"], &[(B1, Fate::Gone)])];
    let got = carriers(&ds, &v, &stranger);
    assert_eq!(got, [gone("d-a"), gone("d-z")]);
    // a lineage that did not record its blocks proves nothing
    let l = [lineage("d-a", &["d-b"], &[])];
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
}

/// A neighbour on the same block, accepted before it became a successor, clears nothing: the
/// pilot had not been told that it takes the rejection over.
#[test]
fn st223_an_acceptance_older_than_the_succession_clears_nothing() {
    let at = |d: &str, v: Verdict, at: i64| Entry {
        at,
        ..entry(d, v, "r1")
    };
    let named = |at: i64| Lineage {
        at,
        ..lineage(
            "d-a",
            &["d-x"],
            &[(B1, followed(&[B1])), ("src/a.rs#9", Fate::Gone)],
        )
    };
    let ds = [on("d-x", &[B1])];
    let before = [at("d-x", Accepted, 1), at("d-a", Rejected, 2)];
    assert_eq!(carriers(&ds, &before, &[named(5)]), [gone("d-a")]);
    let late = [at("d-a", Rejected, 2), at("d-x", Accepted, 3)];
    assert_eq!(carriers(&ds, &late, &[named(5)]), [gone("d-a")]);
    // neither a question nor an acceptance of the very moment is a later verdict
    let mut v = before.to_vec();
    v.push(at("d-x", ClarificationRequested, 6));
    assert_eq!(carriers(&ds, &v, &[named(5)]), [gone("d-a")]);
    let very = [at("d-a", Rejected, 2), at("d-x", Accepted, 5)];
    assert_eq!(carriers(&ds, &very, &[named(5)]), [gone("d-a")]);
    // cleared by the acknowledgement, or by a verdict given once it was named
    let mut acked = before.to_vec();
    acked.push(at("d-a", Acknowledged, 6));
    assert_eq!(carriers(&ds, &acked, &[named(5)]), []);
    v.push(at("d-x", Accepted, 7));
    assert_eq!(carriers(&ds, &v, &[named(5)]), []);
    // the next reports write the lineage again: the first naming counts
    assert_eq!(carriers(&ds, &v, &[named(5), named(9)]), []);
}

fn verdict_at(d: &str, v: Verdict, at: i64) -> Entry {
    Entry {
        at,
        ..entry(d, v, "r1")
    }
}

fn named_at(d: &str, by: &str, at: i64) -> Lineage {
    Lineage {
        at,
        ..lineage(d, &[by], &[(B1, followed(&[B1]))])
    }
}

/// C-2: the pilot acknowledged the successor on a head that was not analysed, never the rejected
/// decision.
#[test]
fn st223_acknowledging_a_successor_clears_that_one_alone() {
    let l = [named_at("d-a", "d-c", 5)];
    let mut v = vec![
        verdict_at("d-a", Rejected, 1),
        verdict_at("d-c", Acknowledged, 7),
    ];
    let ds = [on("d-c", &[B1])];
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
    v.push(verdict_at("d-c", Accepted, 8));
    assert_eq!(carriers(&ds, &v, &l), []);
}

/// The branch went back, the pilot rejected there, the branch came forward again.
#[test]
fn st223_an_acceptance_older_than_the_rejection_clears_nothing() {
    let ds = [on("d-b", &[B1])];
    let mut l = vec![named_at("d-a", "d-b", 5)];
    let mut v = vec![
        verdict_at("d-b", Accepted, 7),
        verdict_at("d-a", Rejected, 9),
    ];
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")], "not named since");
    l.push(named_at("d-a", "d-b", 11));
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
    v.push(verdict_at("d-b", Accepted, 12));
    assert_eq!(carriers(&ds, &v, &l), []);
}

/// The same, when the rejection was given on a predecessor.
#[test]
fn st223_an_inherited_rejection_keeps_its_own_time() {
    let ds = [on("d-b", &[B1])];
    let l = [
        named_at("d-r", "d-a", 3),
        named_at("d-a", "d-b", 5),
        named_at("d-r", "d-a", 10),
        named_at("d-a", "d-b", 11),
    ];
    let mut v = vec![
        verdict_at("d-b", Accepted, 7),
        verdict_at("d-r", Rejected, 9),
        verdict_at("d-r", Acknowledged, 10),
    ];
    assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
    v.push(verdict_at("d-b", Accepted, 12));
    assert_eq!(carriers(&ds, &v, &l), []);
}

/// The branch went back and forth: a rejection the pilot settled since is not counted again.
#[test]
fn st223_a_settled_rejection_of_a_predecessor_does_not_come_back() {
    let ds = [on("d-p", &[B1])];
    let l = [named_at("d-p", "d-a", 3), named_at("d-a", "d-p", 8)];
    let mut v = vec![
        verdict_at("d-a", Rejected, 4),
        verdict_at("d-p", Rejected, 9),
    ];
    assert_eq!(carriers(&ds, &v, &l), [live("d-p")]);
    v.push(verdict_at("d-p", Accepted, 10));
    assert_eq!(carriers(&ds, &v, &l), []);
}

#[test]
fn st223_of_two_inherited_rejections_the_latest_counts() {
    let ds = [on("d-b", &[B1])];
    let v = [
        verdict_at("d-q", Rejected, 4),
        verdict_at("d-b", Accepted, 7),
        verdict_at("d-p", Rejected, 9),
        verdict_at("d-p", Acknowledged, 9),
        verdict_at("d-q", Acknowledged, 9),
    ];
    for [p, q] in [["d-p", "d-q"], ["d-q", "d-p"]] {
        let l = [
            named_at(p, "d-a", 3),
            named_at(q, "d-a", 3),
            named_at("d-a", "d-b", 5),
            named_at("d-a", "d-b", 11),
        ];
        assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
    }
}

/// The successor took more lines after the pilot accepted it.
#[test]
fn st223_an_acceptance_of_another_content_clears_nothing() {
    let ds = [on("d-b", &[B1])];
    let l = [named_at("d-a", "d-b", 5)];
    let v = [
        verdict_at("d-a", Rejected, 1),
        verdict_at("d-b", Accepted, 7),
    ];
    let at = |r: &str| BTreeMap::from([("d-b".to_string(), r.to_string())]);
    assert_eq!(
        lineage::carriers(&ds, &at("r1"), &BTreeMap::new(), &v, &l),
        []
    );
    assert_eq!(
        lineage::carriers(&ds, &at("r2"), &BTreeMap::new(), &v, &l),
        [gone("d-a")]
    );
    let unknown = BTreeMap::new();
    assert_eq!(
        lineage::carriers(&ds, &unknown, &BTreeMap::new(), &v, &l),
        [gone("d-a")]
    );
}

/// The store does not list lineages by time.
#[test]
fn st223_the_order_of_the_lineage_records_does_not_matter() {
    let old = lineage("d-a", &["d-b"], &[(B1, followed(&[B1]))]);
    let new = Lineage {
        at: 25,
        ..lineage("d-a", &["d-b"], &[(B1, Fate::Unmapped)])
    };
    let v = log(&[("d-a", Rejected), ("d-b", Accepted)]);
    let ds = [on("d-b", &[B1])];
    for l in [[old.clone(), new.clone()], [new, old]] {
        assert_eq!(carriers(&ds, &v, &l), [gone("d-a")]);
    }
}

/// Every withdrawn carrier can be cleared, a damaged store included: otherwise nothing would ever
/// merge again.
#[test]
fn st223_every_withdrawn_carrier_can_be_acknowledged() {
    let l = [lineage("d-a", &["d-b"], &[(B1, followed(&[B1]))])];
    let v = log(&[("d-a", Rejected), ("d-lost", Rejected)]);
    let got = carriers(&[], &v, &l);
    assert_eq!(got, [gone("d-a"), gone("d-b"), gone("d-lost")]);
    let revision = |id: &str| last_revision(id, &v, &l);
    assert_eq!(revision("d-a"), "r-gone", "its lineage first");
    assert_eq!(revision("d-lost"), "r1", "else its last verdict");
    assert_eq!(last_revision("d-a", &v, &[]), "r1");
    let newer = Lineage {
        at: 99,
        review_revision: "r-newer".into(),
        ..l[0].clone()
    };
    let both = [newer, l[0].clone()];
    assert_eq!(last_revision("d-a", &v, &both), "r-newer");
    let empty = Lineage {
        review_revision: String::new(),
        ..l[0].clone()
    };
    assert_eq!(last_revision("d-a", &v, &[empty]), "r1", "nothing recorded");
    let ids = ["d-a", "d-b", "d-lost"];
    let now = Now {
        head: "h".into(),
        analysed: true,
        decisions: BTreeMap::new(),
        owed: ids.map(|d| (d.to_string(), revision(d))).into(),
        blocks: BTreeMap::new(),
    };
    for decision in ids {
        let review_revision = &revision(decision);
        assert!(!review_revision.is_empty());
        let at = Pointed::Decision {
            decision,
            review_revision,
        };
        let got = allowed_actions("h", at, &now);
        let got: Vec<Verdict> = got.iter().map(|a| a.verdict).collect();
        assert_eq!(got, [Acknowledged], "{decision}");
    }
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
        analysis: None,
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
        outcome: Resolved::Settled,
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
    let Outstanding::Unknown(why) = outstanding(Ok(vec![live("d-a")]), got) else {
        panic!("known")
    };
    assert!(why.contains("api.changed"));
}

#[test]
fn st223_outstanding_lists_carriers_then_objections() {
    let got = outstanding(Ok(vec![live("d-a")]), Ok(vec![objection("api.changed", 5)]));
    let want = [live("d-a"), Carrier::Objection("api.changed".into())];
    assert_eq!(got, Outstanding::Known(want.to_vec()));
    assert_eq!(
        outstanding(Ok(vec![]), Ok(vec![])),
        Outstanding::Known(vec![])
    );
}

#[test]
fn st223_an_unreadable_log_or_lineage_is_unknown() {
    let got = outstanding(Err("lineage d-a".into()), Ok(vec![]));
    assert_eq!(got, Outstanding::Unknown("lineage d-a".into()));
}

#[test]
fn st223_resolving_an_objection() {
    let open = [objection("api.changed", 5)];
    let go = |id: &str, outcome: Resolved, reason: &str| {
        resolve(&open, id, outcome, reason, |d| d == "d-rejected")
    };
    assert_eq!(
        go("api.changed", Resolved::Settled, "seen again"),
        Ok(settled("api.changed", 5))
    );
    let moved = go(
        "api.changed",
        Resolved::Moved("d-rejected".into()),
        "same one",
    )
    .unwrap();
    assert_eq!(moved.outcome, Resolved::Moved("d-rejected".into()));
    let other = Resolved::Moved("d-accepted".into());
    assert_eq!(
        go("api.changed", other, "x"),
        Err("objection_target_invalid")
    );
    assert_eq!(
        go("nope", Resolved::Settled, "x"),
        Err("objection_not_found")
    );
    let long = "x".repeat(201);
    for bad in ["", "a\nb", &long] {
        let got = go("api.changed", Resolved::Settled, bad);
        assert_eq!(got, Err("review_reason_invalid"), "{bad:?}");
    }
    assert!(go("api.changed", Resolved::Settled, &long[..200]).is_ok());
}

// ---- RG-26: a refused content that comes back

/// A verdict at `at` on blocks holding `contents`.
fn held(d: &str, v: Verdict, at: i64, contents: &[&str]) -> Entry {
    Entry {
        contents: contents.iter().map(|c| c.to_string()).collect(),
        ..verdict_at(d, v, at)
    }
}

/// `carriers` when the current report has `blocks`: occurrence, content.
fn with_blocks(
    live: &[Decision],
    blocks: &[(&str, &str)],
    log: &[Entry],
    lineages: &[Lineage],
) -> Vec<Carrier> {
    let now = live.iter().map(|d| (d.id.clone(), "r1".to_string()));
    let of = |(b, c): &(&str, &str)| (b.to_string(), c.to_string());
    let contents = blocks.iter().map(of).collect();
    lineage::carriers(live, &now.collect(), &contents, log, lineages)
}

/// `d-a` refused on two blocks, one removed; the rest accepted through `d-b`.
fn rest_accepted() -> (Vec<Entry>, Vec<Lineage>) {
    let log = vec![
        held("d-a", Rejected, 10, &["one", "two"]),
        held("d-b", Accepted, 20, &["one"]),
    ];
    let fates = [(B1, followed(&[B1])), (B2, Fate::Gone)];
    (log, vec![lineage("d-a", &["d-b"], &fates)])
}

#[test]
fn st223_accepting_the_rest_does_not_lift_the_part_put_back() {
    let (log, l) = rest_accepted();
    let rest = [on("d-b", &[B1])];
    assert_eq!(with_blocks(&rest, &[(B1, "one")], &log, &l), []);
    // put back, nobody explains it: the decision it was refused on owes again
    let back = [(B1, "one"), (B2, "two")];
    assert_eq!(with_blocks(&rest, &back, &log, &l), [gone("d-a")]);
    // put back, told by a new decision: that one owes
    let told = [on("d-b", &[B1]), on("d-n", &[B2])];
    assert_eq!(with_blocks(&told, &back, &log, &l), [live("d-n")]);
}

#[test]
fn st223_a_refused_content_is_known_whatever_its_file() {
    let (log, l) = rest_accepted();
    let ds = [on("d-b", &[B1]), on("d-n", &["src/other.rs#1"])];
    let back = [(B1, "one"), ("src/other.rs#1", "two")];
    assert_eq!(with_blocks(&ds, &back, &log, &l), [live("d-n")]);
}

#[test]
fn st223_only_a_later_act_on_that_content_clears_it() {
    let (mut log, l) = rest_accepted();
    let ds = [on("d-b", &[B1]), on("d-n", &[B2])];
    let back = [(B1, "one"), (B2, "two")];
    log.push(held("d-n", ClarificationRequested, 30, &["two"]));
    assert_eq!(
        with_blocks(&ds, &back, &log, &l),
        [live("d-n")],
        "a question"
    );
    log.push(held("d-n", Accepted, 40, &["two"]));
    assert_eq!(with_blocks(&ds, &back, &log, &l), []);
    // an acknowledgement clears it too, and is not the acceptance of the rest
    let (mut log, l) = rest_accepted();
    log.push(held("d-a", Acknowledged, 30, &["one", "two"]));
    assert_eq!(with_blocks(&ds, &back, &log, &l), []);
    // refused again since
    log.push(held("d-n", Rejected, 40, &["two"]));
    assert_eq!(with_blocks(&ds, &back, &log, &l), [live("d-n")]);
}

#[test]
fn st223_a_decision_that_keeps_its_id_does_not_hide_the_part_put_back() {
    // no lineage at all: `d-a` lost its second block, was accepted, then the block came back
    let log = [
        held("d-a", Rejected, 10, &["one", "two"]),
        held("d-a", Accepted, 20, &["one"]),
    ];
    let ds = [on("d-a", &[B1])];
    assert_eq!(with_blocks(&ds, &[(B1, "one")], &log, &[]), []);
    let back = [(B1, "one"), (B2, "two")];
    assert_eq!(with_blocks(&ds, &back, &log, &[]), [gone("d-a")]);
}

#[test]
fn st223_a_refused_content_already_owed_is_owed_once() {
    let log = [held("d-a", Rejected, 10, &["one"])];
    let ds = [on("d-a", &[B1]), on("d-twin", &[B2])];
    let twins = [(B1, "one"), (B2, "one")];
    assert_eq!(with_blocks(&ds, &twins, &log, &[]), [live("d-a")]);
}

#[test]
fn st223_a_live_decision_that_owes_a_part_nobody_explains_can_be_acknowledged() {
    let n = Now {
        head: "h2".into(),
        analysed: true,
        decisions: [("d-a".to_string(), ("r1".to_string(), State::Accepted))].into(),
        owed: [("d-a".to_string(), "r1".to_string())].into(),
        blocks: BTreeMap::new(),
    };
    let point = Pointed::Decision {
        decision: "d-a",
        review_revision: "r1",
    };
    let got = allowed_actions("h2", point, &n);
    assert!(got.iter().any(|a| a.verdict == Acknowledged), "{got:?}");
}
