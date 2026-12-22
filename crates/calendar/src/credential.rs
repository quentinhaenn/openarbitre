//! Credentials per account and where they rest (RG-ST10-4). Nothing here returns a secret outside
//! the crate: `Store` exposes `save`, `delete` and `list` (ids only); `google.rs` reads.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

/// Longest a keychain or file access may take (a dialog would otherwise hang the caller).
const DEADLINE: Duration = Duration::from_secs(10);

/// The OAuth client and the refresh token of one account.
#[derive(Clone, PartialEq, Eq)]
pub struct Credential {
    pub client_id: String,
    pub client_secret: Option<String>,
    pub refresh_token: String,
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Credential(<redacted>)")
    }
}

impl Credential {
    fn to_json(&self) -> String {
        let mut v = json!({"client_id": self.client_id, "refresh_token": self.refresh_token});
        if let Some(s) = &self.client_secret {
            v["client_secret"] = s.clone().into();
        }
        v.to_string()
    }

    fn from_json(s: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(s).ok()?;
        let text = |k: &str| v[k].as_str().map(String::from);
        Some(Self {
            client_id: text("client_id")?,
            client_secret: text("client_secret"),
            refresh_token: text("refresh_token")?,
        })
    }
}

/// The store could not be read or written, or answered too late.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable;

/// Account ids name a file and an index line: `[A-Za-z0-9._%+@-]`, at most 254, no `..`.
pub fn valid_account(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 254
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._%+@-".contains(c))
}

/// Where secrets rest: one entry per account, plus the plain index of account ids.
pub(crate) trait Backend: Send + Sync {
    fn get(&self, account: &str) -> std::io::Result<Option<String>>;
    fn put(&self, account: &str, secret: &str) -> std::io::Result<()>;
    fn remove(&self, account: &str) -> std::io::Result<()>;
    fn accounts(&self) -> std::io::Result<Vec<String>>;
    fn set_accounts(&self, ids: &[String]) -> std::io::Result<()>;
    fn is_keychain(&self) -> bool {
        false
    }
}

#[derive(Clone)]
pub struct Store {
    backend: Arc<dyn Backend>,
    deadline: Duration,
}

impl Store {
    /// 0600 files under `dir` (`calendar.google.<id>`) and the index `calendar-accounts`.
    pub fn file(dir: PathBuf) -> Self {
        Self::with(Arc::new(FileBackend { dir }))
    }

    /// The login keychain on macOS (secrets) with the index under `dir`; the 0600 files when
    /// `file` is set or off macOS.
    pub fn system(dir: PathBuf, file: bool) -> Self {
        #[cfg(target_os = "macos")]
        if !file {
            return Self::with(Arc::new(Keychain {
                index: FileBackend { dir },
            }));
        }
        let _ = file;
        Self::file(dir)
    }

    /// Whether secrets rest in the login keychain (ST-222: no test may).
    pub fn is_keychain(&self) -> bool {
        self.backend.is_keychain()
    }

    /// In memory, for tests and callers that must not touch the disk.
    pub fn memory() -> Self {
        Self::with(Arc::new(MemoryBackend::default()))
    }

    pub(crate) fn with(backend: Arc<dyn Backend>) -> Self {
        Self {
            backend,
            deadline: DEADLINE,
        }
    }

    /// Runs `f` on a thread and gives up at the deadline.
    fn timed<T: Send + 'static>(
        &self,
        f: impl FnOnce(&dyn Backend) -> std::io::Result<T> + Send + 'static,
    ) -> Result<T, Unavailable> {
        let (tx, rx) = mpsc::channel();
        let backend = self.backend.clone();
        // ponytail: a hung access leaves its thread behind until the process exits.
        std::thread::spawn(move || {
            let _ = tx.send(f(backend.as_ref()));
        });
        match rx.recv_timeout(self.deadline) {
            Ok(Ok(v)) => Ok(v),
            _ => Err(Unavailable),
        }
    }

    /// Stores `c` for `account` and lists the account (an existing credential is replaced).
    pub fn save(&self, account: &str, c: &Credential) -> Result<(), Unavailable> {
        if !valid_account(account) {
            return Err(Unavailable);
        }
        let (a, secret) = (account.to_string(), c.to_json());
        self.timed(move |b| b.put(&a, &secret))?;
        let mut ids = self.list()?;
        if !ids.iter().any(|i| i == account) {
            ids.push(account.into());
            ids.sort();
            self.backend.set_accounts(&ids).map_err(|_| Unavailable)?;
        }
        Ok(())
    }

    /// Removes the credential and the index line; an unknown account is not an error.
    pub fn delete(&self, account: &str) -> Result<(), Unavailable> {
        if !valid_account(account) {
            return Err(Unavailable);
        }
        let a = account.to_string();
        self.timed(move |b| b.remove(&a))?;
        let ids: Vec<String> = self.list()?.into_iter().filter(|i| i != account).collect();
        self.backend.set_accounts(&ids).map_err(|_| Unavailable)
    }

    /// Connected account ids in order, from the index only: no secret is read.
    pub fn list(&self) -> Result<Vec<String>, Unavailable> {
        self.backend.accounts().map_err(|_| Unavailable)
    }

    /// The credential of `account`; `None` when the index names it but no item exists.
    pub(crate) fn load(&self, account: &str) -> Result<Option<Credential>, Unavailable> {
        if !valid_account(account) {
            return Err(Unavailable);
        }
        let a = account.to_string();
        let raw = self.timed(move |b| b.get(&a))?;
        match raw {
            None => Ok(None),
            Some(s) => Credential::from_json(&s).map(Some).ok_or(Unavailable),
        }
    }
}

#[derive(Default)]
struct MemoryBackend {
    items: Mutex<BTreeMap<String, String>>,
    index: Mutex<Vec<String>>,
}

impl Backend for MemoryBackend {
    fn get(&self, a: &str) -> std::io::Result<Option<String>> {
        let items = self.items.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(items.get(a).cloned())
    }
    fn put(&self, a: &str, s: &str) -> std::io::Result<()> {
        let mut items = self.items.lock().unwrap_or_else(PoisonError::into_inner);
        items.insert(a.into(), s.into());
        Ok(())
    }
    fn remove(&self, a: &str) -> std::io::Result<()> {
        let mut items = self.items.lock().unwrap_or_else(PoisonError::into_inner);
        items.remove(a);
        Ok(())
    }
    fn accounts(&self) -> std::io::Result<Vec<String>> {
        Ok(self
            .index
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }
    fn set_accounts(&self, ids: &[String]) -> std::io::Result<()> {
        *self.index.lock().unwrap_or_else(PoisonError::into_inner) = ids.to_vec();
        Ok(())
    }
}

struct FileBackend {
    dir: PathBuf,
}

const INDEX: &str = "calendar-accounts";

impl FileBackend {
    /// Writes `content` to a new 0600 file next to `name`, then renames it over (a wider
    /// existing mode is replaced, and the content is never readable before the mode is set).
    fn write(&self, name: &str, content: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{name}.tmp"));
        let _ = std::fs::remove_file(&tmp);
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        let mut f = o.open(&tmp)?;
        f.write_all(content.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, self.dir.join(name))
    }

    fn read(&self, name: &str) -> std::io::Result<Option<String>> {
        match std::fs::read_to_string(self.dir.join(name)) {
            Ok(s) => Ok(Some(s)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
}

impl Backend for FileBackend {
    fn get(&self, a: &str) -> std::io::Result<Option<String>> {
        self.read(&format!("calendar.google.{a}"))
    }
    fn put(&self, a: &str, s: &str) -> std::io::Result<()> {
        self.write(&format!("calendar.google.{a}"), s)
    }
    fn remove(&self, a: &str) -> std::io::Result<()> {
        match std::fs::remove_file(self.dir.join(format!("calendar.google.{a}"))) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
    fn accounts(&self) -> std::io::Result<Vec<String>> {
        let text = self.read(INDEX)?.unwrap_or_default();
        let mut ids: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| valid_account(l))
            .map(String::from)
            .collect();
        ids.sort();
        Ok(ids)
    }
    fn set_accounts(&self, ids: &[String]) -> std::io::Result<()> {
        self.write(
            INDEX,
            &ids.iter().map(|i| format!("{i}\n")).collect::<String>(),
        )
    }
}

/// One generic-password item per account, service `anvil.calendar`, account
/// `google:<id>`; the index of ids stays a plain file (the crate cannot enumerate items).
#[cfg(target_os = "macos")]
struct Keychain {
    index: FileBackend,
}

#[cfg(target_os = "macos")]
impl Keychain {
    fn entry(a: &str) -> std::io::Result<keyring::Entry> {
        keyring::Entry::new("anvil.calendar", &format!("google:{a}")).map_err(io)
    }
}

#[cfg(target_os = "macos")]
fn io(e: keyring::Error) -> std::io::Error {
    std::io::Error::other(e.to_string())
}

#[cfg(target_os = "macos")]
impl Backend for Keychain {
    fn is_keychain(&self) -> bool {
        true
    }
    fn get(&self, a: &str) -> std::io::Result<Option<String>> {
        match Self::entry(a)?.get_password() {
            Ok(s) => Ok(Some(s)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(io(e)),
        }
    }
    fn put(&self, a: &str, s: &str) -> std::io::Result<()> {
        Self::entry(a)?.set_password(s).map_err(io)
    }
    fn remove(&self, a: &str) -> std::io::Result<()> {
        match Self::entry(a)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(io(e)),
        }
    }
    fn accounts(&self) -> std::io::Result<Vec<String>> {
        self.index.accounts()
    }
    fn set_accounts(&self, ids: &[String]) -> std::io::Result<()> {
        self.index.set_accounts(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFRESH: &str = "RT-marker-7f3a";
    const SECRET: &str = "CS-marker-91bc";

    fn cred() -> Credential {
        Credential {
            client_id: "cid.apps.example.com".into(),
            client_secret: Some(SECRET.into()),
            refresh_token: REFRESH.into(),
        }
    }

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("anvil-cal-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn case_29_save_then_list_gives_ids_only_and_the_index_holds_nothing_else() {
        let d = dir("c29");
        let s = Store::file(d.clone());
        s.save("a@example.com", &cred()).unwrap();
        assert_eq!(s.list().unwrap(), ["a@example.com"]);
        assert_eq!(
            std::fs::read_to_string(d.join("calendar-accounts")).unwrap(),
            "a@example.com\n"
        );
        assert!(s.load("a@example.com").unwrap().is_some());
        // an index id without an item
        let b = Store::file(d.clone());
        std::fs::write(
            d.join("calendar-accounts"),
            "a@example.com\nghost@example.com\n",
        )
        .unwrap();
        assert_eq!(b.load("ghost@example.com"), Ok(None));
    }

    #[test]
    fn case_30_delete_removes_and_unknown_is_fine() {
        let s = Store::memory();
        s.save("a@example.com", &cred()).unwrap();
        s.save("b@example.com", &cred()).unwrap();
        s.delete("a@example.com").unwrap();
        assert_eq!(s.list().unwrap(), ["b@example.com"]);
        assert_eq!(s.load("a@example.com"), Ok(None));
        s.delete("never@example.com").unwrap();
        assert_eq!(s.list().unwrap(), ["b@example.com"]);
    }

    #[test]
    fn case_31_debug_hides_every_secret() {
        let shown = format!("{:?}", cred());
        assert!(
            !shown.contains(REFRESH) && !shown.contains(SECRET),
            "{shown}"
        );
    }

    struct Never;
    impl Backend for Never {
        fn get(&self, _: &str) -> std::io::Result<Option<String>> {
            std::thread::sleep(Duration::from_secs(3600));
            Ok(None)
        }
        fn put(&self, _: &str, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        fn remove(&self, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        fn accounts(&self) -> std::io::Result<Vec<String>> {
            Ok(vec![])
        }
        fn set_accounts(&self, _: &[String]) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn case_32_a_reader_that_never_answers_fails_at_the_deadline() {
        let mut s = Store::with(Arc::new(Never));
        s.deadline = Duration::from_millis(100);
        let t = std::time::Instant::now();
        assert_eq!(s.load("a@example.com"), Err(Unavailable));
        assert!(t.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn case_33_file_mode_is_0600_even_over_a_wider_existing_file() {
        use std::os::unix::fs::PermissionsExt;
        let d = dir("c33");
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("calendar.google.a@example.com");
        std::fs::write(&f, "old").unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
        Store::file(d.clone())
            .save("a@example.com", &cred())
            .unwrap();
        let mode = |p: &PathBuf| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&f), 0o600);
        assert_eq!(mode(&d.join("calendar-accounts")), 0o600);
        assert_eq!(
            Credential::from_json(&std::fs::read_to_string(&f).unwrap()),
            Some(cred())
        );
    }

    #[test]
    fn account_ids_that_could_forge_a_line_or_escape_the_directory_are_refused() {
        let s = Store::memory();
        for bad in [
            "a\nb@example.com",
            "../x",
            "a/b",
            "a..b@example.com",
            "",
            &"a".repeat(255),
        ] {
            assert_eq!(s.save(bad, &cred()), Err(Unavailable), "{bad:?}");
        }
        assert_eq!(s.list().unwrap(), Vec::<String>::new());
        assert!(valid_account("first.last+tag@sub.example.com"));
    }

    /// `ANVIL_PROBE=put|get|del` on the login keychain; prints lengths only.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "touches the real login keychain; run by hand, ST-10 T-6 (ACL measurement)"]
    fn keychain_probe() {
        let s = Store::system(dir("probe"), false);
        let id = "acl-probe@example.com";
        match std::env::var("ANVIL_PROBE").as_deref() {
            Ok("put") => println!("put {:?}", s.save(id, &cred())),
            Ok("get") => println!(
                "get {:?}",
                s.load(id).map(|c| c.map(|c| c.refresh_token.len()))
            ),
            Ok("del") => println!("del {:?}", s.delete(id)),
            _ => panic!("ANVIL_PROBE=put|get|del"),
        }
    }

    #[test]
    fn case_54_two_accounts_list_in_order_and_delete_leaves_the_other() {
        let s = Store::memory();
        s.save("b@example.com", &cred()).unwrap();
        s.save("a@example.com", &cred()).unwrap();
        assert_eq!(s.list().unwrap(), ["a@example.com", "b@example.com"]);
        s.delete("a@example.com").unwrap();
        assert_eq!(s.list().unwrap(), ["b@example.com"]);
    }
}
