//! Verdicts on decisions: review revision, state, what changed (ST-223 RG-1 to 4). Pure.

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::Value;

use crate::account::digest;
use crate::model::{Decision, Rationale, Stmt};
use crate::revision::{quote, s};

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
pub fn presented(d: &Decision) -> BTreeMap<String, Value> {
    let stmt = |x: &Stmt| {
        let mut m = BTreeMap::from([("text".into(), s(&x.text)), ("basis".into(), s(&x.basis))]);
        m.extend(quote(x).map(|q| ("quote".into(), s(q))));
        Value::Object(m)
    };
    let rationale = match &d.rationale {
        Rationale::Stmt(x) => stmt(x),
        Rationale::Unknown => s("unknown"),
    };
    [
        ("after", stmt(&d.after)),
        ("alternatives", Value::List(d.alternatives.clone())),
        ("before", stmt(&d.before)),
        ("category", s(&d.category)),
        ("importance", s(&d.importance)),
        (
            "questions",
            Value::List(d.questions.iter().map(|q| s(q)).collect()),
        ),
        ("rationale", rationale),
        ("risks", Value::List(d.risks.iter().map(stmt).collect())),
    ]
    .map(|(k, v)| (k.to_string(), v))
    .into()
}

/// RG-1. `evidence` is the evidence revision; when it cannot be computed the caller gives a text
/// proper to the report, so that no verdict outlives it.
pub fn review_revision(d: &Decision, evidence: &str) -> String {
    digest(Value::List(vec![s(evidence), Value::Object(presented(d))]))
}

/// What is stored with a verdict: `presented`, and each of `revision::parts` as `evidence.<name>`.
pub fn snapshot(d: &Decision, parts: Vec<(&'static str, Value)>) -> BTreeMap<String, Value> {
    let mut out = presented(d);
    out.extend(parts.into_iter().map(|(k, v)| (format!("evidence.{k}"), v)));
    out
}

/// RG-2: the state of `decision`, whose review revision is `now`. `answered`: its latest request
/// at this revision has an answer that applies (`request::answered`).
pub fn state(decision: &str, now: &str, log: &[Entry], answered: bool) -> State {
    let Some(last) = log.iter().rev().find(|e| e.decision == decision) else {
        return State::ToReview;
    };
    if last.review_revision != now {
        return State::Stale;
    }
    match last.verdict {
        Verdict::Accepted => State::Accepted,
        Verdict::Rejected => State::Rejected,
        Verdict::ClarificationRequested if !answered => State::ClarificationRequested,
        Verdict::ClarificationRequested | Verdict::Acknowledged => State::ToReview,
    }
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
    was: &BTreeMap<String, Value>,
    now: &BTreeMap<String, Value>,
) -> (Vec<String>, Vec<Changed>) {
    let (mut held, mut changed) = (Vec::new(), Vec::new());
    for field in was.keys().chain(now.keys()).collect::<BTreeSet<_>>() {
        let (a, b) = (was.get(field), now.get(field));
        if a == b {
            held.push(field.clone());
        } else {
            changed.push(Changed {
                field: field.clone(),
                was: a.cloned(),
                now: b.cloned(),
            });
        }
    }
    (held, changed)
}
