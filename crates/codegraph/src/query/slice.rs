//! `slice` (ST-113 T-3).

use crate::Project;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    Unknown(String),
}

/// `notes` and `rules` stay empty until chantiers 3 and 4.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slice {
    /// Source text of the targets (read through `read`), joined by `\n`, cut to `max_bytes`.
    pub body: String,
    /// Used types, then called functions, of the targets (depth 1): their `signature_skeleton`.
    pub skeletons: Vec<String>,
    /// Direct callers (ids, sorted).
    pub callers: Vec<String>,
    /// Test symbols in the reverse closure of the targets (ids, sorted).
    pub tests: Vec<String>,
    pub notes: Vec<String>,
    pub rules: Vec<String>,
    pub truncated: bool,
}

impl Project {
    /// `read(path)` gives a file's text. `depth` 0: no skeletons; 1: depth-1 neighbours.
    pub fn slice(
        &self,
        _targets: &[&str],
        _depth: usize,
        _max_bytes: usize,
        _read: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Slice, QueryError> {
        unimplemented!("ST-113 T-3")
    }
}
