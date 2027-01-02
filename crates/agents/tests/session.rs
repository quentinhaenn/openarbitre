//! ST-38a T-1: the pure session rules, with literal values (specs RG-ST38a-1.x to 3.1).

use anvil_agents::launcher::{Capability, Observation, ReadError, SimLauncher};
use anvil_agents::session::*;
use proptest::prelude::*;

const ALL: [State; 6] = [
    State::Active,
    State::WaitingPermission,
    State::Inactive,
    State::Stopped,
    State::NotFound,
    State::Unknown,
];

#[test]
fn a_report_is_fresh_up_to_a_session_age_included_and_unknown_one_ms_later() {
    let r = Report {
        state: State::Active,
        observed_at: 1_000,
    };
    assert_eq!(state_of(Some(&r), 31_000, 30_000), State::Active);
    assert_eq!(state_of(Some(&r), 31_001, 30_000), State::Unknown);
    assert_eq!(state_of(Some(&r), 1_000, 30_000), State::Active);
}

#[test]
fn an_ended_session_does_not_age_and_the_others_do() {
    let now = |s, at| state_now(s, at, 100_000, 30_000);
    assert_eq!(now(Some(State::Stopped), Some(0)), State::Stopped);
    assert_eq!(now(Some(State::NotFound), None), State::NotFound);
    assert_eq!(now(Some(State::Active), Some(70_000)), State::Active);
    assert_eq!(now(Some(State::Active), Some(69_999)), State::Unknown);
    assert_eq!(now(Some(State::Active), None), State::Unknown);
    assert_eq!(now(None, Some(99_000)), State::Unknown);
}

#[test]
fn no_report_is_unknown_never_active() {
    assert_eq!(state_of(None, 0, 30_000), State::Unknown);
    assert_eq!(state_of(None, 99_999_999, 0), State::Unknown);
}

proptest! {
    #[test]
    fn state_is_the_report_while_fresh_else_unknown(
        i in 0usize..6, at in 0u64..1_000_000, age in 0u64..100_000, a in 0u64..100_000,
    ) {
        let r = Report { state: ALL[i], observed_at: at };
        let got = state_of(Some(&r), at + age, a);
        prop_assert_eq!(got, if age <= a { ALL[i] } else { State::Unknown });
    }

    #[test]
    fn one_alert_per_entry_and_none_on_staying(i in 0usize..6, j in 0usize..6) {
        let (prev, new) = (ALL[i], ALL[j]);
        let alert = alert_transition(Some(prev), new);
        let alerting = matches!(new, State::WaitingPermission | State::NotFound);
        prop_assert_eq!(alert.is_some(), alerting && prev != new);
    }
}

#[test]
fn every_state_follows_every_state() {
    for from in ALL {
        for to in ALL {
            let t = Tracked {
                id: "s".into(),
                tool_ref: Some("r".into()),
                state: Some(from),
                vocabulary_unknown: false,
                resuming: false,
            };
            let raw = match to {
                State::Active => ("busy", "blocked", ""),
                State::WaitingPermission => ("waiting", "blocked", "permission prompt"),
                State::Inactive => ("idle", "done", ""),
                State::Stopped => ("", "stopped", ""),
                State::Unknown => ("dreaming", "", ""),
                State::NotFound => continue,
            };
            let o = obs("r", raw);
            let got = plan_poll(&[t], &Ok(vec![o]));
            // `unknown` is a vocabulary failure: it sets the watched flag, so it is a change
            // even from `unknown`.
            // a stopped session reads live again only when the tool shows it alive (RG-254-26)
            let alive = matches!(to, State::Active | State::WaitingPermission);
            let want = if from == State::Stopped && !alive {
                State::Stopped
            } else {
                to
            };
            let changed = from != want || to == State::Unknown;
            assert_eq!(got.len(), usize::from(changed), "{from:?} -> {to:?}");
            if let Some(u) = got.first() {
                assert_eq!(u.state, want);
            }
        }
    }
}

fn obs(tool_ref: &str, (status, state, waiting): (&str, &str, &str)) -> Observation {
    let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
    Observation {
        tool_ref: tool_ref.into(),
        name: format!("an-{tool_ref}"),
        status: some(status),
        state: some(state),
        waiting_for: some(waiting),
        ..Observation::default()
    }
}

#[test]
fn the_tool_vocabulary_maps_as_in_s7() {
    // RG-254-26: no stored state is passed here, so the mapping reads as today.
    let m = |s, st, w| map_observation(s, st, w, None);
    assert_eq!(
        m(Some("waiting"), Some("blocked"), Some("permission prompt")),
        (State::WaitingPermission, false)
    );
    assert_eq!(
        m(Some("busy"), Some("blocked"), None),
        (State::Active, false)
    );
    assert_eq!(
        m(Some("idle"), Some("done"), None),
        (State::Inactive, false)
    );
    assert_eq!(m(None, Some("blocked"), None), (State::Inactive, false));
    assert_eq!(m(None, Some("stopped"), None), (State::Stopped, false));
    assert_eq!(m(None, Some("failed"), None), (State::Stopped, false));
    // unknown words: unknown and watched, never active or idle
    assert_eq!(m(Some("dreaming"), None, None), (State::Unknown, true));
    assert_eq!(m(None, Some("working"), None), (State::Unknown, true));
    assert_eq!(m(None, None, None), (State::Unknown, true));
    assert_eq!(
        m(Some("waiting"), None, Some("a human")),
        (State::Unknown, true)
    );
}

#[test]
fn a_wait_seen_over_three_polls_alerts_once_and_wait_active_wait_alerts_twice() {
    let wait = ("waiting", "blocked", "permission prompt");
    let busy = ("busy", "blocked", "");
    let mut t = Tracked {
        id: "s".into(),
        tool_ref: Some("r".into()),
        state: None,
        vocabulary_unknown: false,
        resuming: false,
    };
    let mut alerts = 0;
    for raw in [wait, wait, wait, busy, wait] {
        for u in plan_poll(std::slice::from_ref(&t), &Ok(vec![obs("r", raw)])) {
            alerts += usize::from(u.alert == Some(Alert::WaitingPermission));
            t.state = Some(u.state);
        }
    }
    assert_eq!(alerts, 2);
}

#[test]
fn a_failed_read_changes_nothing_and_a_good_read_without_the_session_loses_it_once() {
    let t = |state| Tracked {
        id: "s".into(),
        tool_ref: Some("r".into()),
        state,
        vocabulary_unknown: false,
        resuming: false,
    };
    for e in [
        ReadError::Timeout,
        ReadError::Failed("x".into()),
        ReadError::Unparsable("y".into()),
    ] {
        assert_eq!(plan_poll(&[t(Some(State::Active))], &Err(e)), vec![]);
    }
    let gone = plan_poll(&[t(Some(State::Active))], &Ok(vec![]));
    assert_eq!(gone.len(), 1);
    assert_eq!(
        (gone[0].state, gone[0].alert),
        (State::NotFound, Some(Alert::NotFound))
    );
    // once: already not found or stopped: nothing
    assert_eq!(plan_poll(&[t(Some(State::NotFound))], &Ok(vec![])), vec![]);
    assert_eq!(plan_poll(&[t(Some(State::Stopped))], &Ok(vec![])), vec![]);
    // no tool reference yet: skipped
    let none = Tracked {
        tool_ref: None,
        ..t(None)
    };
    assert_eq!(plan_poll(&[none], &Ok(vec![])), vec![]);
}

#[test]
fn nothing_is_planned_when_nothing_changed() {
    let t = Tracked {
        id: "s".into(),
        tool_ref: Some("r".into()),
        state: Some(State::Active),
        vocabulary_unknown: false,
        resuming: false,
    };
    assert_eq!(
        plan_poll(&[t], &Ok(vec![obs("r", ("busy", "blocked", ""))])),
        vec![]
    );
}

#[test]
fn start_checks_in_order_with_stable_ids() {
    use Capability::*;
    let all = [Launch, ReadState, Restrict, Stop];
    let id = |r: Result<(), Refused>| r.unwrap_err().id;
    assert_eq!(check_start(&all, true, false), Ok(()));
    assert_eq!(
        id(check_start(&[ReadState], false, false)),
        "launcher_cannot_launch"
    );
    assert_eq!(
        id(check_start(&[Launch], true, false)),
        "sandbox_unsupported"
    );
    assert_eq!(check_start(&[Launch], false, false), Ok(()));
    assert_eq!(id(check_start(&all, false, true)), "sandbox_downgrade");
    assert_eq!(check_start(&all, true, true), Ok(()));
}

#[test]
fn the_cap_refuses_at_n_and_not_at_n_minus_one() {
    assert_eq!(check_cap(3, 4), Ok(()));
    assert_eq!(check_cap(4, 4).unwrap_err().id, "session_cap_reached");
    assert_eq!(check_cap(5, 4).unwrap_err().id, "session_cap_reached");
}

#[test]
fn identity_matches_only_its_own_digest() {
    assert_eq!(identify(Some("d1"), Some("d1")), Identity::Verified);
    assert_eq!(identify(Some("d1"), Some("d2")), Identity::Mismatch);
    assert_eq!(identify(Some("d1"), None), Identity::Mismatch);
    assert_eq!(identify(None, Some("d1")), Identity::Unstarted);
    assert_eq!(identify(None, None), Identity::Unstarted);
}

#[test]
fn a_missing_capability_marks_its_rule_watched_with_a_reason() {
    use Capability::*;
    // nothing lacks but `ReplyToBusy`, which no launcher has (ST-38b RG-ST38b-3.8)
    let sim_all = SimLauncher::new();
    let all = anvil_agents::launcher::Launcher::capabilities(&sim_all);
    let busy = watched_rules(&all, false, false);
    assert_eq!(
        busy.iter().map(|w| w.rule).collect::<Vec<_>>(),
        ["reply to a busy session"]
    );
    assert_eq!(
        busy[0].reason,
        "delivered when the session is idle or stopped, never while it works"
    );
    let caps = [Launch, ReadState, Restrict, Stop];
    let rules: Vec<_> = watched_rules(&caps, false, false)
        .iter()
        .map(|w| w.rule)
        .collect();
    assert_eq!(
        rules,
        [
            "push of a reply",
            "resume with link",
            "reply to a busy session",
            "freshness of the tool's own report",
            "model in use",
            "memory in the session",
            "usage readings"
        ]
    );
    let full = [
        SendReply,
        Resume,
        FreshReport,
        ModelEffective,
        Memory,
        UsageReport,
    ];
    let vocab = watched_rules(&full, true, false);
    assert_eq!(
        vocab.iter().map(|w| w.rule).collect::<Vec<_>>(),
        ["reply to a busy session", "state vocabulary"]
    );
}

#[test]
fn a_session_with_a_link_shows_the_identity_rule_and_one_without_does_not() {
    use Capability::*;
    let full = [
        SendReply,
        Resume,
        FreshReport,
        ModelEffective,
        Memory,
        UsageReport,
    ];
    let linked = watched_rules(&full, false, true);
    let rules: Vec<_> = linked.iter().map(|w| w.rule).collect();
    assert_eq!(
        rules,
        ["reply to a busy session", "identity after a resume"]
    );
    let plain = watched_rules(&full, false, false);
    assert!(plain.iter().all(|w| w.rule != "identity after a resume"));
}

#[test]
fn a_session_a_resume_reserved_is_left_alone_by_the_poll() {
    // RG-ST38b-2.2: the poll cannot write the old `stopped` over the reservation
    let mut t = Tracked {
        id: "s-1".into(),
        tool_ref: Some("sim-1".into()),
        state: Some(State::Unknown),
        vocabulary_unknown: false,
        resuming: true,
    };
    let read = Ok(vec![obs("sim-1", ("", "stopped", ""))]);
    assert_eq!(plan_poll(&[t.clone()], &read), vec![]);
    t.resuming = false;
    let ups = plan_poll(&[t], &read);
    assert_eq!(ups.len(), 1);
    assert_eq!(ups[0].state, State::Stopped);
}

#[test]
fn names_paths_and_branches() {
    assert!(valid_name("chantier-1"));
    for bad in ["", "A", "a b", "a/b", "..", "a_b", "é"] {
        assert!(!valid_name(bad), "{bad:?}");
    }
    assert_eq!(copy_path("/d", "c-1", "s-ab"), "/d/worktrees/c-1/s-ab");
    assert_eq!(branch_name("c-1", "s-ab"), "an/c-1/s-ab");
    assert_ne!(copy_path("/d", "c", "s-1"), copy_path("/d", "c", "s-2"));
    assert_ne!(branch_name("c", "s-1"), branch_name("c", "s-2"));
}

#[test]
fn state_words_round_trip_and_only_stopped_and_not_found_are_not_live() {
    for s in ALL {
        assert_eq!(State::parse(s.as_str()), Some(s));
        assert_eq!(s.live(), !matches!(s, State::Stopped | State::NotFound));
    }
    assert_eq!(State::parse("busy"), None);
}

#[test]
fn the_launch_message_gains_the_memory_line_only_with_the_capability_and_a_prompt() {
    let with = launch_message("fix the build", true).unwrap();
    assert_eq!(with, format!("fix the build\n\n{MEMORY_LINE}"));
    assert_eq!(
        launch_message("fix the build", false).unwrap(),
        "fix the build"
    );
    assert_eq!(launch_message("", true), None);
    assert_eq!(MEMORY_LINE.lines().count(), 1, "one line");
    assert_eq!(
        MEMORY_LINE,
        "Anvil shares what this project knows through the `anvil kg` tools (search, read, context-for, node add, link); `anvil kg context-for` gives what is known around a file. As you work, record findings, decisions and conventions with `anvil kg node add`, linked to the files they concern."
    );
}

#[test]
fn a_new_copy_path_gains_the_project_segment_st134() {
    assert_eq!(
        scoped_copy_path("/d", "acme", "st-1", "s-ab"),
        "/d/worktrees/p-0724d383f4f6de0f/st-1/s-ab"
    );
    assert_ne!(
        scoped_copy_path("/d", "acme", "st-1", "s-1"),
        scoped_copy_path("/d", "other", "st-1", "s-1")
    );
}

#[test]
fn ended_without_return_needs_idle_unconfined_non_orchestrator_and_nothing_returned_st194() {
    let f = ended_without_return;
    assert!(f(State::Inactive, false, false, false));
    assert!(!f(State::Inactive, false, false, true), "returned");
    assert!(!f(State::Inactive, true, false, false), "confined role");
    assert!(!f(State::Inactive, false, true, false), "orchestrator");
    for s in [
        State::Active,
        State::WaitingPermission,
        State::Stopped,
        State::NotFound,
        State::Unknown,
    ] {
        assert!(!f(s, false, false, false), "{s:?}");
    }
}

#[test]
fn the_new_alert_reads_ended_without_returning_st194() {
    assert_eq!(
        Alert::EndedWithoutReturn.as_str(),
        "ended without returning"
    );
}

#[test]
fn a_copy_names_its_project_only_in_the_exact_shape_of_a_scoped_copy() {
    let scoped = scoped_copy_path("/d", "acme", "st-1", "s-1");
    assert_eq!(copy_prefix(&scoped), Some("p-0724d383f4f6de0f"));
    for copy in [
        "",
        "/elsewhere",
        "/d/worktrees/st-1/s-1",
        // a data directory inside a scoped copy, and its own unscoped copy
        "/d/worktrees/p-0724d383f4f6de0f/st-1/s-1/data/worktrees/st-1/s-2",
        // a work item named like a prefix, in an unscoped copy
        "/d/worktrees/p-0724d383f4f6de0f/s-1",
        "/d/other/p-0724d383f4f6de0f/st-1/s-1",
    ] {
        assert_eq!(copy_prefix(copy), None, "{copy}");
    }
}

// CTDD: RG-253-13
#[test]
fn one_alert_per_entry_into_the_question_wait_and_leaving_rearms_it() {
    assert_eq!(question_wait(false, false), (false, None));
    assert_eq!(
        question_wait(false, true),
        (true, Some(Alert::QuestionWait)),
        "entering the wait raises the alert once"
    );
    assert_eq!(
        question_wait(true, true),
        (true, None),
        "already waiting: no second alert"
    );
    assert_eq!(
        question_wait(true, false),
        (false, None),
        "leaving the wait re-arms it"
    );
    assert_eq!(
        question_wait(false, true),
        (true, Some(Alert::QuestionWait)),
        "a new wait raises it again"
    );
    assert_eq!(Alert::QuestionWait.as_str(), "question waiting");
}

// CTDD: RG-254-21
#[test]
fn a_session_whose_run_has_ended_takes_no_memory() {
    for state in [State::Active, State::WaitingPermission, State::Unknown] {
        assert!(state.takes_memory(), "{state:?}");
    }
    for state in [State::Inactive, State::Stopped, State::NotFound] {
        assert!(!state.takes_memory(), "{state:?}");
    }
}

// ---- RG-254-26: a stopped session stays stopped ----

// CTDD: RG-254-26
#[test]
fn a_session_stopped_by_anvil_reads_stopped_when_the_tool_reports_it_idle() {
    // da A5 truth table, stored stopped x tool reading; red against the stub, which ignores
    // the stored state and maps idle to inactive whatever the record says.
    let stopped = Some(State::Stopped);
    // idle reads stopped, never inactive again
    assert_eq!(
        map_observation(Some("idle"), Some("done"), None, stopped),
        (State::Stopped, false)
    );
    assert_eq!(
        map_observation(None, Some("blocked"), None, stopped),
        (State::Stopped, false)
    );
    // working reads working: a hand resume that works again reads live
    assert_eq!(
        map_observation(Some("busy"), Some("blocked"), None, stopped),
        (State::Active, false)
    );
    // a prompt proves it is alive: resumed by hand in the tool, it waits for a permission
    assert_eq!(
        map_observation(
            Some("waiting"),
            Some("blocked"),
            Some("permission prompt"),
            stopped
        ),
        (State::WaitingPermission, false)
    );
    // an unknown word reads stopped: never reactivate on an unreadable word
    assert_eq!(
        map_observation(Some("dreaming"), None, None, stopped),
        (State::Stopped, true)
    );
    // no stored state: the mapping reads as today
    assert_eq!(
        map_observation(Some("idle"), Some("done"), None, None),
        (State::Inactive, false)
    );
    assert_eq!(
        map_observation(Some("idle"), Some("done"), None, Some(State::Active)),
        (State::Inactive, false)
    );
}

// CTDD: RG-254-26
#[test]
fn the_poll_writes_no_update_for_a_stopped_session_observed_idle() {
    let t = Tracked {
        id: "s".into(),
        tool_ref: Some("r".into()),
        state: Some(State::Stopped),
        vocabulary_unknown: false,
        resuming: false,
    };
    // red against the stub: the poll writes inactive over stopped, so the reconciliation
    // re-stops the session at every tick
    assert_eq!(
        plan_poll(
            std::slice::from_ref(&t),
            &Ok(vec![obs("r", ("idle", "done", ""))])
        ),
        vec![]
    );
    // absent from the listing: as today, an ended session stays ended
    assert_eq!(plan_poll(std::slice::from_ref(&t), &Ok(vec![])), vec![]);
    // observed working reads live again: the update is written
    let ups = plan_poll(&[t], &Ok(vec![obs("r", ("busy", "blocked", ""))]));
    assert_eq!(ups.len(), 1, "{ups:?}");
    assert_eq!(ups[0].state, State::Active);
}
