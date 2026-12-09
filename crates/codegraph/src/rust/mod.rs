//! The Rust extractor.

mod edges;
pub mod parse;
mod symbols;

use crate::FileIndex;

/// Symbols and edges of one Rust file.
pub fn extract_rust(text: &str) -> FileIndex {
    FileIndex {
        symbols: symbols::extract(text),
        edges: edges::extract(text),
        error: None,
    }
}
