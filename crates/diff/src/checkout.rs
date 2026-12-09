//! Git shell at a sha: data-only checkout, zones files, base, main tree, origin (ST-64 RG-ST64-8, 9).

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::facts::{FileProblem, Snapshot};
use crate::repo::{git, run};

fn text(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out).into_owned()
}

fn rev_ok(sha: &str) -> Result<(), String> {
    if sha.is_empty() || sha.starts_with('-') {
        return Err(format!("invalid revision {sha:?}"));
    }
    Ok(())
}

/// Runs `f` on a throwaway checkout of the tracked files at `sha` (hooks off, LFS smudge off,
/// nothing executed), removed afterwards; a killed run's entry is pruned by the next call.
pub fn with_checkout<T>(root: &Path, sha: &str, f: impl FnOnce(&Path) -> T) -> Result<T, String> {
    static N: AtomicU32 = AtomicU32::new(0);
    rev_ok(sha)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = std::env::temp_dir().join(format!(
        "arbitre-checkout-{}-{nanos}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let tmp_arg = tmp.to_string_lossy().into_owned();
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let hooks = format!("core.hooksPath={null}");
    // Prune and remove delete entries and `.git/worktrees` under a concurrent add: they never overlap it.
    let lock = add_lock(root)?;
    let _ = run(root, &["worktree", "prune"]);
    let out = git(
        root,
        &[
            "-c", &hooks, "worktree", "add", "--detach", "--force", &tmp_arg, sha,
        ],
    )
    .env("GIT_LFS_SKIP_SMUDGE", "1")
    .output()
    .map_err(|e| format!("cannot run git ({e})"));
    drop(lock);
    let out = out?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err
            .lines()
            .find(|l| l.starts_with("fatal:") || l.starts_with("error:"))
            .or_else(|| err.lines().next());
        return Err(line.unwrap_or("git worktree add failed").into());
    }
    let result = f(&tmp);
    // Remove deletes `.git/worktrees` once empty, under a concurrent add: same lock.
    let _lock = add_lock(root).ok();
    if run(root, &["worktree", "remove", "--force", &tmp_arg]).is_err() {
        let _ = fs::remove_dir_all(&tmp);
        let _ = run(root, &["worktree", "prune"]);
    }
    Ok(result)
}

/// Exclusive lock on `<git common dir>/arbitre-checkout.lock`, across threads and processes; released on drop.
fn add_lock(root: &Path) -> Result<fs::File, String> {
    let dir = text(run(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?);
    let path = Path::new(dir.trim()).join("arbitre-checkout.lock");
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| format!("cannot open {} ({e})", path.display()))?;
    file.lock()
        .map_err(|e| format!("cannot lock {} ({e})", path.display()))?;
    Ok(file)
}

struct Entry {
    mode: String,
    kind: String,
    oid: String,
    path: String,
}

/// The entries `git ls-tree -z` prints.
fn tree_entries(root: &Path, args: &[&str]) -> Result<Vec<Entry>, String> {
    let out = text(run(root, args)?);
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
        if self.live.is_none() {
            let mut c = git(&self.root, &["cat-file", "--batch"])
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
            let size: usize = head.split(' ').nth(2)?.trim().parse().ok()?;
            let mut buf = vec![0; size + 1];
            stdout.read_exact(&mut buf).ok()?;
            buf.pop();
            Some(buf)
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
        let bytes = b.blob(oid).ok_or(FileProblem::CannotRead)?;
        String::from_utf8(bytes).map_err(|_| FileProblem::NotUtf8)
    }))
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
    let listed = text(run(root, &["ls-tree", "-r", "--name-only", "-z", sha])?);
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
    let out = text(run(root, &["worktree", "list", "--porcelain"])?);
    out.lines()
        .next()
        .and_then(|l| l.strip_prefix("worktree "))
        .map(PathBuf::from)
        .ok_or_else(|| "no main working tree".into())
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
