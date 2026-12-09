//! The Rust extractor.

mod edges;
pub mod items;
pub mod parse;
pub(crate) mod symbols;

use crate::FileIndex;
use tree_sitter::Parser;

/// Symbols and edges of one Rust file.
pub fn extract_rust(text: &str) -> FileIndex {
    let facts = parse::parse_file(text);
    let mut parser = Parser::new();
    let tree = parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()
        .and_then(|()| parser.parse(text, None));
    let Some(tree) = tree else {
        return FileIndex {
            error: facts.error,
            ..FileIndex::default()
        };
    };
    let root = tree.root_node();
    let symbols = symbols::extract(root, text);
    let edges = edges::extract(root, text, &symbols, &facts);
    // ST-119 skeleton: the coder fills `facts` (the parse above) and `public`.
    FileIndex {
        symbols,
        edges,
        error: facts.error,
        ..FileIndex::default()
    }
}
