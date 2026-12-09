//! The TypeScript / TSX extractor (ST-111).

mod edges;
mod symbols;

use crate::FileIndex;

/// Symbols and edges of one `.ts`/`.mts` (`tsx` false) or `.tsx` (`tsx` true) file; `path` tells `*.test.ts(x)`.
pub fn extract_ts(_path: &str, _text: &str, _tsx: bool) -> FileIndex {
    let _ = (symbols::extract, edges::extract);
    FileIndex::default() // skeleton (ST-111 T-2, T-3)
}
