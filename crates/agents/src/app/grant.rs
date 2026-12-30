//! Gesture approval at the shown revision (ST-249).
use crate::pilot::{Authorized, CopyState, Shown, Stale};
use crate::pilot::{Facts, Go, grant_checks, grant_copy};
use crate::refusal::{CHANGED, Refusal};
use crate::reply::CopyCheck;
use anvil_core::ActionError;

pub fn for_scope<'a>(scope: &str, seen: Shown<'a>) -> Shown<'a> {
    if scope == "merge" {
        seen
    } else {
        Shown {
            branch: "",
            head: "",
            ..seen
        }
    }
}

pub fn check_target(seen: Shown<'_>, branch: &str, head: &str) -> Result<(), Refusal> {
    if seen.branch != branch {
        return Err(Refusal::new(
            CHANGED,
            "target_branch",
            format!("the pull request merges into {branch}: display it again"),
        ));
    }
    if seen.head != head {
        return Err(Refusal::new(
            CHANGED,
            "head",
            format!("the pull request is at {head}: display it again"),
        ));
    }
    Ok(())
}

pub fn checked_authorization(
    seen: Shown<'_>,
    copy: &CopyState,
    at: i64,
) -> Result<Authorized, Stale> {
    if let Some(stale) = grant_copy(copy, at) {
        return Err(stale);
    }
    Ok(Authorized {
        fingerprint: seen.fingerprint.into(),
        at,
        target_branch: seen.branch.into(),
        head: seen.head.into(),
    })
}

/// One atomic extension update, including any refusal to return after writing.
pub enum Effect {
    Unchanged,
    Granted(Authorized),
    Stale { stale: Stale, revoke: bool },
}

/// The origin-only path must never contact the forge or read a fresh working copy.
pub async fn grant(
    facts: &Facts<'_>,
    seen: Shown<'_>,
    origin: impl Future<Output = CopyCheck>,
    check_merge: impl AsyncFnOnce(Shown<'_>) -> Result<(), ActionError>,
    copy: impl Future<Output = Result<CopyState, ActionError>>,
    now: impl FnOnce() -> i64,
) -> Result<Effect, ActionError> {
    let shown = for_scope(&facts.ext.scope, seen);
    if grant_checks(facts, &shown).map_err(|r| r.to_action_error())? == Go::Unchanged {
        if let CopyCheck::Read(state) = origin.await
            && let Some(stale) = grant_copy(&state, now())
        {
            return Ok(Effect::Stale {
                stale,
                revoke: true,
            });
        }
        return Ok(Effect::Unchanged);
    }
    check_merge(shown).await?;
    let state = copy.await?;
    Ok(match checked_authorization(shown, &state, now()) {
        Ok(a) => Effect::Granted(a),
        Err(stale) => Effect::Stale {
            stale,
            revoke: false,
        },
    })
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
