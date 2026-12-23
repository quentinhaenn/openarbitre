//! The build folder of `law.verify`, and the contents it was built from (docs/decisions/verify-stale-build.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use anvil_core::ActionError;
use anvil_ctdd::revision::sha256_hex;
use anvil_diff::repo;
use serde_json::{Value, json};

const FORMAT: u64 = 1;
/// Date given to every artefact that must be built again: one second after 1970.
const AGED: i64 = 1_000_000_000;

/// A file as found, by its target when it is a link; `hash` is `None` when it cannot be resolved or read.
#[derive(Clone, Default, PartialEq)]
struct State {
    /// Where the system resolves it.
    path: String,
    hash: Option<String>,
    mtime: i64,
    /// The newer of the target's and of the link's own.
    ctime: i64,
}

/// `None` for a folder.
fn state(path: &Path) -> Option<State> {
    let Ok(real) = path.canonicalize() else {
        return Some(State::default());
    };
    let Ok(meta) = fs::metadata(&real) else {
        return Some(State::default());
    };
    let link = fs::symlink_metadata(path).unwrap_or_else(|_| meta.clone());
    let changed = |m: &fs::Metadata| nanos(m.ctime(), m.ctime_nsec());
    (!meta.is_dir()).then(|| State {
        hash: fs::read(&real).ok().map(|b| sha256_hex(&b)),
        path: real.to_string_lossy().into_owned(),
        mtime: nanos(meta.mtime(), meta.mtime_nsec()),
        ctime: changed(&meta).max(changed(&link)),
    })
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}

fn nanos(secs: i64, nsec: i64) -> i64 {
    secs.saturating_mul(1_000_000_000).saturating_add(nsec)
}

/// Every file under `path` that `keep` accepts, links not followed; `skip` and rustc's `incremental` cache are left out.
fn walk(
    path: &Path,
    skip: &Path,
    keep: &dyn Fn(&str) -> bool,
    out: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let kind = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        r => r?.file_type(),
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if kind.is_dir() {
        if path != skip && name != "incremental" {
            for e in fs::read_dir(path)? {
                walk(&e?.path(), skip, keep, out)?;
            }
        }
    } else if kind.is_file() && keep(&name) {
        out.push(path.to_path_buf());
    }
    Ok(())
}

/// What the build folder says of itself.
struct Built {
    /// Files the compiler read, as it names them from the workspace.
    inputs: BTreeSet<PathBuf>,
    /// Moves whenever something was compiled: rustc writes a dep-info file each time.
    stamp: String,
}

/// What the last run left beside the folder.
///
/// For each file, with where it resolved: any artefact of the folder that reads it was built from this content, or is older than this date.
struct Record {
    stamp: String,
    files: BTreeMap<String, (String, String, i64)>,
}

fn read_record(path: &Path) -> Option<Record> {
    let v: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    if v["format"].as_u64() != Some(FORMAT) {
        return None;
    }
    let files = v["files"].as_object()?.iter().map(|(n, s)| {
        let state = (s[0].as_str()?.into(), s[1].as_str()?.into(), s[2].as_i64()?);
        Some((n.clone(), state))
    });
    Some(Record {
        stamp: v["stamp"].as_str()?.to_string(),
        files: files.collect::<Option<_>>()?,
    })
}

/// What must be done before cargo can be trusted with the folder.
#[derive(Clone, Copy, PartialEq)]
enum Doubt {
    None,
    /// Every crate read from the disk is built again, rustc's cache kept.
    Age,
    /// Everything is built again.
    Remove,
}

/// Whether `name` is in a vendored package: cargo never looks at those files again.
fn vendored(name: &str) -> bool {
    Path::new(name)
        .ancestors()
        .skip(1)
        .any(|d| d.join(".cargo-checksum.json").is_file())
}

fn doubt(record: Option<&Record>, files: &BTreeMap<String, State>) -> Doubt {
    let none = BTreeMap::new();
    let was = record.map_or(&none, |r| &r.files);
    let mut found = if record.is_some() {
        Doubt::None
    } else {
        Doubt::Age
    };
    for name in files.keys().chain(was.keys()) {
        let same = matches!((was.get(name), files.get(name)), (Some((path, hash, date)), Some(s))
            if s.path == *path && s.hash.as_ref() == Some(hash) && s.mtime >= *date);
        if !same {
            if vendored(name) {
                return Doubt::Remove;
            }
            found = Doubt::Age;
        }
    }
    found
}

/// The files a dep-info file names, as cargo writes them from `workspace`.
fn named(dep_info: &Path, workspace: &Path) -> io::Result<Vec<PathBuf>> {
    let text = fs::read(dep_info)?;
    let text = String::from_utf8_lossy(&text);
    let names = text.lines().filter_map(|l| l.strip_suffix(':'));
    let names = names.filter(|l| !l.starts_with('#'));
    Ok(names
        .map(|n| workspace.join(n.replace("\\ ", " ")))
        .collect())
}

/// Makes every artefact older than any source: cargo then builds again what it reads from the disk.
/// The dep-info of a deleted source goes: nothing would write it again.
fn age(folder: &Path, workspace: &Path) -> io::Result<()> {
    let mut files = Vec::new();
    // cargo never compares an object file
    walk(
        folder,
        &folder.join("tmp"),
        &|n| !n.ends_with(".o"),
        &mut files,
    )?;
    let date = SystemTime::UNIX_EPOCH + Duration::from_nanos(AGED.unsigned_abs());
    files.iter().try_for_each(|f| {
        let info = f.extension().is_some_and(|e| e == "d");
        if info && named(f, workspace)?.iter().any(|n| !n.exists()) {
            return fs::remove_file(f);
        }
        File::open(f)?.set_modified(date)
    })
}

/// Refuses a folder that Verify did not make: a link, or something not empty that cargo did not mark.
fn ours(folder: &Path) -> io::Result<()> {
    let other = || {
        io::Error::other(format!(
            "{} is not a build folder of Verify, delete it or move it",
            folder.display()
        ))
    };
    match fs::symlink_metadata(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(m) if m.file_type().is_symlink() => Err(other()),
        Ok(_) if folder.join("CACHEDIR.TAG").is_file() => Ok(()),
        // cargo marks only the folder it creates
        Ok(_) if fs::read_dir(folder)?.next().is_none() => fs::remove_dir(folder),
        Ok(_) => Err(other()),
    }
}

/// The first folder no other run holds, and its lock: a run never waits for another, nor for the one whose test started it.
fn free(target: &Path) -> io::Result<(PathBuf, File)> {
    let mut n = 1;
    loop {
        let folder = match n {
            1 => target.join("law-verify"),
            n => target.join(format!("law-verify-{n}")),
        };
        let lock = File::options()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(folder.with_extension("lock"))?;
        match lock.try_lock() {
            Ok(()) => return ours(&folder).map(|()| (folder, lock)),
            Err(TryLockError::WouldBlock) => n += 1,
            Err(TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// The folder of the workspace: cargo writes the paths of dep-info from there.
fn workspace(root: &Path) -> PathBuf {
    let mut cmd = Command::new("cargo");
    cmd.args(["locate-project", "--workspace", "--message-format", "plain"]);
    let found = cmd
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success());
    let text = found.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    text.and_then(|t| Path::new(&t).parent().map(Path::to_path_buf))
        .unwrap_or_else(|| root.to_path_buf())
}

/// The build folder, held by one `law.verify` at a time, ready for its cargo.
pub(super) struct Build {
    root: PathBuf,
    target: PathBuf,
    workspace: PathBuf,
    folder: PathBuf,
    files: BTreeMap<String, State>,
    /// When the build began.
    start: i64,
    held: File,
}

impl Build {
    /// Takes a folder under `target`, then ages or removes what may not match the files of `root`.
    pub(super) fn open(
        root: &Path,
        target: &Path,
        crates: &[(String, String)],
    ) -> Result<Build, ActionError> {
        let failed = |e: io::Error| {
            ActionError::refusal(
                "law_unwritable",
                format!(
                    "cannot prepare the build folder in {} ({e}); no test was run",
                    target.display()
                ),
            )
        };
        let missing_ok = |r: io::Result<()>| match r {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
        let root = root.canonicalize().map_err(failed)?;
        fs::create_dir_all(target).map_err(failed)?;
        let target = target.canonicalize().map_err(failed)?;
        let (folder, held) = free(&target).map_err(failed)?;
        let mut build = Build {
            workspace: workspace(&root),
            files: BTreeMap::new(),
            start: 0,
            folder,
            held,
            root,
            target,
        };
        let record = read_record(&build.record());
        // a run that does not reach `close` leaves none
        missing_ok(fs::remove_file(build.record())).map_err(failed)?;
        let built = build.built().map_err(failed)?;
        let names = build.names()?;
        let manifests = crates.iter().filter_map(|(_, d)| {
            fs::read_to_string(build.root.join(format!("{d}Cargo.toml"))).ok()
        });
        // a build script or a procedural macro of ours can read any file without saying so
        let any = names
            .iter()
            .map(Path::new)
            .chain(built.inputs.iter().map(PathBuf::as_path))
            .any(|p| p.file_name().is_some_and(|f| f == "build.rs"))
            || manifests.into_iter().any(|t| {
                t.lines().map(str::trim).any(|l| {
                    l.contains("proc-macro")
                        || l.contains("proc_macro")
                        || l.strip_prefix("build")
                            .is_some_and(|r| r.trim_start().starts_with('='))
                })
            });
        build.files = names
            .iter()
            .filter(|n| any || crates.iter().any(|(_, d)| n.starts_with(d.as_str())))
            .map(|n| build.root.join(n))
            .chain(built.inputs.iter().cloned())
            .filter_map(|p| Some((p.to_string_lossy().into_owned(), state(&p)?)))
            .collect();
        let mut found = doubt(
            record.as_ref().filter(|r| r.stamp == built.stamp),
            &build.files,
        );
        let old = |s: &State| !s.path.is_empty() && s.mtime <= AGED;
        if found == Doubt::Age
            && (build.files.values().any(old) || age(&build.folder, &build.workspace).is_err())
        {
            found = Doubt::Remove;
        }
        if found == Doubt::Remove {
            missing_ok(fs::remove_dir_all(&build.folder)).map_err(failed)?;
        }
        build.start = now();
        Ok(build)
    }

    fn record(&self) -> PathBuf {
        self.folder.with_extension("json")
    }

    /// The dep-info files of the folder: the files the compiler read, and when it last ran.
    fn built(&self) -> io::Result<Built> {
        let home = std::env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|h| h.join(".cargo")));
        // immutable for cargo too
        let skipped: Vec<PathBuf> = home
            .iter()
            .flat_map(|h| [h.join("registry"), h.join("git")])
            .map(|p| p.canonicalize().unwrap_or(p))
            .chain([self.folder.clone()])
            .collect();
        let mut files = Vec::new();
        walk(
            &self.folder,
            &self.folder.join("tmp"),
            &|n| n.ends_with(".d"),
            &mut files,
        )?;
        files.sort();
        let (mut inputs, mut dates) = (BTreeSet::new(), String::new());
        for f in files {
            let m = fs::metadata(&f)?;
            dates.push_str(&format!(
                "{} {}\n",
                f.display(),
                nanos(m.mtime(), m.mtime_nsec())
            ));
            // rustc gives each source a line of its own, `<path>:`
            for joined in named(&f, &self.workspace)? {
                let full = joined.canonicalize().unwrap_or_else(|_| joined.clone());
                if !skipped.iter().any(|s| full.starts_with(s)) {
                    inputs.insert(joined);
                }
            }
        }
        Ok(Built {
            inputs,
            stamp: sha256_hex(dates.as_bytes()),
        })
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
    /// The cargo inherits the lock as its stdin: a Verify that dies does not free the folder while it builds.
    pub(super) fn aim(&self, cmd: &mut Command) -> io::Result<()> {
        cmd.arg("--target-dir")
            .arg(&self.folder)
            .arg("--config")
            .arg(format!(
                "build.build-dir={}",
                json!(self.folder.to_string_lossy())
            ))
            .env("CARGO_TARGET_DIR", &self.target)
            .stdin(Stdio::from(self.held.try_clone()?));
        Ok(())
    }

    /// Keeps what was built from what. Refuses when a file the compiler read has another content or
    /// place, or cannot be checked; a file only touched is left out, so the next run builds again.
    pub(super) fn close(self) -> Result<(), ActionError> {
        let moved = |m: String| ActionError::refusal("revision_moved", m);
        let built = self.built().map_err(|e| {
            moved(format!(
                "the build folder cannot be checked ({e}); run law.verify again"
            ))
        })?;
        let read = built
            .inputs
            .iter()
            .map(|p| p.to_string_lossy().into_owned());
        let read: BTreeSet<String> = read.collect();
        let mut files = serde_json::Map::new();
        for name in self
            .files
            .keys()
            .collect::<BTreeSet<_>>()
            .union(&read.iter().collect())
        {
            let (was, is) = (self.files.get(*name), state(Path::new(name)));
            if was.is_none() && is.is_none() {
                continue; // a folder
            }
            let built_from = is.as_ref().is_some_and(|s| {
                s.hash.is_some()
                    && was.map_or(s.ctime < self.start, |w| {
                        w.hash == s.hash && w.path == s.path
                    })
            });
            if read.contains(*name) && !built_from {
                return Err(moved(format!(
                    "{name} changed while the tests ran; run law.verify again"
                )));
            }
            if let Some(s) = is.filter(|s| was.is_none_or(|w| w == s))
                && let Some(hash) = s.hash
            {
                files.insert((*name).clone(), json!([s.path, hash, s.mtime]));
            }
        }
        let record = json!({"format": FORMAT, "stamp": built.stamp, "files": files});
        let _ = fs::write(self.record(), record.to_string());
        Ok(())
    }
}
