//! Shared by the acceptance tests: spawn the binary in a clean environment, read stores.
//! ST-04 tooling (frozen after ST-04; extension point: `surfaces/` only): `network`,
//! `surfaces`, `conformance`.
#![allow(dead_code)]

pub mod agents;
pub mod conformance;
pub mod memory;
pub mod network;
pub mod surfaces;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use anvil_core::{Author, Change, DeviceId, LocalChange, Position, RecordId, Store, Write, ready};
use anvil_sqlite::{Options, SqliteStore};

/// Writes an executable script and waits until it can run. Linux: a parallel test's fork can
/// still hold the write fd (ETXTBSY, #149), so run it once (probe) and retry while busy; `logs`
/// are files the probe may have created, removed afterwards.
pub fn write_exec(path: &Path, body: &str, logs: &[&Path]) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    for _ in 0..100 {
        match Command::new(path).env_clear().arg("probe").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
    for l in logs {
        let _ = std::fs::remove_file(l);
    }
}

/// Fresh empty directory under the system temp dir.
pub fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-st03-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Guard of a fresh temporary directory (ST-218). SKELETON: `Drop` removes nothing yet.
/// Never `.clone()`/`.to_owned()` it (they give `&Tmp`): use `.to_path_buf()` while it is bound.
#[derive(Debug)]
pub struct Tmp(PathBuf);

impl std::ops::Deref for Tmp {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Tmp {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        // SKELETON (ST-218 T-1): the coder adds `let _ = std::fs::remove_dir_all(&self.0);`
    }
}

/// Guard under `CARGO_TARGET_TMPDIR` (`temp_dir()` when Cargo does not set it).
pub fn tmp_guard(tag: &str) -> Tmp {
    make(
        option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from),
        tag,
    )
}

/// Guard under the system temp dir, for the tests listed in `scripts/tmp-outside-repo.txt`.
pub fn tmp_outside_repo(tag: &str) -> Tmp {
    outside_repo_in(std::env::temp_dir(), tag)
}

/// `tmp_outside_repo` on an explicit root (tests use a private one); panics inside a repository.
pub fn outside_repo_in(root: PathBuf, tag: &str) -> Tmp {
    // SKELETON: no ancestor check; the coder asserts no ancestor holds `.git`.
    make(root, tag)
}

fn make(root: PathBuf, tag: &str) -> Tmp {
    static N: AtomicUsize = AtomicUsize::new(0);
    loop {
        let d = root.join(format!(
            "anvil-st03-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&d) {
            Ok(()) => return Tmp(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("tmp {}: {e}", d.display()),
        }
    }
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The binary with `HOME = home`, no `XDG_DATA_HOME`, no `ANVIL_STORE`.
pub fn cmd(home: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_anvil"));
    c.args(args)
        .env_remove("XDG_DATA_HOME")
        .env_remove("ANVIL_STORE")
        .env("HOME", home);
    c
}

/// `args --store <store>` with `vars`; `HOME` is the store's directory.
pub fn on(store: &Path, vars: &[(OsString, OsString)], args: &[&str]) -> Command {
    let s = store.display().to_string();
    let mut v = args.to_vec();
    v.extend(["--store", s.as_str()]);
    let mut c = cmd(store.parent().expect("store in a directory"), &v);
    c.envs(vars.iter().cloned());
    c
}

pub fn run(c: &mut Command) -> Run {
    conformance::run_timed(c).expect("no hang")
}

pub fn anvil(home: &Path, args: &[&str]) -> Run {
    run(&mut cmd(home, args))
}

/// The single result document on stdout: one line, `\n`-terminated, nothing else.
#[track_caller]
pub fn doc(r: &Run) -> serde_json::Value {
    let body = r
        .stdout
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("stdout not `\\n`-terminated: {:?}", r.stdout));
    assert!(!body.contains('\n'), "more than one line: {:?}", r.stdout);
    serde_json::from_str(body).unwrap_or_else(|e| panic!("{e}: {:?}", r.stdout))
}

/// `(category, code, id)` of a failure document, after checking its shape (RG-ST03-2.1).
#[track_caller]
pub fn failure(d: &serde_json::Value) -> (String, i64, String) {
    assert_eq!(d["format"], 1);
    assert_eq!(d["ok"], false);
    let e = &d["error"];
    let id = e["id"].as_str().expect("id").to_string();
    assert!(
        id.starts_with(|c: char| c.is_ascii_lowercase())
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
        "id {id:?}"
    );
    assert!(e["message"].is_string());
    (
        e["category"].as_str().expect("category").to_string(),
        e["code"].as_i64().expect("code"),
        id,
    )
}

/// `data` of a success document.
#[track_caller]
pub fn success(d: &serde_json::Value) -> serde_json::Value {
    assert_eq!(d["format"], 1);
    assert_eq!(d["ok"], true);
    assert!(d.get("error").is_none());
    d["data"].clone()
}

/// Some occurrence of `text` starts on a line that also carries `key` (RG-ST03-2.3).
pub fn shown(rendered: &str, key: &str, text: &str) -> bool {
    rendered.match_indices(text).any(|(p, _)| {
        let start = rendered[..p].rfind('\n').map_or(0, |i| i + 1);
        let end = rendered[p..].find('\n').map_or(rendered.len(), |i| p + i);
        rendered[start..end].contains(key)
    })
}

/// The test store of `home`: `<home>/anvil.db`.
pub fn store(home: &Path) -> PathBuf {
    home.join("anvil.db")
}

/// `args --store <path>`, ± `--json`, with `HOME = home`.
pub fn on_store(home: &Path, path: &Path, args: &[&str], json: bool) -> Run {
    let s = path.display().to_string();
    let mut v: Vec<&str> = args.to_vec();
    v.extend(["--store", s.as_str()]);
    if json {
        v.push("--json");
    }
    anvil(home, &v)
}

/// `args --store <home>/anvil.db`, ± `--json`.
pub fn on_home(home: &Path, args: &[&str], json: bool) -> Run {
    on_store(home, &store(home), args, json)
}

/// A store at `path` holding two writes; handle dropped.
pub fn populate(path: &Path) {
    let s = SqliteStore::open(path, &Options::default()).expect("open");
    let lc = |id: &str| LocalChange {
        record: RecordId {
            module: "seed".into(),
            category: "item".into(),
            id: id.into(),
        },
        change: Change::field("v", id.as_bytes()),
        author: Author::System,
    };
    ready(s.apply_local(1_000, &[lc("a"), lc("b")])).expect("seed");
}

/// What the store holds: every write since `START` and the device id.
pub fn snapshot(path: &Path) -> (Vec<(Position, Write)>, DeviceId) {
    let s = SqliteStore::open(path, &Options::default()).expect("open");
    let w = ready(s.writes_since(Position::START)).expect("writes");
    let d = ready(s.device()).expect("device");
    (w, d)
}
