//! The port: how `ctdd` reads code (ST-132 AC-2). The CLI implements it over codegraph.
use crate::{check::Severity, diag::Diagnostic};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymKind {
    Type,
    Enum,
    Field,
    Variant,
    Fn,
    Const,
}

/// `ty` of a field comes from codegraph `Member::ty`. `id` is language-qualified (`rust:pricing::Quote::final_price`); `members`: fields of a type, variants of an enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sym {
    pub id: String,
    pub kind: SymKind,
    /// Type of a field (a primitive name or a type id); empty when the code index does not know it.
    pub ty: String,
    pub members: Vec<String>,
}

/// A test and the law ids of its `// CTDD:` tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedTest {
    pub id: String,
    pub tags: Vec<String>,
}

pub trait Symbols {
    /// Every symbol whose last name segment is exactly `name`.
    fn lookup(&self, name: &str) -> Vec<Sym>;
    /// The symbol `name` of the type or enum `owner` (an id): a field, method or variant.
    fn member(&self, owner: &str, name: &str) -> Vec<Sym>;
    fn tagged_tests(&self) -> Vec<TaggedTest>;
}

/// A diagnostic with its file and severity (the parse diagnostics carry neither).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub severity: Severity,
    pub file: String,
    pub diag: Diagnostic,
}
