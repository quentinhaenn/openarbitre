//! Evidence verification (ST-206 RG-ST206-36 to 38): nothing unverified is published.

use std::path::Path;

use crate::model::{Limit, Observation, Ref};

/// Port for the reference types git cannot check; B.1's wiring passes `|_| Ok(false)` (fail closed).
pub type Exists<'a> = &'a dyn Fn(&Ref) -> Result<bool, String>;

/// `Ok` when `r` verifies; else the drop code: `ref_absent`, `ref_unverifiable`, `ref_unreadable`, `ref_type_unknown`.
pub fn verify(root: &Path, r: &Ref, exists: Exists) -> Result<(), &'static str> {
    let _ = (root, r, exists);
    todo!("T-13")
}

/// Drops the evidence that does not verify or whose range fails RG-38; returns `(analyzer, limit)` per drop.
/// Limit text is `<observation id>: <detail>`; codes are the `verify` codes or `evidence_dropped` (`past_end`, `identifier_absent`).
pub fn filter(
    root: &Path,
    (base, head): (&str, &str),
    observations: &mut [Observation],
    exists: Exists,
) -> Vec<(String, Limit)> {
    let _ = (root, base, head, observations, exists);
    todo!("T-13")
}
