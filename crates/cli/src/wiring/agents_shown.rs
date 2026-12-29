//! The word a session shows in the list (ST-70): derived from its state, its asks and its last
//! sign, never stored. Rules and rationale: `docs/decisions/ST-70-session-states.md`.

use std::collections::BTreeMap;

use anvil_agents::session::State;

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
    use super::*;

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
}
