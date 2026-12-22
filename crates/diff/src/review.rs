//! Verdicts on decisions: review revision, state, what changed (ST-223 RG-1 to 4). Pure.

use std::collections::BTreeMap;

use anvil_core::Value;

use crate::model::Decision;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Accepted,
    Rejected,
    ClarificationRequested,
    Acknowledged,
}

/// What the rules read of one log record; logs are given oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub decision: String,
    pub verdict: Verdict,
    pub review_revision: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    ToReview,
    Accepted,
    Rejected,
    ClarificationRequested,
    /// The last verdict was given on another content.
    Stale,
}

/// The fields the pilot is shown, sources reduced to the text of their quote (RG-1).
pub fn presented(_d: &Decision) -> BTreeMap<String, Value> {
    todo!("T-1")
}

/// RG-1. `evidence` is the evidence revision; when it cannot be computed the caller gives a text
/// proper to the report, so that no verdict outlives it.
pub fn review_revision(_d: &Decision, _evidence: &str) -> String {
    todo!("T-1")
}

/// What is stored with a verdict: `presented`, and each of `revision::parts` as `evidence.<name>`.
pub fn snapshot(_d: &Decision, _parts: Vec<(&'static str, Value)>) -> BTreeMap<String, Value> {
    todo!("T-1")
}

/// RG-2: the state of `decision`, whose review revision is `now`. `answered`: its latest request
/// at this revision has an answer that applies (`request::answered`).
pub fn state(_decision: &str, _now: &str, _log: &[Entry], _answered: bool) -> State {
    todo!("T-1")
}

/// A snapshot field that differs; `None` where one side does not have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub field: String,
    pub was: Option<Value>,
    pub now: Option<Value>,
}

/// RG-3 and 4: the fields that hold, then those that differ, by name.
pub fn compare(
    _was: &BTreeMap<String, Value>,
    _now: &BTreeMap<String, Value>,
) -> (Vec<String>, Vec<Changed>) {
    todo!("T-1")
}
