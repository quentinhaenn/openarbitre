//! Reads the change of a work item's PR from git (ST-208 RG-208-30, 31, 34, 35). Blocking: call
//! it outside the launch lock. `Err` is "unreadable", never "unchanged".

use std::path::Path;

use anvil_agents::change::{AnchorRec, Change, LineMove, PrChange, lines_between, normalise};
use anvil_agents::chantier::Entry;
use anvil_core::{Carried, ForgeObject, ForgeState, LineMap};
use anvil_diff::blocks::{SegError, canon_diff};
use anvil_diff::checkout::{commit_sha, default_base, has_commit, origin_repo};
use anvil_diff::comparison::{commits_between, guards, merge_base, merge_of};
use anvil_sources::forge::pr_locator;
use sha2::{Digest, Sha256};

use super::session::{hex, is_commit};
use crate::modules::diff::fetch;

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

/// What `head` brings to the branch it merges into, as a submission from `copy` records it: the
/// target of the pull request `pr` (its locator and branch), else the default branch.
// ponytail: the default branch as this clone last fetched it; a head that merged a newer one
// fetched it too
pub(super) fn submitted_change(
    copy: &Path,
    head: &str,
    pr: Option<(&str, &str)>,
) -> Result<Change, String> {
    let (branch, target) = if let Some((locator, branch)) = pr {
        (branch.to_string(), target_of(copy, locator, branch)?)
    } else {
        let base = default_base(copy).ok_or("no target branch")?;
        let commit = commit_sha(copy, &base).ok_or("no target branch")?;
        (base.trim_start_matches("origin/").to_string(), commit)
    };
    Ok(Change {
        target: branch,
        ..read_change(copy, &target, head)?
    })
}

/// The commit of `branch`, fetched now from the repository of the pull request `locator`.
fn target_of(root: &Path, locator: &str, branch: &str) -> Result<String, String> {
    let (owner, repo, _) = pr_locator(locator).ok_or_else(|| no("not a pull request"))?;
    let here = (owner.to_ascii_lowercase(), repo.to_ascii_lowercase());
    if origin_repo(root) != Some(here) {
        return Err(no("the clone is not of the pull request's repository"));
    }
    guards(root).map_err(unreadable)?;
    let tracked = format!("refs/remotes/origin/{branch}");
    fetch(root, &format!("+refs/heads/{branch}:{tracked}"))?;
    commit_sha(root, &tracked).ok_or_else(|| no("no target branch"))
}

fn no(what: &str) -> String {
    format!("unreadable change: {what}")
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
        target: String::new(),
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

/// What `o`, the pull request `locator`, brings to its target: the merge itself once merged, else
/// its head. Fetches the target, and the head when this clone lacks it.
pub(super) fn pr_at(
    root: &Path,
    locator: &str,
    o: &ForgeObject,
    old: Option<&Change>,
) -> Result<PrChange, String> {
    #[cfg(test)]
    if let Some(r) = simulated::read(o, old) {
        return r;
    }
    let head = o.head.as_deref().ok_or_else(|| no("the head is unknown"))?;
    let base = o.base.as_deref();
    let base = base.ok_or_else(|| no("the target branch is unknown"))?;
    let target = target_of(root, locator, base)?;
    if !has_commit(root, head) {
        let (_, _, n) = pr_locator(locator).ok_or_else(|| no("not a pull request"))?;
        fetch(root, &format!("refs/pull/{n}/head"))?;
        if !has_commit(root, head) {
            return Err(no("the head could not be fetched"));
        }
    }
    let mut read = if o.state == ForgeState::Merged {
        merged_change(root, &target, head, old)
    } else {
        pr_change(root, &target, head, old)
    }?;
    read.change.target = base.into();
    Ok(read)
}

/// A commit neither the validated head nor the target has.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct NewCommit {
    pub sha: String,
    pub merge: bool,
    /// The first session of the work item whose branch has it, else empty.
    pub session: String,
    /// That session never handed a phase over, or was released.
    pub fenced: bool,
}

/// What the pilot reads before `rebind` (RG-208-43).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Moves {
    pub lines: Vec<LineMove>,
    pub commits: Vec<NewCommit>,
    /// Some lines or commits are left out.
    pub truncated: bool,
}

/// The most lines, and the most commits, served.
pub(super) const MOVES_MAX: usize = 200;

/// What `pr` brings that the validated entry `old` did not. `sessions`: `(id, branch, fenced)`,
/// oldest first.
pub(super) fn moves(
    root: &Path,
    old: &Entry,
    pr: &PrChange,
    sessions: &[(String, String, bool)],
) -> Result<Moves, String> {
    let before = old
        .change
        .as_ref()
        .ok_or_else(|| no("no validated change"))?;
    full_ids(&old.head, &pr.head)?;
    let text = |base: &str, tip: &str| -> Result<Vec<u8>, String> {
        let diff = canon_diff(root, base, tip).map_err(unreadable)?;
        Ok(normalise(&diff)?.text)
    };
    let (a, b) = (
        text(&before.merge_base, &old.head)?,
        text(&pr.change.merge_base, &pr.head)?,
    );
    let (lines, more) = lines_between(&a, &b, MOVES_MAX);
    let mut found =
        commits_between(root, &[&old.head, &pr.change.merge_base], &pr.head).map_err(unreadable)?;
    let truncated = more || found.len() > MOVES_MAX;
    // the newest ones: what was pushed last is what the pilot has not seen
    found.drain(..found.len().saturating_sub(MOVES_MAX));
    let mine: Vec<_> = sessions
        .iter()
        .filter_map(|(id, branch, fenced)| {
            let tip = commit_sha(root, &format!("refs/heads/{branch}"))?;
            let has = commits_between(root, &[&old.head], &tip).ok()?;
            Some((id, *fenced, has))
        })
        .collect();
    let row = |(sha, merge): (String, bool)| {
        let by = mine
            .iter()
            .find(|(.., has)| has.iter().any(|(s, _)| *s == sha));
        NewCommit {
            merge,
            session: by.map_or_else(String::new, |(id, ..)| (*id).clone()),
            fenced: by.is_some_and(|(_, fenced, _)| *fenced),
            sha,
        }
    };
    Ok(Moves {
        lines,
        commits: found.into_iter().map(row).collect(),
        truncated,
    })
}

/// Git for the tests whose repositories are names only.
#[cfg(test)]
pub(super) mod simulated {
    use super::*;

    thread_local!(static UNCHANGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

    /// From now on in this test, every pull request brings exactly the validated change,
    /// to its own target.
    pub(in super::super) fn every_pr_is_unchanged() {
        UNCHANGED.set(true);
    }

    pub(super) fn read(o: &ForgeObject, old: Option<&Change>) -> Option<Result<PrChange, String>> {
        let all = |c: &Change| {
            c.anchors
                .iter()
                .map(|a| Carried::Mapped(a.anchor))
                .collect()
        };
        UNCHANGED.get().then(|| {
            let change = Change {
                target: o.base.clone().unwrap_or_default(),
                ..old.ok_or("no validated change")?.clone()
            };
            Ok(PrChange {
                head: o.head.clone().unwrap_or_default(),
                carried: all(&change),
                change,
            })
        })
    }
}
