//! Store location, opening, storage error mapping, single-poll executor
//! (ST-03 specs RG-ST03-3.3, 5.1 to 5.3; plan P-6, P-13).

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::future::Future;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::task::{Context, Poll, Waker};

use anvil_core::{ActionError, ApplyError, Cause, Damage, StoreError};
use anvil_sqlite::{Options, SqliteStore};

/// Refusal ids of `.ctdd/stories/ST-243/step-0.md` ("Contract").
pub const STORE_IS_COPY: &str = "store_is_copy";
pub const PRESENCE_UNREADABLE: &str = "presence_unreadable";

/// Refuses `store` when it is not at its own place (`.ctdd/stories/ST-243/step-0.md` R-2).
pub fn at_place(store: &SqliteStore) -> Result<(), ActionError> {
    if store.at_place() {
        return Ok(());
    }
    Err(ActionError::refusal(
        STORE_IS_COPY,
        format!(
            "{} is a copy of a store and only reads: take it over from the interface, or use the store at its own place",
            store.path().display()
        ),
    ))
}

/// A copy accepts no write (R-2).
fn guarded(store: SqliteStore) -> Result<SqliteStore, ActionError> {
    if !store.at_place() {
        store.set_query_only(true).map_err(map_store)?;
    }
    Ok(store)
}

/// The platform's default store, whatever `ANVIL_STORE` says (R-6).
pub fn default_location() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|_| k != "ANVIL_STORE");
    location(None, env, std::env::consts::OS, false).ok()
}

/// The store of this process, for every caller: `flag`, else the environment. A development
/// build, tests included, refuses the platform default (`docs/decisions/store-isolation.md`).
/// Absolute, so that a session started elsewhere finds the same file.
pub fn selected(flag: Option<&OsStr>) -> Result<PathBuf, ActionError> {
    let path = location(
        flag,
        |k| std::env::var_os(k),
        std::env::consts::OS,
        cfg!(debug_assertions) || cfg!(test),
    )?;
    Ok(std::path::absolute(&path).unwrap_or(path))
}

/// Store file path: `flag` > non-empty `ANVIL_STORE` > platform default (RG-ST03-5.1).
/// `env` reads a variable; `os` is `std::env::consts::OS` (no `cfg` here, plan P-13).
/// Linux and other Unix: absolute `XDG_DATA_HOME`, else `HOME/.local/share`; macOS:
/// `HOME/Library/Application Support`; `windows` or no usable `HOME` → `no_default_store`.
/// `dev`: the default is refused with `store_not_named`.
fn location(
    flag: Option<&OsStr>,
    env: impl Fn(&str) -> Option<OsString>,
    os: &str,
    dev: bool,
) -> Result<PathBuf, ActionError> {
    if let Some(f) = flag {
        return Ok(PathBuf::from(f));
    }
    let set = |k: &str| env(k).filter(|v| !v.is_empty());
    if let Some(p) = set("ANVIL_STORE") {
        return Ok(PathBuf::from(p));
    }
    let no_default = || {
        ActionError::tool_error(
            "no_default_store",
            "no store location: pass --store or set ANVIL_STORE",
        )
    };
    let home = set("HOME").map(PathBuf::from);
    let base = match os {
        "windows" => return Err(no_default()),
        "macos" => home
            .ok_or_else(no_default)?
            .join("Library/Application Support"),
        _ => match set("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            Some(x) => x,
            None => home.ok_or_else(no_default)?.join(".local/share"),
        },
    };
    let path = base.join("anvil").join("anvil.db");
    if dev {
        return Err(ActionError::tool_error(
            "store_not_named",
            format!(
                "a development build does not open the default store ({}): pass --store or set ANVIL_STORE",
                path.display()
            ),
        ));
    }
    Ok(path)
}

/// Creates missing parent directories, then opens with default options (plan R-4).
/// Failures map through `map_store`; an uncreatable directory → `storage_unavailable`.
pub fn open(path: &Path) -> Result<SqliteStore, ActionError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| {
            ActionError::tool_error(
                "storage_unavailable",
                format!("cannot create {}: {e}", dir.display()),
            )
        })?;
    }
    guarded(SqliteStore::open(path, &Options::default()).map_err(map_store)?)
}

/// Opens `path` only if it already holds a store, never writing (RG-ST04-2.3; plan P-8):
/// absent or empty file ⇒ `None`; header not SQLite with application id `ANVL` ⇒
/// `storage_corrupted`; otherwise `SqliteStore::open`.
pub fn open_existing(path: &Path) -> Result<Option<SqliteStore>, ActionError> {
    #[cfg(test)]
    openings::bump();
    let io = |e: std::io::Error| map_store(StoreError::Unavailable(Cause::Io(e.to_string())));
    let mut head = Vec::new();
    match File::open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io(e)),
        Ok(f) => f.take(100).read_to_end(&mut head).map_err(io)?,
    };
    if head.is_empty() {
        return Ok(None);
    }
    // SQLite header magic, then `application_id` big-endian at offset 68.
    if !head.starts_with(b"SQLite format 3\0") || head.get(68..72) != Some(&b"ANVL"[..]) {
        return Err(map_store(StoreError::Corrupted(Damage::NotAStore)));
    }
    // No create flag: a file removed since the check is `None`, never a new store (P-12).
    let no_create = Options {
        create: false,
        ..Options::default()
    };
    match SqliteStore::open(path, &no_create) {
        Err(_) if !path.exists() => Ok(None),
        r => guarded(r.map_err(map_store)?).map(Some),
    }
}

/// `StoreError` → `ToolError` with the ids of RG-ST03-3.3.
pub fn map_store(e: StoreError) -> ActionError {
    let (id, msg) = match e {
        StoreError::StorageFull => ("storage_full", "storage is full".to_string()),
        StoreError::Corrupted(d) => ("storage_corrupted", format!("store damaged: {d:?}")),
        StoreError::Unavailable(Cause::Busy) => ("storage_busy", "store is busy".to_string()),
        StoreError::Unavailable(c @ Cause::IncompatibleVersion { .. }) => {
            ("storage_incompatible_version", format!("{c:?}"))
        }
        StoreError::Unavailable(c) => ("storage_unavailable", format!("store unavailable: {c:?}")),
    };
    ActionError::tool_error(id, msg)
}

/// `ApplyError` → `ToolError`: `Rejected` → `write_rejected`, `Store` → `map_store`; `Violated` → refusal `kg_constraint`.
pub fn map_apply(e: ApplyError) -> ActionError {
    match e {
        ApplyError::Rejected(r) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {r:?}"))
        }
        ApplyError::Store(s) => map_store(s),
        ApplyError::Violated(v) => {
            ActionError::refusal("kg_constraint", format!("graph constraint broken: {v:?}"))
        }
    }
}

/// `ItemApplyError` → the op's own refusal, or `map_apply`.
pub fn map_item(e: anvil_core::ItemApplyError) -> ActionError {
    match e {
        anvil_core::ItemApplyError::Refused(e) => e,
        anvil_core::ItemApplyError::Apply(a) => map_apply(a),
    }
}

/// One poll on a no-op waker (ST-02 futures are ready, spike S1-A); `Pending` → `internal_error`.
pub fn block_on<F: Future>(fut: F) -> Result<F::Output, ActionError> {
    match std::pin::pin!(fut).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => Ok(v),
        Poll::Pending => Err(ActionError::tool_error(
            "internal_error",
            "store future not ready",
        )),
    }
}

/// `block_on` then `map_store`.
pub fn wait<T>(fut: impl Future<Output = Result<T, StoreError>>) -> Result<T, ActionError> {
    block_on(fut)?.map_err(map_store)
}

/// Test seam (ST-254 RG-254-6/7): counts the `open_existing` calls of a run, so a test counts
/// the openings of the store, not the time. nextest runs each test in its own process.
#[cfg(test)]
pub(crate) mod openings {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNT: AtomicUsize = AtomicUsize::new(0);

    pub fn bump() {
        COUNT.fetch_add(1, Ordering::SeqCst);
    }

    pub fn read() -> usize {
        COUNT.load(Ordering::SeqCst)
    }

    pub fn reset() {
        COUNT.store(0, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use anvil_core::{Category, Rejection};

    use super::*;

    fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let m: BTreeMap<String, OsString> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), OsString::from(v)))
            .collect();
        move |k| m.get(k).cloned()
    }

    fn at(os: &str, vars: &[(&str, &str)]) -> Result<PathBuf, ActionError> {
        location(None, env(vars), os, false)
    }

    #[track_caller]
    fn tool(e: ActionError, id: &str) {
        assert_eq!(e.category(), Category::ToolError);
        assert_eq!(e.id(), id);
    }

    fn tmp() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!(
            "anvil-cli-store-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn flag_beats_env_beats_default() {
        let vars = [("ANVIL_STORE", "/e/a.db"), ("HOME", "/h")];
        assert_eq!(
            location(Some(OsStr::new("b.db")), env(&vars), "linux", false).unwrap(),
            PathBuf::from("b.db")
        );
        assert_eq!(at("linux", &vars).unwrap(), PathBuf::from("/e/a.db"));
        assert_eq!(at("macos", &vars).unwrap(), PathBuf::from("/e/a.db"));
        assert_eq!(at("windows", &vars).unwrap(), PathBuf::from("/e/a.db"));
    }

    #[test]
    fn empty_env_ignored() {
        assert_eq!(
            at("linux", &[("ANVIL_STORE", ""), ("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/.local/share/anvil/anvil.db")
        );
    }

    #[test]
    fn linux_defaults() {
        assert_eq!(
            at("linux", &[("XDG_DATA_HOME", "/x"), ("HOME", "/h")]).unwrap(),
            PathBuf::from("/x/anvil/anvil.db")
        );
        assert_eq!(
            at("linux", &[("XDG_DATA_HOME", "rel"), ("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/.local/share/anvil/anvil.db")
        );
        assert_eq!(
            at("linux", &[("XDG_DATA_HOME", ""), ("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/.local/share/anvil/anvil.db")
        );
        assert_eq!(
            at("linux", &[("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/.local/share/anvil/anvil.db")
        );
        assert_eq!(
            at("freebsd", &[("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/.local/share/anvil/anvil.db")
        );
    }

    #[test]
    fn macos_default() {
        assert_eq!(
            at("macos", &[("XDG_DATA_HOME", "/x"), ("HOME", "/h")]).unwrap(),
            PathBuf::from("/h/Library/Application Support/anvil/anvil.db")
        );
    }

    #[test]
    fn a_development_build_needs_a_named_store() {
        let dev = |flag: Option<&str>, vars: &[(&str, &str)]| {
            location(flag.map(OsStr::new), env(vars), "macos", true)
        };
        let home = ("HOME", "/h");
        tool(dev(None, &[home]).unwrap_err(), "store_not_named");
        tool(
            dev(None, &[home, ("ANVIL_STORE", "")]).unwrap_err(),
            "store_not_named",
        );
        let real = "/h/Library/Application Support/anvil/anvil.db";
        assert_eq!(dev(Some(real), &[home]).unwrap(), PathBuf::from(real));
        assert_eq!(
            dev(None, &[home, ("ANVIL_STORE", real)]).unwrap(),
            PathBuf::from(real)
        );
        tool(dev(None, &[]).unwrap_err(), "no_default_store");
    }

    #[test]
    fn no_default_store() {
        tool(at("linux", &[]).unwrap_err(), "no_default_store");
        tool(at("macos", &[]).unwrap_err(), "no_default_store");
        tool(
            at("linux", &[("HOME", "")]).unwrap_err(),
            "no_default_store",
        );
        tool(
            at("windows", &[("HOME", "/h")]).unwrap_err(),
            "no_default_store",
        );
    }

    #[test]
    fn store_errors_mapped() {
        let cases = [
            (StoreError::StorageFull, "storage_full"),
            (StoreError::Corrupted(Damage::Layout), "storage_corrupted"),
            (
                StoreError::Corrupted(Damage::NotAStore),
                "storage_corrupted",
            ),
            (StoreError::Unavailable(Cause::Busy), "storage_busy"),
            (
                StoreError::Unavailable(Cause::IncompatibleVersion {
                    stored: 2,
                    supported: 1,
                }),
                "storage_incompatible_version",
            ),
            (
                StoreError::Unavailable(Cause::Io("disk".into())),
                "storage_unavailable",
            ),
            (
                StoreError::Unavailable(Cause::RandomSource),
                "storage_unavailable",
            ),
        ];
        for (e, id) in cases {
            tool(map_store(e.clone()), id);
            tool(map_apply(ApplyError::Store(e)), id);
        }
        tool(
            map_apply(ApplyError::Rejected(Rejection::LocalIdentityReused {
                index: 0,
            })),
            "write_rejected",
        );
    }

    #[test]
    fn open_creates_parent_directories() {
        let d = tmp();
        let p = d.join("a/b/anvil.db");
        drop(open(&p).expect("opened"));
        assert!(p.exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn uncreatable_directory_is_unavailable() {
        let d = tmp();
        let file = d.join("file");
        std::fs::write(&file, b"x").unwrap();
        tool(
            open(&file.join("x/anvil.db")).err().expect("refused"),
            "storage_unavailable",
        );
        let _ = std::fs::remove_dir_all(d);
    }

    /// A valid one-page SQLite database with no table and `application_id` 0, which
    /// `SqliteStore::open` would initialise.
    fn schemaless_sqlite() -> Vec<u8> {
        let mut p = vec![0u8; 4096];
        p[..16].copy_from_slice(b"SQLite format 3\0");
        p[16..24].copy_from_slice(&[0x10, 0, 1, 1, 0, 64, 32, 32]);
        for at in [24, 28, 44, 92] {
            p[at + 3] = 1; // change counter, page count, schema format, version-valid-for
        }
        p[100..108].copy_from_slice(&[0x0d, 0, 0, 0, 0, 0x10, 0, 0]); // empty table leaf
        p
    }

    #[test]
    fn open_existing_reads_only_stores() {
        let d = tmp();
        let p = d.join("a.db");
        assert!(open_existing(&p).expect("absent").is_none());
        std::fs::write(&p, b"").unwrap();
        assert!(open_existing(&p).expect("empty").is_none());
        std::fs::write(&p, schemaless_sqlite()).unwrap();
        tool(
            open_existing(&p).err().expect("refused"),
            "storage_corrupted",
        );
        assert_eq!(std::fs::read(&p).unwrap(), schemaless_sqlite());
        tool(
            open_existing(&p.join("x")).err().expect("parent is a file"),
            "storage_unavailable",
        );
        let q = d.join("b.db");
        drop(open(&q).expect("created"));
        assert!(open_existing(&q).expect("store").is_some());
        // The open itself must not create (the check-then-open race, without timing luck).
        let gone = d.join("gone.db");
        let no_create = Options {
            create: false,
            ..Options::default()
        };
        assert!(SqliteStore::open(&gone, &no_create).is_err());
        assert!(!gone.exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn block_on_ready_and_pending() {
        assert_eq!(block_on(async { 7 }).unwrap(), 7);
        tool(
            block_on(std::future::pending::<()>()).unwrap_err(),
            "internal_error",
        );
    }
}
