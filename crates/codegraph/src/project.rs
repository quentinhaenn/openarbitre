//! Project graph (ST-113 T-1): per-file indexes resolved into one graph. Skeleton: the coder replaces the body.

use crate::{EdgeKind, FileIndex};

/// How an edge target was found. `Exact`: module structure, explicit types, `use`, qualified paths.
/// `Heuristic`: method name plus arity, one candidate. `Ambiguous`: several candidates (listed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Exact,
    Heuristic,
    Ambiguous,
}

impl Resolution {
    /// The literal wire form: `"exact"`, `"heuristic"`, `"ambiguous"`.
    pub fn as_str(self) -> &'static str {
        unimplemented!("ST-113 T-1")
    }
}

/// A resolved edge. `to` is a project `symbol_id`, `ext:<path as written>` when it leaves the project,
/// or `.name` for an ambiguous method call (then `candidates` lists the ids, sorted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub resolution: Resolution,
    pub candidates: Vec<String>,
}

/// The resolved project. Ids: `rust:<crate>::<module path>::<local symbol_id>`.
#[derive(Debug)]
pub struct Project(());

impl Project {
    /// `files`: (path, index). `crates`: (crate name, directory prefix of its files); longest prefix wins.
    /// Module path = path under the prefix, `src/` and `.rs` dropped, `lib`/`main`/`mod` = their directory.
    pub fn build(_files: Vec<(String, FileIndex)>, _crates: &[(&str, &str)]) -> Project {
        unimplemented!("ST-113 T-1")
    }

    /// Every symbol id, sorted.
    pub fn ids(&self) -> Vec<String> {
        unimplemented!("ST-113 T-1")
    }

    /// Every resolved edge.
    pub fn edges(&self) -> &[Edge] {
        unimplemented!("ST-113 T-1")
    }
}
