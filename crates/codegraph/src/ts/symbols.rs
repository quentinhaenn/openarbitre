//! Symbols (T-2): top-level interface, type, function, component, const, and `test(...)` blocks of test files (AC-2).

use crate::SymbolNode;
use tree_sitter::Node;

pub(super) fn extract(_root: Node, _src: &str, _tsx: bool, _test_file: bool) -> Vec<SymbolNode> {
    Vec::new() // skeleton
}
