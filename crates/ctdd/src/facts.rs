//! Facts of a law for `law.status` v2 and `law.check` (RG-209-20..30): projections over the existing passes.
use crate::{
    ast::{Law, Rule},
    check::Exploration,
    diag::{Diagnostic, Pos, Range},
    examples::{Example, of_rule},
    resolve::{Status, resolve},
    sort::Sorts,
    spec::{Spec, build},
    symbols::Symbols,
};
use alloc::{string::String, vec, vec::Vec};

/// Exactly one of the two per domain (RG-209-20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Explored {
    Explored {
        states: u64,
        bound: u32,
    },
    /// `parse_error`, `no_state_rules`, `no_initial` or `state_space_too_large`.
    Not(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolves {
    pub term: String,
    pub ids: Vec<String>,
    /// `exact`, `ambiguous` or `missing`.
    pub status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleFacts {
    pub id: String,
    pub hash: String,
    pub range: Option<Range>,
    pub resolves: Vec<Resolves>,
    pub checks: Vec<String>,
    pub examples: Vec<Example>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftResult {
    pub diagnostics: Vec<Diagnostic>,
    pub law_hash: String,
    /// `""` when the draft does not parse.
    pub spec_hash: String,
    pub explored: Explored,
    pub rules: Vec<RuleFacts>,
}

/// `None` law: the text did not parse (RG-209-20).
pub fn explored(law: Option<&Law>, exp: Option<&Exploration>) -> Explored {
    let (Some(_), Some(exp)) = (law, exp) else {
        return Explored::Not("parse_error");
    };
    let found = |code| exp.findings.iter().any(|f| f.code == code);
    if found("state_space_too_large") {
        Explored::Not("state_space_too_large")
    } else if found("not_explored") {
        Explored::Not("no_initial")
    } else if exp.reached.is_empty() {
        Explored::Not("no_state_rules")
    } else {
        Explored::Explored {
            states: exp.reached.iter().map(|&n| n as u64).sum(),
            bound: u32::try_from(exp.reached.len() - 1).unwrap_or(u32::MAX),
        }
    }
}

/// One entry per rule of the law as compiled now in memory, in id order; never read from the committed `.spec` (RG-209-22, -23).
pub fn rule_facts(
    law: &Law,
    sorts: &Sorts,
    syms: &dyn Symbols,
    exp: &Exploration,
) -> Vec<RuleFacts> {
    facts_of(law, sorts, syms, &build(law, sorts, syms, exp))
}

fn facts_of(law: &Law, sorts: &Sorts, syms: &dyn Symbols, spec: &Spec) -> Vec<RuleFacts> {
    // Same stable order as `spec.rules`.
    let mut rules: Vec<&Rule> = law.rules.iter().collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    rules
        .into_iter()
        .zip(&spec.rules)
        .map(|(rule, compiled)| {
            let one = Law {
                rules: vec![rule.clone()],
                ..law.clone()
            };
            let resolves = resolve(&one, sorts, syms, true)
                .resolutions
                .into_iter()
                .map(|r| Resolves {
                    term: r.term,
                    ids: r.ids,
                    status: match r.status {
                        Status::Exact => "exact",
                        Status::Ambiguous => "ambiguous",
                        Status::Missing => "missing",
                    },
                })
                .collect();
            RuleFacts {
                id: compiled.id.clone(),
                hash: compiled.hash.clone(),
                // ponytail: the tree keeps no keyword column; an indented keyword reads col 1 until `Rule` carries it.
                range: Some(Range {
                    start: Pos {
                        line: rule.line,
                        col: 1,
                    },
                    end: Pos {
                        line: rule.end.0,
                        col: rule.end.1,
                    },
                }),
                resolves,
                checks: compiled.checks.clone(),
                examples: of_rule(rule),
            }
        })
        .collect()
}

/// Compiles `text` as `laws/<domain>.law` against `syms`; `others` are `(domain, law text)` of the other laws; `spec_drift` is not raised.
pub fn draft(
    domain: &str,
    text: &str,
    syms: &dyn Symbols,
    others: &[(String, String)],
) -> DraftResult {
    let _ = (domain, text, syms, others);
    todo!("ST-209 T-11: RG-209-25, RG-209-26")
}
