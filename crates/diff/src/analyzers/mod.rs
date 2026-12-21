//! The six analyzers of the comparison (ST-206 RG-30 to 35). Behaviour change: bump `version` (RG-25).

pub mod files;
pub mod impact;
pub mod laws;
pub mod rules;
pub mod structural;
pub mod symbols;
pub mod tests;

use crate::comparison::Analyzer;
use crate::model::Observation;

/// Every shipped analyzer, in name order.
pub fn all() -> Vec<Box<dyn Analyzer>> {
    vec![
        Box::new(files::Files),
        Box::new(impact::Impact),
        Box::new(laws::Laws),
        Box::new(rules::Rules),
        Box::new(structural::Structural),
        Box::new(tests::Tests),
    ]
}

/// Makes ids unique: the second of two equal ids becomes `<id>#2`, the third `#3` (RG-31).
pub fn dedupe_ids(obs: &mut [Observation]) {
    unimplemented!("ST-206 T-11 {}", obs.len())
}
