//! Name resolution against code, by case conversion only (lang 7.1, L-17, L-19).
use crate::{
    ast::Law,
    sort::Sorts,
    symbols::{Report, Sym, Symbols},
};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Exact,
    Ambiguous,
    Missing,
}

/// `term` as the law writes it (`quote`, `quote.final_price`, `Employee`, `price`); `ids` sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub term: String,
    pub status: Status,
    pub ids: Vec<String>,
    pub sym: Option<Sym>,
}

/// Reports: `missing`, `ambiguous`, `enum_mismatch`, `sort_mismatch`; `missing` is a warning when `code_written` is false.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub resolutions: Vec<Resolution>,
    pub reports: Vec<Report>,
}

pub fn resolve(_law: &Law, _sorts: &Sorts, _syms: &dyn Symbols, _code_written: bool) -> Resolved {
    Resolved {
        resolutions: Vec::new(),
        reports: Vec::new(),
    }
}
