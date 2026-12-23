//! Shared ports of the foundation that modules and adapters meet (ST-A1 specs RG-STA1-11).
//! `Forge` arrives with PR 2.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::module::LocalBoxFuture;

/// Why a port call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    Unreachable,
    NotFound,
    Failed(String),
}

/// Where `Repo::fingerprints` looks: a given working copy, or the repository's default branch.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Copy(String),
    Default,
}

/// A git repository, by name or path (RG-STA1-11.1). Only the operations modules need.
pub trait Repo {
    /// Commit id of `HEAD`.
    fn head<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>>;
    /// No uncommitted change to a tracked file.
    fn tracked_clean<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<bool, PortError>>;
    /// `ancestor` is an ancestor of (or equal to) `commit`.
    fn is_ancestor<'a>(
        &'a self,
        repo: &'a str,
        ancestor: &'a str,
        commit: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>>;
    /// The checked-out branch is protected.
    fn on_protected_branch<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>>;
    /// Path ↦ fingerprint, `None` when the path is absent at `place`.
    fn fingerprints<'a>(
        &'a self,
        repo: &'a str,
        place: &'a Place,
        paths: &'a [String],
    ) -> LocalBoxFuture<'a, Result<BTreeMap<String, Option<String>>, PortError>>;
    fn worktree_add<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        branch: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>>;
    /// `worktree_add` starting at the commit `start` (ST-76). The default delegates when `start`
    /// is empty and refuses otherwise, so existing implementations compile unchanged.
    fn worktree_add_at<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        branch: &'a str,
        start: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        if start.is_empty() {
            return self.worktree_add(repo, path, branch);
        }
        let why = String::from("worktree_add_at: this repository port cannot start at a commit");
        Box::pin(core::future::ready(Err(PortError::Failed(why))))
    }
    fn worktree_remove<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>>;
    /// Worktree paths, sorted.
    fn worktree_list<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<String>, PortError>>;
    fn default_branch<'a>(&'a self, repo: &'a str)
    -> LocalBoxFuture<'a, Result<String, PortError>>;
}

/// What a forge object is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ForgeKind {
    Review,
    CiRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeState {
    Open,
    Closed,
    Merged,
}

/// What `Forge::read` returns for one object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgeObject {
    pub state: ForgeState,
    /// Changes whenever the object does.
    pub version: u64,
    pub head: Option<String>,
    /// The branch a review merges into; `None` when the forge does not say, or for a CI run.
    pub base: Option<String>,
    /// A finished CI run succeeded (ST-34 amendment); `false` for anything else.
    pub passed: bool,
}

/// A code forge, read only (RG-STA1-11.2).
pub trait Forge {
    /// The object of `kind` at `locator` (a URL or `owner/repo#n`, opaque here).
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>>;
}
