//! `Repo` by the git CLI: fixed argument vectors, never a shell (ST-33 RG-ST33-5.4).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use arbitre_core::{LocalBoxFuture, Place, PortError, Repo};

/// Git on the local machine. `repo` is the path of a working copy.
pub struct Git;

/// Message of the operations nobody needs yet.
pub const NOT_IMPLEMENTED: &str = "not implemented, ST-38a";

/// Stdout of `git -C repo args`; spawn error `Unreachable`, absent directory `NotFound`,
/// any other failure `Failed(stderr)`.
fn git(repo: &str, args: &[&str]) -> Result<String, PortError> {
    if !Path::new(repo).is_dir() {
        return Err(PortError::NotFound);
    }
    let out = Command::new("git")
        .args(["-c", "core.fsmonitor=false", "-C", repo])
        .args(args)
        .output()
        .map_err(|_| PortError::Unreachable)?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(PortError::Failed(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ))
    }
}

/// A ready future (the CLI polls once).
fn done<'a, T: 'a>(r: Result<T, PortError>) -> LocalBoxFuture<'a, Result<T, PortError>> {
    Box::pin(async move { r })
}

// ponytail: only `head` and `tracked_clean` exist; the rest waits for ST-38a (worktrees,
// ancestry, branches) and ST-42 (fingerprints).
fn stub<'a, T: 'a>() -> LocalBoxFuture<'a, Result<T, PortError>> {
    done(Err(PortError::Failed(NOT_IMPLEMENTED.into())))
}

impl Repo for Git {
    fn head<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        done(git(repo, &["rev-parse", "HEAD"]).map(|s| s.trim().to_string()))
    }

    fn tracked_clean<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        done(git(repo, &["status", "--porcelain", "--untracked-files=no"]).map(|s| s.is_empty()))
    }

    fn is_ancestor<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        stub()
    }

    fn on_protected_branch<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        stub()
    }

    fn fingerprints<'a>(
        &'a self,
        _: &'a str,
        _: &'a Place,
        _: &'a [String],
    ) -> LocalBoxFuture<'a, Result<BTreeMap<String, Option<String>>, PortError>> {
        stub()
    }

    fn worktree_add<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        stub()
    }

    fn worktree_remove<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        stub()
    }

    fn worktree_list<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<String>, PortError>> {
        stub()
    }

    fn default_branch<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        stub()
    }
}
