//! Sort inference (lang 4.3, 4.4): from the tree alone, never declared.
use crate::{ast::Law, diag::Diagnostic};
use alloc::{boxed::Box, collections::BTreeMap, collections::BTreeSet, string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Int,
    Decimal,
    Percent,
    Duration,
    Bool,
    /// The members the law names for the path.
    Enum(BTreeSet<String>),
    Instant,
    List(Box<Sort>),
    Entity,
    Text,
    Numeric,
    /// Two paths tested for equality with nothing else known: one sort, fixed by the code (lang 4.3).
    FromCode,
}

/// Key: a path (`quote.final_price`, a bound variable normalized to `work_item.phases[].state`) or a call (`length(note)`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sorts(pub BTreeMap<String, Sort>);

impl Sorts {
    pub fn get(&self, key: &str) -> Option<&Sort> {
        self.0.get(key)
    }
}

/// Sorts of every term and the diagnostics (`sort_unknown`, `sort_conflict`, `sort_mismatch`, `arithmetic_refused`).
pub fn infer(_law: &Law) -> (Sorts, Vec<Diagnostic>) {
    todo!()
}
