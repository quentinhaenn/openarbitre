//! RG-ST206-22: the code-graph symbol of each fragment and block, added after segmentation (T-20).

use std::path::Path;

use anvil_codegraph::FileIndex;

use crate::model::Block;

/// Sets `Fragment.symbol` and `Block.symbols` from one index per side and file; unreadable or unparsed files get none.
pub fn annotate(
    _root: &Path,
    _base: &str,
    _head: &str,
    _blocks: &mut [Block],
    _index: &dyn Fn(&str) -> FileIndex,
) {
    unimplemented!("ST-206 T-20")
}
