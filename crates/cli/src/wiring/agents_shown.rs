//! The asks of the sessions with a verified, pending request (ST-70). Rules and rationale:
//! `docs/decisions/ST-70-session-states.md`.

use std::collections::BTreeMap;

use super::RequestFact;

pub(super) use anvil_agents::shown::{Ask, Shown, shown};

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
