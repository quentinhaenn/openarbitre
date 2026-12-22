//! ST-216 T-1: lifecycle, fence fact, observation base, verdict by lifecycle (RG-216-1, 2, 16,
//! 17, 30), literal values.

use anvil_agents::chantier::{Chantier, End, Entry, builtin_full};
use anvil_agents::resource::{Reason, Verdict, session_verdict};
use anvil_agents::session::*;
use anvil_ctdd::rt::{case, when};

const STATES: [State; 6] = [
    State::Active,
    State::WaitingPermission,
    State::Inactive,
    State::Stopped,
    State::NotFound,
    State::Unknown,
];

fn facts() -> SessionFacts {
    SessionFacts::default()
}

fn with_ref(state: Option<State>) -> SessionFacts {
    SessionFacts {
        has_tool_ref: true,
        state,
        ..facts()
    }
}

#[test]
fn released_wins_over_everything() {
    let f = SessionFacts {
        released: true,
        lost: true,
        adopted: true,
        ended_by_pilot: true,
        ..with_ref(Some(State::Stopped))
    };
    assert_eq!(lifecycle(&f), Lifecycle::Released);
    let f = SessionFacts {
        released: true,
        lost: true,
        ..facts()
    };
    assert_eq!(lifecycle(&f), Lifecycle::Released);
}

#[test]
fn referenced_stopped_is_ended_stopped_before_lost() {
    let f = SessionFacts {
        lost: true,
        ..with_ref(Some(State::Stopped))
    };
    assert_eq!(lifecycle(&f), Lifecycle::Ended(EndedAs::Stopped));
    let f = SessionFacts {
        lost: true,
        ..with_ref(Some(State::NotFound))
    };
    assert_eq!(lifecycle(&f), Lifecycle::Ended(EndedAs::NotFound));
    assert_eq!(
        lifecycle(&with_ref(Some(State::Stopped))),
        Lifecycle::Ended(EndedAs::Stopped)
    );
    // a referenced, lost session that is only observed active stays lost
    let f = SessionFacts {
        lost: true,
        ..with_ref(Some(State::Active))
    };
    assert_eq!(lifecycle(&f), Lifecycle::Lost);
}

#[test]
fn lost_without_reference_is_lost_and_counts() {
    let f = SessionFacts {
        lost: true,
        ..facts()
    };
    let l = lifecycle(&f);
    assert_eq!(l, Lifecycle::Lost);
    assert!(!l.live());
    assert!(l.counts_toward_cap());
}

#[test]
fn adopted_without_reference_is_running() {
    let f = SessionFacts {
        adopted: true,
        ..facts()
    };
    let l = lifecycle(&f);
    assert_eq!(l, Lifecycle::Running);
    assert!(l.live() && l.counts_toward_cap());
    assert_eq!(
        lifecycle(&with_ref(Some(State::Active))),
        Lifecycle::Running
    );
    assert_eq!(lifecycle(&with_ref(None)), Lifecycle::Running);
}

#[test]
fn state_without_reference_is_reserved() {
    for s in STATES {
        let f = SessionFacts {
            state: Some(s),
            ..facts()
        };
        assert_eq!(lifecycle(&f), Lifecycle::Reserved, "{s:?}");
    }
    let l = lifecycle(&facts());
    assert_eq!(l, Lifecycle::Reserved);
    assert!(l.live() && l.counts_toward_cap());
}

#[test]
fn ended_by_pilot_without_reference_is_ended_not_found() {
    // D-6: the pilot's declare-ended of a ref-less record stores `ended_by_pilot`
    for (state, want) in [
        (Some(State::NotFound), Lifecycle::Ended(EndedAs::NotFound)),
        (Some(State::Stopped), Lifecycle::Ended(EndedAs::Stopped)),
    ] {
        let f = SessionFacts {
            ended_by_pilot: true,
            lost: true,
            state,
            ..facts()
        };
        assert_eq!(lifecycle(&f), want, "{state:?}");
    }
    // without the pilot's mark the same facts stay lost
    let f = SessionFacts {
        lost: true,
        state: Some(State::NotFound),
        ..facts()
    };
    assert_eq!(lifecycle(&f), Lifecycle::Lost);
}

#[test]
fn live_and_cap_per_lifecycle_and_words() {
    let rows = [
        (Lifecycle::Reserved, true, true),
        (Lifecycle::Running, true, true),
        (Lifecycle::Lost, false, true),
        (Lifecycle::Ended(EndedAs::Stopped), false, false),
        (Lifecycle::Ended(EndedAs::NotFound), false, false),
        (Lifecycle::Released, false, false),
    ];
    for (l, live, counts) in rows {
        assert_eq!((l.live(), l.counts_toward_cap()), (live, counts), "{l:?}");
    }
    let words: Vec<_> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(
        words,
        ["reserved", "running", "lost", "ended", "ended", "released"]
    );
}

#[test]
fn counts_toward_cap_equals_old_live_definition() {
    let all_states = std::iter::once(None).chain(STATES.map(Some));
    for state in all_states {
        for bits in 0u8..16 {
            let f = SessionFacts {
                released: false,
                lost: bits & 1 != 0,
                adopted: bits & 2 != 0,
                ended_by_pilot: bits & 4 != 0,
                has_tool_ref: bits & 8 != 0,
                state,
            };
            // a state without a reference (and no pilot mark) is not an observation
            if f.state.is_some() && !f.has_tool_ref && !f.ended_by_pilot {
                continue;
            }
            let old = state_now(state, Some(1_000), 1_000, A_SESSION_MS).live();
            assert_eq!(lifecycle(&f).counts_toward_cap(), old, "{f:?}");
        }
    }
}

fn item_at(attempt: usize) -> Chantier {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    for _ in 1..attempt {
        c.history.push(Entry {
            kind: "resumed".into(),
            by: "pilot".into(),
            ..Entry::default()
        });
    }
    assert_eq!(c.attempt(), attempt as u32);
    c
}

#[test]
fn session_fenced_rows() {
    let c = item_at(5);
    assert!(!session_fenced(Some(&c), Some(5), false));
    assert!(session_fenced(Some(&c), Some(3), false));
    assert!(session_fenced(Some(&c), None, false));
    assert!(session_fenced(Some(&c), Some(5), true));
    let mut ended = c.clone();
    ended.end = End::Ended;
    assert!(session_fenced(Some(&ended), Some(5), false));
    assert!(!session_fenced(None, Some(5), false));
    assert!(!session_fenced(None, None, true));
}

#[test]
fn observation_since_boundary() {
    // strictly more than 300 000 ms after the base
    assert_eq!(
        observation_since(Some(1_000_000), Some(1_000_000), 1_000_000),
        None
    );
    assert_eq!(
        observation_since(Some(1_000_000), Some(1_000_000), 1_300_000),
        None
    );
    assert_eq!(
        observation_since(Some(1_000_000), Some(1_000_000), 1_300_001),
        Some(1_000_000)
    );
    // no read_at: the earliest running start is the base
    assert_eq!(observation_since(None, Some(1_000_000), 1_300_000), None);
    assert_eq!(
        observation_since(None, Some(1_000_000), 1_300_001),
        Some(1_000_000)
    );
    // no running record: nothing to be unavailable
    assert_eq!(observation_since(Some(0), None, 9_000_000), None);
    assert_eq!(observation_since(None, None, 9_000_000), None);
}

#[test]
fn observation_since_base_is_the_later_of_read_at_and_running_start() {
    let five_days = 5 * 86_400_000;
    let now = 10 * 86_400_000;
    // F-5: a stale read_at does not make a fresh session unavailable
    assert_eq!(
        observation_since(Some(now - five_days), Some(now - 2_000), now),
        None
    );
    assert_eq!(
        observation_since(Some(now - 400_000), Some(now - five_days), now),
        Some(now - 400_000)
    );
    // a base in the future is not unavailable
    assert_eq!(observation_since(Some(now + 1), Some(now + 1), now), None);
}

#[test]
fn verdict_reserved_running_lost_are_kept_ended_released_recoverable() {
    let kept = Verdict::Kept(Reason::SessionLive);
    assert_eq!(session_verdict(Lifecycle::Reserved), kept);
    assert_eq!(session_verdict(Lifecycle::Running), kept);
    assert_eq!(session_verdict(Lifecycle::Lost), kept);
    assert_eq!(
        session_verdict(Lifecycle::Ended(EndedAs::Stopped)),
        Verdict::Recoverable
    );
    assert_eq!(
        session_verdict(Lifecycle::Ended(EndedAs::NotFound)),
        Verdict::Recoverable
    );
    assert_eq!(session_verdict(Lifecycle::Released), Verdict::Recoverable);
}

#[test]
fn not_found_is_final_boundary() {
    let started = 5_000_000;
    assert!(!not_found_is_final(started, started));
    assert!(!not_found_is_final(started, started + 59_999));
    assert!(not_found_is_final(started, started + 60_000));
    assert!(not_found_is_final(started, started + 600_000));
    // a clock before the start is not final
    assert!(!not_found_is_final(started, started - 1));
}

/// The `\allow session_life` lines of `laws/cycle.law` are the moves `lifecycle` permits (TR-05).
// CTDD: TR-05, RG-216-1
#[test]
fn cycle_law_session_moves_equal_lifecycle_table() {
    let law = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../laws/cycle.law"))
        .unwrap();
    let mut from_law: Vec<String> = law
        .lines()
        .filter_map(|l| l.strip_prefix("\\allow session_life "))
        .map(|l| l.replace(" \\becomes ", ">"))
        .collect();
    from_law.sort();
    // One event changes one fact: a reference, an adoption or a loss set, `lost` cleared together with the found reference (F-9),
    // a state observed, a release. `Released` is absorbing.
    let mut from_code: Vec<String> = Vec::new();
    for bits in 0..64u8 {
        for state in [
            None,
            Some(State::Active),
            Some(State::Stopped),
            Some(State::NotFound),
        ] {
            let f = SessionFacts {
                released: bits & 32 != 0,
                lost: bits & 1 != 0,
                adopted: bits & 2 != 0,
                ended_by_pilot: bits & 4 != 0,
                has_tool_ref: bits & 8 != 0,
                state: if bits & 16 != 0 { state } else { None },
            };
            let events = [
                SessionFacts { lost: true, ..f },
                SessionFacts {
                    lost: false,
                    has_tool_ref: true,
                    ..f
                },
                SessionFacts { adopted: true, ..f },
                SessionFacts {
                    has_tool_ref: true,
                    ..f
                },
                SessionFacts {
                    ended_by_pilot: true,
                    ..f
                },
                SessionFacts {
                    state: Some(State::Stopped),
                    ..f
                },
                SessionFacts {
                    state: Some(State::NotFound),
                    ..f
                },
                SessionFacts {
                    released: true,
                    ..f
                },
            ];
            for g in events {
                let (a, b) = (lifecycle(&f).life(), lifecycle(&g).life());
                let step = format!("{a:?}>{b:?}");
                assert!(a == b || from_law.contains(&step), "{f:?} {g:?}: {step}");
                if when("TR-05", case(&(f, g)), a != b) {
                    from_code.push(step);
                }
            }
        }
    }
    from_code.sort();
    from_code.dedup();
    assert_eq!(from_law, from_code);
    assert_eq!(from_law.len(), 11);
}
