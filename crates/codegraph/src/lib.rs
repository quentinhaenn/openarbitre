//! Per-file code model: symbols and raw edges (ST-110). Structure only, no name resolution.

#[cfg(feature = "cache")]
mod cache;
mod model;
pub mod rust;
#[cfg(feature = "cache")]
mod tree;

pub use model::{CodeEdge, EdgeKind, FileIndex, Kind, Span, SymbolNode, Vis};
pub use rust::extract_rust;
#[cfg(feature = "cache")]
pub use {
    cache::Cache,
    tree::{Stats, blob_sha, index_tree},
};

/// Version of the extractor's output; bound to it by the golden test (AC-6).
pub const EXTRACTOR_VERSION: u32 = 1;
