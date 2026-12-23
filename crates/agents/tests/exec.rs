//! ST-37 T-1: the pure rules of the executor (INV-ST37-1, 3, 5, 6; PROP-ST37-3, 5 pure part).
mod common;

use anvil_agents::exec::*;
use anvil_agents::gesture::WorkItem;
use anvil_agents::pilot::{CopyState, Extension, Outcome, Unreadable};
use anvil_agents::refusal::*;
use anvil_core::{Recipient, StoredStatus};
use common::*;
use proptest::prelude::*;

fn go() -> Extension {
    Extension {
        authorized: authorized("F1"),
        ..ext()
    }
}

#[test]
fn settle_table_literal() {
    let s = |res, critical| {
        let x = settle(res, critical);
        (x.consume, x.done, x.alert)
    };
    assert_eq!(s(Res::Success, false), (true, true, false));
    assert_eq!(s(Res::Success, true), (true, true, false));
    assert_eq!(s(Res::Failure, true), (true, false, true));
    assert_eq!(s(Res::Unknown, true), (true, false, true));
    assert_eq!(s(Res::Failure, false), (false, false, true));
    assert_eq!(s(Res::Unknown, false), (false, false, true));
}

#[test]
fn exit_status_mapping() {
    assert_eq!(result_of(Cause::Exited, Some(0)), Res::Success);
    assert_eq!(result_of(Cause::Exited, Some(3)), Res::Failure);
    assert_eq!(result_of(Cause::Exited, None), Res::Failure);
    // stopped by us: unknown whatever the shell said (DA F-5)
    assert_eq!(result_of(Cause::Timeout, Some(0)), Res::Unknown);
    assert_eq!(result_of(Cause::Interrupted, Some(0)), Res::Unknown);
    assert_eq!(result_of(Cause::Lost, None), Res::Unknown);
}

fn not_yours() -> Result<(), Refusal> {
    Err(Refusal::new(NOT_YOURS, "gesture", "not your gesture"))
}

fn asks<'a>(session: &'a str, item: &'a str) -> Caller<'a> {
    Caller {
        pilot: false,
        session,
        item,
    }
}

#[test]
fn allowed_by_pilot_or_depositing_session_whatever_the_work_item() {
    let pilot = Caller {
        pilot: true,
        ..Caller::default()
    };
    let key = WorkItem::Key("p-b/x".into());
    assert_eq!(allowed(&pilot, "s1", &WorkItem::Unresolved), Ok(()));
    for item in [WorkItem::None, key] {
        assert_eq!(allowed(&pilot, "s1", &item), Ok(()));
        assert_eq!(allowed(&asks("s1", ""), "s1", &item), Ok(()));
        // control characters are stripped on both sides
        let noisy = allowed(&asks("s\u{1b}[31m1", ""), "s1\u{200b}", &item);
        assert_eq!(noisy, Ok(()));
    }
}

#[test]
fn a_work_item_is_matched_by_key_and_an_unresolved_one_by_nothing() {
    let ask = |c_item, g_item: &WorkItem| {
        // no session on either side never matches by emptiness
        let by_none = allowed(&asks("", c_item), "", g_item).map_err(|r| r.id);
        let by_other = allowed(&asks("s2", c_item), "s1", g_item).map_err(|r| r.id);
        assert_eq!(by_none, by_other);
        by_other
    };
    let key = WorkItem::Key("p-b/x".into());
    assert_eq!(ask("p-b/x", &key), Ok(()));
    for other in ["p-a/x", "x", ""] {
        assert_eq!(ask(other, &key), Err(NOT_YOURS), "{other}");
    }
    // deliberately tied to no work item: a caller that designates none
    assert_eq!(ask("", &WorkItem::None), Ok(()));
    assert_eq!(ask("p-b/x", &WorkItem::None), Err(NOT_YOURS));
    // tied to one that cannot be found: its own reason, whoever asks but the pilot
    for other in ["p-b/x", "x", "?", ""] {
        let got = ask(other, &WorkItem::Unresolved);
        assert_eq!(got, Err(IDENTITY_UNRESOLVED), "{other}");
        let depositor = allowed(&asks("s1", other), "s1", &WorkItem::Unresolved);
        assert_eq!(depositor.map_err(|r| r.id), Err(IDENTITY_UNRESOLVED));
    }
}

#[test]
fn take_order_is_who_then_rule_then_playable() {
    let (i, e) = (item(StoredStatus::Active, Recipient::Pilot), ext());
    // not yours wins over not authorized and not playable
    let f = facts(&i, &e, false);
    assert_eq!(take_checks(&f, not_yours()).unwrap_err().id, NOT_YOURS);
    // not authorized wins over not playable
    assert_eq!(take_checks(&f, Ok(())).unwrap_err().id, NOT_AUTHORIZED);
    let e = go();
    let f = facts(&i, &e, false);
    let r = take_checks(&f, Ok(())).unwrap_err();
    assert_eq!((r.id, r.blockers), (NOT_PLAYABLE, vec!["b-1".to_string()]));
    assert_eq!(take_checks(&facts(&i, &e, true), Ok(())), Ok(()));
}

#[test]
fn taker_rule_names_its_reason() {
    let why =
        |i: &anvil_core::Item, e: &Extension| taker_rule(&facts(i, e, true)).unwrap_err().reason;
    let active = item(StoredStatus::Active, Recipient::Pilot);
    assert_eq!(why(&active, &ext()), "absent");
    let wrong = Extension {
        authorized: authorized("F0"),
        ..ext()
    };
    assert_eq!(why(&active, &wrong), "fingerprint changed");
    let to_agent = item(StoredStatus::Active, Recipient::Agent);
    assert_eq!(why(&to_agent, &go()), "recipient is the agent");
    let stale = Extension {
        stale: stale("head_moved"),
        ..go()
    };
    assert_eq!(why(&active, &stale), "stale");
    let done = item(StoredStatus::Done, Recipient::Pilot);
    assert_eq!(why(&done, &go()), "closed");
    let by_hand = Extension {
        form: "by_hand".into(),
        ..go()
    };
    assert_eq!(why(&active, &by_hand), "not a gesture to authorize");
    assert_eq!(taker_rule(&facts(&active, &go(), true)), Ok(()));
}

#[test]
fn copy_check_refusals_and_markers() {
    let ok = |s: CopyState| copy_check("r1", &Ok(s), 40);
    assert_eq!(ok(CopyState::Conforming), Ok(()));
    let d = ok(CopyState::HeadMoved { seen: "h2".into() }).unwrap_err();
    assert_eq!(d.refusal.id, REVISION_STALE);
    assert_eq!(d.stale.unwrap().reason, "head_moved");
    let d = ok(CopyState::TrackedModified).unwrap_err();
    assert_eq!(d.stale.unwrap().reason, "tracked_modified");
    let d = ok(CopyState::Missing).unwrap_err();
    assert_eq!(d.stale.unwrap().at, 40);
    // unreadable: refused, no marker, nothing decided
    let d = copy_check("r1", &Err(Unreadable("boom".into())), 40).unwrap_err();
    assert_eq!((d.refusal.id, d.stale), (COPY_UNREADABLE, None));
}

/// `go()` is held at time 5.
fn with_outcome(result: &str, at: i64) -> Extension {
    Extension {
        last_outcome: Some(Outcome {
            result: result.into(),
            at,
            copy_changed: false,
            cause: None,
            code: None,
        }),
        ..go()
    }
}

#[test]
fn unknown_outcome_locks_while_not_older_than_the_go() {
    // ST-72 RG-1.1, matrix 1 to 5, 13 to 15
    assert!(!outcome_unknown_since_go(&go()), "never run");
    assert!(outcome_unknown_since_go(&with_outcome("unknown", 6)));
    assert!(
        outcome_unknown_since_go(&with_outcome("unknown", 5)),
        "equal times lock"
    );
    assert!(
        !outcome_unknown_since_go(&with_outcome("unknown", 4)),
        "older than the go"
    );
    assert!(!outcome_unknown_since_go(&with_outcome("failure", 6)));
    assert!(!outcome_unknown_since_go(&with_outcome("success", 6)));
    let no_go = Extension {
        authorized: None,
        ..with_outcome("unknown", 6)
    };
    assert!(
        !outcome_unknown_since_go(&no_go),
        "go consumed or withdrawn"
    );
    let unreadable = Extension {
        unreadable: vec!["last_outcome"],
        ..go()
    };
    assert!(
        outcome_unknown_since_go(&unreadable),
        "A-3: unreadable fails closed"
    );
    let no_go_unreadable = Extension {
        authorized: None,
        ..unreadable
    };
    assert!(
        !outcome_unknown_since_go(&no_go_unreadable),
        "no go: nothing to lock"
    );
}

#[test]
fn take_refuses_a_locked_request_after_the_rule_and_before_playable() {
    // ST-72 INV-2
    let i = item(StoredStatus::Active, Recipient::Pilot);
    let locked = with_outcome("unknown", 6);
    let r = take_checks(&facts(&i, &locked, false), Ok(())).unwrap_err();
    assert_eq!((r.id, r.field.as_str()), (OUTCOME_UNKNOWN, "outcome"));
    assert!(r.reason.contains("withdraws the go"), "{}", r.reason);
    assert_eq!(
        take_checks(&facts(&i, &locked, true), not_yours())
            .unwrap_err()
            .id,
        NOT_YOURS
    );
    let no_go = Extension {
        authorized: None,
        ..locked.clone()
    };
    assert_eq!(
        take_checks(&facts(&i, &no_go, true), Ok(()))
            .unwrap_err()
            .id,
        NOT_AUTHORIZED
    );
    let stale = Extension {
        stale: stale("head_moved"),
        ..locked
    };
    assert_eq!(
        take_checks(&facts(&i, &stale, true), Ok(()))
            .unwrap_err()
            .id,
        NOT_AUTHORIZED
    );
    let unlocked = with_outcome("unknown", 4);
    assert_eq!(take_checks(&facts(&i, &unlocked, true), Ok(())), Ok(()));
    let failed = with_outcome("failure", 6);
    assert_eq!(take_checks(&facts(&i, &failed, true), Ok(())), Ok(()));
}

#[test]
fn recovery_decision() {
    let running = Extension {
        executing: true,
        started: Some(100),
        ..go()
    };
    assert_eq!(recovery(Probe::Held, &running), Recovery::Nothing);
    assert_eq!(recovery(Probe::Free, &running), Recovery::Lost);
    assert_eq!(recovery(Probe::Free, &go()), Recovery::Nothing);
    let outcome = |at| Outcome {
        result: "success".into(),
        at,
        copy_changed: false,
        cause: None,
        code: None,
    };
    let with = |at| Extension {
        last_outcome: Some(outcome(at)),
        ..running.clone()
    };
    assert_eq!(recovery(Probe::Free, &with(99)), Recovery::Lost);
    assert_eq!(recovery(Probe::Free, &with(100)), Recovery::Nothing);
    // an unreadable `executing` (no start) is still lost
    let bad = Extension {
        started: None,
        ..running
    };
    assert_eq!(recovery(Probe::Free, &bad), Recovery::Lost);
}

#[test]
fn causes_from_the_interrupt_field() {
    let e = |interrupt| Extension {
        executing: true,
        started: Some(100),
        interrupt,
        ..go()
    };
    assert_eq!(lost_cause(&e(None)), Cause::Lost);
    assert_eq!(lost_cause(&e(Some(99))), Cause::Lost);
    assert_eq!(lost_cause(&e(Some(100))), Cause::Interrupted);
    assert_eq!(ended_cause(&e(None), false), Cause::Exited);
    assert_eq!(ended_cause(&e(None), true), Cause::Timeout);
    assert_eq!(ended_cause(&e(Some(120)), true), Cause::Interrupted);
}

#[test]
fn copy_in_use_by_authorization_run_or_lease() {
    let g = |copy, authorized, executing| Use {
        copy,
        authorized,
        executing,
    };
    let all = [
        g("/a", true, false),
        g("/b", false, true),
        g("/c", false, false),
    ];
    assert!(copy_in_use("/a", &all, false));
    assert!(copy_in_use("/b", &all, false));
    assert!(!copy_in_use("/c", &all, false));
    assert!(!copy_in_use("/d", &all, false));
    assert!(copy_in_use("/d", &all, true));
}

#[test]
fn codecs_are_canonical_and_exact() {
    let e = Executing {
        started: 5,
        pgid: None,
    };
    assert_eq!(e.encode(), r#"{"started":5}"#);
    assert_eq!(Executing::decode(&e.encode()), Ok(Some(e)));
    let e = Executing {
        started: 5,
        pgid: Some(77),
    };
    assert_eq!(e.encode(), r#"{"pgid":77,"started":5}"#);
    assert_eq!(Executing::decode(&e.encode()), Ok(Some(e)));
    assert_eq!(Executing::decode(""), Ok(None));
    assert!(Executing::decode("{}").is_err());
    assert_eq!(Interrupt { at: 9 }.encode(), r#"{"at":9}"#);
    assert_eq!(
        encode_outcome(Res::Failure, 9, true, Cause::Exited, Some(3)),
        r#"{"at":9,"cause":"exited","code":3,"copy_changed":true,"result":"failure"}"#
    );
    assert_eq!(
        encode_outcome(Res::Unknown, 9, false, Cause::Timeout, None),
        r#"{"at":9,"cause":"timeout","copy_changed":false,"result":"unknown"}"#
    );
    // ST-44's reader accepts the added keys
    let o = Outcome::decode(&encode_outcome(Res::Unknown, 9, false, Cause::Lost, None));
    assert_eq!(o.unwrap().unwrap().result, "unknown");
}

#[test]
fn extension_reads_the_new_fields() {
    let t = |k: &str| match k {
        "executing" => Some(r#"{"pgid":77,"started":5}"#.to_string()),
        "interrupt" => Some(r#"{"at":8}"#.to_string()),
        "chantier" => Some("ch".to_string()),
        _ => None,
    };
    let e = Extension::read(t);
    assert_eq!(
        (
            e.executing,
            e.started,
            e.pgid,
            e.interrupt,
            e.chantier.as_str()
        ),
        (true, Some(5), Some(77), Some(8), "ch")
    );
}

#[test]
fn d_exec_default_and_override() {
    assert_eq!(d_exec_secs(None), 1800);
    assert_eq!(d_exec_secs(Some("120")), 120);
    assert_eq!(d_exec_secs(Some("0")), 1800);
    assert_eq!(d_exec_secs(Some("abc")), 1800);
    assert_eq!(d_exec_secs(Some("-5")), 1800);
}

#[test]
fn file_name_charset() {
    for ok in ["g-0123456789abcdef", "a.b_c-D", "p-1"] {
        assert!(id_is_file_name(ok), "{ok}");
    }
    for bad in ["", ".", "..", "a/b", "a b", "../x", "g\0", "é"] {
        assert!(!id_is_file_name(bad), "{bad:?}");
    }
}

proptest! {
    // INV-ST37-1: settle is total and consistent for every pair.
    #[test]
    fn settle_is_total(res in 0u8..3, critical in any::<bool>()) {
        let res = [Res::Success, Res::Failure, Res::Unknown][res as usize];
        let s = settle(res, critical);
        prop_assert_eq!(s.done, res == Res::Success);
        prop_assert_eq!(s.alert, res != Res::Success);
        prop_assert_eq!(s.consume, res == Res::Success || critical);
    }

    // The order of the take is stable: the first failing step names the refusal.
    #[test]
    fn first_failure_wins(who in any::<bool>(), authorized_ok in any::<bool>(), playable in any::<bool>()) {
        let i = item(StoredStatus::Active, Recipient::Pilot);
        let e = if authorized_ok { go() } else { ext() };
        let r = take_checks(&facts(&i, &e, playable), if who { Ok(()) } else { not_yours() });
        let expected = if !who { Some(NOT_YOURS) }
            else if !authorized_ok { Some(NOT_AUTHORIZED) }
            else if !playable { Some(NOT_PLAYABLE) } else { None };
        prop_assert_eq!(r.err().map(|x| x.id), expected);
    }

    // `allowed` ignores control and invisible characters on both sides.
    #[test]
    fn allowed_ignores_control(s in "[a-z0-9]{1,8}") {
        let noisy = format!("\u{200b}{s}\u{1b}[0m");
        prop_assert_eq!(allowed(&asks(&noisy, ""), &s, &WorkItem::Key("p-b/x".into())), Ok(()));
    }
}

#[test]
fn a_go_covers_only_the_order_it_sealed() {
    let sealed = [
        "make", "draft", "app", "acme/app", "/w", "c0ffee", "sub", "p-b/x", "b", "v1",
    ];
    let l = anvil_core::Value::List(sealed.map(|s| anvil_core::Value::Str(s.into())).into());
    let fp = anvil_core::encode(&l);
    let o = Order {
        command: "make",
        scope: "draft",
        target: "app",
        repo: "acme/app",
        copy: "/w",
        revision: "c0ffee",
        rel_dir: "sub",
        object: "",
    };
    assert!(bound(&fp, &o));
    let others = [
        Order { command: "x", ..o },
        Order {
            scope: "merge",
            ..o
        },
        Order { target: "x", ..o },
        Order { repo: "x", ..o },
        Order { copy: "x", ..o },
        Order { revision: "x", ..o },
        Order { rel_dir: "x", ..o },
    ];
    for other in others {
        assert!(!bound(&fp, &other), "{other:?}");
    }
    assert!(!bound("", &o));
    // the object is part of the order for a merge, which has no command to name it
    assert!(bound(&fp, &Order { object: "x", ..o }));
    let pr = "code_review:acme/app#36";
    let merge = fp.replace("draft", "merge").replace("v1", pr);
    let o = Order {
        scope: "merge",
        object: pr,
        ..o
    };
    assert!(bound(&merge, &o));
    for object in ["", "code_review:acme/app#37"] {
        assert!(!bound(&merge, &Order { object, ..o }), "{object}");
    }
}
