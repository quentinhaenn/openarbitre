//! Reading and identity (ST-44 T-2; INV-ST44-1, 4, 7; matrix US-3).
mod common;

use anvil_agents::pilot::*;
use anvil_agents::reply::*;
use anvil_core::{Item, Recipient::*, StoredStatus::*};
use common::*;
use proptest::prelude::*;

fn read(i: &Item, e: &Extension, playable: bool, copy: CopyCheck) -> Reading {
    reading(&facts(i, e, playable), &copy)
}

fn waiting() -> (Item, Extension) {
    (item(Active, Pilot), ext())
}

#[test]
fn each_row_alone() {
    let (i, e) = waiting();
    let r = read(&i, &e, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.blocked, r.next.as_str()),
        (State::Waiting, false, NEXT_WAITING)
    );
    assert!(read(&i, &e, false, CopyCheck::Skipped).blocked);

    let r = read(&item(Deleted, Pilot), &e, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.next.as_str()),
        (State::Withdrawn, NEXT_WITHDRAWN)
    );

    let mut chosen = item(Done, Pilot);
    chosen.options = vec![("a".into(), "Yes".into()), ("b".into(), "No".into())];
    chosen.chosen = Some("b".into());
    let r = read(&chosen, &e, true, CopyCheck::Skipped);
    assert_eq!(r.state, State::Answered);
    assert_eq!(r.answer, Some(("b".into(), "No".into())));
    assert_eq!(r.next, "continue with option b");

    let r = read(&item(Done, Pilot), &e, true, CopyCheck::Skipped);
    assert_eq!((r.state, r.next.as_str()), (State::Done, NEXT_DONE));

    let mut sb = ext();
    sb.sent_back = sent_back("fix the test first");
    let r = read(&item(Active, Agent), &sb, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.note.as_deref()),
        (State::SentBack, Some("fix the test first"))
    );
    assert_eq!(r.next, NEXT_SENT_BACK);

    let mut run = ext();
    run.executing = true;
    run.started = Some(11);
    let r = read(&i, &run, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.started, r.next.as_str()),
        (State::Executing, Some(11), NEXT_EXECUTING)
    );

    let mut st = ext();
    st.stale = stale("head_moved");
    let r = read(&i, &st, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.reason.as_deref(), r.seen_head.as_deref()),
        (State::Stale, Some("head_moved"), Some("h2"))
    );

    let mut go = ext();
    go.authorized = authorized("F1");
    let r = read(&i, &go, true, CopyCheck::Read(CopyState::Conforming));
    assert_eq!(
        (r.state, r.authorized_at, r.next.as_str()),
        (State::Authorized, Some(5), NEXT_AUTHORIZED)
    );
}

#[test]
fn live_stale_reasons_and_their_sentences() {
    let i = item(Active, Pilot);
    let mut go = ext();
    go.authorized = authorized("F1");
    let live = |c| read(&i, &go, true, c);
    let r = live(CopyCheck::Read(CopyState::HeadMoved { seen: "h9".into() }));
    assert_eq!(
        (r.state, r.reason.as_deref(), r.seen_head.as_deref()),
        (State::Stale, Some("head_moved"), Some("h9"))
    );
    assert_eq!(r.next, NEXT_REDEPOSIT);
    let r = live(CopyCheck::Read(CopyState::TrackedModified));
    assert_eq!(
        (r.reason.as_deref(), r.next.as_str()),
        (Some("tracked_modified"), NEXT_COMMIT)
    );
    let r = live(CopyCheck::Read(CopyState::Missing));
    assert_eq!(
        (r.reason.as_deref(), r.next.as_str()),
        (Some("copy_missing"), NEXT_RESTORE)
    );
    // the gesture changed since the go: no copy needed
    let mut moved = ext();
    moved.fingerprint = "F2".into();
    moved.authorized = authorized("F1");
    let r = read(&i, &moved, true, CopyCheck::Skipped);
    assert_eq!(
        (r.state, r.reason.as_deref(), r.next.as_str()),
        (State::Stale, Some("gesture_changed"), NEXT_REDEPOSIT)
    );
    // an unreadable copy keeps `authorized` and warns
    let r = live(CopyCheck::Unreadable("Unreachable".into()));
    assert_eq!(r.state, State::Authorized);
    assert_eq!(
        r.warnings,
        vec!["copy not checked (Unreachable)".to_string()]
    );
    // a decision with an `authorized` field is not checked against a copy
    let mut dec = ext();
    dec.form = "decision".into();
    dec.authorized = authorized("F1");
    assert!(!needs_copy(&facts(&i, &dec, true)));
    assert!(needs_copy(&facts(&i, &go, true)));
    assert!(!needs_copy(&facts(&i, &ext(), true)));
}

#[test]
fn earlier_row_wins_a_tie() {
    let go = || {
        let mut e = ext();
        e.authorized = authorized("F1");
        e
    };
    let state =
        |i: &Item, e: &Extension| read(i, e, true, CopyCheck::Read(CopyState::Conforming)).state;
    assert_eq!(state(&item(Deleted, Pilot), &go()), State::Withdrawn);
    assert_eq!(state(&item(Done, Pilot), &go()), State::Done);
    assert_eq!(state(&item(Active, Agent), &go()), State::SentBack);
    let mut run = go();
    run.executing = true;
    run.stale = stale("head_moved");
    assert_eq!(state(&item(Active, Pilot), &run), State::Executing);
    // marker beats live: the stored reason shows, not the live one
    let mut marked = go();
    marked.stale = stale("copy_missing");
    let r = read(
        &item(Active, Pilot),
        &marked,
        true,
        CopyCheck::Read(CopyState::HeadMoved { seen: "x".into() }),
    );
    assert_eq!(r.reason.as_deref(), Some("copy_missing"));
    assert_eq!(r.next, NEXT_RESTORE);
    marked.stale = stale("target_moved");
    let r = read(&item(Active, Pilot), &marked, true, CopyCheck::Skipped);
    assert_eq!(r.next, NEXT_RETARGETED);
    marked.stale = stale("pr_head_moved");
    let r = read(&item(Active, Pilot), &marked, true, CopyCheck::Skipped);
    assert_eq!(r.next, NEXT_PUSHED);
}

#[test]
fn outcome_shows_in_any_state_and_bad_fields_warn() {
    let mut e = ext();
    e.last_outcome = outcome("failure", true);
    let r = read(&item(Done, Pilot), &e, true, CopyCheck::Skipped);
    assert_eq!(r.outcome, outcome("failure", true));
    assert_eq!(
        read(&item(Active, Pilot), &ext(), true, CopyCheck::Skipped).outcome,
        None
    );
    let mut bad = ext();
    bad.unreadable = vec!["last_outcome"];
    let r = read(&item(Active, Pilot), &bad, true, CopyCheck::Skipped);
    assert_eq!(
        (r.outcome, r.warnings),
        (None, vec!["last_outcome unreadable".to_string()])
    );
}

#[test]
fn every_state_has_a_next_and_only_stale_says_deposit_again() {
    let mut all = Vec::new();
    let (i, e) = waiting();
    all.push(read(&i, &e, true, CopyCheck::Skipped));
    all.push(read(&item(Deleted, Pilot), &e, true, CopyCheck::Skipped));
    all.push(read(&item(Done, Pilot), &e, true, CopyCheck::Skipped));
    all.push(read(&item(Active, Agent), &e, true, CopyCheck::Skipped));
    let mut run = ext();
    run.executing = true;
    all.push(read(&i, &run, true, CopyCheck::Skipped));
    let mut go = ext();
    go.authorized = authorized("F1");
    all.push(read(&i, &go, true, CopyCheck::Read(CopyState::Conforming)));
    for c in [
        CopyState::HeadMoved { seen: "x".into() },
        CopyState::TrackedModified,
        CopyState::Missing,
    ] {
        all.push(read(&i, &go, true, CopyCheck::Read(c)));
    }
    for r in &all {
        assert!(!r.next.is_empty());
        assert_eq!(
            r.next.contains("new go"),
            r.state == State::Stale,
            "{:?}",
            r.state
        );
        if r.state != State::Stale {
            assert!(!r.next.contains("deposit it again"), "{:?}", r.state);
        }
    }
    // the three stale sentences differ, and only the first of them offers no preliminary step
    assert_ne!(NEXT_REDEPOSIT, NEXT_COMMIT);
    assert_ne!(NEXT_COMMIT, NEXT_RESTORE);
    assert!(NEXT_COMMIT.starts_with("commit or revert"));
    assert!(NEXT_RESTORE.starts_with("the working copy is missing"));
}

#[test]
fn state_words_are_the_closed_set() {
    let words = [
        State::Waiting,
        State::Authorized,
        State::Stale,
        State::Executing,
        State::Answered,
        State::Done,
        State::SentBack,
        State::Withdrawn,
    ]
    .map(State::as_str);
    assert_eq!(
        words,
        [
            "waiting",
            "authorized",
            "stale",
            "executing",
            "answered",
            "done",
            "sent_back",
            "withdrawn"
        ]
    );
}

#[test]
fn identity_cases() {
    let c = |s, t, p| Carrier {
        session: s,
        tool: t,
        copy: p,
    };
    let g = c("s1", "tool", "/w");
    assert!(allowed(&g, &c("s1", "tool", "/w")));
    assert!(!allowed(&g, &c("s2", "tool", "/w")));
    assert!(
        !allowed(&g, &c("", "tool", "/w")),
        "session at deposit, reader without"
    );
    assert!(!allowed(&g, &c("s1", "other", "/w")));
    assert!(
        !allowed(&g, &c("s1", "tool", "/x")),
        "same tool, another copy"
    );
    assert!(
        allowed(&c("", "tool", "/w"), &c("", "tool", "/w")),
        "no session on both sides"
    );
    assert!(!allowed(&c("", "tool", "/w"), &c("s1", "tool", "/w")));
    assert!(
        allowed(&g, &c("s\u{1b}[31m1\u{200b}", "t\u{7}ool", "/w")),
        "control noise is stripped"
    );
}

proptest! {
    #[test]
    fn allowed_iff_cleaned_components_are_equal(
        a in "[a-c]{0,3}", b in "[a-c]{0,3}", noise in "[\u{200b}\u{202e}\u{7}]{0,3}",
    ) {
        let g = Carrier { session: &a, tool: "t", copy: "/w" };
        let noisy = format!("{noise}{b}{noise}");
        let r = Carrier { session: &noisy, tool: "t", copy: "/w" };
        prop_assert_eq!(allowed(&g, &r), a == b);
    }
}

#[test]
fn a_locked_request_reads_authorized_and_says_not_to_run() {
    // ST-72 INV-3, matrix 21, 22
    let i = item(Active, Pilot);
    let mut e = ext();
    e.authorized = authorized("F1"); // go at 5
    for (at, next) in [(9, NEXT_UNKNOWN), (5, NEXT_UNKNOWN), (4, NEXT_AUTHORIZED)] {
        e.last_outcome = Some(Outcome {
            at,
            ..outcome("unknown", false).unwrap()
        });
        let r = read(&i, &e, true, CopyCheck::Read(CopyState::Conforming));
        assert_eq!(
            (r.state, r.next.as_str()),
            (State::Authorized, next),
            "at {at}"
        );
    }
    e.last_outcome = outcome("failure", false);
    let r = read(&i, &e, true, CopyCheck::Read(CopyState::Conforming));
    assert_eq!(r.next, NEXT_AUTHORIZED);
}

#[test]
fn a_lost_run_names_the_recovery_without_changing_its_state() {
    use anvil_agents::reply::{NEXT_EXECUTING, NEXT_LOST, mark_lost};
    let i = item(Active, Pilot);
    let mut run = ext();
    run.executing = true;
    let mut r = read(&i, &run, true, CopyCheck::Skipped);
    mark_lost(&mut r, false);
    assert_eq!(
        (r.state, r.next.as_str()),
        (State::Executing, NEXT_EXECUTING)
    );
    mark_lost(&mut r, true);
    assert_eq!((r.state, r.next.as_str()), (State::Executing, NEXT_LOST));
    // only a running gesture is concerned
    let mut w = read(&i, &ext(), true, CopyCheck::Skipped);
    mark_lost(&mut w, true);
    assert_eq!(w.state, State::Waiting);
}
