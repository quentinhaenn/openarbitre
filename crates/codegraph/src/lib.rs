//! Per-file code model: symbols and raw edges (ST-110). Structure only, no name resolution.

#[cfg(feature = "cache")]
mod cache;
mod model;
mod project;
mod query;
pub mod rust;
#[cfg(feature = "cache")]
mod tree;

pub use model::{CodeEdge, EdgeKind, FileIndex, Kind, PublicItem, Span, SymbolNode, Vis};
pub use project::{Edge, Project, Resolution};
pub use query::{Impact, Location, QueryError, Slice};
pub use rust::extract_rust;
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
