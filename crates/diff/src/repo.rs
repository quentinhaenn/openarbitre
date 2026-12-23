//! I/O shell: repository root, file listing through `git`, disk reads (RG-ST22-2.2, 2.9).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::ActionError;

use crate::facts::{FileProblem, Snapshot};
use crate::invariants::{Issue, PATH};
use crate::report::{base_invalid, base_unreadable, not_a_repository, repository_unreadable};

/// `git` that reads neither the machine's config nor `GIT_*` variables and runs nothing
/// the repository's own config names (INV-ST22-16, archi m-C).
pub(crate) fn git(cwd: &Path, args: &[&str]) -> Command {
    git_prog("git", cwd, args)
}

/// `git` run from exactly `program` (the binary the floor probed, RG-54).
pub(crate) fn git_prog(program: impl AsRef<std::ffi::OsStr>, cwd: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(program);
    c.current_dir(cwd)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.untrackedCache=false",
        ])
        .args(args);
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("GIT_") {
            c.env_remove(k);
        }
    }
    // no download, no prompt (ST-225 R-4, .ctdd/stories/ST-225/engine/02_plan.md)
    c.env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_OPTIONAL_LOCKS", "0");
    c
}

thread_local! {
    static UNTIL: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with every `git` of this thread that goes through `run` or the capped reads killed
/// at `until` (their callers then see a failure).
pub fn within<T>(until: std::time::Instant, f: impl FnOnce() -> T) -> T {
    let before = UNTIL.replace(Some(until));
    let out = f();
    UNTIL.set(before);
    out
}

/// Kills `child` at the thread's `within` deadline unless dropped first; nothing when none is set.
pub(crate) struct Watch(Option<std::sync::Arc<std::sync::atomic::AtomicBool>>);

impl Watch {
    pub(crate) fn of(child: &std::process::Child) -> Watch {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        let Some(until) = UNTIL.get() else {
            return Watch(None);
        };
        let (done, id) = (std::sync::Arc::new(AtomicBool::new(false)), child.id());
        let flag = done.clone();
        std::thread::spawn(move || {
            while !flag.load(Relaxed) {
                if std::time::Instant::now() >= until {
                    // ponytail: unix only (`kill`); elsewhere the call is not cut
                    let _ = Command::new("kill").args(["-9", &id.to_string()]).status();
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        });
        Watch(Some(done))
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(d) = &self.0 {
            d.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Runs `git`; `Err` carries git's first stderr line (or why it did not start).
pub(crate) fn run(cwd: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let child = git(cwd, args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run git ({e})"))?;
    let _watch = Watch::of(&child);
    let out = child
        .wait_with_output()
        .map_err(|e| format!("cannot run git ({e})"))?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err.lines().next().unwrap_or("git failed").to_string())
}

/// `git rev-parse --show-toplevel` from `cwd`.
pub fn root(cwd: &Path) -> Result<PathBuf, ActionError> {
    match run(cwd, &["rev-parse", "--show-toplevel"]) {
        Ok(out) => Ok(PathBuf::from(String::from_utf8_lossy(&out).trim_end())),
        Err(e)
            if e.contains("not a git repository") || e.contains("must be run in a work tree") =>
        {
            let dir = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
            Err(not_a_repository(&dir.display().to_string()))
        }
        Err(e) => Err(repository_unreadable(&e)),
    }
}

/// The commit of `HEAD`; `None` when there is none.
pub fn head(root: &Path) -> Option<String> {
    let out = run(root, &["rev-parse", "HEAD"]).ok()?;
    Some(String::from_utf8_lossy(&out).trim_end().to_string())
}

/// No tracked change, and no untracked file under `under`; no program the config names runs
/// (docs/contract/ST-209.md). Anything that cannot be read is not clean.
pub fn clean(root: &Path, under: &[&str]) -> bool {
    let Some(off) = filters_off(root) else {
        return false;
    };
    // `dirty`: git would run its own `status` inside each submodule, under that config
    let mut status = git(
        root,
        &[
            "status",
            "--porcelain",
            "--untracked-files=no",
            "--ignore-submodules=dirty",
        ],
    );
    // not `-c`: a filter name may hold `=`
    status
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_CONFIG_COUNT", off.len().to_string());
    for (i, (key, value)) in off.iter().enumerate() {
        status.env(format!("GIT_CONFIG_KEY_{i}"), key);
        status.env(format!("GIT_CONFIG_VALUE_{i}"), value);
    }
    let mut untracked = vec!["ls-files", "--others", "--exclude-standard", "--"];
    untracked.extend(under);
    status
        .output()
        .is_ok_and(|o| o.status.success() && o.stdout.is_empty())
        && run(root, &untracked).is_ok_and(|o| o.is_empty())
}

/// The overrides that switch off every filter program; `None` when the config cannot be read.
fn filters_off(root: &Path) -> Option<Vec<(String, &'static str)>> {
    let args = ["config", "-z", "--name-only", "--get-regexp", "^filter\\."];
    let out = git(root, &args).output().ok()?;
    // 1: no such key
    if !matches!(out.status.code(), Some(0 | 1)) {
        return None;
    }
    let keys = String::from_utf8(out.stdout).ok()?;
    let off = keys.split('\0').filter_map(|key| {
        let value = match key.rsplit_once('.')?.1 {
            "clean" | "process" => "",
            "required" => "false",
            _ => return None,
        };
        Some((key.to_string(), value))
    });
    Some(off.collect())
}

/// Files git does not ignore, listed at `root`, sorted. Directories (submodules, nested
/// repositories) and tracked files missing on disk are left out.
pub fn list(root: &Path) -> Result<Vec<String>, ActionError> {
    let out = run(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )
    .map_err(|e| repository_unreadable(&e))?;
    let mut paths: Vec<String> = out
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| on_disk(root, p))
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// Whether `list` keeps `path`: on disk and not a directory.
fn on_disk(root: &Path, path: &str) -> bool {
    fs::symlink_metadata(root.join(path)).is_ok_and(|m| !m.is_dir())
}

/// Refuses when a sparse checkout leaves out of the disk a tracked file that `needed` accepts.
/// A tracked file missing for another reason was deleted: `list` leaves it out.
pub fn refuse_left_out(root: &Path, needed: impl Fn(&str) -> bool) -> Result<(), ActionError> {
    let out =
        run(root, &["ls-files", "-z", "-t", "--cached"]).map_err(|e| repository_unreadable(&e))?;
    let left: Vec<String> = out
        .split(|b| *b == 0)
        .filter_map(|e| e.strip_prefix(b"S "))
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| needed(p) && !on_disk(root, p))
        .collect();
    let Some(first) = left.first() else {
        return Ok(());
    };
    Err(repository_unreadable(&format!(
        "the sparse checkout leaves out files this action reads ({first}, {} in all); run `git sparse-checkout disable`",
        left.len()
    )))
}

/// Reads `rel` under `root`; symbolic links are not followed (D-8).
pub fn read_file(root: &Path, rel: &str) -> Result<String, FileProblem> {
    let full = root.join(rel);
    let meta = fs::symlink_metadata(&full).map_err(|_| FileProblem::CannotRead)?;
    if meta.file_type().is_symlink() {
        return Err(FileProblem::Symlink);
    }
    if !meta.is_file() {
        return Err(FileProblem::CannotRead);
    }
    let bytes = fs::read(&full).map_err(|_| FileProblem::CannotRead)?;
    String::from_utf8(bytes).map_err(|_| FileProblem::NotUtf8)
}

fn cannot_read(reason: &str) -> Issue {
    Issue {
        line: 0,
        column: 0,
        text: format!("cannot read the file ({reason})"),
    }
}

/// The invariants file by path, ignored or not (D-15); `Ok(None)` when absent (RG-ST22-1.1).
pub fn read_invariants(root: &Path) -> Result<Option<String>, Issue> {
    let full = root.join(PATH);
    let meta = match fs::symlink_metadata(&full) {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
            return Err(cannot_read("permission denied"));
        }
        Err(_) => return Err(cannot_read("not a regular file")),
    };
    if meta.file_type().is_symlink() {
        return Err(cannot_read("symbolic link"));
    }
    if !meta.is_file() {
        return Err(cannot_read("not a regular file"));
    }
    let bytes = fs::read(&full).map_err(|e| {
        cannot_read(if e.kind() == ErrorKind::PermissionDenied {
            "permission denied"
        } else {
            "not a regular file"
        })
    })?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| cannot_read("not valid UTF-8"))
}

/// Refuses a revision git could read as an option (RG-ST24-1).
pub fn check_rev(rev: &str) -> Result<(), ActionError> {
    if rev.is_empty() || rev.starts_with('-') {
        return Err(base_invalid());
    }
    Ok(())
}

/// Full sha of `git merge-base <rev> HEAD` (RG-ST24-2).
pub fn merge_base(root: &Path, rev: &str) -> Result<String, ActionError> {
    merge_base_at(root, rev, "HEAD")
}

/// `merge_base` against the commit `head` instead of `HEAD`.
pub fn merge_base_at(root: &Path, rev: &str, head: &str) -> Result<String, ActionError> {
    check_rev(rev)?;
    let spec = format!("{rev}^{{commit}}");
    let sha = run(root, &["rev-parse", "--verify", "--end-of-options", &spec])
        .and_then(|o| {
            run(
                root,
                &["merge-base", String::from_utf8_lossy(&o).trim(), head],
            )
        })
        .map_err(|_| base_unreadable(rev))?;
    Ok(String::from_utf8_lossy(&sha).trim().to_string())
}

/// Why a revision gave no invariants text.
#[derive(Debug, PartialEq, Eq)]
pub enum NoInvariants {
    /// Git could not read it: what it declares is unknown.
    Unreadable(String),
    /// Read, and not a file the check accepts.
    Refused(Issue),
}

/// The invariants file as a blob of `sha`, no checkout (RG-ST24-3); `Ok(None)` when absent.
pub fn read_invariants_at(root: &Path, sha: &str) -> Result<Option<String>, NoInvariants> {
    let tree = run(root, &["ls-tree", "-z", sha, "--", PATH]).map_err(NoInvariants::Unreadable)?;
    let Some(entry) = tree.split(|b| *b == 0).find(|e| !e.is_empty()) else {
        return Ok(None);
    };
    if !entry.starts_with(b"100644 blob ") && !entry.starts_with(b"100755 blob ") {
        let link = entry.starts_with(b"120000 ");
        return Err(NoInvariants::Refused(cannot_read(if link {
            "symbolic link"
        } else {
            "not a regular file"
        })));
    }
    let blob = run(root, &["cat-file", "blob", &format!("{sha}:{PATH}")])
        .map_err(NoInvariants::Unreadable)?;
    String::from_utf8(blob)
        .map(Some)
        .map_err(|_| NoInvariants::Refused(cannot_read("not valid UTF-8")))
}

/// Tracked paths that differ between `sha` and the working tree, sorted (RG-ST24-7).
pub fn changed(root: &Path, sha: &str) -> Result<Vec<String>, ActionError> {
    diff_names(root, &[sha, "--"])
}

/// Paths that differ between the commits `from` and `to`, sorted.
pub fn changed_between(root: &Path, from: &str, to: &str) -> Result<Vec<String>, ActionError> {
    diff_names(root, &[from, to])
}

fn diff_names(root: &Path, revs: &[&str]) -> Result<Vec<String>, ActionError> {
    let mut args = vec!["diff", "--name-only", "--no-renames", "-z"];
    args.extend(revs);
    let out = run(root, &args).map_err(|e| repository_unreadable(&e))?;
    let mut paths: Vec<String> = out
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub fn snapshot(root: &Path, paths: Vec<String>) -> Snapshot<'_> {
    let root = root.to_path_buf();
    Snapshot::new(paths, move |rel| read_file(&root, rel))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_git_command_forbids_downloads_and_prompts() {
        let c = git_prog("git", Path::new("."), &[]);
        let env = |k: &str| c.get_envs().find(|(n, _)| *n == k).and_then(|(_, v)| v);
        assert_eq!(env("GIT_NO_LAZY_FETCH"), Some("1".as_ref()));
        assert_eq!(env("GIT_TERMINAL_PROMPT"), Some("0".as_ref()));
    }
}
