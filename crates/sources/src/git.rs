//! `Repo` by the git CLI: fixed argument vectors, never a shell (ST-33 RG-ST33-5.4).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use anvil_core::{LocalBoxFuture, Place, PortError, Repo};

/// Git on the local machine. `repo` is the path of a working copy.
pub struct Git;

/// Message of the operations nobody needs yet.
pub const NOT_IMPLEMENTED: &str = "not implemented yet";

/// Stdout of `git -C repo args`; spawn error `Unreachable`, absent directory `NotFound`,
/// any other failure `Failed(stderr)`.
fn git(repo: &str, args: &[&str]) -> Result<String, PortError> {
    git_index(repo, None, args)
}

/// `git`, optionally on another index file (`GIT_INDEX_FILE`).
fn git_index(repo: &str, index: Option<&Path>, args: &[&str]) -> Result<String, PortError> {
    if !Path::new(repo).is_dir() {
        return Err(PortError::NotFound);
    }
    let mut cmd = Command::new("git");
    cmd.args(["-c", "core.fsmonitor=false", "-C", repo])
        .args(args);
    if let Some(i) = index {
        cmd.env("GIT_INDEX_FILE", i);
    }
    let out = cmd.output().map_err(|_| PortError::Unreachable)?;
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

/// `worktree add -b branch path [start]`; a branch this call made is dropped when it fails.
fn add_at(repo: &str, path: &str, branch: &str, start: Option<&str>) -> Result<(), PortError> {
    let had = |r: &str| git(r, &["branch", "--list", branch]).is_ok_and(|s| !s.is_empty());
    let existed = had(repo);
    let mut args = vec!["worktree", "add", "-q", "-b", branch, "--", path];
    args.extend(start);
    let r = git(repo, &args).map(drop);
    if r.is_err() && !existed && had(repo) {
        let _ = git(repo, &["branch", "-D", branch]);
    }
    r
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

// ponytail: protected branch and default branch are not implemented yet.
fn stub<'a, T: 'a>() -> LocalBoxFuture<'a, Result<T, PortError>> {
    done(Err(PortError::Failed(NOT_IMPLEMENTED.into())))
}

/// `merge-base --is-ancestor a b`: exit 0 yes, 1 no, anything else (unknown commit) an error.
/// Both ids must be hexadecimal, so neither can pass for an option.
fn ancestor(repo: &str, a: &str, b: &str) -> Result<bool, PortError> {
    let hex = |s: &str| (4..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit());
    if !hex(a) || !hex(b) {
        return Err(PortError::Failed("not a commit id".into()));
    }
    if !Path::new(repo).is_dir() {
        return Err(PortError::NotFound);
    }
    let out = Command::new("git")
        .args(["-c", "core.fsmonitor=false", "-C", repo])
        .args(["merge-base", "--is-ancestor", a, b])
        .output()
        .map_err(|_| PortError::Unreachable)?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(PortError::Failed(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        )),
    }
}

/// Git id of `path` (empty = the whole tree): blob of a file, tree of a folder; `None` if absent.
/// In a copy the uncommitted state counts. Paths come validated and follow `--`.
fn fingerprint(repo: &str, place: &Place, path: &str) -> Result<Option<String>, PortError> {
    let id = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    match place {
        Place::Default => {
            let head = git(repo, &["symbolic-ref", "-q", "refs/remotes/origin/HEAD"]);
            let rev = head.as_deref().map_or("HEAD", str::trim);
            if path.is_empty() {
                return git(repo, &["rev-parse", &format!("{rev}^{{tree}}")]).map(id);
            }
            let line = git(repo, &["ls-tree", rev, "--", path])?;
            Ok(line.split_whitespace().nth(2).map(str::to_string))
        }
        Place::Copy(dir) => {
            let full = Path::new(dir).join(path);
            if full.is_file() {
                git(dir, &["hash-object", "--", path]).map(id)
            } else if full.is_dir() {
                tree_of_copy(dir, path)
            } else {
                Ok(None)
            }
        }
    }
}

/// Tree id of a folder of the working copy, through a scratch index so the real one is untouched.
fn tree_of_copy(dir: &str, path: &str) -> Result<Option<String>, PortError> {
    static N: AtomicUsize = AtomicUsize::new(0);
    let index = std::env::temp_dir().join(format!(
        "anvil-index-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let run = |args: &[&str]| git_index(dir, Some(&index), args);
    let built = (|| {
        run(&["add", "--", if path.is_empty() { "." } else { path }])?;
        let prefix = format!("--prefix={path}/");
        let args: &[&str] = if path.is_empty() {
            &["write-tree"]
        } else {
            &["write-tree", &prefix]
        };
        // A folder with nothing in it has no tree to write: absent.
        Ok(run(args)
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty()))
    })();
    let _ = std::fs::remove_file(&index);
    built
}

impl Git {
    /// `git log --since=<since> --name-status` in `anvil_agents::setup_units::LOG_ARGS` format,
    /// limited to `scope` (`.` is the whole tree), newest commit first (RG-196-14).
    pub fn log_files(repo: &str, since: &str, scope: &str) -> Result<String, PortError> {
        if scope.starts_with('-') {
            return Err(PortError::Failed("not a path".into()));
        }
        let since = format!("--since={since}");
        git(
            repo,
            &[
                "log",
                &since,
                // same as `LOG_ARGS` in `crates/agents/src/setup_units.rs`
                "--name-status",
                "--format=@%H%x09%ct%x09%s",
                "--",
                scope,
            ],
        )
    }

    /// Whether `sha` (7 to 40 hex, nothing else) names exactly one commit: a tree or blob prefix,
    /// an ambiguous or an absent one is `false` (RG-196-10).
    pub fn object_exists(repo: &str, sha: &str) -> bool {
        let hex = (7..=40).contains(&sha.len()) && sha.bytes().all(|c| c.is_ascii_hexdigit());
        hex && git(repo, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
    }

    /// Git blob id of `<rev>:<path>`, `None` when absent, not a file, or when `rev` or `path`
    /// could pass for an option (RG-196-24).
    pub fn rev_parse(repo: &str, rev: &str, path: &str) -> Option<String> {
        if rev.starts_with('-') || path.is_empty() || path.starts_with('-') {
            return None;
        }
        let spec = format!("{rev}:{path}");
        let id = git(repo, &["rev-parse", "--verify", "-q", &spec]).ok()?;
        let id = id.trim().to_string();
        let kind = git(repo, &["cat-file", "-t", &id]).ok()?;
        (kind.trim() == "blob").then_some(id)
    }

    /// Tracked files of the working copy (`git ls-files`), untracked ones left out (RG-196-1).
    pub fn tracked(repo: &str) -> Result<Vec<String>, PortError> {
        let out = git(repo, &["ls-files", "-z"])?;
        Ok(out
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// Root of the working copy that contains `dir`, `None` outside any.
    pub fn toplevel(dir: &str) -> Option<String> {
        let top = git(dir, &["rev-parse", "--show-toplevel"]).ok()?;
        Some(top.trim().to_string()).filter(|t| !t.is_empty())
    }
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
        repo: &'a str,
        ancestor_id: &'a str,
        commit: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        done(ancestor(repo, ancestor_id, commit))
    }

    fn on_protected_branch<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        stub()
    }

    fn fingerprints<'a>(
        &'a self,
        repo: &'a str,
        place: &'a Place,
        paths: &'a [String],
    ) -> LocalBoxFuture<'a, Result<BTreeMap<String, Option<String>>, PortError>> {
        done(
            paths
                .iter()
                .map(|p| Ok((p.clone(), fingerprint(repo, place, p)?)))
                .collect(),
        )
    }

    fn worktree_add<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        branch: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        done(add_at(repo, path, branch, None))
    }

    fn worktree_add_at<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        branch: &'a str,
        start: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        done(add_at(
            repo,
            path,
            branch,
            Some(start).filter(|s| !s.is_empty()),
        ))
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
