//! Requests for clarification and the actions the pilot may take (ST-223 RG-12 to 15). Pure.

use std::collections::BTreeMap;

use crate::carry::Fate;
use crate::review::{State, Verdict};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Decision {
        decision: String,
        review_revision: String,
    },
    /// Lines of one block of one report.
    Lines {
        report: String,
        block: String,
        fragments: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    pub pr: String,
    pub target: Target,
    pub question: String,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    Text(String),
    /// The answer is a new head.
    Head(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub request: String,
    /// Given by the responder: a repeated one is a no-op.
    pub event: String,
    pub responder: String,
    pub body: Body,
    /// Whether the target still applied when it was written.
    pub applicable: bool,
    pub at: i64,
}

/// RG-13; a block nobody can follow still applies: only the pilot closes its question.
/// `revisions`: review revision per live decision; `fates`: what became of the blocks of the
/// report the request names.
pub fn applies(
    target: &Target,
    revisions: &BTreeMap<String, String>,
    fates: &BTreeMap<String, Fate>,
) -> bool {
    match target {
        Target::Decision {
            decision,
            review_revision,
        } => revisions.get(decision) == Some(review_revision),
        Target::Lines { block, .. } => fates.get(block) != Some(&Fate::Gone),
    }
}

/// The latest request on `decision` at `review_revision` has an answer that applied.
pub fn answered(
    decision: &str,
    review_revision: &str,
    requests: &[Request],
    answers: &[Answer],
) -> bool {
    let on = |r: &&Request| {
        matches!(&r.target, Target::Decision { decision: d, review_revision: v }
            if d == decision && v == review_revision)
    };
    let latest = requests.iter().filter(on).max_by_key(|r| r.at);
    latest.is_some_and(|r| replied(r, answers))
}

fn replied(request: &Request, answers: &[Answer]) -> bool {
    answers
        .iter()
        .any(|a| a.applicable && a.request == request.id)
}

/// The requests that still apply and have no answer that applied.
pub fn open<'a>(
    requests: &'a [Request],
    answers: &[Answer],
    applies: impl Fn(&Target) -> bool,
) -> Vec<&'a Request> {
    let waiting = |r: &&Request| applies(&r.target) && !replied(r, answers);
    requests.iter().filter(waiting).collect()
}

/// RG-14: what to record for `sent`, answered for the pull request `pr`; `None` for an event
/// already recorded, else the refusal id. `sent.applicable` is recomputed.
pub fn answer(
    requests: &[Request],
    answers: &[Answer],
    pr: &str,
    sent: Answer,
    applies: impl Fn(&Target) -> bool,
) -> Result<Option<Answer>, &'static str> {
    let request = requests.iter().find(|r| r.id == sent.request);
    let request = request.ok_or("request_not_found")?;
    if request.pr != pr {
        return Err("request_other_pr");
    }
    let known = |a: &Answer| a.request == sent.request && a.event == sent.event;
    if answers.iter().any(known) {
        return Ok(None);
    }
    Ok(Some(Answer {
        applicable: applies(&request.target),
        ..sent
    }))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    /// `ClarificationRequested` to ask, on a line too.
    pub verdict: Verdict,
    pub reason_required: bool,
    /// What to tell the pilot first, empty when nothing.
    pub note: &'static str,
}

/// Shown with an acknowledgement on a head without analysis (D-10).
pub const NOT_ANALYSED: &str = "clears your rejection; this head is not analysed";

/// What the pilot points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointed<'a> {
    Decision {
        decision: &'a str,
        review_revision: &'a str,
    },
    Block(&'a str),
}

/// The current report, as the actions need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Now {
    pub head: String,
    /// `false` when the current report is `unavailable`: `decisions` and `blocks` are then ignored.
    pub analysed: bool,
    /// Live decisions: review revision and state.
    pub decisions: BTreeMap<String, (String, State)>,
    /// Withdrawn carriers, or every carrier when not analysed: review revision.
    pub owed: BTreeMap<String, String>,
    /// Block states of the report (`explained`, `partial`, `unexplained`, `mechanical`).
    pub blocks: BTreeMap<String, String>,
}

/// RG-15; the writes call it too. Empty when the head or the review revision is not current.
pub fn allowed_actions(head: &str, at: Pointed, now: &Now) -> Vec<Action> {
    use Verdict::{Accepted, Acknowledged, ClarificationRequested, Rejected};
    if head != now.head {
        return vec![];
    }
    let act = |verdict| Action {
        verdict,
        reason_required: verdict == Rejected,
        note: "",
    };
    let (decision, revision) = match at {
        Pointed::Block(block) => {
            let state = now.blocks.get(block).map(String::as_str);
            let asks = now.analysed && matches!(state, Some("unexplained" | "partial"));
            return asks
                .then(|| act(ClarificationRequested))
                .into_iter()
                .collect();
        }
        Pointed::Decision {
            decision,
            review_revision,
        } => (decision, review_revision),
    };
    let owed = now.owed.get(decision).is_some_and(|r| r == revision);
    if !now.analysed {
        let clear = Action {
            verdict: Acknowledged,
            reason_required: true,
            note: NOT_ANALYSED,
        };
        return owed.then_some(clear).into_iter().collect();
    }
    let live = now.decisions.get(decision).filter(|(r, _)| r == revision);
    let verdicts: &[Verdict] = match live.map(|(_, state)| state) {
        Some(State::ToReview | State::Stale | State::ClarificationRequested) => {
            &[Accepted, Rejected, ClarificationRequested]
        }
        Some(State::Accepted) => &[Rejected, ClarificationRequested],
        Some(State::Rejected) => &[Accepted, ClarificationRequested],
        None if owed => &[Acknowledged],
        None => &[],
    };
    // a live decision also listed as withdrawn (RG-26)
    let clear = (live.is_some() && owed).then_some(Acknowledged);
    verdicts.iter().copied().chain(clear).map(act).collect()
}
