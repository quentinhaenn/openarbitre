//! Comparison of one `(base, head)` pair: key, statuses, caps (ST-206 T-9, RG-ST206-25 to 29, 50). Library only.

use std::collections::BTreeMap;
use std::path::Path;

use crate::blocks::SegError;
use crate::model::{Block, Comparison, Observation};

/// Encoded comparison over this many bytes is `unavailable comparison_too_large` (RG-50).
pub const MAX_COMPARISON_BYTES: usize = 8_388_608;
/// Segmentation label of ST-199's `canon-2`.
pub const SEGMENTATION: &str = "canon-2";

/// One analyzer: run in name order, isolated; `Err` makes it `failed` with the text as a limit (RG-30).
pub trait Analyzer {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn run(&self, blocks: &[Block]) -> Result<Vec<Observation>, String>;
}

/// Versions that enter the key; a test changes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    pub segmentation: String,
    pub analyzers: BTreeMap<String, String>,
}

impl Versions {
    /// `canon-2` and the given analyzers at their own versions.
    pub fn of(analyzers: &[&dyn Analyzer]) -> Self {
        let _ = analyzers;
        unimplemented!("ST-206 T-9")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Built(Comparison),
    /// `change_too_large`, `no_merge_base`, `too_many_fragments`, `comparison_too_large`.
    Unavailable {
        reason: &'static str,
    },
}

/// `hex(sha256(encode({analyzers, base: requested base oid, head, segmentation})))` (RG-25).
pub fn key(versions: &Versions, base_requested: &str, head: &str) -> String {
    let _ = (versions, base_requested, head);
    unimplemented!("ST-206 T-9")
}

/// `Some(reason)` when an encoded comparison of `len` bytes is over the cap (exactly the cap is accepted).
pub fn size_reason(len: usize) -> Option<&'static str> {
    let _ = len;
    unimplemented!("ST-206 T-9")
}

/// `anvil_core::encode(c.to_value())`.
pub fn encode(c: &Comparison) -> String {
    let _ = c;
    unimplemented!("ST-206 T-9")
}

/// Pin, guard, section cap, diff, blocks, analyzers (RG-28, 29, 55). `base_oid` is the requested base; the diff
/// runs from `git merge-base base head` to `head`. Errors: git floor and `unsafe_attributes` before anything runs.
pub fn build(
    root: &Path,
    base_oid: &str,
    head_oid: &str,
    versions: &Versions,
    analyzers: &[&dyn Analyzer],
) -> Result<Outcome, SegError> {
    let _ = (root, base_oid, head_oid, versions, analyzers);
    unimplemented!("ST-206 T-9")
}
