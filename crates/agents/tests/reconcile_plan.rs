//! ST-216 T-4: classes, backoff, stored refusal, `plan_reconcile` (RG-216-5, 6, 7, 12), literal
//! values.

use anvil_agents::reconcile::*;
use anvil_agents::session::{EndedAs, Lifecycle, State};
use proptest::prelude::*;

#[test]
fn class_of_every_row_and_unknown_is_terminal() {
    use Class::*;
    let rows = [
        ("session_cap_reached", Transient),
        ("quota_economy", Transient),
        ("copy_failed", Transient),
        ("launch_failed", Transient),
        ("launcher_cannot_launch", Transient),
        ("launch_refused", Transient),
        ("escalation_exhausted", Terminal),
        ("cycle_cap_reached", Terminal),
        ("story_blocked", Terminal),
        ("repo_not_trusted", Terminal),
        ("permissions_not_accepted", Terminal),
        ("quota_reserved", Terminal),
        ("session_lost", Terminal),
        ("sandbox_unsupported", Terminal),
        ("base_unsupported", Terminal),
        ("project_ambiguous", Terminal),
        ("role_has_no_card", Terminal),
        ("chantier_invalid", Terminal),
        ("does_not_exist", Terminal),
        ("", Terminal),
    ];
    for (id, class) in rows {
        assert_eq!(class_of(id), class, "{id:?}");
    }
}

#[test]
fn backoff_table_1_to_7_and_64() {
    let rows = [
        (1, 10_000),
        (2, 20_000),
        (3, 40_000),
        (4, 80_000),
        (5, 160_000),
        (6, 300_000),
        (7, 300_000),
        (64, 300_000),
        (u32::MAX, 300_000),
    ];
    for (tries, ms) in rows {
        assert_eq!(backoff_ms(tries), ms, "tries {tries}");
    }
    assert_eq!(MAX_TRIES, 10);
}

fn stored(id: &str, attempt: u32, tries: u32) -> StoredRefusal {
    StoredRefusal {
        id: id.into(),
        message: "m".into(),
        at: 0,
        attempt,
        tries,
        not_before: None,
        cause: String::new(),
        after: String::new(),
    }
}

#[test]
fn stored_refusal_tries_increment_same_id_attempt_else_reset() {
    let first = StoredRefusal::next(None, "copy_failed", "no disk", 5, 100_000, "");
    assert_eq!(
        first,
        StoredRefusal {
            id: "copy_failed".into(),
            message: "no disk".into(),
            at: 100_000,
            attempt: 5,
            tries: 1,
            not_before: Some(110_000),
            cause: String::new(),
            after: String::new(),
        }
    );
    let prev = stored("copy_failed", 5, 2);
    let again = StoredRefusal::next(Some(&prev), "copy_failed", "still", 5, 200_000, "");
    assert_eq!((again.tries, again.not_before), (3, Some(240_000)));
    assert_eq!((again.at, again.message.as_str()), (200_000, "still"));
    // another id restarts at 1
    let prev = stored("copy_failed", 5, 3);
    let other = StoredRefusal::next(Some(&prev), "session_cap_reached", "full", 5, 200_000, "");
    assert_eq!((other.tries, other.not_before), (1, Some(210_000)));
    // another attempt restarts at 1
    let prev = stored("copy_failed", 4, 6);
    let moved = StoredRefusal::next(Some(&prev), "copy_failed", "x", 5, 200_000, "");
    assert_eq!(moved.tries, 1);
    // the delay is capped
    let prev = stored("launch_refused", 5, 6);
    let capped = StoredRefusal::next(Some(&prev), "launch_refused", "x", 5, 1_000_000, "");
    assert_eq!((capped.tries, capped.not_before), (7, Some(1_300_000)));
}

#[test]
fn a_terminal_refusal_has_no_not_before_and_keeps_its_cause() {
    let t = StoredRefusal::next(
        None,
        "story_blocked",
        "at-11 is after at-10",
        5,
        1_000,
        "prerequisite_open",
    );
    assert_eq!(t.not_before, None);
    assert_eq!(t.cause, "prerequisite_open");
    // an unknown id is terminal too
    assert_eq!(
        StoredRefusal::next(None, "does_not_exist", "", 5, 1, "").not_before,
        None
    );
}

#[test]
fn stored_refusal_invalid_when_attempt_moved_or_holder_exists() {
    let s = stored("copy_failed", 5, 1);
    assert!(s.valid_for(5, &[], false));
    assert!(s.valid_for(5, &[Some(3), None], false));
    assert!(!s.valid_for(6, &[], false));
    assert!(!s.valid_for(5, &[Some(5)], false));
    assert!(!s.valid_for(5, &[Some(3), Some(5)], false));
    // `any_lost` changes nothing for another id
    assert!(s.valid_for(5, &[], true));
}

#[test]
fn stored_session_lost_invalid_once_no_record_is_lost() {
    let s = stored("session_lost", 5, 1);
    assert!(s.valid_for(5, &[], true));
    assert!(!s.valid_for(5, &[], false));
    assert!(!s.valid_for(5, &[Some(5)], true));
    assert!(!s.valid_for(6, &[], true));
}

// ---- plan_reconcile ----

fn session(id: &str, key: &str, lifecycle: Lifecycle) -> SessionRow {
    SessionRow {
        id: id.into(),
        chantier_key: key.into(),
        lifecycle,
        lease_free: None,
        launching: false,
        has_tool_ref: false,
        found_by_name: None,
        observation: State::Unknown,
        fenced: false,
        copy_in_use: false,
    }
}

fn item(key: &str, owed: Option<u32>) -> ItemFacts {
    ItemFacts {
        key: key.into(),
        name: key.into(),
        owed,
        refused: None,
        decision_ok: DecisionCheck::Ok,
        merged: None,
    }
}

fn refusal(id: &str, tries: u32, not_before: Option<u64>) -> StoredRefusal {
    StoredRefusal {
        not_before,
        ..stored(id, 5, tries)
    }
}

fn facts(caller: Caller, items: Vec<ItemFacts>, sessions: Vec<SessionRow>) -> Facts {
    Facts {
        now: 70_000,
        caller,
        read_ok: true,
        items,
        sessions,
    }
}

fn plan(f: &Facts) -> Vec<Action> {
    plan_reconcile(f)
}

fn launch(key: &str, attempt: u32) -> Action {
    Action::Launch {
        chantier: key.into(),
        attempt,
    }
}

#[test]
fn row_a_reserved_with_a_free_lease() {
    let mut s = session("s-7", "at-10", Lifecycle::Reserved);
    s.lease_free = Some(true);
    s.launching = true;
    let f = facts(Caller::System, vec![], vec![s.clone()]);
    assert_eq!(
        plan(&f),
        [Action::MarkLost {
            session: "s-7".into(),
            why: "launcher_died".into()
        }]
    );
    s.launching = false;
    let f = facts(Caller::System, vec![], vec![s]);
    assert_eq!(
        plan(&f),
        [Action::UndoReserved {
            session: "s-7".into()
        }]
    );
}

#[test]
fn row_b_reserved_with_a_held_or_unknown_lease_and_other_lifecycles_do_nothing() {
    for lease in [Some(false), None] {
        let mut s = session("s-7", "at-10", Lifecycle::Reserved);
        s.lease_free = lease;
        s.launching = true;
        assert_eq!(
            plan(&facts(Caller::System, vec![], vec![s])),
            [],
            "{lease:?}"
        );
    }
    // the lease rule is for reserved records only
    for l in [
        Lifecycle::Running,
        Lifecycle::Lost,
        Lifecycle::Ended(EndedAs::Stopped),
        Lifecycle::Released,
    ] {
        let mut s = session("s-7", "at-10", l);
        s.lease_free = Some(true);
        s.launching = true;
        let out = plan(&facts(Caller::System, vec![], vec![s]));
        assert!(
            !out.iter()
                .any(|a| matches!(a, Action::MarkLost { .. } | Action::UndoReserved { .. })),
            "{l:?}: {out:?}"
        );
    }
}

#[test]
fn rows_c_d_adopt_a_lost_session_found_by_name_only_on_a_good_read() {
    let mut s = session("s-7", "at-10", Lifecycle::Lost);
    s.found_by_name = Some("ref-9".into());
    let adopt = Action::Adopt {
        session: "s-7".into(),
        tool_ref: "ref-9".into(),
    };
    let mut f = facts(Caller::System, vec![], vec![s.clone()]);
    assert_eq!(plan(&f), std::slice::from_ref(&adopt));
    f.read_ok = false;
    assert_eq!(plan(&f), []);
    // not found: nothing
    s.found_by_name = None;
    assert_eq!(plan(&facts(Caller::System, vec![], vec![s])), []);
}

#[test]
fn a_running_session_without_reference_is_adopted_when_found_one_with_a_reference_is_not() {
    let mut s = session("s-7", "at-10", Lifecycle::Running);
    s.found_by_name = Some("ref-9".into());
    let adopt = Action::Adopt {
        session: "s-7".into(),
        tool_ref: "ref-9".into(),
    };
    assert_eq!(
        plan(&facts(Caller::System, vec![], vec![s.clone()])),
        [adopt]
    );
    s.has_tool_ref = true;
    assert_eq!(plan(&facts(Caller::System, vec![], vec![s])), []);
}

#[test]
fn adopt_not_planned_when_read_not_ok() {
    let mut lost = session("s-1", "a", Lifecycle::Lost);
    lost.found_by_name = Some("r-1".into());
    let mut running = session("s-2", "a", Lifecycle::Running);
    running.found_by_name = Some("r-2".into());
    let mut f = facts(Caller::Pilot, vec![], vec![lost, running]);
    f.read_ok = false;
    assert_eq!(plan(&f), []);
}

#[test]
fn row_e_fenced_inactive_is_stopped_active_waiting_unknown_are_not() {
    let all = [
        State::Active,
        State::WaitingPermission,
        State::Inactive,
        State::Stopped,
        State::NotFound,
        State::Unknown,
    ];
    for obs in all {
        let mut s = session("s-7", "at-10", Lifecycle::Running);
        s.has_tool_ref = true;
        s.fenced = true;
        s.observation = obs;
        let want: &[Action] = if obs == State::Inactive {
            &[Action::StopFenced {
                session: "s-7".into(),
            }]
        } else {
            &[]
        };
        assert_eq!(
            plan(&facts(Caller::System, vec![], vec![s])),
            want,
            "{obs:?}"
        );
    }
    // the other conditions
    let base = || {
        let mut s = session("s-7", "at-10", Lifecycle::Running);
        s.has_tool_ref = true;
        s.fenced = true;
        s.observation = State::Inactive;
        s
    };
    let mut not_fenced = base();
    not_fenced.fenced = false;
    let mut in_use = base();
    in_use.copy_in_use = true;
    let mut no_ref = base();
    no_ref.has_tool_ref = false;
    let mut lost = base();
    lost.lifecycle = Lifecycle::Lost;
    for s in [not_fenced, in_use, no_ref, lost] {
        assert_eq!(
            plan(&facts(Caller::System, vec![], vec![s.clone()])),
            [],
            "{s:?}"
        );
    }
}

#[test]
fn row_f_an_owed_item_without_refusal_is_launched_and_only_once() {
    let f = facts(Caller::System, vec![item("at-10", Some(5))], vec![]);
    assert_eq!(plan(&f), [launch("at-10", 5)]);
    let f = facts(Caller::Pilot, vec![item("at-10", Some(5))], vec![]);
    assert_eq!(plan(&f), [launch("at-10", 5)]);
}

#[test]
fn row_g_transient_waits_for_not_before_boundary() {
    let mut it = item("at-10", Some(5));
    it.refused = Some(refusal("session_cap_reached", 1, Some(70_000)));
    let mut f = facts(Caller::System, vec![it], vec![]);
    f.now = 69_999;
    assert_eq!(plan(&f), []);
    f.now = 70_000;
    assert_eq!(plan(&f), [launch("at-10", 5)]);
    f.now = 69_999;
    f.caller = Caller::Pilot;
    assert_eq!(plan(&f), [launch("at-10", 5)]);
}

#[test]
fn row_h_pilot_retries_terminal_system_does_not() {
    for id in [
        "repo_not_trusted",
        "story_blocked",
        "session_lost",
        "does_not_exist",
    ] {
        let mut it = item("at-10", Some(5));
        it.refused = Some(refusal(id, 1, None));
        let sys = facts(Caller::System, vec![it.clone()], vec![]);
        assert_eq!(plan(&sys), [], "{id}");
        let pilot = facts(Caller::Pilot, vec![it], vec![]);
        assert_eq!(plan(&pilot), [launch("at-10", 5)], "{id}");
    }
}

#[test]
fn row_i_nothing_owed_nothing_launched() {
    for caller in [Caller::System, Caller::Pilot] {
        let mut it = item("at-10", None);
        it.refused = Some(refusal("repo_not_trusted", 1, None));
        assert_eq!(plan(&facts(caller, vec![it], vec![])), []);
        assert_eq!(plan(&facts(caller, vec![item("at-10", None)], vec![])), []);
    }
}

#[test]
fn row_j_mark_lost_comes_before_the_launch() {
    let mut s = session("s-7", "at-10", Lifecycle::Reserved);
    s.lease_free = Some(true);
    s.launching = true;
    let f = facts(Caller::System, vec![item("at-10", Some(5))], vec![s]);
    assert_eq!(
        plan(&f),
        [
            Action::MarkLost {
                session: "s-7".into(),
                why: "launcher_died".into()
            },
            launch("at-10", 5)
        ]
    );
}

#[test]
fn transient_tries_9_system_launches_tries_10_system_skips_pilot_launches() {
    let mk = |tries, caller| {
        let mut it = item("at-10", Some(5));
        it.refused = Some(refusal("launch_failed", tries, Some(60_000)));
        facts(caller, vec![it], vec![])
    };
    assert_eq!(plan(&mk(9, Caller::System)), [launch("at-10", 5)]);
    assert_eq!(plan(&mk(10, Caller::System)), []);
    assert_eq!(plan(&mk(11, Caller::System)), []);
    assert_eq!(plan(&mk(10, Caller::Pilot)), [launch("at-10", 5)]);
}

#[test]
fn actions_follow_the_rule_order_items_by_key_sessions_by_id() {
    let mut r2 = session("s-2", "b", Lifecycle::Reserved);
    r2.lease_free = Some(true);
    let mut r1 = session("s-1", "b", Lifecycle::Reserved);
    r1.lease_free = Some(true);
    r1.launching = true;
    let mut lost = session("s-0", "b", Lifecycle::Lost);
    lost.found_by_name = Some("ref-0".into());
    let mut fenced = session("s-5", "b", Lifecycle::Running);
    fenced.has_tool_ref = true;
    fenced.fenced = true;
    fenced.observation = State::Inactive;
    let mut late = item("at-12", Some(2));
    late.decision_ok = DecisionCheck::Missing;
    let mut early = item("at-10", Some(1));
    early.merged = Some(true);
    let f = facts(
        Caller::System,
        vec![late, early],
        vec![r2, fenced, lost, r1],
    );
    assert_eq!(
        plan(&f),
        [
            Action::MarkLost {
                session: "s-1".into(),
                why: "launcher_died".into()
            },
            Action::UndoReserved {
                session: "s-2".into()
            },
            Action::Adopt {
                session: "s-0".into(),
                tool_ref: "ref-0".into()
            },
            Action::StopFenced {
                session: "s-5".into()
            },
            launch("at-10", 1),
            launch("at-12", 2),
            Action::Warn {
                chantier: "at-12".into(),
                id: "decision_missing".into()
            },
            Action::MergedOutside {
                chantier: "at-10".into()
            },
        ]
    );
}

#[test]
fn report_only_rows_warn_and_merged_outside() {
    let one = |f: fn(&mut ItemFacts)| {
        let mut it = item("at-10", None);
        f(&mut it);
        plan(&facts(Caller::System, vec![it], vec![]))
    };
    assert_eq!(one(|_| {}), []);
    assert_eq!(
        one(|i| i.decision_ok = DecisionCheck::Missing),
        [Action::Warn {
            chantier: "at-10".into(),
            id: "decision_missing".into()
        }]
    );
    assert_eq!(
        one(|i| i.decision_ok = DecisionCheck::Unexpected),
        [Action::Warn {
            chantier: "at-10".into(),
            id: "decision_unexpected".into()
        }]
    );
    assert_eq!(
        one(|i| i.merged = Some(true)),
        [Action::MergedOutside {
            chantier: "at-10".into()
        }]
    );
    assert_eq!(one(|i| i.merged = Some(false)), []);
}

// ---- properties ----

fn any_lifecycle() -> impl Strategy<Value = Lifecycle> {
    prop_oneof![
        Just(Lifecycle::Reserved),
        Just(Lifecycle::Running),
        Just(Lifecycle::Lost),
        Just(Lifecycle::Ended(EndedAs::Stopped)),
        Just(Lifecycle::Ended(EndedAs::NotFound)),
        Just(Lifecycle::Released),
    ]
}

fn any_state() -> impl Strategy<Value = State> {
    prop_oneof![
        Just(State::Active),
        Just(State::WaitingPermission),
        Just(State::Inactive),
        Just(State::Stopped),
        Just(State::NotFound),
        Just(State::Unknown),
    ]
}

fn any_session() -> impl Strategy<Value = SessionRow> {
    (
        "s-[0-9]",
        "at-1[0-3]",
        any_lifecycle(),
        proptest::option::of(any::<bool>()),
        (
            any::<bool>(),
            any::<bool>(),
            proptest::option::of("ref-[0-9]"),
        ),
        (any_state(), any::<bool>(), any::<bool>()),
    )
        .prop_map(
            |(
                id,
                key,
                lifecycle,
                lease_free,
                (launching, has_tool_ref, found),
                (observation, fenced, copy_in_use),
            )| {
                SessionRow {
                    id,
                    chantier_key: key,
                    lifecycle,
                    lease_free,
                    launching,
                    has_tool_ref,
                    found_by_name: found,
                    observation,
                    fenced,
                    copy_in_use,
                }
            },
        )
}

fn any_item() -> impl Strategy<Value = ItemFacts> {
    (
        "at-1[0-3]",
        proptest::option::of(1u32..8),
        proptest::option::of((
            prop_oneof![
                Just("session_cap_reached"),
                Just("launch_failed"),
                Just("repo_not_trusted"),
                Just("session_lost")
            ],
            1u32..14,
            proptest::option::of(0u64..140_000),
        )),
        prop_oneof![
            Just(DecisionCheck::Ok),
            Just(DecisionCheck::Missing),
            Just(DecisionCheck::Unexpected)
        ],
        proptest::option::of(any::<bool>()),
    )
        .prop_map(|(key, owed, refused, decision_ok, merged)| ItemFacts {
            name: key.clone(),
            key,
            owed,
            refused: refused.map(|(id, tries, nb)| refusal(id, tries, nb)),
            decision_ok,
            merged,
        })
}

fn any_facts() -> impl Strategy<Value = Facts> {
    (
        0u64..140_000,
        prop_oneof![Just(Caller::Pilot), Just(Caller::System)],
        any::<bool>(),
        proptest::collection::vec(any_item(), 0..5),
        proptest::collection::vec(any_session(), 0..6),
    )
        .prop_map(|(now, caller, read_ok, items, sessions)| Facts {
            now,
            caller,
            read_ok,
            items,
            sessions,
        })
}

proptest! {
    #[test]
    fn at_most_one_launch_per_item_and_never_when_not_owed(f in any_facts()) {
        let out = plan_reconcile(&f);
        for it in &f.items {
            let mine: Vec<_> = out
                .iter()
                .filter(|a| matches!(a, Action::Launch { chantier, .. } if *chantier == it.key))
                .collect();
            // duplicated keys in the generated facts are separate items with the same key
            let same_key = f.items.iter().filter(|o| o.key == it.key).count();
            prop_assert!(mine.len() <= same_key);
            if f.items.iter().filter(|o| o.key == it.key).all(|o| o.owed.is_none()) {
                prop_assert!(mine.is_empty());
            }
        }
        for a in &out {
            if let Action::Launch { chantier, attempt } = a {
                prop_assert!(f.items.iter().any(|i| i.key == *chantier && i.owed == Some(*attempt)));
            }
        }
    }

    #[test]
    fn no_action_writes_w_or_loses_a_running_session(f in any_facts()) {
        let row = |id: &str| f.sessions.iter().filter(|s| s.id == id).collect::<Vec<_>>();
        for a in plan_reconcile(&f) {
            match a {
                Action::MarkLost { session, .. } | Action::UndoReserved { session } => {
                    prop_assert!(row(&session).iter().any(|s| s.lifecycle == Lifecycle::Reserved && s.lease_free == Some(true)));
                }
                Action::Adopt { session, .. } => {
                    prop_assert!(f.read_ok);
                    prop_assert!(row(&session).iter().any(|s| s.found_by_name.is_some()
                        && (s.lifecycle == Lifecycle::Lost
                            || (s.lifecycle == Lifecycle::Running && !s.has_tool_ref))));
                }
                Action::StopFenced { session } => {
                    prop_assert!(row(&session).iter().any(|s| s.lifecycle == Lifecycle::Running
                        && s.fenced && s.has_tool_ref && s.observation == State::Inactive && !s.copy_in_use));
                }
                Action::Launch { .. } | Action::Warn { .. } | Action::MergedOutside { .. } => {}
            }
        }
    }
}

// ---- T-16: resume_guard (RG-216-25, RG-216-23) ----

mod guard {
    use anvil_agents::chantier::{Chantier, End, builtin_full};
    use anvil_agents::reconcile::{HeldRec, resume_guard};
    use anvil_agents::session::{EndedAs, Lifecycle};

    fn rec(id: &str, attempt: Option<u32>, lifecycle: Lifecycle) -> HeldRec {
        HeldRec {
            id: id.into(),
            attempt,
            lifecycle,
        }
    }

    /// Attempt 1, first phase `in_progress`.
    fn in_progress() -> Chantier {
        Chantier::create(&builtin_full(), "pilot", 1)
    }

    fn to_validate() -> Chantier {
        let c = in_progress();
        let role = c.phases[0].roles[0].clone();
        c.submit(&role, "s", 1).unwrap().next
    }

    fn all_validated() -> Chantier {
        let mut c = in_progress();
        while let Some(i) = c.current() {
            let role = c.phases[i].roles[0].clone();
            let sub = c.submit(&role, "s", 1).unwrap().next;
            c = sub.decide("validate", 1).unwrap().next;
        }
        c
    }

    const RUN: Lifecycle = Lifecycle::Running;
    const END: Lifecycle = Lifecycle::Ended(EndedAs::Stopped);

    #[test]
    fn rows_of_the_table_in_progress() {
        let c = in_progress();
        let rows: [(Vec<HeldRec>, Result<(), &str>); 7] = [
            (vec![], Ok(())),
            (vec![rec("a", Some(1), END)], Ok(())),
            (vec![rec("a", Some(1), RUN)], Err("session_live")),
            (
                vec![rec("a", Some(1), Lifecycle::Reserved)],
                Err("session_live"),
            ),
            (vec![rec("a", None, RUN)], Ok(())), // an old record holds no attempt
            (
                vec![rec("a", Some(1), Lifecycle::Lost)],
                Err("session_lost"),
            ),
            // a Lost record wins over a live one of the current attempt
            (
                vec![rec("a", Some(1), RUN), rec("b", Some(1), Lifecycle::Lost)],
                Err("session_lost"),
            ),
        ];
        for (records, want) in rows {
            assert_eq!(resume_guard(Some(&c), &records), want, "{records:?}");
        }
    }

    #[test]
    fn to_validate_accepts_whatever_the_sessions_except_lost() {
        let c = to_validate();
        assert_eq!(resume_guard(Some(&c), &[rec("a", Some(1), RUN)]), Ok(()));
        assert_eq!(resume_guard(Some(&c), &[]), Ok(()));
        assert_eq!(
            resume_guard(Some(&c), &[rec("a", Some(1), Lifecycle::Lost)]),
            Err("session_lost")
        );
    }

    #[test]
    fn a_final_item_is_work_item_final_a_pseudo_item_is_no_work_item() {
        for end in [End::Ended, End::OutsideCycle, End::Abandoned] {
            let c = in_progress().finish(end, "pilot", 2);
            assert_eq!(
                resume_guard(Some(&c), &[rec("a", Some(1), END)]),
                Err("work_item_final"),
                "{end:?}"
            );
        }
        assert_eq!(resume_guard(None, &[]), Err("no_work_item"));
        assert_eq!(
            resume_guard(None, &[rec("a", Some(1), Lifecycle::Lost)]),
            Err("no_work_item")
        );
    }

    #[test]
    fn nothing_waiting_is_phase_not_resumable() {
        let c = all_validated();
        assert_eq!(c.current(), None);
        assert_eq!(resume_guard(Some(&c), &[]), Err("phase_not_resumable"));
        assert_eq!(
            resume_guard(Some(&c), &[rec("a", Some(1), END)]),
            Err("phase_not_resumable")
        );
    }

    #[test]
    fn live_record_on_a_not_resumable_phase_is_phase_not_resumable() {
        let c = all_validated();
        let a = c.attempt();
        let cases = [
            vec![rec("a", Some(a), RUN)],
            vec![rec("a", Some(a), Lifecycle::Reserved)],
        ];
        for records in cases {
            assert_eq!(
                resume_guard(Some(&c), &records),
                Err("phase_not_resumable"),
                "{records:?}"
            );
        }
        // an older attempt holds nothing: same word
        let older = [rec("a", Some(a + 1), RUN)];
        assert_eq!(resume_guard(Some(&c), &older), Err("phase_not_resumable"));
    }

    #[test]
    fn older_attempt_live_record_does_not_block_an_in_progress_resume() {
        let c = in_progress();
        let older = [rec("a", Some(c.attempt() + 1), RUN)];
        assert_eq!(resume_guard(Some(&c), &older), Ok(()));
    }
}
