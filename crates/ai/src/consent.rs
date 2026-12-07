//! Consent record, the `permitted` rule, and the device files with read-time trust (ST-30 RG-ST30-2, 3).

use crate::provider::{Provider, Settings};
use arbitre_core::{AiError, Value, decode, encode};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

pub const SETTINGS_FILE: &str = "ai.json";
pub const CONSENT_FILE: &str = "ai-consent.json";
const MAX_FILE: u64 = 64 * 1024;

/// Consent to send data to one remote provider, written by `arbitre ai consent` only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consent {
    pub provider: Provider,
    pub at: u64,
}

/// Canonical JSON `{"at":..,"provider":..}`.
pub fn to_body(provider: Provider, at: u64) -> String {
    let mut o = BTreeMap::new();
    o.insert("at".into(), Value::Int(at.try_into().unwrap_or(i64::MAX)));
    o.insert("provider".into(), Value::Str(provider.name().into()));
    encode(&Value::Object(o))
}

/// `None` unless both fields are present, `at` is a non-negative integer and the provider is remote.
pub fn from_body(body: &str) -> Option<Consent> {
    let Value::Object(o) = decode(body)? else {
        return None;
    };
    let (Some(Value::Str(p)), Some(Value::Int(at))) = (o.get("provider"), o.get("at")) else {
        return None;
    };
    let provider = Provider::parse(p).ok().filter(|p| p.remote())?;
    Some(Consent {
        provider,
        at: u64::try_from(*at).ok()?,
    })
}

/// What `arbitre ai consent` shows before asking (CONFLIT-16).
pub fn warning(provider: Provider) -> String {
    format!(
        "Consenting lets arbitre send source code and excerpts of diffs to {} ({}), \
         on explicit commands only. Withdraw it with `arbitre ai revoke`.",
        provider.name(),
        provider.host().unwrap_or("127.0.0.1")
    )
}

/// True iff the typed line, minus its line ending, is exactly the provider name.
pub fn confirmed(typed: &str, provider: Provider) -> bool {
    typed.trim_end_matches(['\n', '\r']) == provider.name()
}

/// The consent prompt needs both a terminal on stdin and on stderr (ST-30 F-20).
pub fn may_prompt(stdin_tty: bool, stderr_tty: bool) -> bool {
    stdin_tty && stderr_tty
}

/// The rule: may the adapter open a connection? Key presence is the adapter's check.
pub fn permitted(
    settings: Option<&Settings>,
    consent: Option<&Consent>,
) -> Result<Provider, AiError> {
    let s = settings.ok_or(AiError::NotConfigured)?;
    if !s.provider.remote() {
        return s
            .port
            .filter(|p| *p >= 1)
            .map(|_| s.provider)
            .ok_or(AiError::NotConfigured);
    }
    consent
        .filter(|c| c.provider == s.provider)
        .map(|_| s.provider)
        .ok_or(AiError::NotConfigured)
}

/// Atomic write: temporary file (0600) beside the target, renamed over it; directory 0700.
pub fn write(dir: &Path, file: &str, body: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    let tmp = dir.join(format!(".{file}.{}.tmp", std::process::id()));
    let mut f = create_private(&tmp).or_else(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => fs::remove_file(&tmp).and_then(|()| create_private(&tmp)),
        _ => Err(e),
    })?;
    let done = f
        .write_all(body.as_bytes())
        .and_then(|()| f.sync_all())
        .and_then(|()| fs::rename(&tmp, dir.join(file)));
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

/// A new file, mode 0600, never following or reusing an existing path (`O_EXCL`).
pub fn create_private(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(path)
}

/// Content of a device file, or `None` if absent, too large or not trusted: a regular file
/// (no symlink) owned by us, no group or world write bit, in a directory likewise (F-17).
pub fn read(dir: &Path, file: &str) -> Option<String> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, libc::O_NOFOLLOW);
    let f = o.open(dir.join(file)).ok()?;
    if !trusted(&f.metadata().ok()?) || !trusted(&fs::metadata(dir).ok()?) {
        return None;
    }
    let mut s = String::new();
    f.take(MAX_FILE).read_to_string(&mut s).ok()?;
    Some(s)
}

#[cfg(unix)]
fn trusted(m: &fs::Metadata) -> bool {
    // SAFETY: geteuid has no preconditions and cannot fail.
    trusted_by(m, unsafe { libc::geteuid() })
}

/// A file or directory owned by `me` with no group or world write bit.
#[cfg(unix)]
fn trusted_by(m: &fs::Metadata, me: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    (m.is_file() || m.is_dir()) && m.uid() == me && m.mode() & 0o022 == 0
}

#[cfg(not(unix))]
fn trusted(m: &fs::Metadata) -> bool {
    m.is_file() || m.is_dir()
}

pub fn read_settings(dir: &Path) -> Option<Settings> {
    Settings::from_body(&read(dir, SETTINGS_FILE)?)
}

pub fn read_consent(dir: &Path) -> Option<Consent> {
    from_body(&read(dir, CONSENT_FILE)?)
}

/// Removes a device file; absent is success.
pub fn remove(dir: &Path, file: &str) -> io::Result<()> {
    match fs::remove_file(dir.join(file)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn tmp() -> std::path::PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!(
            "arbitre-consent-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn set(p: Provider, port: Option<u16>) -> Settings {
        Settings {
            provider: p,
            model: "m".into(),
            port,
        }
    }

    fn consent(p: Provider) -> Consent {
        Consent { provider: p, at: 1 }
    }

    #[test]
    fn cases_4_to_9_permitted_table() {
        use Provider::*;
        let nc = Err(AiError::NotConfigured);
        // settings absent: whatever the consent
        assert_eq!(permitted(None, None), nc);
        assert_eq!(permitted(None, Some(&consent(Claude))), nc);
        // local, good port: consent never needed
        let l = set(Local, Some(11434));
        for c in [None, Some(consent(Local)), Some(consent(Claude))] {
            assert_eq!(permitted(Some(&l), c.as_ref()), Ok(Local));
        }
        // local, bad port (case 9) and no port
        for p in [Some(0), None] {
            let bad = set(Local, p);
            assert_eq!(permitted(Some(&bad), Some(&consent(Local))), nc);
        }
        // remote: only the same provider's consent
        let g = set(Gpt, None);
        assert_eq!(permitted(Some(&g), None), nc);
        assert_eq!(permitted(Some(&g), Some(&consent(Claude))), nc);
        assert_eq!(permitted(Some(&g), Some(&consent(Gpt))), Ok(Gpt));
        let c = set(Claude, None);
        assert_eq!(permitted(Some(&c), None), nc);
        assert_eq!(permitted(Some(&c), Some(&consent(Claude))), Ok(Claude));
        assert_eq!(permitted(Some(&c), Some(&consent(Mistral))), nc);
    }

    #[test]
    fn case_10_consent_body() {
        assert_eq!(
            to_body(Provider::Claude, 7),
            r#"{"at":7,"provider":"claude"}"#
        );
        assert_eq!(
            from_body(r#"{"at":7,"provider":"claude"}"#),
            Some(Consent {
                provider: Provider::Claude,
                at: 7
            })
        );
        for b in [
            r#"{"at":1,"provider":"local"}"#,
            r#"{"provider":"claude"}"#,
            r#"{"at":1}"#,
            "[]",
            r#"{"at":"x","provider":"claude"}"#,
            r#"{"at":-1,"provider":"claude"}"#,
            r#"{"at":1,"provider":"x"}"#,
        ] {
            assert_eq!(from_body(b), None, "{b}");
        }
    }

    #[test]
    fn case_11_confirmed() {
        let c = Provider::Claude;
        for (t, ok) in [
            ("claude\n", true),
            ("claude\r\n", true),
            ("claude", true),
            ("Claude", false),
            (" claude", false),
            ("claude x", false),
            ("claude \n", false),
            ("y", false),
            ("", false),
        ] {
            assert_eq!(confirmed(t, c), ok, "{t:?}");
        }
        assert!(!confirmed("claude", Provider::Gpt));
    }

    #[test]
    fn case_12_warning() {
        let w = warning(Provider::Claude);
        for s in [
            "claude",
            "api.anthropic.com",
            "source code",
            "arbitre ai revoke",
        ] {
            assert!(w.contains(s), "{s}");
        }
    }

    #[test]
    fn case_21_may_prompt_truth_table() {
        assert!(!may_prompt(false, false));
        assert!(!may_prompt(false, true));
        assert!(!may_prompt(true, false));
        assert!(may_prompt(true, true));
    }

    #[test]
    fn write_then_read_round_trips_and_modes() {
        let d = tmp();
        write(&d, CONSENT_FILE, &to_body(Provider::Gpt, 5)).unwrap();
        assert_eq!(
            read_consent(&d),
            Some(Consent {
                provider: Provider::Gpt,
                at: 5
            })
        );
        write(&d, CONSENT_FILE, &to_body(Provider::Claude, 6)).unwrap();
        assert_eq!(read_consent(&d).unwrap().provider, Provider::Claude);
        let s = set(Provider::Local, Some(9));
        write(&d, SETTINGS_FILE, &s.to_body()).unwrap();
        assert_eq!(read_settings(&d), Some(s));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&d), 0o700);
            assert_eq!(mode(&d.join(CONSENT_FILE)), 0o600);
        }
        remove(&d, CONSENT_FILE).unwrap();
        remove(&d, CONSENT_FILE).unwrap();
        assert_eq!(read_consent(&d), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_half_written_file_leaves_the_old_consent_intact() {
        let d = tmp();
        write(&d, CONSENT_FILE, &to_body(Provider::Claude, 1)).unwrap();
        let stale = d.join(format!(".{CONSENT_FILE}.{}.tmp", std::process::id()));
        fs::write(&stale, "{\"at\":").unwrap();
        assert_eq!(read_consent(&d).unwrap().provider, Provider::Claude);
        // a retry over the stale temporary file succeeds
        write(&d, CONSENT_FILE, &to_body(Provider::Gpt, 2)).unwrap();
        assert_eq!(read_consent(&d).unwrap().provider, Provider::Gpt);
        assert!(!stale.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn case_32_untrusted_files_read_as_absent() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let d = tmp();
        let body = to_body(Provider::Claude, 1);
        write(&d, CONSENT_FILE, &body).unwrap();
        assert!(read(&d, CONSENT_FILE).is_some());
        let chmod = |p: &Path, m| fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();
        let f = d.join(CONSENT_FILE);
        // group- or world-writable file
        for m in [0o620, 0o602] {
            chmod(&f, m);
            assert_eq!(read(&d, CONSENT_FILE), None, "{m:o}");
        }
        chmod(&f, 0o600);
        // group-writable directory
        chmod(&d, 0o770);
        assert_eq!(read(&d, CONSENT_FILE), None);
        chmod(&d, 0o700);
        assert!(read(&d, CONSENT_FILE).is_some());
        // a symlink to a good file
        fs::write(d.join("real"), &body).unwrap();
        chmod(&d.join("real"), 0o600);
        symlink(d.join("real"), d.join("ai.json")).unwrap();
        assert_eq!(read(&d, "ai.json"), None);
        // a directory named like the file, and an absent file
        fs::create_dir(d.join("dir.json")).unwrap();
        assert_eq!(read(&d, "dir.json"), None);
        assert_eq!(read(&d, "nope.json"), None);
        // another uid: only a root run can make one
        // SAFETY: geteuid has no preconditions.
        if unsafe { libc::geteuid() } == 0 {
            let p = d.join(CONSENT_FILE);
            let c = std::ffi::CString::new(p.to_str().unwrap()).unwrap();
            // SAFETY: valid NUL-terminated path.
            assert_eq!(unsafe { libc::chown(c.as_ptr(), 12345, 12345) }, 0);
            assert_eq!(read(&d, CONSENT_FILE), None);
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn owner_check_compares_the_uid() {
        use std::os::unix::fs::MetadataExt;
        let d = tmp();
        write(&d, CONSENT_FILE, &to_body(Provider::Claude, 1)).unwrap();
        let m = fs::metadata(d.join(CONSENT_FILE)).unwrap();
        assert!(trusted_by(&m, m.uid()));
        assert!(!trusted_by(&m, m.uid() + 1));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_file_over_the_cap_is_cut_not_read_whole() {
        let d = tmp();
        write(&d, SETTINGS_FILE, &"x".repeat(100_000)).unwrap();
        assert_eq!(read(&d, SETTINGS_FILE).unwrap().len(), 64 * 1024);
        let _ = fs::remove_dir_all(&d);
    }
}
