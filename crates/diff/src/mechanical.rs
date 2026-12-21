//! Mechanical blocks (ST-206 RG-ST206-39): computed last, in doubt a block stays unexplained.

use std::path::Path;

use crate::model::Comparison;

/// Sets `Block.mechanical` (`"whitespace"` or `"comment"`) on every eligible block of `c`; run after every analyzer.
pub fn mark(root: &Path, c: &mut Comparison) {
    let _ = (root, c);
    todo!("T-14")
}
