//! Refusal ids to plain sentences (ST-36 T-3; RG-ST36-2.3). The id is never the only text.

/// "Refused: ..." for a refusal id; an unknown id prints the server's message verbatim.
pub fn sentence(_id: &str, _message: &str) -> String {
    todo!("T-3 RG-ST36-2.3, INV-ST36-3")
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDS: [&str; 19] = [
        "presence_required",
        "proof_required",
        "proof_invalid",
        "proof_expired",
        "confirmation_required",
        "production_too_recent",
        "nothing_to_name",
        "object_changed",
        "not_verifiable",
        "gesture_changed",
        "gesture_not_playable",
        "gesture_revision_stale",
        "gesture_executing",
        "gesture_not_authorizable",
        "gesture_note_invalid",
        "last_authenticator",
        "lock_unreadable",
        "settings_invalid",
        "storage_unavailable",
    ];

    #[test]
    fn every_known_id_has_a_sentence_that_starts_with_refused_and_is_not_the_id() {
        for id in IDS {
            let s = sentence(id, "detail");
            assert!(s.starts_with("Refused: "), "{id}: {s}");
            assert!(!s.contains('_'), "{id}: {s}");
        }
    }

    #[test]
    fn detail_ids_carry_the_servers_message() {
        assert_eq!(
            sentence("production_too_recent", "20 s left"),
            "Refused: this production change is too recent; wait. 20 s left"
        );
        assert!(sentence("gesture_not_playable", "blocked by a").ends_with("blocked by a"));
        assert_eq!(
            sentence("presence_required", "x"),
            "Refused: open the presence window first (Touch ID)."
        );
    }

    #[test]
    fn an_unknown_id_prints_the_message_verbatim() {
        assert_eq!(
            sentence("brand_new", "the new thing"),
            "Refused: the new thing"
        );
    }
}
