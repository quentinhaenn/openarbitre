//! Builders shared by the ST-223 rule tests.
#![allow(dead_code)]

use std::collections::BTreeMap;

use anvil_core::Value;
use anvil_diff::carry::Fate;
use anvil_diff::lineage::Lineage;
use anvil_diff::model::{Decision, Impact, Rationale, Review, Stmt};
use anvil_diff::review::{Entry, Verdict};

pub fn s(x: &str) -> Value {
    Value::Str(x.into())
}

pub fn strings(x: &[&str]) -> Vec<String> {
    x.iter().map(|x| x.to_string()).collect()
}

pub fn stmt(text: &str, basis: &str) -> Stmt {
    Stmt {
        text: text.into(),
        basis: basis.into(),
        source: None,
        support: vec![],
    }
}

pub fn decision(id: &str, fragments: &[&str]) -> Decision {
    Decision {
        id: id.into(),
        evidence_revision: None,
        review_revision: None,
        category: "behaviour".into(),
        importance: "normal".into(),
        before: stmt("before", "observed"),
        after: stmt("after", "observed"),
        rationale: Rationale::Unknown,
        alternatives: vec![],
        risks: vec![],
        questions: vec![],
        symbols: vec![],
        users: None,
        fragments: strings(fragments),
        observations: vec![],
        evidence: vec![],
        guarantees: vec![],
        impact: Impact {
            callers: vec![],
            tests: vec![],
        },
        review: Review {
            state: "to_review".into(),
            rest: BTreeMap::new(),
        },
    }
}

pub fn entry(decision: &str, verdict: Verdict, revision: &str) -> Entry {
    Entry {
        decision: decision.into(),
        verdict,
        review_revision: revision.into(),
        contents: Default::default(),
        at: 10,
    }
}

/// Written between the first and the second verdict of a `log`.
pub fn lineage(decision: &str, successors: &[&str], blocks: &[(&str, Fate)]) -> Lineage {
    Lineage {
        decision: decision.into(),
        at: 15,
        review_revision: "r-gone".into(),
        successors: strings(successors),
        blocks: blocks
            .iter()
            .map(|(b, f)| (b.to_string(), f.clone()))
            .collect(),
    }
}

pub fn followed(to: &[&str]) -> Fate {
    Fate::Followed(strings(to))
}
