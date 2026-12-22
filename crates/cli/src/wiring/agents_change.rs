//! Reads the change of a work item's PR from git (ST-208 RG-208-30, 31, 34, 35). Blocking: call
//! it outside the launch lock. `Err` is "unreadable", never "unchanged".
#![cfg_attr(
    not(test),
    expect(dead_code, reason = "wired by the next commits of ST-208")
)]

use std::path::Path;

use anvil_agents::change::{AnchorRec, Change, PrChange, normalise};
use anvil_core::{Carried, LineMap};
use anvil_diff::blocks::{SegError, canon_diff};
use anvil_diff::checkout::{commit_sha, default_base};
use anvil_diff::comparison::{merge_base, merge_of};
use sha2::{Digest, Sha256};

use super::session::{hex, is_commit};

/// `Change::patch` of a PR that changes nothing.
pub(super) const EMPTY: &str = "empty";

/// The change `head` brings to `target`, from their merge base; both are full commit ids.
pub(super) fn read_change(root: &Path, target: &str, head: &str) -> Result<Change, String> {
    full_ids(target, head)?;
    let base = merge_base(root, target, head)
        .map_err(unreadable)?
        .ok_or("unreadable change: no common ancestor")?;
    diff_change(root, base, head)
}

/// What `head` brings to the default branch, as a submission from `copy` records it.
// ponytail: the target as this clone last fetched it; a head that merged a newer one fetched it too
pub(super) fn submitted_change(copy: &Path, head: &str) -> Result<Change, String> {
    let target = default_base(copy).and_then(|b| commit_sha(copy, &b));
    read_change(copy, &target.ok_or("no target branch")?, head)
}

/// `anchors` read on `from`, carried to the commit `to` in the same order; anything that cannot
/// be told is `Unmapped`.
pub(super) fn carry_anchors(
    root: &Path,
    from: &str,
    to: &str,
    anchors: &[AnchorRec],
) -> Vec<Carried> {
    if from == to {
        return anchors.iter().map(|a| Carried::Mapped(a.anchor)).collect();
    }
    let map = canon_diff(root, from, to)
        .ok()
        .and_then(|d| LineMap::parse(&String::from_utf8_lossy(&d)).ok());
    let carry = |a: &AnchorRec| map.as_ref()?.carry(&a.path, a.anchor).ok();
    anchors
        .iter()
        .map(|a| carry(a).unwrap_or(Carried::Unmapped))
        .collect()
}

/// The PR as read now, compared with the validated change `old`.
pub(super) fn pr_change(
    root: &Path,
    target: &str,
    head: &str,
    old: Option<&Change>,
) -> Result<PrChange, String> {
    let change = read_change(root, target, head)?;
    Ok(carried_from(root, head, change, old))
}

/// What the merge of `head` really brought in: the merge commit on `target` whose second parent
/// is `head`, against its first parent. No such commit (squash, rebase, fast-forward) is an `Err`.
pub(super) fn merged_change(
    root: &Path,
    target: &str,
    head: &str,
    old: Option<&Change>,
) -> Result<PrChange, String> {
    full_ids(target, head)?;
    let (first, merge) = merge_of(root, target, head)
        .map_err(unreadable)?
        .ok_or("unreadable change: no merge commit of this head on the target")?;
    let change = diff_change(root, first, &merge)?;
    Ok(carried_from(root, head, change, old))
}

fn full_ids(target: &str, head: &str) -> Result<(), String> {
    let full = |id: &str| id.len() == 40 && is_commit(id);
    if full(target) && full(head) {
        Ok(())
    } else {
        Err("unreadable change: not a full commit id".into())
    }
}

fn unreadable(e: SegError) -> String {
    format!("unreadable change: {}", e.id())
}

/// The change from `base` to `tip`.
fn diff_change(root: &Path, base: String, tip: &str) -> Result<Change, String> {
    let diff = canon_diff(root, &base, tip).map_err(unreadable)?;
    let read = normalise(&diff)?;
    let patch = if read.text.is_empty() {
        EMPTY.into()
    } else {
        hex(&Sha256::digest(&read.text))
    };
    Ok(Change {
        merge_base: base,
        patch,
        anchors: read.anchors,
    })
}

/// `old`'s anchors carried to the merge base of `change`.
fn carried_from(root: &Path, head: &str, change: Change, old: Option<&Change>) -> PrChange {
    let carried = old.map_or_else(Vec::new, |o| {
        carry_anchors(root, &o.merge_base, &change.merge_base, &o.anchors)
    });
    PrChange {
        head: head.into(),
        change,
        carried,
    }
}
