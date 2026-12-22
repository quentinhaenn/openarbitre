//! Requests for clarification and the actions the pilot may take (ST-223 RG-12 to 15). Pure.

use std::collections::BTreeMap;

use crate::carry::Fate;
use crate::review::State;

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

/// RG-13. `revisions`: review revision per live decision; `fates`: what became of the blocks of
/// the report the request names.
pub fn applies(
    _target: &Target,
    _revisions: &BTreeMap<String, String>,
    _fates: &BTreeMap<String, Fate>,
) -> bool {
    todo!("T-3")
}

/// The latest request on `decision` at `review_revision` has an answer that applied.
pub fn answered(
    _decision: &str,
    _review_revision: &str,
    _requests: &[Request],
    _answers: &[Answer],
) -> bool {
    todo!("T-3")
}

/// The requests that still apply and have no answer that applied.
pub fn open<'a>(
    _requests: &'a [Request],
    _answers: &[Answer],
    _applies: impl Fn(&Target) -> bool,
) -> Vec<&'a Request> {
    todo!("T-3")
}

/// RG-14: what to record for `sent`, answered for the pull request `pr`; `None` for an event
/// already recorded, else the refusal id. `sent.applicable` is recomputed.
pub fn answer(
    _requests: &[Request],
    _answers: &[Answer],
    _pr: &str,
    _sent: Answer,
    _applies: impl Fn(&Target) -> bool,
) -> Result<Option<Answer>, &'static str> {
    todo!("T-3")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Accept,
    Reject,
    Ask,
    Acknowledge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub kind: Kind,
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
pub fn allowed_actions(_head: &str, _at: Pointed, _now: &Now) -> Vec<Action> {
    todo!("T-3")
}
