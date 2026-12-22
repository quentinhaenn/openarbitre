//! The validated change of a work item: patch identity, anchors, cycle gate (ST-208 RG-208-30,
//! 32 to 36, 40). Pure: the wiring runs git, hashes and carries the anchors.

use anvil_core::{Anchor, Carried};

use crate::chantier::Chantier;
use crate::refusal::Refusal;

/// One hunk of the PR on the base side; `path` is the base (old) path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorRec {
    pub path: String,
    pub anchor: Anchor,
}

/// What a `submitted` or `rebound` entry records: `patch` is the hash of the normalised text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub merge_base: String,
    pub patch: String,
    pub anchors: Vec<AnchorRec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalised {
    /// The bytes to hash; empty for an empty diff.
    pub text: Vec<u8>,
    pub anchors: Vec<AnchorRec>,
}

/// The PR as read now. `carried` holds `validated_change(..).anchors` carried to
/// `change.merge_base`, in the same order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrChange {
    pub head: String,
    pub change: Change,
    pub carried: Vec<Carried>,
}

/// ponytail: no check facts yet; S-A5 PR 2 passes the refusals of the required checks.
pub const NOT_REQUIRED_YET: &[Refusal] = &[];

/// Patch text and anchors of one `CANON` diff. `Err` is "unreadable", never "unchanged".
pub fn normalise(_diff: &[u8]) -> Result<Normalised, String> {
    todo!("T-12")
}

/// The change of the latest `submitted` or `rebound` entry that has one (RG-208-36).
pub fn validated_change(_c: &Chantier) -> Option<&Change> {
    todo!("T-14")
}

/// `None` when the PR still is the validated change, else `patch`, `anchors` or `unreadable`
/// (RG-208-34). `pr` is `None` when its facts could not be read.
pub fn patch_differs(_c: &Chantier, _pr: Option<&PrChange>) -> Option<&'static str> {
    todo!("T-14")
}

/// RG-208-40: the PR head this answer is about (`None` without a PR), or every refusal.
pub fn cycle_gate<'a>(
    _c: &Chantier,
    _name: &str,
    _pr: Option<&'a PrChange>,
    _checks: &[Refusal],
) -> Result<Option<&'a str>, Vec<Refusal>> {
    todo!("T-14")
}
