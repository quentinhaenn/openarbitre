//! Pilot rules (ST-44 T-1; matrix US-1, US-2 rows 5 and 6; PROP-ST44-2, 3, 6).
mod common;

use anvil_agents::pilot::*;
use anvil_agents::refusal::*;
use anvil_core::{PortError, Recipient::*, StoredStatus::*};
use common::*;
use proptest::prelude::*;

fn id<T: std::fmt::Debug>(r: Result<T, Refusal>) -> &'static str {
    r.expect_err("a refusal").id
}

#[test]
fn go_nominal_then_copy_step() {
    let (i, e) = (item(Active, Pilot), ext());
    assert_eq!(
        grant_checks(&facts(&i, &e, true), "F1", ""),
        Ok(Go::CheckCopy)
    );
    assert_eq!(grant_copy(&CopyState::Conforming, 1), None);
}

#[test]
fn go_refusals_by_step() {
    let (active, pilot) = (item(Active, Pilot), ext());
    let go = |i: &anvil_core::Item, e: &Extension, playable, fp| {
        grant_checks(&facts(i, e, playable), fp, "")
    };
    let mut by_hand = ext();
    by_hand.form = "by_hand".into();
    assert_eq!(id(go(&active, &by_hand, true, "F1")), NOT_AUTHORIZABLE);
    assert_eq!(
        id(go(&item(Done, Pilot), &pilot, true, "F1")),
        NOT_AUTHORIZABLE
    );
    assert_eq!(
        id(go(&item(Deleted, Pilot), &pilot, true, "F1")),
        NOT_AUTHORIZABLE
    );
    assert_eq!(
        id(go(&item(Active, Agent), &pilot, true, "F1")),
        NOT_AUTHORIZABLE
    );
    let mut running = ext();
    running.executing = true;
    assert_eq!(id(go(&active, &running, true, "F1")), EXECUTING);
    assert_eq!(id(go(&active, &pilot, true, "F0")), CHANGED);
    let blocked = go(&active, &pilot, false, "F1").unwrap_err();
    assert_eq!(blocked.id, NOT_PLAYABLE);
    assert_eq!(blocked.blockers, vec!["b-1".to_string()]);
}

#[test]
fn go_checks_run_in_the_fixed_order() {
    // Two violations at once: the earlier step names the refusal.
    let active = item(Active, Pilot);
    let e = ext();
    // changed fingerprint (5) and blocked (6) -> changed
    assert_eq!(
        id(grant_checks(&facts(&active, &e, false), "F0", "")),
        CHANGED
    );
    // not authorizable (1) and executing (4) -> not authorizable
    let mut both = ext();
    both.form = "decision".into();
    both.executing = true;
    assert_eq!(
        id(grant_checks(&facts(&active, &both, true), "F1", "")),
        NOT_AUTHORIZABLE
    );
    // executing (4) and changed (5) -> executing
    let mut running = ext();
    running.executing = true;
    assert_eq!(
        id(grant_checks(&facts(&active, &running, true), "F0", "")),
        EXECUTING
    );
    // blocked (6) wins over a stale copy (7): step 7 is never reached
    assert_eq!(
        id(grant_checks(&facts(&active, &e, false), "F1", "")),
        NOT_PLAYABLE
    );
}

#[test]
fn a_repeated_go_changes_nothing_a_go_on_another_fingerprint_is_changed() {
    let i = item(Active, Pilot);
    let mut e = ext();
    e.authorized = authorized("F1");
    assert_eq!(
        grant_checks(&facts(&i, &e, true), "F1", ""),
        Ok(Go::Unchanged)
    );
    // first answer wins even while executing or blocked
    e.executing = true;
    assert_eq!(
        grant_checks(&facts(&i, &e, false), "F1", ""),
        Ok(Go::Unchanged)
    );
    assert_eq!(id(grant_checks(&facts(&i, &e, true), "F0", "")), CHANGED);
    // authorization on a fingerprint the gesture no longer has: never "unchanged"
    let mut moved = ext();
    moved.fingerprint = "F2".into();
    moved.authorized = authorized("F1");
    assert_eq!(
        id(grant_checks(&facts(&i, &moved, true), "F1", "")),
        CHANGED
    );
}

// CTDD: ST-208 T-d, T-e: a go is for one fingerprint and one branch
#[test]
fn a_go_for_another_branch_is_a_new_go_with_every_check() {
    let i = item(Active, Pilot);
    let mut e = ext();
    e.authorized = authorized("F1");
    let for_main = |a: Authorized| Authorized {
        target_branch: "main".into(),
        ..a
    };
    e.authorized = e.authorized.map(for_main);
    let go = |e: &Extension, playable, branch| grant_checks(&facts(&i, e, playable), "F1", branch);
    assert_eq!(go(&e, true, "main"), Ok(Go::Unchanged));
    assert_eq!(go(&e, true, "release"), Ok(Go::CheckCopy));
    assert_eq!(go(&e, true, ""), Ok(Go::CheckCopy));
    assert_eq!(id(go(&e, false, "release")), NOT_PLAYABLE);
    e.executing = true;
    assert_eq!(id(go(&e, true, "release")), EXECUTING);
}

// CTDD: RG-208-41, arbitration 2: another pull request can have the same head
#[test]
fn a_merge_command_names_the_checked_pull_request_and_the_validated_head() {
    let check = |c: &str| pinned(c, "acme/app#7", "abc1");
    for c in [
        "gh pr merge 7 --match-head-commit abc1",
        "GH_TOKEN=$(gh auth token) gh  pr merge 7 \\\n --match-head-commit abc1 --merge -d",
        "gh pr merge 7 --match-head-commit abc1 && git pull",
        "gh pr merge 7 --match-head-commit abc1; git pull",
    ] {
        assert_eq!(check(c), Ok(()), "{c}");
    }
    for c in [
        "",
        "gh pr merge 7",
        "gh pr merge 7 --match-head-commit",
        "gh pr merge 7 --match-head-commit abc12",
        "gh pr merge 7 --match-head-commit abc",
        "gh pr merge 8 --match-head-commit abc1",
        "gh pr merge 77 --match-head-commit abc1",
        "gh pr merge 7 --match-head-commit abc1 --match-head-commit abc2",
        "gh pr merge 7 --match-head-commit abc1 && gh pr merge 8",
        "gh pr merge 7 # --match-head-commit abc1",
        "gh pr merge 7 --body '--match-head-commit abc1'",
    ] {
        let r = check(c).unwrap_err();
        assert_eq!((r.id, r.field.as_str()), (MERGE_NOT_PINNED, "command"));
        let text = "gh pr merge 7 --match-head-commit abc1";
        assert!(r.reason.contains(text), "{}", r.reason);
    }
    for (pr, head) in [("", "abc1"), ("acme/app#7", ""), ("acme/app", "abc1")] {
        assert!(pinned("gh pr merge 7 --match-head-commit abc1", pr, head).is_err());
        assert!(pinned("gh pr merge  --match-head-commit ", pr, head).is_err());
    }
}

#[test]
fn copy_state_of_the_go() {
    let go = |c: CopyState| grant_copy(&c, 8);
    assert_eq!(go(CopyState::Conforming), None);
    let stale = go(CopyState::HeadMoved { seen: "h2".into() }).unwrap();
    assert_eq!(
        (stale.reason.as_str(), stale.seen_head.as_str(), stale.at),
        ("head_moved", "h2", 8)
    );
    let r = stale.refusal("r1");
    assert_eq!(
        (r.id, r.field.as_str(), r.reason.as_str()),
        (REVISION_STALE, "revision", "head h2 is not r1")
    );
    let stale = go(CopyState::TrackedModified).unwrap();
    assert_eq!(stale.reason, "tracked_modified");
    let r = stale.refusal("r1");
    assert_eq!(
        (r.field.as_str(), r.reason.as_str()),
        ("copy", "tracked files modified")
    );
    let stale = go(CopyState::OriginChanged).unwrap();
    let r = stale.refusal("r1");
    assert_eq!((r.id, r.field.as_str()), (REVISION_STALE, "chantier"));
    assert_eq!(stale.reason, "origin_changed");
    let stale = go(CopyState::Missing).unwrap();
    assert_eq!(stale.reason, "copy_missing");
    assert_eq!(stale.refusal("r1").reason, "missing");
}

#[test]
fn conform_over_head_and_cleanliness() {
    let ok = |h: &str| Ok::<_, PortError>(h.to_string());
    assert_eq!(conform("r1", ok("r1"), Ok(true)), Ok(CopyState::Conforming));
    assert_eq!(
        conform("r1", ok("r1"), Ok(false)),
        Ok(CopyState::TrackedModified)
    );
    assert_eq!(
        conform("r1", ok("r2"), Ok(false)),
        Ok(CopyState::HeadMoved { seen: "r2".into() })
    );
    assert_eq!(
        conform("r1", Err(PortError::NotFound), Ok(true)),
        Ok(CopyState::Missing)
    );
    assert_eq!(
        conform("r1", Err(PortError::Unreachable), Ok(true)),
        Err(Unreadable("Unreachable".into()))
    );
    assert_eq!(
        conform("r1", ok("r1"), Err(PortError::Failed("x".into())))
            .unwrap_err()
            .0,
        "Failed(\"x\")"
    );
}

#[test]
fn revoke_cases() {
    let i = item(Active, Pilot);
    let mut e = ext();
    assert_eq!(revoke(&facts(&i, &e, true)), Ok(false));
    e.authorized = authorized("F1");
    assert_eq!(revoke(&facts(&i, &e, true)), Ok(true));
    e.executing = true;
    assert_eq!(id(revoke(&facts(&i, &e, true))), EXECUTING);
    assert_eq!(
        id(revoke(&facts(&item(Done, Pilot), &ext(), true))),
        NOT_AUTHORIZABLE
    );
}

#[test]
fn send_back_cases() {
    let i = item(Active, Pilot);
    let e = ext();
    let sb = send_back(&facts(&i, &e, true), "fix the test first").unwrap();
    assert_eq!(
        (sb.flip, sb.note.as_deref(), sb.changed()),
        (true, Some("fix the test first"), true)
    );
    // no note: the recipient flips, an empty note is written so the field is fresh
    let sb = send_back(&facts(&i, &e, true), "").unwrap();
    assert_eq!((sb.flip, sb.note.as_deref()), (true, Some("")));
    // already with the agent: a new note replaces, the same note changes nothing
    let to_agent = item(Active, Agent);
    let mut had = ext();
    had.sent_back = sent_back("old");
    let sb = send_back(&facts(&to_agent, &had, true), "new").unwrap();
    assert_eq!((sb.flip, sb.note.as_deref()), (false, Some("new")));
    let sb = send_back(&facts(&to_agent, &had, true), "old").unwrap();
    assert_eq!(
        (sb.flip, sb.note.clone(), sb.changed()),
        (false, None, false)
    );
    let sb = send_back(&facts(&to_agent, &had, true), "").unwrap();
    assert!(!sb.changed());
    assert_eq!(
        id(send_back(&facts(&item(Done, Pilot), &e, true), "")),
        NOT_AUTHORIZABLE
    );
    let mut running = ext();
    running.executing = true;
    assert_eq!(id(send_back(&facts(&i, &running, true), "")), EXECUTING);
}

#[test]
fn send_back_note_boundaries() {
    let (i, e) = (item(Active, Pilot), ext());
    let note = |n: &str| send_back(&facts(&i, &e, true), n);
    assert!(note(&"a".repeat(200)).is_ok());
    assert_eq!(id(note(&"a".repeat(201))), NOTE_INVALID);
    // invisible characters are stripped before counting
    assert_eq!(
        note(&format!("{}\u{202e}", "a".repeat(200))).unwrap().note,
        Some("a".repeat(200))
    );
    assert_eq!(id(note("two\nlines")), NOTE_INVALID);
    assert_eq!(id(note("two\r\nlines")), NOTE_INVALID);
}

#[test]
fn done_cases() {
    let e = ext();
    assert_eq!(done(&facts(&item(Active, Pilot), &e, true)), Ok(true));
    assert_eq!(done(&facts(&item(Done, Pilot), &e, false)), Ok(false));
    assert_eq!(
        id(done(&facts(&item(Deleted, Pilot), &e, true))),
        NOT_AUTHORIZABLE
    );
    let blocked = done(&facts(&item(Active, Pilot), &e, false)).unwrap_err();
    assert_eq!(
        (blocked.id, blocked.blockers),
        (NOT_PLAYABLE, vec!["b-1".to_string()])
    );
    let mut running = ext();
    running.executing = true;
    assert_eq!(
        id(done(&facts(&item(Active, Pilot), &running, false))),
        EXECUTING
    );
}

#[test]
fn resolve_and_withdraw_cases() {
    let e = ext();
    assert_eq!(resolve(&facts(&item(Active, Agent), &e, true)), Ok(true));
    assert_eq!(resolve(&facts(&item(Done, Agent), &e, true)), Ok(false));
    assert_eq!(
        id(resolve(&facts(&item(Active, Pilot), &e, true))),
        NOT_SENT_BACK
    );
    assert_eq!(
        id(resolve(&facts(&item(Deleted, Agent), &e, true))),
        NOT_SENT_BACK
    );
    // withdraw: any recipient, never a decided gesture
    assert_eq!(withdraw(&facts(&item(Active, Pilot), &e, true)), Ok(true));
    assert_eq!(withdraw(&facts(&item(Active, Agent), &e, true)), Ok(true));
    assert_eq!(withdraw(&facts(&item(Deleted, Pilot), &e, true)), Ok(false));
    assert_eq!(
        id(withdraw(&facts(&item(Done, Pilot), &e, true))),
        NOT_AUTHORIZABLE
    );
    let mut running = ext();
    running.executing = true;
    assert_eq!(
        id(withdraw(&facts(&item(Active, Pilot), &running, true))),
        EXECUTING
    );
}

#[test]
fn codecs_round_trip_and_malformed_is_none() {
    let a = Authorized {
        fingerprint: "F".into(),
        at: 3,
        target_branch: String::new(),
    };
    assert_eq!(a.encode(), r#"{"at":3,"fingerprint":"F"}"#);
    assert_eq!(Authorized::decode(&a.encode()), Ok(Some(a.clone())));
    let a = Authorized {
        target_branch: "main".into(),
        ..a
    };
    let stored = r#"{"at":3,"fingerprint":"F","target_branch":"main"}"#;
    assert_eq!(a.encode(), stored);
    assert_eq!(Authorized::decode(stored), Ok(Some(a)));
    let bad = r#"{"at":3,"fingerprint":"F","target_branch":1}"#;
    assert_eq!(Authorized::decode(bad), Err(Malformed));
    let s = Stale {
        reason: "head_moved".into(),
        seen_head: "h".into(),
        at: 4,
    };
    assert_eq!(Stale::decode(&s.encode()), Ok(Some(s)));
    let b = SentBack {
        note: "n".into(),
        at: 5,
    };
    assert_eq!(SentBack::decode(&b.encode()), Ok(Some(b)));
    assert_eq!(Authorized::decode(""), Ok(None));
    for bad in [
        "x",
        "[]",
        r#"{"fingerprint":1,"at":1}"#,
        r#"{"fingerprint":"F"}"#,
    ] {
        assert_eq!(Authorized::decode(bad), Err(Malformed), "{bad}");
    }
    let o = |r: &str| Outcome::decode(&format!(r#"{{"at":1,"copy_changed":true,"result":"{r}"}}"#));
    assert_eq!(o("success").unwrap().unwrap().result, "success");
    assert_eq!(o("failure").unwrap().unwrap().result, "failure");
    assert_eq!(o("unknown").unwrap().unwrap().result, "unknown");
    assert_eq!(o("maybe"), Err(Malformed));
    let full = Outcome::decode(
        r#"{"at":5,"cause":"timeout","code":3,"copy_changed":false,"result":"failure"}"#,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        (full.cause.as_deref(), full.code, full.at),
        (Some("timeout"), Some(3), 5)
    );
    let bare = o("failure").unwrap().unwrap();
    assert_eq!((bare.cause, bare.code), (None, None));
    let odd =
        Outcome::decode(r#"{"at":1,"cause":7,"code":"x","copy_changed":true,"result":"failure"}"#)
            .unwrap()
            .unwrap();
    assert_eq!((odd.cause, odd.code), (None, None));
    assert_eq!(
        Outcome::decode(r#"{"at":1,"result":"success"}"#),
        Err(Malformed)
    );
}

#[test]
fn extension_names_unreadable_fields_and_counts_them_absent() {
    let get = |k: &str| match k {
        "form" => Some("authorize".to_string()),
        "authorized" => Some("garbage".into()),
        "stale" => Some(r#"{"at":1,"reason":"head_moved","seen_head":"h"}"#.into()),
        "executing" => Some("{}".into()),
        _ => None,
    };
    let e = Extension::read(get);
    assert_eq!(e.authorized, None);
    assert_eq!(e.stale.unwrap().reason, "head_moved");
    assert!(
        e.executing,
        "a non-empty executing field counts even when unreadable"
    );
    assert_eq!(e.unreadable, vec!["authorized", "executing"]);
}

#[test]
fn settings_targets() {
    let v = |l: &[&str]| validate_targets(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(v(&[]), Ok("[]".to_string()));
    assert_eq!(v(&["prod", "app"]), Ok(r#"["prod","app"]"#.to_string()));
    assert!(v(&[&"a".repeat(200)]).is_ok());
    for bad in [
        vec![""],
        vec!["  "],
        vec!["a", "a"],
        vec!["a\nb"],
        vec!["a\u{202e}"],
    ] {
        assert_eq!(v(&bad).unwrap_err().id, SETTINGS_INVALID, "{bad:?}");
    }
    assert_eq!(
        v(&[&"a".repeat(201)]).unwrap_err().field,
        "critical_targets"
    );
}

// ---- ST-58: defer a request -----------------------------------------------------------------

#[test]
fn a_deferral_is_now_plus_the_minutes_and_zero_clears() {
    let (i, e) = (item(Active, Pilot), ext());
    let f = facts(&i, &e, true);
    assert_eq!(defer(&f, 60, 1_000), Ok(Some(3_601_000)));
    assert_eq!(defer(&f, 1, 0), Ok(Some(60_000)));
    assert_eq!(defer(&f, 0, 1_000), Ok(None));
}

#[test]
fn a_deferral_is_bounded_to_a_week() {
    let (i, e) = (item(Active, Pilot), ext());
    let f = facts(&i, &e, true);
    assert_eq!(DEFER_MAX_MINUTES, 10_080);
    assert_eq!(defer(&f, 10_080, 0), Ok(Some(604_800_000)));
    assert_eq!(defer(&f, 10_081, 0), Ok(Some(604_800_000)));
    assert_eq!(defer(&f, i64::MAX, 0), Ok(Some(604_800_000)));
    assert_eq!(defer(&f, -5, 7), Ok(None));
}

#[test]
fn only_an_active_request_for_the_pilot_can_be_deferred() {
    let e = ext();
    assert_eq!(
        id(defer(&facts(&item(Done, Pilot), &e, true), 60, 0)),
        NOT_AUTHORIZABLE
    );
    assert_eq!(
        id(defer(&facts(&item(Deleted, Pilot), &e, true), 60, 0)),
        NOT_AUTHORIZABLE
    );
    assert_eq!(
        id(defer(&facts(&item(Active, Agent), &e, true), 60, 0)),
        NOT_AUTHORIZABLE
    );
}

#[test]
fn a_request_in_any_state_can_be_deferred() {
    let i = item(Active, Pilot);
    let mut e = ext();
    e.authorized = authorized("F1");
    e.stale = stale("head_moved");
    e.executing = true;
    assert_eq!(defer(&facts(&i, &e, false), 60, 0), Ok(Some(3_600_000)));
}

#[test]
fn the_deferral_is_read_from_its_field() {
    let read = |v: &'static str| {
        Extension::read(move |k| (k == "deferred_until").then(|| v.to_string())).deferred_until
    };
    assert_eq!(read("3600000"), Some(3_600_000));
    assert_eq!(read(""), None);
    assert_eq!(read("soon"), None);
    assert_eq!(Extension::read(|_| None).deferred_until, None);
    let bad = Extension::read(|k| (k == "deferred_until").then(|| "soon".to_string()));
    assert!(
        bad.unreadable.is_empty(),
        "an unreadable deferral is not a problem"
    );
}

proptest! {
    // PROP-ST44-6 rule part: while executing, no mutation is allowed.
    #[test]
    fn nothing_mutates_while_executing(to_agent in any::<bool>(), playable in any::<bool>()) {
        let i = item(Active, if to_agent { Agent } else { Pilot });
        let mut e = ext();
        e.executing = true;
        let f = facts(&i, &e, playable);
        prop_assert_eq!(revoke(&f).unwrap_err().id, EXECUTING);
        prop_assert_eq!(send_back(&f, "x").unwrap_err().id, EXECUTING);
        prop_assert_eq!(done(&f).unwrap_err().id, EXECUTING);
        prop_assert_eq!(withdraw(&f).unwrap_err().id, EXECUTING);
    }

    // A note of at most 200 clean characters is accepted whatever invisible noise surrounds it.
    #[test]
    fn note_noise_is_stripped(n in 0usize..=200, noise in "[\u{200b}\u{202e}\u{7}]{0,5}") {
        let (i, e) = (item(Active, Pilot), ext());
        let note = format!("{noise}{}{noise}", "a".repeat(n));
        let sb = send_back(&facts(&i, &e, true), &note).unwrap();
        prop_assert_eq!(sb.note.unwrap(), "a".repeat(n));
    }
}
