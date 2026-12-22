//! Facts of a law for `law.status` v2 and `law.check` (RG-209-20..30): projections over the existing passes.
use crate::{
    ast::Law,
    check::Exploration,
    diag::{Diagnostic, Range},
    examples::Example,
    sort::Sorts,
    symbols::Symbols,
};
use alloc::{string::String, vec::Vec};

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

/// `None` law: the text did not parse.
pub fn explored(law: Option<&Law>, exp: Option<&Exploration>) -> Explored {
    let _ = (law, exp);
    todo!("ST-209 T-10: RG-209-20")
}

/// One entry per rule of the law as compiled now in memory, in id order; never read from the committed `.spec`.
pub fn rule_facts(
    law: &Law,
    sorts: &Sorts,
    syms: &dyn Symbols,
    exp: &Exploration,
) -> Vec<RuleFacts> {
    let _ = (law, sorts, syms, exp);
    todo!("ST-209 T-10: RG-209-22, RG-209-23")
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
