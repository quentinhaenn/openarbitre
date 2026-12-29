//! Verdicts on decisions: review revision, state, what changed (ST-223 RG-1 to 4). Pure.

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::Value;

use crate::account::digest;
use crate::compose::by_model;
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
    /// Same clock as `Lineage::at`.
    pub at: i64,
    /// Contents of the blocks it was given on (ST-223 RG-26).
    pub contents: BTreeSet<String>,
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

/// The fields the pilot is shown (RG-1). A quote is its text alone, `claims` what the model says of
/// each source: ids, revisions and places change at each head.
pub fn presented(d: &Decision) -> BTreeMap<String, Value> {
    let stmt = |x: &Stmt| {
        let mut m = BTreeMap::from([("text".into(), s(&x.text)), ("basis".into(), s(&x.basis))]);
        m.extend(quote(x).map(|q| ("quote".into(), s(q))));
        Value::Object(m)
    };
    let claims = d.evidence.iter().filter(|e| by_model(e));
    let claims = claims.map(|e| Value::List(vec![s(&e.role), s(&e.claim)]));
    let rationale = match &d.rationale {
        Rationale::Stmt(x) => stmt(x),
        Rationale::Unknown => s("unknown"),
    };
    [
        ("after", stmt(&d.after)),
        ("alternatives", Value::List(d.alternatives.clone())),
        ("before", stmt(&d.before)),
        ("category", s(&d.category)),
        ("claims", Value::List(claims.collect())),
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
    let on = || log.iter().rev().filter(|e| e.decision == decision);
    let Some(last) = on().next() else {
        return State::ToReview;
    };
    // C-5: an acknowledgement leaves a question open, only an acceptance or an answer closes it
    let closing = [Verdict::Accepted, Verdict::ClarificationRequested];
    let asked = || {
        let e = on().find(|e| e.review_revision == now && closing.contains(&e.verdict));
        e.is_some_and(|e| e.verdict != Verdict::Accepted)
    };
    match last.verdict {
        Verdict::Acknowledged if !answered && asked() => State::ClarificationRequested,
        Verdict::Acknowledged => State::ToReview,
        _ if last.review_revision != now => State::Stale,
        Verdict::Accepted => State::Accepted,
        Verdict::Rejected => State::Rejected,
        Verdict::ClarificationRequested if !answered => State::ClarificationRequested,
        Verdict::ClarificationRequested => State::ToReview,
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

/// Block follow-up for a question (ST-249).
pub fn question_fate(
    report: &str,
    block: &str,
    current: Option<(&str, &BTreeMap<String, String>)>,
    previous_content: Option<&str>,
) -> crate::carry::Fate {
    todo!()
}

pub fn carried_state(state: State, owes: bool) -> State {
    todo!()
}

pub fn verdict_contents<'a>(
    decision: &str,
    verdict: Verdict,
    analysed: bool,
    log: impl IntoIterator<Item = &'a Entry>,
    cited: impl IntoIterator<Item = &'a String>,
) -> BTreeSet<&'a String> {
    todo!()
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    use crate::carry::Fate;

    #[test]
    fn block_in_same_file_keeps_question_open_when_content_changed() {
        let map = BTreeMap::from([("dir#x.rs#2".into(), "new".into())]);
        let now = Some(("new-report", &map));
        let fate = |block, old| question_fate("old-report", block, now, old);
        assert_eq!(fate("dir#x.rs#1", Some("old")), Fate::Unmapped);
        assert_eq!(fate("dir#y.rs#1", Some("old")), Fate::Gone);
        assert_eq!(fate("dir#y.rs#1", Some("new")), Fate::Followed(vec![]));
        assert_eq!(fate("dir#y.rs#1", None), Fate::Unmapped);
        assert_eq!(
            question_fate("new-report", "dir#x.rs#2", now, None),
            Fate::Followed(vec!["dir#x.rs#2".into()])
        );
        assert_eq!(
            question_fate("new-report", "dir#x.rs#2", None, Some("old")),
            Fate::Unmapped
        );
    }

    #[test]
    fn only_a_carried_acceptance_becomes_stale() {
        assert_eq!(carried_state(State::Accepted, true), State::Stale);
        assert_eq!(carried_state(State::Accepted, false), State::Accepted);
        assert_eq!(carried_state(State::Rejected, true), State::Rejected);
    }

    #[test]
    fn acknowledgement_clears_own_rejections_and_unanalysed_citations_only() {
        let entry = |id: &str, verdict, block: &str| Entry {
            decision: id.into(),
            verdict,
            review_revision: "r1".into(),
            at: 1,
            contents: BTreeSet::from([block.into()]),
        };
        let log = [
            entry("d", Verdict::Rejected, "own"),
            entry("d", Verdict::Accepted, "other"),
            entry("x", Verdict::Rejected, "unrelated"),
        ];
        let cited = [String::from("new")];
        let actual = |v, analysed| {
            verdict_contents("d", v, analysed, &log, &cited)
                .into_iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        };
        assert_eq!(actual(Verdict::Acknowledged, true), ["own"]);
        assert_eq!(actual(Verdict::Acknowledged, false), ["new", "own"]);
        assert_eq!(actual(Verdict::Accepted, false), ["new"]);
    }
}
