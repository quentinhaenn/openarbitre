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
    pub fn locate(&self, id: &str) -> Option<Location> {
        let s = self.sym(id)?;
        Some(Location {
            id: s.id.clone(),
            kind: s.node.kind,
            file: s.file.clone(),
            line: s.node.span.start_line,
        })
    }

    /// Ids of the symbols of `file` (path as given to `build`), sorted; empty if the file is unknown.
    pub fn ids_in_file(&self, file: &str) -> Vec<String> {
        let mut ids: Vec<String> = self
            .symbols
            .iter()
            .filter(|s| s.file == file)
            .map(|s| s.id.clone())
            .collect();
        ids.sort();
        ids
    }
}
