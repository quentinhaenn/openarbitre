//! Work-item ownership at the post-merge boundary (ST-249 RG-5).

use crate::chantier::{Actor, Applied, Call, Chantier, End, PilotEvent, Step};

/// What a merge did to the work item of its head branch (ST-197 RG-197-13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closed {
    /// No work item matched, or it was already ended.
    Nothing,
    /// The work item (its name) is now `ended`.
    Ended(String),
    /// What was merged is not the validated change: now `outside_cycle`, with its alert.
    Outside(String),
    /// Matched, but a phase is not validated or the review is not proven its own: unchanged.
    NotReady(String),
    /// Matched and ready, but the write failed: unchanged.
    Failed(String),
}

impl Closed {
    /// `close_not_ready` or `close_failed`, the warning the merge output carries.
    pub fn warning(&self) -> Option<&'static str> {
        match self {
            Closed::NotReady(_) => Some("close_not_ready"),
            Closed::Outside(_) => Some("outside_cycle"),
            Closed::Failed(_) => Some("close_failed"),
            Closed::Nothing | Closed::Ended(_) => None,
        }
    }
}

/// The merged review: `target` is where it merged (`<owner>/<repo>#<n>`), its source the branch
/// `head_ref` of that same repository, or of another one (`fork`).
pub struct Merged<'a> {
    pub target: &'a str,
    pub head_ref: &'a str,
    pub fork: bool,
}

pub enum Ownership {
    Skip,
    Elsewhere,
    Candidate(bool),
}

impl Merged<'_> {
    /// Match the last submitter against the source repository and named review (ST-197 Q-1).
    pub fn ownership(
        &self,
        item: &Chantier,
        review: &str,
        session: &str,
        released: bool,
        origin: Option<&str>,
    ) -> Ownership {
        if item.end != End::None || item.last_submitter() != Some(session) {
            return Ownership::Skip;
        }
        let target = self.target.rsplit_once('#').map_or("", |(r, _)| r);
        let here = origin.map(|o| o.eq_ignore_ascii_case(target));
        let named = review.eq_ignore_ascii_case(self.target);
        if here == Some(false) && !named {
            return Ownership::Elsewhere;
        }
        let own = here == Some(true) && (named || item.review.is_empty());
        Ownership::Candidate(own && !self.fork && !released)
    }
}

/// Only one proven candidate of a recorded merge may proceed to the phase gate.
pub fn close_merged<T>(
    recorded: bool,
    mut candidates: Vec<(String, T, bool)>,
    elsewhere: Option<String>,
) -> Result<(String, T), Closed> {
    if !recorded {
        return Err(Closed::Nothing);
    }
    let Some((name, item, proven)) = candidates.pop() else {
        return Err(elsewhere.map_or(Closed::Nothing, Closed::NotReady));
    };
    if !proven || !candidates.is_empty() {
        return Err(Closed::NotReady(name));
    }
    Ok((name, item))
}

pub fn ready<T>(
    candidates: Vec<(String, T, bool)>,
    elsewhere: Option<String>,
    item: impl FnOnce(&T) -> &Chantier,
) -> Result<(String, T), Closed> {
    let (name, st) = close_merged(true, candidates, elsewhere)?;
    if item(&st).gate(&name).is_err() {
        return Err(Closed::NotReady(name));
    }
    Ok((name, st))
}

/// The system's end has neither a revision nor an event key (RG-208-25).
pub fn end_step(
    item: &Chantier,
    name: String,
    bypassed: Option<&str>,
    now: u64,
) -> Result<(Step, Closed), Closed> {
    let end = match bypassed {
        None => End::Ended,
        Some(_) => End::OutsideCycle,
    };
    let call = Call {
        actor: Actor::System,
        rev: 0,
        payload: "",
        lazy_digest: "",
        now,
    };
    let Ok(Applied::Step(step)) = item.apply(&PilotEvent::End { end }, &call) else {
        return Err(Closed::Failed(name));
    };
    let closed = if end == End::Ended {
        Closed::Ended(name)
    } else {
        Closed::Outside(name)
    };
    Ok((because(step, bypassed), closed))
}

/// `step` with `why` on its `cycle_bypassed` entry.
pub fn because(mut step: Step, why: Option<&str>) -> Step {
    let entries = step.next.history.iter_mut();
    let entry = entries.rev().find(|e| e.kind == "cycle_bypassed");
    if let (Some(e), Some(why)) = (entry, why) {
        e.warnings = vec![why.into()];
    }
    step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_only_or_ambiguous_merge_cannot_select_an_owner() {
        let one = ("a".to_string(), 7, true);
        let two = ("b".to_string(), 9, true);
        assert_eq!(
            close_merged(false, vec![one.clone()], None),
            Err(Closed::Nothing)
        );
        assert_eq!(
            close_merged(true, vec![one.clone(), two], None),
            Err(Closed::NotReady("b".into()))
        );
        assert_eq!(close_merged(true, vec![one], None), Ok(("a".into(), 7)));
    }

    #[test]
    fn missing_proof_and_a_branch_namesake_are_not_ready() {
        assert_eq!(
            close_merged(true, vec![("a".into(), 7, false)], None),
            Err(Closed::NotReady("a".into()))
        );
        assert_eq!(
            close_merged::<i32>(true, vec![], Some("other".into())),
            Err(Closed::NotReady("other".into()))
        );
        assert_eq!(
            close_merged::<i32>(true, vec![], None),
            Err(Closed::Nothing)
        );
    }
}
