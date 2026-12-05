//! Refusal ids to plain sentences (ST-36 T-3; RG-ST36-2.3). The id is never the only text.

/// "Refused: ..." for a refusal id; an unknown id prints the server's message verbatim.
pub fn sentence(id: &str, message: &str) -> String {
    {
        let (lead, detail) = match id {
            "presence_required" => ("open the presence window first (Touch ID).", false),
            "proof_required" => ("this target is critical; confirm with Touch ID.", false),
            "proof_invalid" => (
                "the proof was not accepted; try again from http://localhost.",
                false,
            ),
            "proof_expired" => ("the proof took too long; try again.", false),
            "confirmation_required" => {
                ("type the name of the production target to confirm.", false)
            }
            "production_too_recent" => ("this production change is too recent; wait.", true),
            "nothing_to_name" => (
                "nothing names this production change, so it cannot be confirmed.",
                false,
            ),
            "object_changed" => ("the review changed since you looked; read it again.", true),
            "not_verifiable" => ("the review cannot be checked now.", true),
            "gesture_changed" => ("the agent changed this gesture; read it again.", false),
            "gesture_not_playable" => ("this gesture is blocked.", true),
            "gesture_revision_stale" => ("the working copy moved.", true),
            "gesture_executing" => ("this gesture is running.", false),
            "gesture_not_authorizable" => ("this gesture cannot be authorized.", true),
            "gesture_note_invalid" => (
                "the note must be one line of 200 characters at most.",
                false,
            ),
            "last_authenticator" => ("the last authenticator cannot be removed.", false),
            "lock_unreadable" => ("the screen lock cannot be read on this machine.", false),
            "settings_invalid" => ("that setting is not valid.", true),
            "storage_unavailable" => ("the store could not be read.", true),
            _ => return format!("Refused: {message}"),
        };
        if detail && !message.is_empty() {
            format!("Refused: {lead} {message}")
        } else {
            format!("Refused: {lead}")
        }
    }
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
