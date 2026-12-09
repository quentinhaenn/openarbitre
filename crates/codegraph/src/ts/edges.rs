//! Edges (T-3): imports with aliases, calls, type uses, tested-by (AC-3).

use crate::{CodeEdge, SymbolNode};
use tree_sitter::Node;

pub(super) fn extract(_root: Node, _src: &str, _symbols: &[SymbolNode]) -> Vec<CodeEdge> {
    Vec::new() // skeleton
}
