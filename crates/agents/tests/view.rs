//! ST-217 T-2, T-3, T-4: the blocking view, pure (RG-217-1..22). Red until phase 7.

mod view_common;

use anvil_agents::chantier::{Chantier, End, option_label};
use anvil_agents::reconcile::{Prereq, resume_guard};
use anvil_agents::view::*;
use view_common::*;

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn blocking(s: &Scene) -> Blocking {
    s.view().blocking.expect("a condition is raised")
}

fn with_since(since: u64) -> Option<Since> {
    Some(Since { since: Some(since) })
}

// ---- T-1: the constructor ----

#[test]
fn facts_construct_through_later_absent_only() {
    let rec = at10_code_in_progress();
    let f = Facts::later_absent(NAME, &rec, &[], NOW, DIGEST);
    assert_eq!(f.refusal, None);
    assert_eq!(f.pr, PrState::NoReview);
    assert_eq!(f.patch_changed, None);
    assert_eq!(f.rejections, Rejections::Absent);
    assert_eq!(f.limit, None);
    assert_eq!(f.request_open, None);
    assert_eq!(f.delivery_failed, None);
    assert!(f.prerequisites.is_empty());
    assert!(!f.law_changed_since_plan);
    assert_eq!(f.wait, None);
    assert!(!f.question_open);
    assert_eq!(raised(&f), ["launch_pending"]);
}

#[test]
fn conditions_has_twenty_ids_waiting_external_last() {
    assert_eq!(CONDITIONS.len(), 20);
    assert_eq!(CONDITIONS[0], "ended");
    assert_eq!(CONDITIONS[18], "working");
    assert_eq!(CONDITIONS[19], "waiting_external");
}

// ---- T-2: one row per condition ----

type Row = (&'static str, fn() -> Scene, &'static str);

fn validated() -> Scene {
    Scene::of(all_validated())
}

/// `(id, a situation that raises it, the id that leads there)`.
const ROWS: [Row; 20] = [
    ("ended", || Scene::of(ended_item()), "ended"),
    (
        "merged_outside",
        || validated().pr(PrState::Merged),
        "merged_outside",
    ),
    (
        "rejection_outstanding",
        || s0().known(&["d-subsets"]),
        "rejection_outstanding",
    ),
    (
        "rejection_unknown",
        || {
            let mut s = s0();
            s.rejections = Rejections::Unknown { since: Some(t(8)) };
            s
        },
        "rejection_unknown",
    ),
    (
        "pr_patch_changed",
        || {
            let mut s = validated();
            s.patch_changed = with_since(t(11));
            s
        },
        "pr_patch_changed",
    ),
    (
        "waiting_pilot",
        || Scene::of(at10_code_to_validate()),
        "waiting_pilot",
    ),
    (
        "session_lost",
        || {
            Scene::of(at10_code_in_progress()).records(vec![with_holder(
                "s-7",
                Some(7),
                Life::Lost,
            )])
        },
        "session_lost",
    ),
    (
        "launch_refused",
        || Scene::of(at10_code_in_progress()).refused("copy_failed", true),
        "launch_refused",
    ),
    (
        "launch_pending",
        || Scene::of(at10_code_in_progress()),
        "launch_pending",
    ),
    (
        "no_live_session",
        || {
            Scene::of(at10_code_in_progress()).records(vec![with_holder(
                "s-7",
                Some(7),
                Life::Ended,
            )])
        },
        "no_live_session",
    ),
    (
        "observation_unavailable",
        || {
            let mut r = with_holder("s-7", Some(7), Life::Running);
            r.observation_since = Some(NOW - 400_000);
            Scene::of(at10_code_in_progress()).records(vec![r])
        },
        "observation_unavailable",
    ),
    (
        "limit_until",
        || {
            let mut s = s0();
            s.limit = Some(LimitFact {
                until: NOW + 1,
                since: Some(t(8)),
            });
            s
        },
        "limit_until",
    ),
    (
        "request_open",
        || {
            let mut s = validated();
            s.request_open = with_since(t(11));
            s
        },
        "request_open",
    ),
    (
        "delivery_failed",
        || {
            let mut s = validated();
            s.delivery_failed = with_since(t(11));
            s
        },
        "delivery_failed",
    ),
    (
        "prerequisite_open",
        || {
            let mut s = s0();
            s.prerequisites = vec![prereq("st-12", Prereq::Open)];
            s
        },
        "prerequisite_open",
    ),
    (
        "prerequisite_abandoned",
        || {
            let mut s = s0();
            s.prerequisites = vec![prereq("st-12", Prereq::Abandoned)];
            s
        },
        "prerequisite_abandoned",
    ),
    (
        "prerequisite_not_started",
        || {
            let mut s = s0();
            s.prerequisites = vec![prereq("st-12", Prereq::NotStarted)];
            s
        },
        "prerequisite_not_started",
    ),
    (
        "law_changed_since_plan",
        || {
            let mut s = s0();
            s.law_changed_since_plan = true;
            s
        },
        "law_changed_since_plan",
    ),
    ("working", s0, "working"),
    (
        "waiting_external",
        || {
            let mut s = s0();
            s.wait = with_since(t(8));
            s
        },
        "working",
    ),
];

#[test]
fn rows_ids_equal_conditions_as_sets() {
    let rows: Vec<&str> = ROWS.iter().map(|r| r.0).collect();
    assert_eq!(rows, CONDITIONS);
}

#[test]
fn every_row_raises_its_id_and_the_leading_one_leads() {
    for (id, build, leading) in ROWS {
        let s = build();
        assert!(s.raised().contains(&id), "{id} not raised");
        assert_eq!(blocking(&s).condition, leading, "leading of row {id}");
    }
}

#[test]
fn raised_is_in_conditions_order_with_no_duplicate() {
    for (id, build, _) in ROWS {
        let r = build().raised();
        let pos: Vec<usize> = r
            .iter()
            .map(|c| CONDITIONS.iter().position(|x| x == c).unwrap())
            .collect();
        assert!(pos.windows(2).all(|w| w[0] < w[1]), "row {id}: {r:?}");
    }
}

#[test]
fn absent_fact_adds_exactly_its_id() {
    assert_eq!(s0().raised(), ["working"]);
    let cases: [(&str, Scene, Vec<&str>); 8] = [
        (
            "Known",
            s0().known(&["d-a", "d-b"]),
            vec!["rejection_outstanding", "working"],
        ),
        (
            "Unknown",
            {
                let mut s = s0();
                s.rejections = Rejections::Unknown { since: None };
                s
            },
            vec!["rejection_unknown", "working"],
        ),
        (
            "patch_changed",
            {
                let mut s = s0();
                s.patch_changed = Some(Since { since: None });
                s
            },
            vec!["pr_patch_changed", "working"],
        ),
        (
            "request_open",
            {
                let mut s = s0();
                s.request_open = Some(Since { since: None });
                s
            },
            vec!["request_open", "working"],
        ),
        (
            "delivery_failed",
            {
                let mut s = s0();
                s.delivery_failed = Some(Since { since: None });
                s
            },
            vec!["delivery_failed", "working"],
        ),
        (
            "law_changed_since_plan",
            {
                let mut s = s0();
                s.law_changed_since_plan = true;
                s
            },
            vec!["law_changed_since_plan", "working"],
        ),
        (
            "wait",
            {
                let mut s = s0();
                s.wait = Some(Since { since: None });
                s
            },
            vec!["working", "waiting_external"],
        ),
        ("Known empty", s0().known(&[]), vec!["working"]),
    ];
    for (fact, s, want) in cases {
        assert_eq!(s.raised(), want, "fact {fact}");
    }
}

#[test]
fn limit_boundary() {
    let at = |until: u64| {
        let mut s = s0();
        s.limit = Some(LimitFact {
            until,
            since: Some(t(8)),
        });
        s
    };
    let on = at(NOW + 1);
    assert_eq!(on.raised(), ["limit_until", "working"]);
    let b = blocking(&on);
    assert_eq!(b.condition, "limit_until");
    assert_eq!(b.until, Some(NOW + 1));
    assert_eq!(b.owner, "provider");
    assert_eq!(b.detail, ["working"]);
    for until in [NOW, NOW - 1] {
        let off = at(until);
        assert_eq!(off.raised(), ["working"]);
        let b = blocking(&off);
        assert_eq!(b.condition, "working");
        assert_eq!(b.until, None);
    }
}

#[test]
fn refusal_with_to_validate_not_raised() {
    let s = Scene::of(at10_code_to_validate()).refused("copy_failed", true);
    assert_eq!(s.raised(), ["waiting_pilot"]);
}

#[test]
fn ended_holder_older_attempt_is_launch_pending() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-3", Some(3), Life::Ended)]);
    assert_eq!(s.raised(), ["launch_pending"]);
}

#[test]
fn lost_holder_is_session_lost_not_no_live_session() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Lost)]);
    assert_eq!(s.raised(), ["session_lost"]);
}

#[test]
fn reserved_holder_is_working() {
    let s = Scene::of(at10_code_in_progress()).records(vec![with_holder(
        "s-7",
        Some(7),
        Life::Reserved,
    )]);
    assert_eq!(s.raised(), ["working"]);
}

#[test]
fn released_holder_is_no_live_session_not_launch_pending() {
    let s = Scene::of(at10_code_in_progress()).records(vec![with_holder(
        "s-7",
        Some(7),
        Life::Released,
    )]);
    assert_eq!(s.raised(), ["no_live_session"]);
}

#[test]
fn no_live_session_has_no_since() {
    for life in [Life::Ended, Life::Released] {
        let s = Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), life)]);
        let b = blocking(&s);
        assert_eq!(
            (b.condition, b.owner.as_str(), b.since),
            ("no_live_session", "pilot", None)
        );
    }
}

#[test]
fn owner_by_refusal_class() {
    let rows = [
        ("copy_failed", true, "system"),
        ("quota_economy", true, "provider"),
        ("escalation_exhausted", false, "pilot"),
        ("repo_not_trusted", false, "pilot"),
        ("does_not_exist", false, "pilot"),
    ];
    for (id, transient, owner) in rows {
        let b = blocking(&Scene::of(at10_code_in_progress()).refused(id, transient));
        assert_eq!(
            (b.condition, b.owner.as_str()),
            ("launch_refused", owner),
            "{id}"
        );
    }
}

#[test]
fn since_sources() {
    // waiting_pilot: the latest `submitted` entry of the phase.
    let s = Scene::of(at12_sheet_to_validate());
    assert_eq!(blocking(&s).since, Some(1_768_480_120_000));
    // session_lost: the smallest lost_since.
    let (mut a, mut b) = (
        with_holder("s-1", Some(7), Life::Lost),
        with_holder("s-2", Some(3), Life::Lost),
    );
    (a.lost_since, b.lost_since) = (Some(500), Some(300));
    let s = Scene::of(at10_code_in_progress()).records(vec![a, b]);
    assert_eq!(blocking(&s).since, Some(300));
    // working: started_at, else the entry that opened the attempt (entry 7).
    assert_eq!(blocking(&s0()).since, Some(1_768_480_420_000));
    let mut r = with_holder("s-7", Some(7), Life::Running);
    r.started_at = Some(1_768_480_425_000);
    let s = Scene::of(at10_code_in_progress()).records(vec![r]);
    assert_eq!(blocking(&s).since, Some(1_768_480_425_000));
    // launch_pending: entry att; launch_refused: refusal.at.
    assert_eq!(
        blocking(&Scene::of(at10_code_in_progress())).since,
        Some(1_768_480_420_000)
    );
    let s = Scene::of(at10_code_in_progress()).refused("copy_failed", true);
    assert_eq!(blocking(&s).since, Some(1_768_480_450_000));
    // merged_outside: no time.
    assert_eq!(blocking(&validated().pr(PrState::Merged)).since, None);
    // observation_unavailable: the smallest observation_since.
    let (mut a, mut b) = (
        with_holder("s-1", Some(7), Life::Running),
        with_holder("s-2", Some(6), Life::Running),
    );
    (a.observation_since, b.observation_since) = (Some(900), Some(800));
    let s = Scene::of(at10_code_in_progress()).records(vec![a, b]);
    assert_eq!(blocking(&s).since, Some(800));
    // a fact with no time has none; never 0.
    let mut s = validated();
    s.request_open = Some(Since { since: None });
    assert_eq!(blocking(&s).since, None);
    // ended: the last entry.
    assert_eq!(blocking(&Scene::of(ended_item())).since, Some(t(12)));
}

#[test]
fn pr_states() {
    let r = |p| validated().pr(p).raised();
    assert_eq!(r(PrState::Merged), ["merged_outside"]);
    for p in [PrState::Unreadable, PrState::Open, PrState::NoReview] {
        assert!(r(p).is_empty(), "{p:?}");
    }
}

#[test]
fn prerequisite_owners() {
    let mut s = validated();
    s.prerequisites = vec![prereq("st-14", Prereq::Open), prereq("st-12", Prereq::Open)];
    let b = blocking(&s);
    assert_eq!(
        (b.condition, b.owner.as_str()),
        ("prerequisite_open", "story st-12")
    );
    s.prerequisites = vec![prereq("st-12", Prereq::Abandoned)];
    assert_eq!(blocking(&s).owner, "pilot");
    s.prerequisites = vec![prereq("st-12", Prereq::Finished)];
    assert!(s.raised().is_empty());
}

#[test]
fn working_owner_is_the_holder_session() {
    let b = blocking(&s0());
    assert_eq!((b.condition, b.owner.as_str()), ("working", "session s-7"));
}

// ---- normal wait and ended session (pilot additions, 2026-12-21) ----

#[test]
fn waiting_external_alone_is_informational() {
    let mut s = validated();
    s.wait = with_since(t(11));
    assert_eq!(s.raised(), ["waiting_external"]);
    let b = blocking(&s);
    assert_eq!(b.condition, "waiting_external");
    assert_eq!(b.owner, "event");
    assert_eq!(b.since, Some(t(11)));
    assert_eq!(b.until, None);
    assert!(b.detail.is_empty());
}

#[test]
fn waiting_external_never_leads_over_another_condition() {
    for (id, build, leading) in ROWS {
        if id == "waiting_external" {
            continue;
        }
        let mut s = build();
        s.wait = with_since(t(8));
        let b = blocking(&s);
        assert_eq!(b.condition, leading, "row {id}");
        if id != "ended" {
            assert!(b.detail.contains(&"waiting_external"), "row {id}");
        }
    }
}

#[test]
fn waiting_external_is_not_raised_on_a_final_item() {
    let mut s = Scene::of(ended_item());
    s.wait = with_since(t(8));
    assert_eq!(s.raised(), ["ended"]);
    assert!(blocking(&s).detail.is_empty());
}

#[test]
fn ended_is_raised_only_for_a_final_item() {
    for (id, build, _) in ROWS {
        let s = build();
        assert_eq!(
            s.raised().contains(&"ended"),
            s.rec.end != End::None,
            "row {id}"
        );
    }
}

#[test]
fn an_ended_session_is_no_live_session_never_a_delivery() {
    // The session ended with the phase still in progress: nothing is delivered.
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Ended)]);
    let v = s.view();
    let b = v.blocking.expect("blocking");
    assert_eq!(
        (b.condition, b.owner.as_str()),
        ("no_live_session", "pilot")
    );
    assert!(!s.raised().contains(&"ended"));
    assert!(v.actions.iter().any(|a| a.action == "resume"));
    assert!(!v.actions.iter().any(|a| a.action == "end"));
    // Same with every phase validated and an ended session record: the item is not final.
    let mut s = validated().records(vec![with_holder("s-7", Some(7), Life::Ended)]);
    assert!(!s.raised().contains(&"ended"));
    assert!(s.view().blocking.is_none());
    // A merged PR is not a delivery either: `end` is offered, the item stays live.
    s = s.pr(PrState::Merged);
    assert_eq!(s.raised(), ["merged_outside"]);
    assert!(s.actions().contains(&"end".to_string()));
    // Only a final item reads `ended`.
    assert_eq!(blocking(&Scene::of(ended_item())).condition, "ended");
}

#[test]
fn closed_view_types_carry_no_declared_text() {
    let v = Scene::of(at10_resumed_citing(&[])).view();
    let LastTransition {
        rev,
        kind,
        phase,
        by,
        at,
    } = v.last_transition.expect("last transition");
    assert_eq!(
        (rev, kind.as_str(), phase.as_str(), by.as_str()),
        (8, "resumed", "code", "pilot")
    );
    assert_eq!(at, t(8));
    let Blocking {
        condition,
        owner,
        since,
        until,
        detail,
    } = blocking(&s0());
    assert_eq!(
        (condition, owner.as_str(), until, detail.len()),
        ("working", "session s-7", None, 0)
    );
    assert_eq!(since, Some(t(7)));
    let VerbRow {
        action,
        label,
        name,
        option,
        enabled,
        reason,
        takes_note,
        confirm,
        expects,
    } = s0().view().actions.remove(0);
    let Expects {
        chantier,
        id,
        phase,
        rev,
        digest,
        confirm: c,
        extend_cap,
        answer,
        head,
        base,
        target,
    } = expects;
    assert_eq!(
        (action.as_str(), label.as_str()),
        ("reopen-sheet", "Reopen sheet")
    );
    assert_eq!(
        (name, option.as_str(), enabled, reason),
        ("agents.chantier.reopen", "", true, "")
    );
    assert_eq!((takes_note, confirm), (false, false));
    assert_eq!(chantier.as_deref(), Some("at-10"));
    assert_eq!((id, phase.as_deref(), rev), (None, Some("sheet"), Some(7)));
    assert_eq!((digest, c, extend_cap, answer), (None, None, None, None));
    assert_eq!((head, base, target), (None, None, None));
}

// ---- T-3: last_transition, attempt, final items ----

#[test]
fn last_transition_rev_is_history_len_not_attempt() {
    let v = Scene::of(at10_skeleton_to_validate()).view();
    assert_eq!(
        v.last_transition,
        Some(LastTransition {
            rev: 6,
            kind: "submitted".into(),
            phase: "skeleton".into(),
            by: "s-1".into(),
            at: t(6)
        })
    );
    assert_eq!(v.attempt, 5);
    let v = Scene::of(at10_resumed_citing(&[])).view();
    assert_eq!(
        v.last_transition.map(|l| (l.rev, l.kind)),
        Some((8, "resumed".into()))
    );
    assert_eq!(v.attempt, 8);
    let v = s0().view();
    assert_eq!(
        v.last_transition,
        Some(LastTransition {
            rev: 7,
            kind: "validated".into(),
            phase: "skeleton".into(),
            by: "pilot".into(),
            at: 1_768_480_420_000
        })
    );
    assert_eq!(v.attempt, 7);
}

#[test]
fn empty_history_has_no_last_transition_and_attempt_zero() {
    let mut rec = at10_code_in_progress();
    rec.history.clear();
    let s = Scene::of(rec);
    let v = s.view();
    assert_eq!(v.last_transition, None);
    assert_eq!(v.attempt, 0);
    assert_eq!(v.blocking, None);
    assert!(s.raised().is_empty());
}

#[test]
fn final_item_blocking_ended_owner_empty_since_last_entry() {
    let v = Scene::of(ended_item()).view();
    assert_eq!(
        v.blocking,
        Some(Blocking {
            condition: "ended",
            owner: String::new(),
            since: Some(t(12)),
            until: None,
            detail: vec![]
        })
    );
    assert_eq!(
        v.last_transition.map(|l| (l.rev, l.kind, l.phase)),
        Some((12, "ended".into(), "".into()))
    );
    assert!(v.actions.is_empty());
}

#[test]
fn all_validated_pr_open_has_no_blocking() {
    let s = validated().pr(PrState::Open);
    assert_eq!(s.view().blocking, None);
    assert_eq!(
        s.actions(),
        ids(&[
            "reopen-sheet",
            "reopen-da",
            "reopen-skeleton",
            "reopen-code",
            "reopen-review",
            "amend",
            "abandon"
        ])
    );
}

#[test]
fn waiting_pilot_is_in_raised_for_to_validate() {
    let s = Scene::of(at10_code_to_validate());
    assert!(s.raised().contains(&"waiting_pilot"));
    assert_eq!(blocking(&s).condition, "waiting_pilot");
    assert_eq!(blocking(&s).since, Some(t(8)));
}

#[test]
fn two_calls_are_equal() {
    let s = s0().known(&["d-a"]);
    assert_eq!(s.view(), s.view());
}

// ---- T-4: actions = the dry-run set ----

const BUSY: [&str; 6] = [
    "reopen-sheet",
    "reopen-da",
    "reopen-skeleton",
    "reopen-code",
    "amend",
    "abandon",
];

#[test]
fn at10_code_busy_holder() {
    assert_eq!(s0().actions(), ids(&BUSY));
}

#[test]
fn at10_code_no_record_adds_resume_first() {
    let mut want = vec!["resume"];
    want.extend(BUSY);
    assert_eq!(Scene::of(at10_code_in_progress()).actions(), ids(&want));
}

#[test]
fn lost_holder_has_no_resume() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Lost)]);
    assert_eq!(s.actions(), ids(&BUSY));
}

#[test]
fn list_at12_sheet_to_validate() {
    let mut s = Scene::of(at12_sheet_to_validate());
    s.name = "at-12".into();
    assert_eq!(
        s.actions(),
        ids(&["validate", "resume", "reopen-sheet", "amend", "abandon"])
    );
}

#[test]
fn at10_code_amend_listed_with_kept_three() {
    let s = s0();
    assert_eq!(
        s.rec
            .phases
            .iter()
            .filter(|p| p.state == anvil_agents::chantier::State::Validated)
            .count(),
        3
    );
    assert!(s.actions().contains(&"amend".to_string()));
}

#[test]
fn list_at10_code_to_validate() {
    let s = Scene::of(at10_code_to_validate());
    assert_eq!(
        s.actions(),
        ids(&[
            "validate",
            "resume",
            "back-sheet",
            "back-da",
            "back-skeleton",
            "reopen-sheet",
            "reopen-da",
            "reopen-skeleton",
            "reopen-code",
            "amend",
            "abandon"
        ])
    );
}

#[test]
fn final_item_has_no_actions() {
    assert!(Scene::of(ended_item()).actions().is_empty());
    let abandoned = at10_code_in_progress().finish(End::Abandoned, "pilot", 9);
    assert!(Scene::of(abandoned).actions().is_empty());
}

#[test]
fn reopen_review_not_listed_when_never_reached() {
    assert!(!s0().actions().contains(&"reopen-review".to_string()));
}

#[test]
fn validate_with_empty_digest_not_listed() {
    let bad = [
        "",
        &DIGEST[..63],
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdeF",
    ];
    for d in bad {
        let mut s = Scene::of(at12_sheet_to_validate());
        s.digest = d.into();
        assert!(
            !s.actions().contains(&"validate".to_string()),
            "digest {d:?}"
        );
    }
    let long = format!("{DIGEST}0");
    let mut s = Scene::of(at12_sheet_to_validate());
    s.digest = long;
    assert!(!s.actions().contains(&"validate".to_string()));
}

#[test]
fn back_code_on_code_not_listed() {
    let a = Scene::of(at10_code_to_validate()).actions();
    for q in ["back-code", "back-review"] {
        assert!(!a.contains(&q.to_string()), "{q}");
    }
}

#[test]
fn rebind_not_listed_without_patch_changed() {
    let s = validated().pr(PrState::Open);
    assert!(!s.actions().contains(&"rebind".to_string()));
}

// CTDD: ST-208 T-c: the row carries what the pilot saw, all of it
#[test]
fn rebind_is_listed_with_the_head_the_base_and_the_target_read_now() {
    let mut s = validated().pr(PrState::Open);
    s.rec.review = "acme/app#7".into();
    s.patch_changed = Some(Since { since: None });
    s.rebind = Some(pr_now());
    let v = s.view();
    let row = v.actions.iter().find(|a| a.action == "rebind").unwrap();
    assert_eq!((row.name, row.confirm), ("agents.chantier.rebind", true));
    let x = &row.expects;
    let sent = [&x.head, &x.base, &x.target].map(|v| v.as_deref());
    assert_eq!(sent, [Some("h9"), Some("m9"), Some("main")]);
    assert_eq!(x.rev, Some(s.rec.rev()));
    // unreadable: raised, nothing to accept
    s.rebind = None;
    assert_eq!(s.raised()[0], "pr_patch_changed");
    assert!(!s.actions().contains(&"rebind".to_string()));
}

#[test]
fn end_rows() {
    let tail = |s: &Scene| s.actions().last().cloned().unwrap();
    // every phase validated: NoReview and Merged list `end`, Open and Unreadable do not.
    for (p, listed) in [
        (PrState::NoReview, true),
        (PrState::Open, false),
        (PrState::Merged, true),
        (PrState::Unreadable, false),
    ] {
        let a = validated().pr(p).actions();
        assert_eq!(a.contains(&"end".to_string()), listed, "validated {p:?}");
        assert_eq!(a.last().map(String::as_str), Some("abandon"));
        if listed {
            assert_eq!(a[a.len() - 2], "end");
        }
    }
    // a phase left: Merged lists `end` (outside the cycle), the others do not.
    for (p, listed) in [
        (PrState::NoReview, false),
        (PrState::Open, false),
        (PrState::Merged, true),
        (PrState::Unreadable, false),
    ] {
        let s = s0().pr(p);
        assert_eq!(
            s.actions().contains(&"end".to_string()),
            listed,
            "phase left {p:?}"
        );
        assert_eq!(tail(&s), "abandon");
    }
    let s = s0().pr(PrState::Merged);
    assert_eq!(
        s.actions(),
        ids(&[
            "reopen-sheet",
            "reopen-da",
            "reopen-skeleton",
            "reopen-code",
            "amend",
            "end",
            "abandon"
        ])
    );
}

#[test]
fn escalation_exhausted_lists_resume_extend_cap() {
    for id in ["escalation_exhausted", "cycle_cap_reached"] {
        let s = Scene::of(at10_code_in_progress()).refused(id, false);
        let a = s.actions();
        assert_eq!(
            &a[..3],
            ["resume", "resume_extend_cap", "reopen-sheet"],
            "{id}"
        );
    }
    let s = Scene::of(at10_code_in_progress()).refused("copy_failed", true);
    assert!(!s.actions().contains(&"resume_extend_cap".to_string()));
    let mut s = s0();
    s.refusal = Some(with_refusal("escalation_exhausted", false));
    let a = s.actions();
    assert!(!a.contains(&"resume".to_string()) && !a.contains(&"resume_extend_cap".to_string()));
}

fn row(s: &Scene, action: &str) -> VerbRow {
    s.view()
        .actions
        .into_iter()
        .find(|r| r.action == action)
        .unwrap_or_else(|| panic!("{action} not listed"))
}

fn exp(chantier: &str, rev: u64) -> Expects {
    Expects {
        chantier: Some(chantier.into()),
        rev: Some(rev),
        ..Expects::default()
    }
}

#[test]
fn row_shape_validate() {
    let mut s = Scene::of(at12_sheet_to_validate());
    s.name = "at-12".into();
    assert_eq!(
        row(&s, "validate"),
        VerbRow {
            action: "validate".into(),
            label: "Validate".into(),
            name: "agents.chantier.decide",
            option: "validate".into(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                digest: Some(DIGEST.into()),
                ..exp("at-12", 2)
            },
        }
    );
    assert_eq!(
        row(&s0(), "reopen-code"),
        VerbRow {
            action: "reopen-code".into(),
            label: "Reopen code".into(),
            name: "agents.chantier.reopen",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                phase: Some("code".into()),
                ..exp("at-10", 7)
            },
        }
    );
}

#[test]
fn row_shape_other_verbs() {
    let free = Scene::of(at10_code_in_progress());
    let r = row(&free, "resume");
    assert_eq!(
        (
            r.label.as_str(),
            r.name,
            r.option.as_str(),
            r.takes_note,
            r.confirm
        ),
        ("Resume", "agents.chantier.decide", "resume", true, false)
    );
    assert_eq!(r.expects, exp("at-10", 7));
    let r = row(&Scene::of(at10_code_to_validate()), "back-sheet");
    assert_eq!(
        (r.label.as_str(), r.name, r.option.as_str(), r.takes_note),
        (
            "Send back to sheet",
            "agents.chantier.decide",
            "back-sheet",
            true
        )
    );
    assert_eq!(r.expects, exp("at-10", 8));
    let r = row(
        &free.clone().refused("escalation_exhausted", false),
        "resume_extend_cap",
    );
    assert_eq!(
        (r.label.as_str(), r.name, r.option.as_str(), r.takes_note),
        (
            "Resume with a higher cap",
            "agents.chantier.decide",
            "resume",
            true
        )
    );
    assert_eq!(
        r.expects,
        Expects {
            extend_cap: Some("true".into()),
            ..exp("at-10", 7)
        }
    );
    let r = row(&free, "amend");
    assert_eq!(
        (r.label.as_str(), r.name, r.confirm),
        ("Amend the phases", "agents.chantier.amend", false)
    );
    assert_eq!(r.expects, exp("at-10", 7));
    let r = row(&free, "abandon");
    assert_eq!(
        (r.label.as_str(), r.name, r.confirm),
        ("Abandon", "agents.chantier.abandon", true)
    );
    let r = row(&validated(), "end");
    assert_eq!(
        (r.label.as_str(), r.name, r.option.as_str(), r.confirm),
        ("End", "agents.chantier.end", "", true)
    );
    assert_eq!(r.expects, exp("at-10", 11));
}

#[test]
fn every_row_is_enabled_with_no_reason() {
    for s in [
        s0(),
        Scene::of(at10_code_to_validate()),
        validated().pr(PrState::Merged),
    ] {
        for r in s.view().actions {
            assert!(r.enabled && r.reason.is_empty(), "{}", r.action);
        }
    }
}

#[test]
fn labels_come_from_option_label() {
    let s = Scene::of(at10_code_to_validate());
    let mut n = 0;
    for r in s
        .view()
        .actions
        .iter()
        .filter(|r| r.name == "agents.chantier.decide")
    {
        assert_eq!(
            Some(r.label.clone()),
            option_label(&r.option),
            "{}",
            r.action
        );
        n += 1;
    }
    assert_eq!(n, 5); // validate, resume, three back-<q>
    // the engine's own decision lists the same labels
    let open = at10_code_in_progress()
        .submit("codeur", "s-1", 2)
        .unwrap()
        .open
        .unwrap();
    for (key, label) in open.options {
        let r = row(&s, &key);
        assert_eq!(r.label, label, "{key}");
    }
}

#[test]
fn takes_note_table() {
    let scenes = [
        Scene::of(at10_code_in_progress()).refused("escalation_exhausted", false),
        Scene::of(at10_code_to_validate()),
        validated().pr(PrState::Merged),
    ];
    let mut seen = 0;
    for s in scenes {
        for r in s.view().actions {
            let want = matches!(r.action.as_str(), "resume" | "resume_extend_cap")
                || r.action.starts_with("back-");
            assert_eq!(r.takes_note, want, "{}", r.action);
            seen += 1;
        }
    }
    assert!(seen > 20);
}

#[test]
fn confirm_table() {
    let scenes = [
        Scene::of(at10_code_in_progress()).refused("escalation_exhausted", false),
        Scene::of(at10_code_to_validate()),
        validated().pr(PrState::Merged),
    ];
    for s in scenes {
        for r in s.view().actions {
            assert_eq!(
                r.confirm,
                matches!(r.action.as_str(), "abandon" | "end"),
                "{}",
                r.action
            );
        }
    }
}

#[test]
fn resume_equals_resume_guard_ok() {
    use Life::*;
    let shapes: Vec<Vec<RecordFact>> = vec![
        vec![],
        vec![with_holder("s-7", Some(7), Running)],
        vec![with_holder("s-7", Some(7), Reserved)],
        vec![with_holder("s-7", Some(7), Lost)],
        vec![with_holder("s-3", Some(3), Lost)],
        vec![with_holder("s-7", Some(7), Ended)],
        vec![with_holder("s-7", Some(7), Released)],
        vec![with_holder("s-3", Some(3), Running)],
        vec![with_holder("s-7", None, Running)],
    ];
    let items = [
        at10_code_in_progress(),
        at10_code_to_validate(),
        all_validated(),
        ended_item(),
    ];
    for rec in &items {
        for records in &shapes {
            let s = Scene::of(rec.clone()).records(records.clone());
            let listed = s.actions().contains(&"resume".to_string());
            let guard = resume_guard(Some(rec), &held_recs(records));
            assert_eq!(listed, guard.is_ok(), "{:?} {records:?}", s.view().blocking);
        }
    }
    let lost = with_holder("s-7", Some(7), Lost);
    assert!(resume_guard(Some(&items[0]), &held_recs(&[lost])).is_err());
    let ended = with_holder("s-7", Some(7), Ended);
    assert!(resume_guard(Some(&items[0]), &held_recs(&[ended])).is_ok());
}

#[test]
fn candidate_loop_never_mutates_the_item() {
    let s = s0();
    let before: Chantier = s.rec.clone();
    let _ = s.view();
    assert_eq!(s.rec, before);
}

// ---- T-5: `other_actions`, the five of the named session (RG-217-23, 25) ----

fn others(s: &Scene) -> Vec<VerbRow> {
    s.view().other_actions
}

/// `(action, enabled, reason)` of every row.
fn brief(rows: &[VerbRow]) -> Vec<(&str, bool, &str)> {
    rows.iter()
        .map(|r| (r.action.as_str(), r.enabled, r.reason))
        .collect()
}

fn labels(rows: &[VerbRow]) -> Vec<&str> {
    rows.iter().map(|r| r.label.as_str()).collect()
}

fn rec_with(id: &str, attempt: u32, life: Life, edit: fn(&mut RecordFact)) -> RecordFact {
    let mut r = with_holder(id, Some(attempt), life);
    edit(&mut r);
    r
}

#[test]
fn running_readable() {
    let rows = others(&s0());
    assert_eq!(
        brief(&rows),
        [
            ("stop", true, ""),
            ("declare_lost", false, "observation_available"),
            ("declare_ended", false, "not_lost"),
            ("reconcile_now", true, ""),
            ("resume", false, "session_live"),
        ]
    );
    assert_eq!(
        labels(&rows),
        [
            "Stop s-7",
            "Declare s-7 lost",
            "Declare s-7 ended",
            "Reconcile now",
            "Resume"
        ]
    );
}

#[test]
fn lost_record() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Lost)]);
    assert_eq!(
        brief(&others(&s)),
        [
            ("stop", false, "not_running"),
            ("declare_lost", false, "not_running"),
            ("declare_ended", true, ""),
            ("reconcile_now", true, ""),
            ("resume", false, "session_lost"),
        ]
    );
}

#[test]
fn running_with_observation_since_declare_lost_enabled() {
    let r = rec_with("s-7", 7, Life::Running, |r| {
        r.observation_since = Some(t(8))
    });
    let rows = others(&Scene::of(at10_code_in_progress()).records(vec![r]));
    assert_eq!(
        brief(&rows)[..3],
        [
            ("stop", true, ""),
            ("declare_lost", true, ""),
            ("declare_ended", false, "not_lost"),
        ]
    );
}

#[test]
fn ended_holder_in_progress_resume_enabled() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Ended)]);
    assert_eq!(
        brief(&others(&s)),
        [
            ("stop", false, "not_running"),
            ("declare_lost", false, "not_running"),
            ("declare_ended", false, "not_lost"),
            ("reconcile_now", true, ""),
            ("resume", true, ""),
        ]
    );
}

#[test]
fn no_record_ns_none() {
    let s = Scene::of(at10_code_in_progress());
    let rows = others(&s);
    assert_eq!(
        brief(&rows),
        [
            ("stop", false, "not_running"),
            ("declare_lost", false, "not_running"),
            ("declare_ended", false, "not_lost"),
            ("reconcile_now", true, ""),
            ("resume", true, ""),
        ]
    );
    assert_eq!(
        labels(&rows),
        [
            "Stop",
            "Declare lost",
            "Declare ended",
            "Reconcile now",
            "Resume"
        ]
    );
    for r in &rows[..3] {
        assert_eq!(
            r.expects.id, None,
            "{}: no id without a named session",
            r.action
        );
    }
}

#[test]
fn running_without_reference_stop_disabled_declare_ended_enabled() {
    let r = rec_with("s-7", 7, Life::Running, |r| r.has_ref = false);
    let rows = others(&Scene::of(at10_code_in_progress()).records(vec![r]));
    assert_eq!(
        brief(&rows)[..3],
        [
            ("stop", false, "not_running"),
            ("declare_lost", false, "observation_available"),
            ("declare_ended", true, ""),
        ]
    );
}

#[test]
fn final_item_has_its_five_rows_then_its_cleanup() {
    let rows = others(&Scene::of(ended_item()));
    assert_eq!(
        brief(&rows),
        [
            ("stop", false, "not_running"),
            ("declare_lost", false, "not_running"),
            ("declare_ended", false, "not_lost"),
            ("reconcile_now", true, ""),
            ("resume", false, "work_item_final"),
            ("clean_up", true, ""),
        ]
    );
    assert!(Scene::of(ended_item()).view().actions.is_empty());
}

#[test]
fn final_item_with_question_appends_two_settle_rows() {
    let mut s = Scene::of(ended_item());
    s.question_open = true;
    let rows = others(&s);
    assert_eq!(rows.len(), 7);
    assert_eq!(
        rows[5],
        VerbRow {
            action: "settle_release".into(),
            label: "Settle: release".into(),
            name: "agents.chantier.settle",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: true,
            expects: Expects {
                chantier: Some("at-10".into()),
                answer: Some("release".into()),
                ..Expects::default()
            },
        }
    );
    assert_eq!(rows[6].action, "settle_keep");
    assert_eq!(rows[6].label, "Settle: keep");
    assert_eq!(rows[6].expects.answer.as_deref(), Some("keep"));
    assert!(rows[6].confirm && rows[6].enabled);
}

#[test]
fn final_item_without_question_offers_its_cleanup_rg_240_7() {
    let s = Scene::of(ended_item());
    let rows = others(&s);
    assert_eq!(rows.len(), 6);
    assert_eq!(
        rows[5],
        VerbRow {
            action: "clean_up".into(),
            label: "Clean up".into(),
            name: "agents.chantier.end",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: true,
            expects: Expects {
                chantier: Some("at-10".into()),
                rev: Some(ended_item().rev()),
                ..Expects::default()
            },
        }
    );
}

#[test]
fn question_open_on_a_live_item_adds_no_settle_row() {
    let mut s = s0();
    s.question_open = true;
    assert_eq!(others(&s).len(), 5);
}

#[test]
fn declare_row_literal() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Lost)]);
    let row = others(&s).remove(2);
    assert_eq!(
        row,
        VerbRow {
            action: "declare_ended".into(),
            label: "Declare s-7 ended".into(),
            name: "agents.session.declare-ended",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: true,
            expects: Expects {
                id: Some("s-7".into()),
                confirm: Some(true),
                ..Expects::default()
            },
        }
    );
    let r = rec_with("s-7", 7, Life::Running, |r| {
        r.observation_since = Some(t(8))
    });
    let lost = others(&Scene::of(at10_code_in_progress()).records(vec![r])).remove(1);
    assert_eq!(lost.name, "agents.session.declare-lost");
    assert_eq!(lost.label, "Declare s-7 lost");
    assert_eq!(lost.expects.id.as_deref(), Some("s-7"));
    assert_eq!(lost.expects.confirm, Some(true));
    assert!(lost.confirm);
}

#[test]
fn stop_reconcile_and_resume_rows_literal() {
    let rows = others(&s0());
    assert_eq!(
        rows[0],
        VerbRow {
            action: "stop".into(),
            label: "Stop s-7".into(),
            name: "agents.session.stop",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                id: Some("s-7".into()),
                ..Expects::default()
            },
        }
    );
    assert_eq!(
        rows[3],
        VerbRow {
            action: "reconcile_now".into(),
            label: "Reconcile now".into(),
            name: "agents.reconcile",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                chantier: Some("at-10".into()),
                ..Expects::default()
            },
        }
    );
    assert_eq!(
        rows[4],
        VerbRow {
            action: "resume".into(),
            label: "Resume".into(),
            name: "agents.chantier.decide",
            option: "resume".into(),
            enabled: false,
            reason: "session_live",
            takes_note: true,
            confirm: false,
            expects: exp("at-10", 7),
        }
    );
}

#[test]
fn named_session_is_the_holder_of_the_current_attempt_even_ended() {
    let records = vec![
        with_holder("s-9", Some(3), Life::Running),
        with_holder("s-2", Some(7), Life::Ended),
    ];
    let rows = others(&Scene::of(at10_code_in_progress()).records(records));
    assert_eq!(rows[0].label, "Stop s-2");
}

#[test]
fn named_session_without_a_holder_is_the_highest_id_live_or_lost() {
    let records = vec![
        with_holder("s-2", Some(3), Life::Running),
        with_holder("s-9", Some(4), Life::Lost),
        with_holder("s-11", Some(5), Life::Ended),
        with_holder("s-12", Some(6), Life::Released),
    ];
    let rows = others(&Scene::of(at10_code_in_progress()).records(records));
    assert_eq!(rows[0].label, "Stop s-9");
    assert_eq!(rows[2].expects.id.as_deref(), Some("s-9"));
}

#[test]
fn a_released_holder_is_not_named() {
    let records = vec![
        with_holder("s-7", Some(7), Life::Released),
        with_holder("s-2", Some(3), Life::Running),
    ];
    let rows = others(&Scene::of(at10_code_in_progress()).records(records));
    assert_eq!(rows[0].label, "Stop s-2");
}

const REASONS: [&str; 9] = [
    "",
    "not_running",
    "observation_available",
    "not_lost",
    "no_work_item",
    "work_item_final",
    "session_live",
    "session_lost",
    "phase_not_resumable",
];

const LIVES: [Life; 5] = [
    Life::Reserved,
    Life::Running,
    Life::Ended,
    Life::Lost,
    Life::Released,
];

/// One scene per (life, has_ref, observed) of a current-attempt holder.
fn every_holder() -> Vec<Scene> {
    let mut out = Vec::new();
    for life in LIVES {
        for has_ref in [false, true] {
            for observed in [false, true] {
                let mut r = with_holder("s-7", Some(7), life);
                r.has_ref = has_ref;
                r.observation_since = observed.then(|| t(8));
                out.push(Scene::of(at10_code_in_progress()).records(vec![r]));
            }
        }
    }
    out
}

#[test]
fn reasons_are_a_closed_set() {
    let mut scenes = every_holder();
    scenes.extend([s0(), Scene::of(ended_item()), validated()]);
    for s in scenes {
        let rows = others(&s);
        assert!(rows.len() >= 5, "five rows always");
        for r in rows {
            assert!(REASONS.contains(&r.reason), "{}: {:?}", r.action, r.reason);
            assert_eq!(r.enabled, r.reason.is_empty(), "{}", r.action);
        }
    }
}

#[test]
fn per_record_rows_equal_session_verbs_for_generated_records() {
    use anvil_agents::reconcile::{SessionVerbFacts, session_verbs};
    use anvil_agents::session::{EndedAs, Lifecycle};
    for s in every_holder() {
        let r = &s.records[0];
        // a Released holder is not named: its rows come from no session
        if r.life == Life::Released {
            continue;
        }
        let lifecycle = match r.life {
            Life::Reserved => Lifecycle::Reserved,
            Life::Running => Lifecycle::Running,
            Life::Ended => Lifecycle::Ended(EndedAs::Stopped),
            Life::Lost => Lifecycle::Lost,
            Life::Released => unreachable!(),
        };
        let verbs = session_verbs(&SessionVerbFacts {
            lifecycle,
            has_ref: r.has_ref,
            observation_since: r.observation_since,
        });
        let rows = others(&s);
        assert_eq!(rows.len(), 5, "{r:?}");
        for (row, (action, on)) in rows.iter().zip(verbs) {
            assert_eq!(row.action, action);
            assert_eq!(row.enabled, on.is_ok(), "{action} {r:?}");
            assert_eq!(row.reason, on.err().unwrap_or(""), "{action} {r:?}");
        }
    }
}

#[test]
fn resume_row_equals_actions_membership() {
    let mut scenes = every_holder();
    scenes.extend([
        s0(),
        Scene::of(ended_item()),
        validated(),
        Scene::of(at12_sheet_to_validate()),
        Scene::of(at10_code_in_progress()),
    ]);
    for s in scenes {
        let v = s.view();
        let listed = v.actions.iter().find(|r| r.action == "resume");
        let mirror = v
            .other_actions
            .iter()
            .find(|r| r.action == "resume")
            .expect("resume is always one of the five");
        assert_eq!(mirror.enabled, listed.is_some(), "{:?}", s.records);
        if let Some(l) = listed {
            assert_eq!(mirror.reason, "");
            assert_eq!(
                (
                    &mirror.label,
                    mirror.name,
                    &mirror.option,
                    mirror.takes_note,
                    &mirror.expects
                ),
                (&l.label, l.name, &l.option, l.takes_note, &l.expects)
            );
        } else {
            assert_ne!(mirror.reason, "", "a disabled resume says why");
        }
    }
}

#[test]
fn resume_reason_equals_resume_guard() {
    for s in every_holder() {
        let rows = others(&s);
        let held = held_recs(&s.records);
        let want = resume_guard(Some(&s.rec), &held);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[4].reason, want.err().unwrap_or(""), "{:?}", s.records);
    }
}
