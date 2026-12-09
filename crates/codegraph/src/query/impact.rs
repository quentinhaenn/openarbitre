//! `impact` (ST-113 T-4).

use crate::Project;

/// Everything that can break when `changed` changes; the changed symbols themselves are excluded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Impact {
    pub symbols: Vec<String>,
    pub files: Vec<String>,
    pub tests: Vec<String>,
    /// Requested ids the project does not know.
    pub unknown: Vec<String>,
}

impl Project {
    /// Reverse transitive closure over Calls, UsesType and Implements; sorted, cycle-safe.
    pub fn impact(&self, _changed: &[&str]) -> Impact {
        unimplemented!("ST-113 T-4")
    }
}
