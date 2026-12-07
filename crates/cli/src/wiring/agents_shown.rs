//! The word a session shows in the list (ST-70): derived from its state, its asks and its last
//! sign, never stored. Rules and rationale: `docs/decisions/ST-70-session-states.md`.

use std::collections::BTreeMap;

use arbitre_agents::session::State;

use super::RequestFact;

/// Silence threshold: 30 minutes, in ms.
pub(super) const SILENT_MS: u64 = 1_800_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    Working,
    WaitingPermission,
    WaitingAnswer,
    Silent,
    Idle,
    Finished,
    NotFound,
    Unknown,
}

impl Shown {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::WaitingPermission => "waiting_permission",
            Self::WaitingAnswer => "waiting_answer",
            Self::Silent => "silent",
            Self::Idle => "idle",
            Self::Finished => "finished",
            Self::NotFound => "not_found",
            Self::Unknown => "unknown",
        }
    }
}

/// What a session's pending request asks of the pilot; `Answer` outranks `Permission`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Ask {
    Permission,
    Answer,
}

/// RG-ST70-1.1: first match wins; `age_ms` = now minus the last sign, `None` when unreadable.
pub(super) fn shown(state: State, ask: Option<Ask>, age_ms: Option<u64>) -> Shown {
    match (state, ask) {
        (State::Stopped, _) => Shown::Finished,
        (State::NotFound, _) => Shown::NotFound,
        (State::Unknown, _) => Shown::Unknown,
        (State::WaitingPermission, _) | (_, Some(Ask::Permission)) => Shown::WaitingPermission,
        (_, Some(Ask::Answer)) => Shown::WaitingAnswer,
        (State::Active, None) if age_ms.is_some_and(|a| a > SILENT_MS) => Shown::Silent,
        (State::Active, None) => Shown::Working,
        (State::Inactive, None) => Shown::Idle,
    }
}

/// RG-ST70-2.1: the ask of each session that has a verified, pending request.
pub(super) fn asks(facts: &[RequestFact]) -> BTreeMap<String, Ask> {
    let mut out = BTreeMap::new();
    for f in facts
        .iter()
        .filter(|f| f.verified && !f.authorized && !f.session.is_empty())
    {
        let ask = match f.form.as_str() {
            "decision" | "by_hand" => Ask::Answer,
            "authorize" => Ask::Permission,
            _ => continue,
        };
        let e = out.entry(f.session.clone()).or_insert(ask);
        *e = (*e).max(ask);
    }
    out
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const ALL: [State; 6] = [
        State::Active,
        State::WaitingPermission,
        State::Inactive,
        State::Stopped,
        State::NotFound,
        State::Unknown,
    ];

    #[test]
    fn each_row_gives_its_word() {
        use Ask::*;
        let cases = [
            (State::Stopped, None, None, "finished"),
            (State::NotFound, None, None, "not_found"),
            (State::Unknown, None, None, "unknown"),
            (State::WaitingPermission, None, None, "waiting_permission"),
            (State::Active, Some(Answer), None, "waiting_answer"),
            (
                State::Inactive,
                Some(Permission),
                None,
                "waiting_permission",
            ),
            (State::Active, None, Some(1_800_001), "silent"),
            (State::Active, None, Some(0), "working"),
            (State::Inactive, None, Some(99_999), "idle"),
        ];
        for (state, ask, age, word) in cases {
            assert_eq!(shown(state, ask, age).as_str(), word, "{state:?} {ask:?}");
        }
    }

    #[test]
    fn silence_is_strictly_after_thirty_minutes_and_needs_a_sign() {
        let w = |age| shown(State::Active, None, age).as_str();
        assert_eq!(w(Some(1_800_000)), "working");
        assert_eq!(w(Some(1_800_001)), "silent");
        assert_eq!(w(None), "working");
    }

    #[test]
    fn the_tool_prompt_comes_before_an_ask_and_an_answer_before_a_permission() {
        let w = |s, a| shown(s, a, None).as_str();
        assert_eq!(
            w(State::WaitingPermission, Some(Ask::Answer)),
            "waiting_permission"
        );
        assert_eq!(w(State::Active, Some(Ask::Answer)), "waiting_answer");
    }

    #[test]
    fn an_ended_session_shows_no_wait_even_with_an_ask() {
        for (state, word) in [
            (State::Stopped, "finished"),
            (State::NotFound, "not_found"),
            (State::Unknown, "unknown"),
        ] {
            for ask in [None, Some(Ask::Answer), Some(Ask::Permission)] {
                assert_eq!(shown(state, ask, Some(9_999_999)).as_str(), word);
            }
        }
    }

    fn fact(session: &str, form: &str, verified: bool, authorized: bool) -> RequestFact {
        RequestFact {
            id: "g".into(),
            verified,
            session: session.into(),
            repo: String::new(),
            critical: false,
            form: form.into(),
            authorized,
        }
    }

    #[test]
    fn asks_by_form_and_only_when_verified_pending_and_named() {
        let facts = [
            fact("a", "decision", true, false),
            fact("b", "authorize", true, false),
            fact("c", "by_hand", true, false),
            fact("d", "decision", false, false),
            fact("e", "authorize", true, true),
            fact("", "decision", true, false),
            fact("f", "other", true, false),
        ];
        let got: Vec<_> = asks(&facts).into_iter().collect();
        let want = [
            ("a", Ask::Answer),
            ("b", Ask::Permission),
            ("c", Ask::Answer),
        ];
        assert_eq!(got, want.map(|(s, a)| (s.to_string(), a)));
    }

    #[test]
    fn two_asks_of_one_session_give_the_answer_whatever_the_order() {
        for facts in [
            [
                fact("a", "authorize", true, false),
                fact("a", "decision", true, false),
            ],
            [
                fact("a", "decision", true, false),
                fact("a", "authorize", true, false),
            ],
        ] {
            assert_eq!(asks(&facts)["a"], Ask::Answer);
        }
    }

    proptest! {
        #[test]
        fn the_word_is_a_pure_function_in_the_closed_list(
            i in 0usize..6,
            ask in proptest::option::of(any::<bool>()),
            age in proptest::option::of(0u64..4_000_000),
        ) {
            let ask = ask.map(|a| if a { Ask::Answer } else { Ask::Permission });
            let w = shown(ALL[i], ask, age);
            prop_assert_eq!(w, shown(ALL[i], ask, age));
            let silent = w == Shown::Silent;
            let expect = ALL[i] == State::Active && ask.is_none() && age.is_some_and(|a| a > SILENT_MS);
            prop_assert_eq!(silent, expect);
        }
    }
}
