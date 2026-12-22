//! ST-217 T-5 / amendment A1: the pure per-record session verbs (RG-216-25, ST-216 DA-8).

use anvil_agents::reconcile::{SessionVerbFacts, session_verbs};
use anvil_agents::session::{EndedAs, Lifecycle};

type Row = (&'static str, Result<(), &'static str>);

fn verbs(lifecycle: Lifecycle, has_ref: bool, observed: bool) -> [Row; 3] {
    session_verbs(&SessionVerbFacts {
        lifecycle,
        has_ref,
        observation_since: observed.then_some(1_768_480_000_000),
    })
}

const OK: Result<(), &str> = Ok(());

#[test]
fn running_with_reference_readable() {
    assert_eq!(
        verbs(Lifecycle::Running, true, false),
        [
            ("stop", OK),
            ("declare_lost", Err("observation_available")),
            ("declare_ended", Err("not_lost")),
        ]
    );
}

#[test]
fn running_with_reference_unreadable_can_be_declared_lost() {
    assert_eq!(
        verbs(Lifecycle::Running, true, true),
        [
            ("stop", OK),
            ("declare_lost", OK),
            ("declare_ended", Err("not_lost")),
        ]
    );
}

#[test]
fn running_without_reference_cannot_stop_but_can_be_declared_ended() {
    assert_eq!(
        verbs(Lifecycle::Running, false, false),
        [
            ("stop", Err("not_running")),
            ("declare_lost", Err("observation_available")),
            ("declare_ended", OK),
        ]
    );
    assert_eq!(
        verbs(Lifecycle::Running, false, true),
        [
            ("stop", Err("not_running")),
            ("declare_lost", OK),
            ("declare_ended", OK),
        ]
    );
}

#[test]
fn lost_can_only_be_declared_ended() {
    for has_ref in [false, true] {
        assert_eq!(
            verbs(Lifecycle::Lost, has_ref, false),
            [
                ("stop", Err("not_running")),
                ("declare_lost", Err("not_running")),
                ("declare_ended", OK),
            ],
            "has_ref {has_ref}"
        );
    }
}

#[test]
fn reserved_ended_and_released_offer_nothing() {
    let none = [
        ("stop", Err("not_running")),
        ("declare_lost", Err("not_running")),
        ("declare_ended", Err("not_lost")),
    ];
    for life in [
        Lifecycle::Reserved,
        Lifecycle::Ended(EndedAs::Stopped),
        Lifecycle::Ended(EndedAs::NotFound),
        Lifecycle::Released,
    ] {
        for has_ref in [false, true] {
            for observed in [false, true] {
                assert_eq!(verbs(life, has_ref, observed), none, "{life:?}");
            }
        }
    }
}
