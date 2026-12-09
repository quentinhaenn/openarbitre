//! Single-fact validation before a write (`kg-model.md` 7). Graph constraints (cycles, functional,
//! one active) are checked by the store inside the write's transaction (ST-121).

use alloc::string::String;

use super::Refusal;
use super::fact::{Fact, NodeFact};
use super::tbox::Rel;

pub const STATEMENT_MAX: usize = 2_000;
pub const NAME_MAX: usize = 64;

/// What validation reads of the facts already stored.
pub trait Facts {
    fn node(&self, id: &str) -> Option<NodeFact>;
    fn has_triple(&self, s: &str, p: Rel, o: &str) -> bool;
    /// An active Concept of `scope` has this name (normal form).
    fn concept_name_active(&self, scope: &super::Scope, name: &str) -> bool;
    /// Active `concerns` triples of node `id`.
    fn concerns_count(&self, id: &str) -> usize;
}

/// Refusal ids, one per rule.
pub mod ids {
    pub const STATEMENT: &str = "kg_statement_invalid";
    pub const NAME: &str = "kg_name_invalid";
    pub const UNKNOWN_END: &str = "kg_unknown_end";
    pub const CLASS: &str = "kg_class_mismatch";
    pub const POLARITY: &str = "kg_polarity";
    pub const VIOLATES_POSITIVE: &str = "kg_violates_positive";
    pub const NO_CONCERNS: &str = "kg_finding_without_concerns";
    pub const CROSS_ENVIRONMENT: &str = "kg_cross_environment";
    pub const CROSS_PROJECT: &str = "kg_cross_project";
    pub const SUPERSEDES_CLASS: &str = "kg_supersedes_class";
    pub const SYMMETRIC_ORDER: &str = "kg_symmetric_order";
    pub const DUPLICATE: &str = "kg_duplicate";
    pub const NO_STORED_END: &str = "kg_no_stored_end";
    pub const CONCEPT_NAME_TAKEN: &str = "kg_concept_name_taken";
}

/// Refuses the first rule `batch` breaks, given the stored `facts`; the batch's own nodes count.
pub fn validate(batch: &[Fact], facts: &dyn Facts) -> Result<(), Refusal> {
    let _ = (batch, facts);
    todo!()
}

#[allow(dead_code)]
fn detail(text: &str) -> String {
    text.into()
}
