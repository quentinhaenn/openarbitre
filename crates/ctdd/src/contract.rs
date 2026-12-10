//! The compiled contract of a branch (ST-163, lang 10): rules whose hash changed.
use crate::{lock::Sealed, spec::Spec};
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

pub fn compile_contract(_base: &Spec, _head: &Spec) -> Contract {
    todo!()
}

/// Changed rules none of whose checks changed body hash and that gained no check; sorted.
pub fn untested(_c: &Contract, _base_checks: &[Sealed], _head_checks: &[Sealed]) -> Vec<String> {
    todo!()
}
