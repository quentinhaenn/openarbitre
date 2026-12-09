//! Shared fixture of the ST-113 tests. Locked: a coder never edits it.
#![allow(dead_code)]

use arbitre_codegraph::{Edge, EdgeKind, Project, extract_rust};

pub const A_RS: &str = "pub struct Block { pub id: u32 }\npub fn reconcile(b: &Block) -> u32 { helper(b) }\nfn helper(b: &Block) -> u32 { b.id }";
pub const B_RS: &str =
    "use crate::a::reconcile;\npub fn run() { reconcile(&todo) }\n#[test]\nfn runs() { run(); }";

/// One crate `fx` rooted at the empty prefix; files are (path, source).
pub fn project(files: &[(&str, &str)]) -> Project {
    Project::build(index(files), &[("fx", "")])
}

pub fn index(files: &[(&str, &str)]) -> Vec<(String, arbitre_codegraph::FileIndex)> {
    files
        .iter()
        .map(|(p, s)| (p.to_string(), extract_rust(s)))
        .collect()
}

/// The plan fixture: `a.rs` and `b.rs` of crate `fx`.
pub fn fixture() -> Project {
    project(&[("a.rs", A_RS), ("b.rs", B_RS)])
}

pub fn edge<'a>(p: &'a Project, from: &str, to: &str, kind: EdgeKind) -> Option<&'a Edge> {
    p.edges()
        .iter()
        .find(|e| e.from == from && e.to == to && e.kind == kind)
}

/// Calls edges leaving `from`.
pub fn calls_of<'a>(p: &'a Project, from: &str) -> Vec<&'a Edge> {
    p.edges()
        .iter()
        .filter(|e| e.from == from && e.kind == EdgeKind::Calls)
        .collect()
}
