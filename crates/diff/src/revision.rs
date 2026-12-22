//! Evidence revision and the hash of the declared sources (ST-207 wave 2, `02b_wave2.md` W2-D).

use crate::compose::Inputs;
use crate::declared::Declared;
use crate::model::Decision;

/// Hash of the declared items for `context_revision`; `None` when there is none (D3).
pub fn sources(_items: &[Declared]) -> Option<String> {
    todo!("T-15")
}

/// Evidence revision of `d` against `i` (D1); `Err` when a cited text cannot be read.
pub fn evidence(_i: &Inputs, _d: &Decision) -> Result<String, String> {
    todo!("T-15")
}
