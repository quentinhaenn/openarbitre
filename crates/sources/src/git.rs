//! `Repo` by the git CLI: fixed argument vectors, never a shell (ST-33 RG-ST33-5.4).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use arbitre_core::{LocalBoxFuture, Place, PortError, Repo};

/// Git on the local machine. `repo` is the path of a working copy.
pub struct Git;

/// Message of the operations nobody needs yet.
pub const NOT_IMPLEMENTED: &str = "not implemented yet";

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

/// `(path, branch)` of each worktree, from the porcelain listing.
fn worktrees(repo: &str) -> Result<Vec<(String, Option<String>)>, PortError> {
    let out = git(repo, &["worktree", "list", "--porcelain"])?;
    let mut all: Vec<(String, Option<String>)> = Vec::new();
    for line in out.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            all.push((p.to_string(), None));
        } else if let Some(b) = line.strip_prefix("branch refs/heads/")
            && let Some(last) = all.last_mut()
        {
            last.1 = Some(b.to_string());
        }
    }
    Ok(all)
}

// ponytail: ancestry, protected branches and fingerprints wait for ST-42.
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
        repo: &'a str,
        path: &'a str,
        branch: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        let had = |r: &str| git(r, &["branch", "--list", branch]).is_ok_and(|s| !s.is_empty());
        let existed = had(repo);
        let r = git(repo, &["worktree", "add", "-q", "-b", branch, path]).map(drop);
        if r.is_err() && !existed && had(repo) {
            let _ = git(repo, &["branch", "-D", branch]);
        }
        done(r)
    }

    // No `--force`: a copy with changes is refused, never destroyed (ST-39 RG-28.3). The branch
    // goes with a clean copy only when fully merged (`branch -d`).
    fn worktree_remove<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        let r = (|| {
            let same = |p: &str| match (Path::new(p).canonicalize(), Path::new(path).canonicalize())
            {
                (Ok(a), Ok(b)) => a == b,
                _ => p == path,
            };
            let branch = worktrees(repo)?
                .into_iter()
                .find(|(p, _)| same(p))
                .and_then(|(_, b)| b);
            git(repo, &["worktree", "remove", path])?;
            if let Some(b) = branch {
                let _ = git(repo, &["branch", "-d", &b]);
            }
            Ok(())
        })();
        done(r)
    }

    fn worktree_list<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<String>, PortError>> {
        done(worktrees(repo).map(|w| {
            let mut paths: Vec<String> = w.into_iter().map(|(p, _)| p).collect();
            paths.sort();
            paths
        }))
    }

    fn default_branch<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        stub()
    }
}
