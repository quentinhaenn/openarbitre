//! Per-file code model: symbols and raw edges (ST-110). Structure only, no name resolution.

#[cfg(feature = "cache")]
mod cache;
mod model;
mod project;
mod query;
pub mod rust;
#[cfg(feature = "cache")]
mod tree;
pub mod ts;

pub use model::{CodeEdge, EdgeKind, FileIndex, Kind, PublicItem, Span, SymbolNode, Vis};
pub use project::{Edge, Project, Resolution};
pub use query::{Impact, Location, QueryError, Slice};
pub use rust::extract_rust;
pub use ts::extract_ts;
#[cfg(feature = "cache")]
pub use {
    cache::Cache,
    tree::{Stats, blob_sha, index_tree},
};

/// Version of the extractor's output; bound to it by the golden test (AC-6).
pub const EXTRACTOR_VERSION: u32 = 2;

/// True when a `cfg` predicate can only hold in a test build (`test`, `all(test, ..)`, `any(test, ..)`).
pub fn cfg_requires_test(predicate: &str) -> bool {
    rust::parse::requires_test(predicate)
}

/// Language key of a source path (`rust`, `ts`, `tsx`); `None` for `.d.ts`, `node_modules` and other files.
pub fn lang_of(path: &str) -> Option<&'static str> {
    if path.ends_with(".d.ts") || path.split('/').any(|s| s == "node_modules") {
        return None;
    }
    match path.rsplit_once('.')?.1 {
        "rs" => Some("rust"),
        "ts" | "mts" => Some("ts"),
        "tsx" => Some("tsx"),
        _ => None,
    }
}

/// Index of one source file, by `lang_of`; `None` when the language is not handled.
pub fn extract(path: &str, text: &str) -> Option<FileIndex> {
    Some(match lang_of(path)? {
        "rust" => extract_rust(text),
        lang => extract_ts(path, text, lang == "tsx"),
    })
}
