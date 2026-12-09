//! `locate` and `ids_in_file` (ST-114): what `code.symbol` and `code.slice --files` need.

use crate::{Kind, Project};

/// Where a symbol lives; `line` is 1-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub id: String,
    pub kind: Kind,
    pub file: String,
    pub line: usize,
}

impl Project {
    /// The location of `id`, if the project knows it.
    pub fn locate(&self, _id: &str) -> Option<Location> {
        todo!("ST-114 T-2")
    }

    /// Ids of the symbols of `file` (path as given to `build`), sorted; empty if the file is unknown.
    pub fn ids_in_file(&self, _file: &str) -> Vec<String> {
        todo!("ST-114 T-3")
    }
}
