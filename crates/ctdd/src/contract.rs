//! The compiled contract of a branch (ST-163, lang 10): rules whose hash changed.
use crate::{
    lock::Sealed,
    spec::{Spec, SpecRule},
};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Added,
    Changed,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleChange {
    pub id: String,
    pub change: Change,
    /// Resolved symbol ids, in `\resolve` order.
    pub symbols: Vec<String>,
    pub checks: Vec<String>,
}

/// Sorted by rule id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contract {
    pub rules: Vec<RuleChange>,
}

fn change_of(r: &SpecRule, change: Change) -> RuleChange {
    RuleChange {
        id: r.id.clone(),
        change,
        // a resolve line is `name symbol rigor`
        symbols: r
            .resolves
            .iter()
            .filter_map(|l| l.split_whitespace().nth(1))
            .map(String::from)
            .collect(),
        checks: r.checks.clone(),
    }
}

pub fn compile_contract(base: &Spec, head: &Spec) -> Contract {
    let mut rules: Vec<RuleChange> = Vec::new();
    for h in &head.rules {
        match base.rules.iter().find(|b| b.id == h.id) {
            None => rules.push(change_of(h, Change::Added)),
            Some(b) if b.hash != h.hash => rules.push(change_of(h, Change::Changed)),
            Some(_) => {}
        }
    }
    for b in &base.rules {
        if !head.rules.iter().any(|h| h.id == b.id) {
            rules.push(change_of(b, Change::Removed));
        }
    }
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    Contract { rules }
}

/// Changed rules none of whose checks changed body hash and that gained no check; sorted.
pub fn untested(c: &Contract, base_checks: &[Sealed], head_checks: &[Sealed]) -> Vec<String> {
    let moved = |check: &String| {
        let now = head_checks.iter().find(|h| &h.symbol == check);
        let before = base_checks.iter().find(|b| &b.symbol == check);
        matches!(now, Some(n) if before.is_none_or(|b| b.body_hash != n.body_hash))
    };
    let mut out: Vec<String> = c
        .rules
        .iter()
        .filter(|r| r.change == Change::Changed && !r.checks.iter().any(moved))
        .map(|r| r.id.clone())
        .collect();
    out.sort();
    out
}
