//! `map` and `symbol` (ST-113 T-2).

use crate::Project;

impl Project {
    /// Files whose path starts with `prefix`, sorted by path, each with its `pub` skeletons (no impl, module, test):
    /// `"<path>\n  <skeleton>\n..."`. Skeletons are one line, body dropped.
    pub fn map(&self, _prefix: &str) -> String {
        unimplemented!("ST-113 T-2")
    }

    /// Ids by the symbol's own name (last path segment), case-insensitive: exact, then prefix, then substring;
    /// ties by id; at most 20.
    pub fn symbol(&self, _query: &str) -> Vec<String> {
        unimplemented!("ST-113 T-2")
    }
}
