//! Per-file code model: symbols and raw edges (ST-110). Structure only, no name resolution.

mod model;
pub mod rust;

pub use model::{CodeEdge, EdgeKind, FileIndex, Kind, Span, SymbolNode, Vis};
pub use rust::extract_rust;

/// Version of the extractor's output; bound to it by the golden test (AC-6).
pub const EXTRACTOR_VERSION: u32 = 1;
