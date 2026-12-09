//! `impact` (ST-113).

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
    pub fn impact(&self, changed: &[&str]) -> Impact {
        let (known, unknown): (Vec<&str>, Vec<&str>) =
            changed.iter().partition(|c| self.sym(c).is_some());
        let symbols = self.dependents(&known);
        let syms: Vec<_> = symbols.iter().filter_map(|i| self.sym(i)).collect();
        let files: std::collections::BTreeSet<_> = syms.iter().map(|s| s.file.clone()).collect();
        Impact {
            tests: syms
                .iter()
                .filter(|s| s.node.is_test)
                .map(|s| s.id.clone())
                .collect(),
            symbols: symbols.into_iter().collect(),
            files: files.into_iter().collect(),
            unknown: unknown.into_iter().map(str::to_string).collect(),
        }
    }
}
