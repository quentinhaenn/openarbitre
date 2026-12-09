//! Port of the knowledge-graph adjacency index (`.ctdd/cadre/kg-model/kg-traversal.md` 2, 7):
//! the store keeps it in each write's transaction and checks the declared constraints there.
//! The store reads only this declaration; the model's TBox lives in `arbitre-memory`.

use alloc::string::String;
use alloc::vec::Vec;

use crate::store::StoreError;

/// Categories (module `arbitre`) and field names the index reads; values are canonical JSON.
pub mod kg {
    pub const NODE: &str = "kg-node";
    pub const TRIPLE: &str = "kg-triple";
    pub const TRACE: &str = "kg-trace";
    /// Node: class name (string), scope (`[environment]` or `[environment, project]`).
    pub const CLASS: &str = "class";
    pub const SCOPE: &str = "scope";
    /// Triple: subject, relation, object (strings), scope of each stored end.
    pub const S: &str = "s";
    pub const P: &str = "p";
    pub const O: &str = "o";
    pub const SCOPE_S: &str = "scope_s";
    pub const SCOPE_O: &str = "scope_o";
    /// Trace: the node (string), withdrawn (bool); the latest trace of a node decides.
    pub const NODE_OF: &str = "node";
    pub const WITHDRAWN: &str = "withdrawn";
    /// Versioning relation: its rows are keyed by the real ends, every other relation's under heads.
    pub const SUPERSEDES: &str = "supersedes";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    /// The bucket's node is the subject.
    Out,
    /// The bucket's node is the object.
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConstraintKind {
    Acyclic,
    Functional,
    InverseFunctional,
    /// At most one present triple of the relation into one object.
    OneActiveIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constraint {
    pub rel: &'static str,
    pub kind: ConstraintKind,
}

/// Constraints the store checks in the write's transaction (`kg-model.md` INV-KG-8, 13; 3.3).
pub const CONSTRAINTS: [Constraint; 6] = [
    Constraint {
        rel: "derives_from",
        kind: ConstraintKind::Acyclic,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::Acyclic,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::Functional,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::InverseFunctional,
    },
    Constraint {
        rel: "answers",
        kind: ConstraintKind::OneActiveIn,
    },
    Constraint {
        rel: "defines",
        kind: ConstraintKind::OneActiveIn,
    },
];

/// The rows of one node, scope of the other end, relation, direction and class of the other end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bucket<'a> {
    /// The node we stand on: a stored id (the head of its chain) or a referenced id.
    pub node: &'a str,
    /// `scope_key` of the other end (a referenced end has the environment of the triple's stored end).
    pub scope: &'a str,
    pub rel: &'a str,
    pub dir: Dir,
    /// Class name of the other end (`ref_class` for a referenced end).
    pub class: &'a str,
}

/// One row of a bucket, in bucket order: newest triple first (`at` descending), then `other`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub other: String,
    /// HLC `(l, c)` of the triple record's first write.
    pub at: (u64, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeInfo {
    pub class: String,
    pub scope: String,
    /// Active head of its `supersedes` chain (itself when none supersedes it).
    pub head: String,
    /// Latest trace is a withdrawal.
    pub withdrawn: bool,
}

/// A declared constraint broken by present triples (record ids of `kg-triple`, sorted).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rel: String,
    pub kind: ConstraintKind,
    pub triples: Vec<String>,
}

/// `["environment"]` or `["environment","project"]`: the stored text of a scope.
pub fn scope_key(environment: &str, project: Option<&str>) -> String {
    let _ = (environment, project);
    todo!()
}

/// Class name of a referenced id by its prefix (`sym:` symbol, `file:` file, `repo:` repository,
/// `slot:` slot, `spec:` spec_item, `project:` project); `None` for a stored id.
pub fn ref_class(id: &str) -> Option<&'static str> {
    let _ = id;
    todo!()
}

/// The adjacency index, kept by the store in each write's transaction. A local write that breaks
/// a `CONSTRAINTS` entry fails with `ApplyError::Violated`; a merged one is kept and listed by
/// `violations`. Rows of a withdrawn node are absent while it is withdrawn.
#[allow(async_fn_in_trait)]
pub trait EdgeIndex {
    /// The row of `bucket` after `after` (the first one when `None`), in bucket order.
    async fn next(
        &self,
        bucket: &Bucket<'_>,
        after: Option<&Row>,
    ) -> Result<Option<Row>, StoreError>;

    /// Class, scope, head and withdrawal of a stored node; `None` if no such node.
    async fn node_info(&self, id: &str) -> Result<Option<NodeInfo>, StoreError>;

    /// Violations among present triples (merged writes), sorted.
    async fn violations(&self) -> Result<Vec<Violation>, StoreError>;
}
