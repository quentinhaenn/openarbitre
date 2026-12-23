//! Git shell at a sha: data-only checkout, zones files, base, main tree, origin (ST-64 RG-ST64-8, 9).

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};

use crate::facts::{FileProblem, Snapshot};
use crate::reads::ReadError;
use crate::repo::{git, git_prog, run};

fn text(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out).into_owned()
}

fn rev_ok(sha: &str) -> Result<(), String> {
    if sha.is_empty() || sha.starts_with('-') {
        return Err(format!("invalid revision {sha:?}"));
    }
    Ok(())
}

pub(crate) struct Entry {
    mode: String,
    kind: String,
    pub(crate) oid: String,
    pub(crate) path: String,
}

/// The entries `git ls-tree -z` prints.
pub(crate) fn tree_entries(root: &Path, args: &[&str]) -> Result<Vec<Entry>, String> {
    // The tree the diff was built on, never a replaced one (RG-24, RG-25).
    let args: Vec<&str> = ["--no-replace-objects"]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    let out = text(run(root, &args)?);
    Ok(out
        .split('\0')
        .filter_map(|e| {
            let (meta, path) = e.split_once('\t')?;
            let mut m = meta.split(' ');
            Some(Entry {
                mode: m.next()?.into(),
                kind: m.next()?.into(),
                oid: m.next()?.into(),
                path: path.into(),
            })
        })
        .collect())
}

/// One lazily spawned `git cat-file --batch`, killed on drop.
struct Batch {
    root: PathBuf,
    live: Option<(Child, ChildStdin, BufReader<ChildStdout>)>,
}

impl Batch {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            live: None,
        }
    }

    /// The bytes of the blob `oid`; `None` when absent or the pipe failed.
    fn blob(&mut self, oid: &str) -> Option<Vec<u8>> {
        self.blob_capped(oid, u64::MAX)?
    }

    /// Like `blob`; `Some(None)` when the blob is over `max` bytes: drained into a sink, nothing allocated, the pipe stays up.
    fn blob_capped(&mut self, oid: &str, max: u64) -> Option<Option<Vec<u8>>> {
        if self.live.is_none() {
            let mut c = git(&self.root, &["--no-replace-objects", "cat-file", "--batch"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let (i, o) = (c.stdin.take()?, c.stdout.take()?);
            self.live = Some((c, i, BufReader::new(o)));
        }
        let (_, stdin, stdout) = self.live.as_mut()?;
        let got = (|| {
            writeln!(stdin, "{oid}").ok()?;
            let mut head = String::new();
            stdout.read_line(&mut head).ok()?;
            // `<oid> blob <size>`: another object under a file's mode is refused, as `cat-file blob` does
            let mut fields = head.split(' ').skip(1);
            fields.next().filter(|kind| *kind == "blob")?;
            let size: u64 = fields.next()?.trim().parse().ok()?;
            if size > max {
                let n = std::io::copy(&mut stdout.by_ref().take(size + 1), &mut std::io::sink())
                    .ok()?;
                return (n == size + 1).then_some(None);
            }
            let mut buf = vec![0; usize::try_from(size).ok()? + 1];
            stdout.read_exact(&mut buf).ok()?;
            buf.pop();
            Some(Some(buf))
        })();
        if got.is_none() {
            self.kill();
        }
        got
    }

    fn kill(&mut self) {
        if let Some((mut c, ..)) = self.live.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        self.kill();
    }
}

/// The tracked files of the tree of `sha` as an in-memory snapshot: no checkout.
pub fn read_tree(root: &Path, sha: &str) -> Result<Snapshot<'static>, String> {
    tree_snapshot(root, sha, u64::MAX, Rc::default())
}

/// `read_tree` where a blob over `MAX_READ` bytes reads as `CannotRead` (that file only, never the run) and no byte of it is allocated (RG-5, RG-30).
/// A read of one of its files that fails raises `failed`.
pub fn read_tree_capped(
    root: &Path,
    sha: &str,
    failed: Rc<Cell<bool>>,
) -> Result<Snapshot<'static>, String> {
    tree_snapshot(root, sha, MAX_READ, failed)
}

fn tree_snapshot(
    root: &Path,
    sha: &str,
    max: u64,
    failed: Rc<Cell<bool>>,
) -> Result<Snapshot<'static>, String> {
    rev_ok(sha)?;
    let entries = tree_entries(root, &["ls-tree", "-r", "-z", "--full-tree", sha])?;
    let files: BTreeMap<String, (String, bool)> = entries
        .into_iter()
        .filter(|e| matches!(e.mode.as_str(), "100644" | "100755" | "120000"))
        .map(|e| (e.path, (e.oid, e.mode == "120000")))
        .collect();
    let paths = files.keys().cloned().collect();
    let batch = Mutex::new(Batch::new(root));
    Ok(Snapshot::new(paths, move |rel| {
        let (oid, link) = files.get(rel).ok_or(FileProblem::CannotRead)?;
        if *link {
            return Err(FileProblem::Symlink);
        }
        let mut b = batch.lock().unwrap_or_else(|e| e.into_inner());
        let read = b.blob_capped(oid, max);
        if read.is_none() {
            failed.set(true);
        }
        let bytes = read.flatten().ok_or(FileProblem::CannotRead)?;
        String::from_utf8(bytes).map_err(|_| FileProblem::NotUtf8)
    }))
}

/// Mode (`100644`, `100755`, `120000`, `160000`) of each of `paths` that exists in the tree of `sha`; literal pathspecs.
pub fn modes_at(
    root: &Path,
    sha: &str,
    paths: &[String],
) -> Result<BTreeMap<String, String>, String> {
    rev_ok(sha)?;
    if paths.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut args = vec![sha, "--"];
    args.extend(paths.iter().map(String::as_str));
    Ok(ls_tree(root, &args)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter_map(|(mode, _, p)| Some((String::from_utf8(p).ok()?, mode)))
        .collect())
}

/// The `.ctdd/stories/<story>/zones.toml` files of the tree of `sha`, as `(path, text)`.
pub fn zone_files(root: &Path, sha: &str) -> Result<Vec<(String, String)>, String> {
    rev_ok(sha)?;
    let mut batch = Batch::new(root);
    let mut files = Vec::new();
    for e in tree_entries(root, &["ls-tree", "-r", "-z", sha])? {
        let parts: Vec<&str> = e.path.split('/').collect();
        if !matches!(parts[..], [".ctdd", "stories", _, "zones.toml"]) {
            continue;
        }
        files.push((e.path.clone(), utf8(&mut batch, &e)?));
    }
    Ok(files)
}

fn utf8(batch: &mut Batch, e: &Entry) -> Result<String, String> {
    let blob = (e.kind == "blob")
        .then(|| batch.blob(&e.oid))
        .flatten()
        .ok_or_else(|| format!("{}: cannot read the file", e.path))?;
    String::from_utf8(blob).map_err(|_| format!("{}: not valid UTF-8", e.path))
}

/// Every file path of the tree of `sha`.
pub fn tree_files(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    rev_ok(sha)?;
    let listed = text(run(
        root,
        &[
            "--no-replace-objects",
            "ls-tree",
            "-r",
            "--name-only",
            "-z",
            sha,
        ],
    )?);
    Ok(listed
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(String::from)
        .collect())
}

/// The text of the file `path` in the tree of `sha`; `None` when absent.
pub fn blob_at(root: &Path, sha: &str, path: &str) -> Result<Option<String>, String> {
    rev_ok(sha)?;
    let args = ["ls-tree", "-z", sha, "--", path];
    let Some(entry) = tree_entries(root, &args)?.pop() else {
        return Ok(None);
    };
    utf8(&mut Batch::new(root), &entry).map(Some)
}

fn has_ref(root: &Path, name: &str) -> bool {
    run(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{name}^{{commit}}"),
        ],
    )
    .is_ok()
}

/// `origin/main` if it exists, else `main`, else `None`.
pub fn default_base(root: &Path) -> Option<String> {
    ["origin/main", "main"]
        .into_iter()
        .find(|r| has_ref(root, r))
        .map(String::from)
}

/// The main working tree of the repository (the git directory for a bare one), also from a linked worktree.
pub fn main_tree(root: &Path) -> Result<PathBuf, String> {
    worktrees(root)?
        .into_iter()
        .next()
        .ok_or_else(|| "no main working tree".into())
}

/// Every working tree git lists for the repository of `root`, the main one first.
pub fn worktrees(root: &Path) -> Result<Vec<PathBuf>, String> {
    let out = text(run(root, &["worktree", "list", "--porcelain"])?);
    Ok(out
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .map(PathBuf::from)
        .collect())
}

/// `(owner, repo)` of a GitHub remote URL, lowercased: `git@github.com:o/r(.git)`,
/// `https://github.com/o/r(.git)`, `ssh://git@github.com/o/r(.git)`; anything else is `None`.
pub fn parse_origin(url: &str) -> Option<(String, String)> {
    let url = url.trim().to_ascii_lowercase();
    let path = [
        "git@github.com:",
        "https://github.com/",
        "ssh://git@github.com/",
    ]
    .iter()
    .find_map(|p| url.strip_prefix(p))?;
    let path = path.strip_suffix('/').unwrap_or(path);
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repo) = path.split_once('/')?;
    let ok = |s: &str| {
        !matches!(s, "" | "." | "..")
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (ok(owner) && ok(repo)).then(|| (owner.into(), repo.into()))
}

/// `parse_origin` of the raw `remote.origin.url` (`insteadOf` rewrites are not applied).
pub fn origin_repo(root: &Path) -> Option<(String, String)> {
    let out = run(root, &["config", "--get", "remote.origin.url"]).ok()?;
    parse_origin(&text(out))
}

/// Full sha of the commit `rev` names (`None` when it names none).
pub fn commit_sha(root: &Path, rev: &str) -> Option<String> {
    rev_ok(rev).ok()?;
    let spec = format!("{rev}^{{commit}}");
    let out = run(root, &["rev-parse", "--verify", "--end-of-options", &spec]).ok()?;
    Some(text(out).trim().to_string())
}

/// Whether `sha` is a commit of the repository.
pub fn has_commit(root: &Path, sha: &str) -> bool {
    rev_ok(sha).is_ok() && run(root, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
}

/// Largest blob a read returns, in bytes (RG-5).
pub const MAX_READ: u64 = 1_048_576;

/// Most files `list_files` returns before `list_too_large` (RG-9, RG-50).
pub const MAX_LIST: usize = 20_000;
/// Byte cap of one `ls-tree` output: 20 000 entries of a 4 096-byte path and 64 bytes of metadata, rounded up.
pub const MAX_LS_BYTES: u64 = 100 * 1024 * 1024;

/// Oldest git a B.1 call runs on (RG-54).
pub const MIN_GIT: (u32, u32, u32) = (2, 45, 0);

/// A regular file entry of a tree (mode 100644 or 100755).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    pub oid: String,
    pub executable: bool,
}

/// The git binary a process runs: its absolute path and version (RG-54).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitBinary {
    pub path: PathBuf,
    pub version: String,
}

/// `(major, minor, patch)` of `git version X.Y.Z[...]`; `None` when it does not parse.
pub fn parse_git_version(out: &str) -> Option<(u32, u32, u32)> {
    let token = out
        .trim()
        .strip_prefix("git version ")?
        .split_whitespace()
        .next()?;
    let mut parts = token.split('.');
    let mut num = || {
        let p = parts.next()?;
        let digits = p.len() - p.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        p[..digits].parse().ok()
    };
    Some((num()?, num()?, num()?))
}

/// Runs `<path> --version` (no cache) and checks the floor `MIN_GIT`.
pub fn probe_git(path: &Path) -> Result<GitBinary, ReadError> {
    let shown = path.display();
    let unsupported = |why: String| ReadError::GitUnsupported(format!("{shown}: {why}"));
    let out = std::process::Command::new(path)
        .arg("--version")
        .output()
        .map_err(|e| unsupported(format!("cannot run ({e})")))?;
    let banner = String::from_utf8_lossy(&out.stdout);
    let banner = banner.trim();
    match parse_git_version(banner) {
        Some(v) if out.status.success() && v >= MIN_GIT => Ok(GitBinary {
            path: path.to_path_buf(),
            version: banner["git version ".len()..]
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .into(),
        }),
        _ => Err(unsupported(format!(
            "reports {banner:?}, needs git 2.45.0 or later"
        ))),
    }
}

/// A regular file the shell would run (`execvp` skips the others).
fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    let mode_ok = |m: &std::fs::Metadata| {
        std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0
    };
    #[cfg(not(unix))]
    let mode_ok = |_: &std::fs::Metadata| true;
    p.metadata().is_ok_and(|m| m.is_file() && mode_ok(&m))
}

/// The `PATH` git, probed once per process (RG-54).
pub fn git_binary() -> Result<&'static GitBinary, ReadError> {
    static PROBE: OnceLock<Result<GitBinary, ReadError>> = OnceLock::new();
    PROBE
        .get_or_init(|| {
            let path = std::env::var_os("PATH")
                .into_iter()
                .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
                .filter_map(|d| std::path::absolute(d.join("git")).ok())
                .find(|c| is_executable(c))
                .ok_or_else(|| ReadError::GitUnsupported("no git on PATH".into()))?;
            probe_git(&path)
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// One no-network git call, floor checked, run from the probed binary (RG-49, 54).
fn read_run(root: &Path, args: &[&str]) -> Result<Vec<u8>, ReadError> {
    read_run_capped(root, args, u64::MAX)
}

// ponytail: no wall-clock timeout: a FIFO `include.path` hangs the call; add a watchdog that kills the child.
/// `read_run` whose stdout is cut at `cap` bytes: more is `ListTooLarge` (the child is killed).
fn read_run_capped(root: &Path, args: &[&str], cap: u64) -> Result<Vec<u8>, ReadError> {
    read_run_env(root, args, cap, &[])
}

/// `read_run_capped` with `env` added to the child's environment.
fn read_run_env(
    root: &Path,
    args: &[&str],
    cap: u64,
    env: &[(&str, &str)],
) -> Result<Vec<u8>, ReadError> {
    let bin = git_binary()?;
    let mut cmd = git_prog(
        &bin.path,
        root,
        &[
            "--no-lazy-fetch",
            "--no-replace-objects",
            "--literal-pathspecs",
        ],
    );
    cmd.args(args)
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| ReadError::Git(format!("cannot run git ({e})")))?;
    let _watch = crate::repo::Watch::of(&child);
    let mut out = Vec::new();
    let read = child
        .stdout
        .take()
        .map(|o| o.take(cap.saturating_add(1)).read_to_end(&mut out));
    if out.len() as u64 > cap {
        let _ = child.kill();
        let _ = child.wait();
        return Err(ReadError::ListTooLarge);
    }
    let done = child
        .wait_with_output()
        .map_err(|e| ReadError::Git(format!("cannot run git ({e})")))?;
    if let Some(Err(e)) = read {
        return Err(ReadError::Git(format!("cannot read git output ({e})")));
    }
    if done.status.success() {
        return Ok(out);
    }
    let err = String::from_utf8_lossy(&done.stderr);
    Err(ReadError::Git(
        err.lines().next().unwrap_or("git failed").into(),
    ))
}

/// The common git dir named by `rev-parse --git-common-dir` output `out` (raw bytes).
pub fn common_dir_of(root: &Path, out: &[u8]) -> PathBuf {
    let out = out.strip_suffix(b"\n").unwrap_or(out);
    #[cfg(unix)]
    let dir = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(out).to_owned();
    // ponytail: non-unix paths are read lossily; a non-UTF-8 common dir is misresolved there.
    #[cfg(not(unix))]
    let dir = std::ffi::OsString::from(String::from_utf8_lossy(out).into_owned());
    root.join(dir)
}

/// Whether a `remote.*.promisor` value (`None` for a bare key) is true, as git reads booleans.
fn is_true(value: Option<&str>) -> bool {
    !matches!(
        value.map(str::to_ascii_lowercase).as_deref(),
        Some("false" | "no" | "off" | "0" | "")
    )
}

/// Whether one `git config --null --list` entry is a partial-clone signal (RG-49).
fn config_signal(key: &str, value: Option<&str>) -> bool {
    key == "extensions.partialclone"
        || key.strip_prefix("remote.").is_some_and(|rest| {
            rest.strip_suffix(".partialclonefilter").is_some()
                || (rest.strip_suffix(".promisor").is_some() && is_true(value))
        })
}

/// Whether a file name ends in `.promisor`, on its raw bytes.
pub fn is_promisor_name(name: &std::ffi::OsStr) -> bool {
    #[cfg(unix)]
    return <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::as_bytes(name)
        .ends_with(b".promisor");
    // ponytail: non-unix names are matched lossily; a non-UTF-8 `.promisor` name slips through there.
    #[cfg(not(unix))]
    return name.to_string_lossy().ends_with(".promisor");
}

/// A guard read, cut at 1 MiB: more is a refusal (`Git`), never `ListTooLarge`.
fn guard_run(root: &Path, args: &[&str]) -> Result<Vec<u8>, ReadError> {
    read_run_capped(root, args, 1 << 20).map_err(|e| match e {
        ReadError::ListTooLarge => ReadError::Git("config too large".into()),
        other => other,
    })
}

/// Whether the common dir's `objects/pack` holds a `.promisor` file; a missing directory is no.
fn promisor_pack(root: &Path, git: GuardGit) -> Result<bool, ReadError> {
    let raw = git(
        root,
        &["--no-replace-objects", "rev-parse", "--git-common-dir"],
    )?;
    let pack = common_dir_of(root, &raw).join("objects/pack");
    let entries = match std::fs::read_dir(&pack) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(ReadError::Git(format!("cannot read objects/pack ({e})"))),
    };
    for entry in entries {
        let name = entry
            .map_err(|e| ReadError::Git(format!("cannot read objects/pack ({e})")))?
            .file_name();
        if is_promisor_name(&name) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// How a guard runs git.
type GuardGit = fn(&Path, &[&str]) -> Result<Vec<u8>, ReadError>;

/// `partial_clone_guard` without the version floor: it reads the configuration and the pack directory, no object.
pub(crate) fn partial_clone_guard_any_git(root: &Path) -> Result<(), ReadError> {
    refuse_partial(root, |root, args| run(root, args).map_err(ReadError::Git))
}

/// Refuses a partial clone: `extensions.partialClone`, a `remote.*.promisor` true, any `remote.*.partialclonefilter`,
/// or a `.promisor` file in the common dir's `objects/pack` (RG-49).
pub fn partial_clone_guard(root: &Path) -> Result<(), ReadError> {
    refuse_partial(root, guard_run)
}

fn refuse_partial(root: &Path, git: GuardGit) -> Result<(), ReadError> {
    let raw = git(
        root,
        &["--no-replace-objects", "config", "--null", "--list"],
    )?;
    let listed = String::from_utf8_lossy(&raw);
    let configured = listed.split('\0').any(|entry| {
        let (key, value) = match entry.split_once('\n') {
            Some((k, v)) => (k, Some(v)),
            None => (entry, None),
        };
        config_signal(key, value)
    });
    if configured || promisor_pack(root, git)? {
        return Err(ReadError::PartialCloneUnsupported);
    }
    Ok(())
}

/// RG-1: 40 lowercase hex or a full `refs/{heads,remotes,tags}/` name; nothing else.
pub fn rev_safe(rev: &str) -> Result<(), ReadError> {
    let hex = rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let named = rev.len() <= 200
        && ["refs/heads/", "refs/remotes/", "refs/tags/"]
            .iter()
            .any(|p| rev.starts_with(p))
        && rev
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
        && !rev.contains("..")
        && !rev.ends_with('/')
        && !rev.split('/').any(str::is_empty);
    if (hex && rev.bytes().any(|b| b != b'0')) || named {
        Ok(())
    } else {
        Err(ReadError::InvalidRev)
    }
}

/// The 40-hex commit `rev` names, read without network (RG-1).
pub fn resolve_commit(root: &Path, rev: &str) -> Result<String, ReadError> {
    rev_safe(rev)?;
    partial_clone_guard(root)?;
    let spec = format!("{rev}^{{commit}}");
    let out = read_run(root, &["rev-parse", "--verify", "--end-of-options", &spec]);
    match out {
        Err(ReadError::GitUnsupported(d)) => Err(ReadError::GitUnsupported(d)),
        Err(_) => Err(ReadError::InvalidRev),
        Ok(o) => Ok(text(o).trim().to_string()),
    }
}

/// `(mode, oid, path bytes)` of each `ls-tree -z` entry.
fn ls_tree(root: &Path, args: &[&str]) -> Result<Vec<(String, String, Vec<u8>)>, ReadError> {
    let mut full = vec!["ls-tree", "-z", "--full-tree"];
    full.extend(args);
    Ok(read_run_capped(root, &full, MAX_LS_BYTES)?
        .split(|b| *b == 0)
        .filter_map(|e| {
            let tab = e.iter().position(|b| *b == b'\t')?;
            let meta = String::from_utf8_lossy(&e[..tab]);
            let mut m = meta.split(' ');
            let (mode, _kind, oid) = (m.next()?, m.next()?, m.next()?);
            Some((mode.into(), oid.into(), e[tab + 1..].to_vec()))
        })
        .collect())
}

pub(crate) fn is_regular(mode: &str) -> bool {
    matches!(mode, "100644" | "100755")
}

/// The raw `diff-tree -z` records from the tree of commit `since` to that of `rev` (docs/contract/ST-239.md).
pub(crate) fn diff_trees(root: &Path, since: &str, rev: &str) -> Result<Vec<u8>, ReadError> {
    let args = [
        // attributes from the empty tree, so none of the working tree's changes the rename detection
        "--attr-source=4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        "diff-tree",
        "-r",
        "-z",
        "--raw",
        "--no-abbrev",
        "--find-renames=50%",
        "-l1000",
        "--ignore-submodules=none",
        since,
        rev,
    ];
    // an index that does not exist: git reads an absent one as empty
    let env = [("GIT_INDEX_FILE", "/var/empty/anvil-no-index")];
    read_run_env(root, &args, MAX_LS_BYTES, &env).map_err(|e| match e {
        ReadError::Git(_) => ReadError::ObjectNotLocal,
        other => other,
    })
}

/// The regular file `path` of the tree of commit `oid`, looked up literally (RG-2, 3).
pub fn entry_at(root: &Path, oid: &str, path: &str) -> Result<Blob, ReadError> {
    if path.is_empty() || path.contains('\0') {
        return Err(ReadError::PathAbsent);
    }
    ls_tree(root, &[oid, "--", path])?
        .into_iter()
        .find(|(mode, _, p)| p == path.as_bytes() && is_regular(mode))
        .map(|(mode, oid, _)| Blob {
            oid,
            executable: mode == "100755",
        })
        .ok_or(ReadError::PathAbsent)
}

/// The bytes of `blob`: size against `MAX_READ` first, no filter, no textconv, no fetch (RG-4, 5, 49).
pub fn read_at(root: &Path, blob: &Blob) -> Result<Vec<u8>, ReadError> {
    let missing = |e| match e {
        ReadError::Git(_) => ReadError::ObjectNotLocal,
        other => other,
    };
    let size = read_run(root, &["cat-file", "-s", &blob.oid]).map_err(missing)?;
    if text(size)
        .trim()
        .parse::<u64>()
        .map_err(|_| ReadError::ObjectNotLocal)?
        > MAX_READ
    {
        return Err(ReadError::TooLarge);
    }
    read_run(root, &["cat-file", "blob", &blob.oid]).map_err(missing)
}

/// Every regular file path of the tree of commit `oid`, byte-sorted, UTF-8 only (RG-9).
pub fn list_files(root: &Path, oid: &str) -> Result<Vec<String>, ReadError> {
    list_files_under(root, oid, "")
}

/// `list_files` restricted to the directory `under` (`""` = all); `MAX_LIST` counts the files listed (RG-9).
pub fn list_files_under(root: &Path, oid: &str, under: &str) -> Result<Vec<String>, ReadError> {
    let dir = format!("{under}/");
    let mut args = vec!["-r", oid];
    if !under.is_empty() {
        args.extend(["--", &dir]);
    }
    let mut files: Vec<String> = ls_tree(root, &args)?
        .into_iter()
        .filter(|(mode, ..)| is_regular(mode))
        .filter_map(|(_, _, p)| String::from_utf8(p).ok())
        .collect();
    if files.len() > MAX_LIST {
        return Err(ReadError::ListTooLarge);
    }
    files.sort_unstable();
    Ok(files)
}
