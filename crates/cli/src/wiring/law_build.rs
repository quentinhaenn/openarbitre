//! The build folder of `law.verify`, and the contents it was built from (docs/decisions/verify-stale-build.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime};

use anvil_core::ActionError;
use anvil_ctdd::revision::sha256_hex;
use anvil_diff::repo;
use serde_json::{Value, json};

const FORMAT: u64 = 1;
/// Date given to every artefact that must be built again: one second after 1970.
const AGED: i64 = 1_000_000_000;

/// A file as found: `hash` is `None` when it cannot be read.
#[derive(Clone, PartialEq)]
struct State {
    hash: Option<String>,
    mtime: i64,
    ctime: i64,
    inode: u64,
}

/// `None` when nothing is there, or a folder.
fn state(path: &Path) -> Option<State> {
    let link = fs::symlink_metadata(path).ok()?;
    let (meta, hash) = match fs::metadata(path) {
        Ok(m) if m.is_dir() => return None,
        Err(e) if e.kind() == ErrorKind::NotFound => return None,
        Ok(m) => (m, fs::read(path).ok().map(|b| sha256_hex(&b))),
        Err(_) => (link.clone(), None),
    };
    // of a link and its target, cargo reads the newer date
    Some(State {
        hash,
        mtime: nanos(&meta).max(nanos(&link)),
        ctime: changed(&meta).max(changed(&link)),
        inode: meta.ino(),
    })
}

fn nanos(m: &fs::Metadata) -> i64 {
    m.mtime()
        .saturating_mul(1_000_000_000)
        .saturating_add(m.mtime_nsec())
}

fn changed(m: &fs::Metadata) -> i64 {
    m.ctime()
        .saturating_mul(1_000_000_000)
        .saturating_add(m.ctime_nsec())
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}

/// Every file under `dir` that `keep` accepts, links not followed; rustc's `incremental` cache is left out.
fn walk(dir: &Path, keep: &dyn Fn(&str) -> bool, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        r => r?,
    };
    for e in entries {
        let e = e?;
        let (name, kind) = (e.file_name(), e.file_type()?);
        let name = name.to_string_lossy();
        if kind.is_dir() && name != "incremental" {
            walk(&e.path(), keep, out)?;
        } else if kind.is_file() && keep(&name) {
            out.push(e.path());
        }
    }
    Ok(())
}

/// `path` without `.` and `..`, links not resolved.
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => drop(out.pop()),
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// What the build folder says of itself.
#[derive(Default)]
struct Built {
    /// Files the compiler read: relative to the checkout, or absolute outside it.
    inputs: BTreeSet<String>,
    /// Moves whenever something was compiled: rustc writes a dep-info file each time.
    stamp: String,
}

fn built(root: &Path, folder: &Path) -> std::io::Result<Built> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|h| h.join(".cargo")));
    // immutable for cargo too
    let skipped: Vec<PathBuf> = home
        .iter()
        .flat_map(|h| [h.join("registry"), h.join("git")])
        .chain([folder.to_path_buf()])
        .collect();
    let mut files = Vec::new();
    walk(folder, &|n| n.ends_with(".d"), &mut files)?;
    files.sort();
    let (mut inputs, mut dates) = (BTreeSet::new(), String::new());
    for f in files {
        dates.push_str(&format!("{} {}\n", f.display(), nanos(&fs::metadata(&f)?)));
        // rustc gives each source a line of its own, `<path>:`
        for line in String::from_utf8_lossy(&fs::read(&f)?).lines() {
            let Some(name) = line.strip_suffix(':').filter(|l| !l.starts_with('#')) else {
                continue;
            };
            let full = plain(&root.join(name.replace("\\ ", " ")));
            if !skipped.iter().any(|s| full.starts_with(s)) {
                let name = full.strip_prefix(root).unwrap_or(&full);
                inputs.insert(name.to_string_lossy().into_owned());
            }
        }
    }
    Ok(Built {
        inputs,
        stamp: sha256_hex(dates.as_bytes()),
    })
}

/// The files a build may depend on.
struct Watched {
    /// Folders of the packages, `""` for one at the top.
    packages: Vec<String>,
    /// A build script or a procedural macro of ours can read any file without saying so.
    any: bool,
}

impl Watched {
    fn of(root: &Path, names: &[String], inputs: &BTreeSet<String>) -> Self {
        let mut packages = Vec::new();
        let mut any = names
            .iter()
            .chain(inputs)
            .any(|n| n.rsplit('/').next() == Some("build.rs"));
        for n in names {
            let Some(dir) = n
                .strip_suffix("Cargo.toml")
                .filter(|d| d.is_empty() || d.ends_with('/'))
            else {
                continue;
            };
            let text = fs::read_to_string(root.join(n)).unwrap_or_default();
            let mut lines = text.lines().map(str::trim);
            any |= lines.clone().any(|l| {
                l.contains("proc-macro")
                    || l.contains("proc_macro")
                    || l.strip_prefix("build")
                        .is_some_and(|r| r.trim_start().starts_with('='))
            });
            if !dir.is_empty() || lines.any(|l| l.starts_with("[package")) {
                packages.push(dir.to_string());
            }
        }
        Watched { packages, any }
    }

    fn has(&self, name: &str) -> bool {
        self.any || self.packages.iter().any(|p| name.starts_with(p.as_str()))
    }
}

/// Whether `name` is in a vendored package: cargo never looks at those files again.
fn vendored(root: &Path, name: &str) -> bool {
    root.join(name)
        .ancestors()
        .skip(1)
        .any(|d| d.join(".cargo-checksum.json").is_file())
}

/// Change time and inode of the folders above `names`, below `root`: a folder put in place of another shows on its parent.
fn folders<'a>(
    root: &Path,
    names: impl Iterator<Item = &'a String>,
) -> BTreeMap<PathBuf, (i64, u64)> {
    let mut out = BTreeMap::new();
    for n in names.filter(|n| !n.starts_with('/')) {
        for d in Path::new(n).ancestors().skip(1) {
            if d.as_os_str().is_empty() || out.contains_key(d) {
                break;
            }
            if let Ok(m) = fs::metadata(root.join(d)) {
                out.insert(d.to_path_buf(), (changed(&m), m.ino()));
            }
        }
    }
    out
}

/// What the last run left beside the folder.
///
/// For each file: any artefact of the folder that reads it was built from this content, or is older than this date.
struct Record {
    end: i64,
    stamp: String,
    files: BTreeMap<String, (String, i64)>,
}

fn read_record(path: &Path) -> Option<Record> {
    let v: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    if v["format"].as_u64() != Some(FORMAT) {
        return None;
    }
    let files = v["files"].as_object()?.iter().map(|(n, s)| {
        let state = (s[0].as_str()?.to_string(), s[1].as_i64()?);
        Some((n.clone(), state))
    });
    Some(Record {
        end: v["end"].as_i64()?,
        stamp: v["stamp"].as_str()?.to_string(),
        files: files.collect::<Option<_>>()?,
    })
}

/// What must be done before cargo can be trusted with the folder.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Doubt {
    None,
    /// Every crate read from the disk is built again, rustc's cache kept.
    Age,
    /// Everything is built again.
    Remove,
}

fn doubt(
    root: &Path,
    record: Option<&Record>,
    built: &Built,
    watched: &Watched,
    files: &BTreeMap<String, State>,
) -> Doubt {
    let Some(record) = record.filter(|r| r.stamp == built.stamp) else {
        // unknown builds: a vendored file may have changed under them
        let found = files.keys().any(|n| vendored(root, n));
        return if found { Doubt::Remove } else { Doubt::Age };
    };
    let mut found = Doubt::None;
    let all: BTreeSet<&String> = files.keys().chain(record.files.keys()).collect();
    for name in all {
        let (was, is) = (record.files.get(name), files.get(name));
        let same = matches!((was, is), (Some((hash, date)), Some(s))
            if s.hash.as_ref() == Some(hash) && s.mtime >= *date);
        if same {
            continue;
        }
        if vendored(root, name) {
            return Doubt::Remove;
        }
        // an ordinary edit: newer than every artefact, cargo sees it
        let seen = !watched.any
            && built.inputs.contains(name)
            && was.is_some()
            && is.is_some_and(|s| s.mtime > record.end);
        if !seen {
            found = Doubt::Age;
        }
    }
    found
}

/// Makes every artefact older than any source: cargo then builds again what it reads from the disk.
fn age(folder: &Path) -> std::io::Result<()> {
    let mut files = Vec::new();
    // cargo never compares an object file
    walk(folder, &|n| !n.ends_with(".o"), &mut files)?;
    let date = SystemTime::UNIX_EPOCH + Duration::from_nanos(AGED.unsigned_abs());
    files
        .iter()
        .try_for_each(|f| File::open(f)?.set_modified(date))
}

/// The first folder no other run holds, and its lock: a run never waits for another, nor for the one whose test started it.
fn free(target: &Path) -> std::io::Result<(PathBuf, File)> {
    let mut n = 1;
    loop {
        let folder = match n {
            1 => target.join("law-verify"),
            n => target.join(format!("law-verify-{n}")),
        };
        let lock = File::create(folder.with_extension("lock"))?;
        match lock.try_lock() {
            Ok(()) => return Ok((folder, lock)),
            Err(TryLockError::WouldBlock) => n += 1,
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// The build folder, held by one `law.verify` at a time, ready for its cargo.
pub(super) struct Build {
    root: PathBuf,
    target: PathBuf,
    folder: PathBuf,
    start: i64,
    files: BTreeMap<String, State>,
    folders: BTreeMap<PathBuf, (i64, u64)>,
    _held: File,
}

impl Build {
    /// Takes a folder under `target`, then ages or removes what may not match the files of `root`.
    pub(super) fn open(root: &Path, target: &Path) -> Result<Build, ActionError> {
        let failed = |e: std::io::Error| {
            ActionError::refusal(
                "law_unwritable",
                format!(
                    "cannot prepare the build folder in {} ({e}); no test was run",
                    target.display()
                ),
            )
        };
        let root = root.canonicalize().map_err(failed)?;
        fs::create_dir_all(target).map_err(failed)?;
        let target = target.canonicalize().map_err(failed)?;
        let (folder, held) = free(&target).map_err(failed)?;
        let mut build = Build {
            folder,
            start: now(),
            files: BTreeMap::new(),
            folders: BTreeMap::new(),
            _held: held,
            root,
            target,
        };
        let record = read_record(&build.record());
        // a run that does not reach `close` leaves none
        match fs::remove_file(build.record()) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(e)),
            _ => {}
        }
        let built = built(&build.root, &build.folder).map_err(failed)?;
        let names = build.names()?;
        let watched = Watched::of(&build.root, &names, &built.inputs);
        build.files = names
            .iter()
            .filter(|n| watched.has(n))
            .chain(&built.inputs)
            .filter_map(|n| Some((n.clone(), state(&build.root.join(n))?)))
            .collect();
        build.folders = folders(&build.root, build.files.keys());
        let mut doubt = doubt(&build.root, record.as_ref(), &built, &watched, &build.files);
        if doubt == Doubt::Age
            && (build.files.values().any(|s| s.mtime <= AGED) || age(&build.folder).is_err())
        {
            doubt = Doubt::Remove;
        }
        if doubt == Doubt::Remove {
            match fs::remove_dir_all(&build.folder) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(e)),
                _ => {}
            }
        }
        build.start = now();
        Ok(build)
    }

    fn record(&self) -> PathBuf {
        self.folder.with_extension("json")
    }

    /// The files git lists, without those of a build folder it does not ignore.
    fn names(&self) -> Result<Vec<String>, ActionError> {
        let mut names = repo::list(&self.root)?;
        if let Ok(own) = self.target.strip_prefix(&self.root)
            && !own.as_os_str().is_empty()
        {
            names.retain(|n| !Path::new(n).starts_with(own));
        }
        Ok(names)
    }

    /// Sends the build of `cmd` to the folder, whatever the config says; a cargo run by a test keeps the target of the caller.
    pub(super) fn aim(&self, cmd: &mut std::process::Command) {
        cmd.arg("--target-dir")
            .arg(&self.folder)
            .arg("--config")
            .arg(format!(
                "build.build-dir={}",
                json!(self.folder.to_string_lossy())
            ))
            .env("CARGO_TARGET_DIR", &self.target);
    }

    /// Keeps what was built from what; refuses when a file the compiler read moved since `open`.
    pub(super) fn close(self) -> Result<(), ActionError> {
        let end = now();
        // without a record the next run builds again
        let Ok(built) = built(&self.root, &self.folder) else {
            return Ok(());
        };
        let mut files = self.files.clone();
        let mut moved = None;
        for name in &built.inputs {
            let (was, is) = (self.files.get(name), state(&self.root.join(name)));
            let still = match (was, &is) {
                (None, Some(s)) => s.ctime < self.start,
                (was, is) => was == is.as_ref(),
            };
            match is {
                Some(s) if still => drop(files.insert(name.clone(), s)),
                _ => drop(files.remove(name)),
            }
            if !still {
                moved.get_or_insert(name.clone());
            }
        }
        for (dir, is) in folders(&self.root, built.inputs.iter()) {
            if self.folders.get(&dir).is_some_and(|was| *was != is) {
                files.clear();
                moved.get_or_insert(dir.display().to_string());
            }
        }
        let files: serde_json::Map<String, Value> = files
            .into_iter()
            .filter_map(|(n, s)| Some((n, json!([s.hash?, s.mtime]))))
            .collect();
        let record = json!({"format": FORMAT, "end": end, "stamp": built.stamp, "files": files});
        let _ = fs::write(self.record(), record.to_string());
        match moved {
            Some(name) => Err(ActionError::refusal(
                "revision_moved",
                format!("{name} changed while the tests ran; run law.verify again"),
            )),
            None => Ok(()),
        }
    }
}
