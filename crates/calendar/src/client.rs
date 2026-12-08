use std::path::Path;

use serde_json::Value;

/// File name under the config directory.
pub const FILE: &str = "google-client.json";

#[derive(Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub id: String,
    pub secret: Option<String>,
}

/// The client to use, `None` when none is configured. `env` reads a variable; `uid` is the
/// user the file must belong to.
pub fn lookup(dir: &Path, env: impl Fn(&str) -> Option<String>, uid: u32) -> Option<ClientConfig> {
    let set = |k: &str| env(k).filter(|v| !v.is_empty());
    if let Some(id) = set("ARBITRE_GOOGLE_CLIENT_ID") {
        return Some(ClientConfig {
            id,
            secret: set("ARBITRE_GOOGLE_CLIENT_SECRET"),
        });
    }
    from_file(&dir.join(FILE), uid)
}

/// Read through the opened descriptor: a regular file, mode 0600 or tighter, owned by `uid`,
/// not a symlink (what is checked is what is read).
#[cfg(unix)]
fn from_file(path: &Path, uid: u32) -> Option<ClientConfig> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    if std::fs::symlink_metadata(path).ok()?.is_symlink() {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let m = file.metadata().ok()?;
    if !m.is_file() || m.permissions().mode() & 0o077 != 0 || m.uid() != uid {
        return None;
    }
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let field = |k: &str| v[k].as_str().filter(|s| !s.is_empty()).map(String::from);
    Some(ClientConfig {
        id: field("client_id")?,
        secret: field("client_secret"),
    })
}

#[cfg(not(unix))]
fn from_file(_: &Path, _: u32) -> Option<ClientConfig> {
    None
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    use super::*;

    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("arbitre-client-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(d: &Path, mode: u32, body: &str) {
        let f = d.join(FILE);
        let _ = std::fs::remove_file(&f);
        std::fs::write(&f, body).unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    fn me(d: &Path) -> u32 {
        std::fs::metadata(d).unwrap().uid()
    }

    const NONE: fn(&str) -> Option<String> = |_| None;

    #[test]
    fn a_private_file_is_read() {
        let d = dir("ok");
        write(&d, 0o600, r#"{"client_id":"cid.x","client_secret":"cs"}"#);
        let c = lookup(&d, NONE, me(&d)).unwrap();
        assert_eq!((c.id.as_str(), c.secret.as_deref()), ("cid.x", Some("cs")));
        write(&d, 0o600, r#"{"client_id":"cid.y"}"#);
        assert_eq!(lookup(&d, NONE, me(&d)).unwrap().secret, None);
    }

    #[test]
    fn a_file_open_to_others_is_not_read() {
        let d = dir("mode");
        write(&d, 0o644, r#"{"client_id":"cid.x"}"#);
        assert!(lookup(&d, NONE, me(&d)).is_none());
        write(&d, 0o640, r#"{"client_id":"cid.x"}"#);
        assert!(lookup(&d, NONE, me(&d)).is_none());
    }

    #[test]
    fn a_file_of_another_user_is_not_read() {
        let d = dir("owner");
        write(&d, 0o600, r#"{"client_id":"cid.x"}"#);
        assert!(lookup(&d, NONE, me(&d) + 1).is_none());
    }

    #[test]
    fn a_symlink_is_not_followed() {
        let d = dir("link");
        let real = d.join("real.json");
        std::fs::write(&real, r#"{"client_id":"cid.x"}"#).unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink(&real, d.join(FILE)).unwrap();
        assert!(lookup(&d, NONE, me(&d)).is_none());
    }

    #[test]
    fn a_bad_file_or_no_file_gives_none() {
        let d = dir("bad");
        assert!(lookup(&d, NONE, me(&d)).is_none());
        write(&d, 0o600, "not json");
        assert!(lookup(&d, NONE, me(&d)).is_none());
        write(&d, 0o600, r#"{"client_id":""}"#);
        assert!(lookup(&d, NONE, me(&d)).is_none());
    }

    #[test]
    fn the_environment_wins_over_the_file() {
        let d = dir("env");
        write(&d, 0o600, r#"{"client_id":"from-file"}"#);
        let env = |k: &str| match k {
            "ARBITRE_GOOGLE_CLIENT_ID" => Some("from-env".to_string()),
            "ARBITRE_GOOGLE_CLIENT_SECRET" => Some("s-env".to_string()),
            _ => None,
        };
        let c = lookup(&d, env, me(&d)).unwrap();
        assert_eq!(
            (c.id.as_str(), c.secret.as_deref()),
            ("from-env", Some("s-env"))
        );
    }
}
