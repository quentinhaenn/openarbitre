//! Gesture approval at the shown revision (ST-249).
use crate::pilot::{Authorized, CopyState, Shown, Stale};
use crate::refusal::Refusal;

pub fn for_scope<'a>(scope: &str, seen: Shown<'a>) -> Shown<'a> {
    todo!()
}

pub fn check_target(seen: Shown<'_>, branch: &str, head: &str) -> Result<(), Refusal> {
    todo!()
}

pub fn checked_authorization(
    seen: Shown<'_>,
    copy: &CopyState,
    at: i64,
) -> Result<Authorized, Stale> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refusal::CHANGED;

    const SEEN: Shown<'static> = Shown {
        fingerprint: "token",
        branch: "main",
        head: "abc",
    };

    #[test]
    fn retargeting_precedes_head_drift() {
        let refusal = check_target(SEEN, "release", "def").unwrap_err();
        assert_eq!(
            (refusal.id, refusal.field.as_str()),
            (CHANGED, "target_branch")
        );
        assert_eq!(check_target(SEEN, "main", "def").unwrap_err().field, "head");
        assert_eq!(check_target(SEEN, "main", "abc"), Ok(()));
    }

    #[test]
    fn stale_copy_cannot_get_an_approval_and_only_merges_pin_a_destination() {
        let merge = for_scope("merge", SEEN);
        assert_eq!(
            checked_authorization(merge, &CopyState::OriginChanged, 53),
            Err(Stale {
                reason: "origin_changed".into(),
                seen_head: String::new(),
                at: 53
            })
        );
        let approved = checked_authorization(merge, &CopyState::Conforming, 55).unwrap();
        assert_eq!(
            approved,
            Authorized {
                fingerprint: "token".into(),
                target_branch: "main".into(),
                head: "abc".into(),
                at: 55
            }
        );
        let draft = for_scope("draft", SEEN);
        assert_eq!(
            (draft.fingerprint, draft.branch, draft.head),
            ("token", "", "")
        );
    }
}
