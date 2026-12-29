//! Session proof and role standing (ST-249).
use crate::card::{RoleCard, card_of, digest};
use crate::orchestrator::MY_AGENT;
use crate::session::{Identity, identify};

#[derive(Debug, Clone, Copy)]
pub struct Session<'a> {
    pub digest: &'a str,
    pub role: &'a str,
    pub card: &'a str,
    pub orchestrates: &'a str,
    pub released: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Standing {
    Unproven,
    Mismatch(Option<&'static RoleCard>),
    NoCard(String),
    Stale(&'static RoleCard),
    Card(&'static RoleCard),
}

pub fn who(session: Option<Session<'_>>, claimed: Option<&str>) -> Standing {
    let Some(session) = session else {
        return Standing::Unproven;
    };
    match identify(Some(session.digest), claimed) {
        Identity::Verified => match card_of(session.role, session.orchestrates) {
            None => Standing::NoCard(session.role.to_string()),
            Some(k) if session.card == digest(k) => Standing::Card(k),
            Some(k) => Standing::Stale(k),
        },
        Identity::Mismatch => Standing::Mismatch(card_of(session.role, session.orchestrates)),
        Identity::Unstarted => Standing::Unproven,
    }
}

pub fn reads_all(session: Session<'_>) -> bool {
    session.orchestrates == MY_AGENT && !session.released
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{card, orchestrator};

    fn session() -> Session<'static> {
        Session {
            digest: "proof",
            role: "codeur",
            card: "old",
            orchestrates: "",
            released: false,
        }
    }

    #[test]
    fn mismatch_precedes_stale_and_missing_cards() {
        let s = session();
        let k = card::card_of("codeur", "").unwrap();
        assert_eq!(who(None, Some("proof")), Standing::Unproven);
        assert_eq!(who(Some(s), None), Standing::Mismatch(Some(k)));
        assert_eq!(who(Some(s), Some("other")), Standing::Mismatch(Some(k)));
        assert_eq!(who(Some(s), Some("proof")), Standing::Stale(k));
        let current = card::digest(k);
        assert_eq!(
            who(
                Some(Session {
                    card: &current,
                    ..s
                }),
                Some("proof")
            ),
            Standing::Card(k)
        );
        let unknown = Session {
            role: "unknown-role",
            ..s
        };
        assert_eq!(who(Some(unknown), None), Standing::Mismatch(None));
        assert_eq!(
            who(Some(unknown), Some("proof")),
            Standing::NoCard("unknown-role".into())
        );
    }

    #[test]
    fn released_or_project_orchestrator_has_no_global_read() {
        let s = Session {
            orchestrates: orchestrator::MY_AGENT,
            ..session()
        };
        assert!(reads_all(s));
        assert!(!reads_all(Session {
            released: true,
            ..s
        }));
        assert!(!reads_all(Session {
            orchestrates: "project-a",
            ..s
        }));
    }
}
