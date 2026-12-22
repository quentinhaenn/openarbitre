//! Reads the change of a work item's PR from git (ST-208 RG-208-30, 31, 34, 35). Blocking: call
//! it outside the launch lock. `Err` is "unreadable", never "unchanged".

use std::path::Path;

use anvil_agents::change::{AnchorRec, Change, PrChange};
use anvil_core::Carried;

/// `Change::patch` of a PR that changes nothing.
pub(super) const EMPTY: &str = "empty";

/// The change `head` brings to `target`, from their merge base; both are full commit ids.
pub(super) fn read_change(_root: &Path, _target: &str, _head: &str) -> Result<Change, String> {
    Err("not written".into())
}

/// `anchors` read on `from`, carried to the commit `to` in the same order; anything that cannot
/// be told is `Unmapped`.
pub(super) fn carry_anchors(
    _root: &Path,
    _from: &str,
    _to: &str,
    _anchors: &[AnchorRec],
) -> Vec<Carried> {
    Vec::new()
}

/// The PR as read now, compared with the validated change `old`.
pub(super) fn pr_change(
    _root: &Path,
    _target: &str,
    _head: &str,
    _old: Option<&Change>,
) -> Result<PrChange, String> {
    Err("not written".into())
}

/// What the merge of `head` really brought in: the merge commit on `target` whose second parent
/// is `head`, against its first parent. No such commit (squash, rebase, fast-forward) is an `Err`.
pub(super) fn merged_change(
    _root: &Path,
    _target: &str,
    _head: &str,
    _old: Option<&Change>,
) -> Result<PrChange, String> {
    Err("not written".into())
}
