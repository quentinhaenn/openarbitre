//! I/O shell: repository root, file listing through `git`, disk reads (RG-ST22-2.2, 2.9).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::ActionError;

use crate::facts::{FileProblem, Snapshot};
use crate::invariants::{Issue, PATH};
use crate::report::{not_a_repository, repository_unreadable};

/// `git` that reads neither the machine's config nor `GIT_*` variables and runs nothing
/// the repository's own config names (INV-ST22-16, archi m-C).
pub(crate) fn git(cwd: &Path, args: &[&str]) -> Command {
    let mut c = Command::new("git");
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
    c.env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_OPTIONAL_LOCKS", "0");
    c
}

/// Runs `git`; `Err` carries git's first stderr line (or why it did not start).
pub(crate) fn run(cwd: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = git(cwd, args)
        .output()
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
        .filter(|p| fs::symlink_metadata(root.join(p)).is_ok_and(|m| !m.is_dir()))
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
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

pub fn snapshot(root: &Path, paths: Vec<String>) -> Snapshot<'_> {
    let root = root.to_path_buf();
    Snapshot::new(paths, move |rel| read_file(&root, rel))
}
