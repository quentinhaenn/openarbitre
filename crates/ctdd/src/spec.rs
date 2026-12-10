//! The `.spec` text: build, print, parse (lang 8).
use crate::{
    ast::{Law, Rigor},
    check::Exploration,
    diag::Diagnostic,
    sort::Sorts,
    symbols::Symbols,
};
use alloc::{string::String, vec::Vec};

/// One line of text per entry, as printed after its keyword.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecRule {
    pub id: String,
    pub hash: String,
    pub canonical: String,
    /// `discount percent`
    pub sorts: Vec<String>,
    /// `discount rust:pricing::Quote::discount exact`
    pub resolves: Vec<String>,
    /// `refuse_and_unchanged`
    pub obligation: String,
    pub min_activations: u32,
    /// `out discount = 50%`
    pub examples: Vec<String>,
    pub checks: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Spec {
    pub domain: String,
    /// `\rigor` of the law; decides whether `VACUOUS` blocks (lang 9.2).
    pub rigor: Rigor,
    pub law_hash: String,
    /// Sorted by id.
    pub rules: Vec<SpecRule>,
    /// `(list length, states reached)`.
    pub explored: Vec<(usize, usize)>,
    /// Terminal states: `var=Member` joined by `,` (the armed bytes print their number).
    pub terminals: Vec<String>,
}

pub fn build(_law: &Law, _sorts: &Sorts, _syms: &dyn Symbols, _exp: &Exploration) -> Spec {
    Spec::default()
}

pub fn print(_spec: &Spec) -> String {
    String::new()
}

/// `spec_malformed` with the line of the first line that is not part of the format.
pub fn parse(_text: &str) -> Result<Spec, Diagnostic> {
    Ok(Spec::default())
}
