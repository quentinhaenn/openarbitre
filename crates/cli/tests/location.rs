//! Store location (ST-03 E-ST03-5, matrix US-5; RG-ST03-5.1 to 5.3, PROP-ST03-2).

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use support::*;

/// Platform default under `home` (RG-ST03-5.1); this test runs on Linux and macOS only.
fn default_under(home: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/anvil/anvil.db")
    } else {
        home.join(".local/share/anvil/anvil.db")
    }
}

/// `args` with no store named.
fn unnamed(home: &Path, args: &[&str]) -> Command {
    let mut c = cmd(home, args);
    c.env_remove("ANVIL_STORE");
    c
}

/// Row 1: a release build uses the default store, a development build refuses it.
#[track_caller]
fn default_store(r: &Run, home: &Path) {
    if cfg!(debug_assertions) {
        assert_eq!(r.code, 3, "{}", r.stderr);
        assert_eq!(failure(&doc(r)).2, "store_not_named");
        assert!(!default_under(home).parent().unwrap().exists());
    } else {
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert!(default_under(home).exists());
    }
}

const WRITE: [&str; 5] = ["test", "write", "--key", "k", "--json"];

#[test]
fn default_location() {
    let home = tmp("loc-default");
    default_store(&run(&mut unnamed(&home, &WRITE)), &home);
}

#[test]
fn empty_env_falls_back_to_default() {
    let home = tmp("loc-empty-env");
    let r = run(cmd(&home, &WRITE).env("ANVIL_STORE", ""));
    default_store(&r, &home);
}

/// Every way in: command, assistant server, interface.
#[cfg(debug_assertions)]
#[test]
fn a_development_build_leaves_an_existing_default_store_alone() {
    let home = tmp("loc-dev");
    let db = default_under(&home);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    populate(&db);
    let files = || {
        let mut v: Vec<_> = std::fs::read_dir(db.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap())
            .map(|e| (e.file_name(), std::fs::read(e.path()).unwrap()))
            .collect();
        v.sort();
        v
    };
    let before = files();
    for args in [
        &["test", "read", "--json"][..],
        &["law", "status", "--json"], // a module that is off
        &["serve", "--port", "0", "--json"],
    ] {
        let r = run(&mut unnamed(&home, args));
        assert_eq!(r.code, 3, "{args:?}: {}", r.stderr);
        assert_eq!(failure(&doc(&r)).2, "store_not_named", "{args:?}");
    }
    let r = run(unnamed(&home, &["status-line"]).stdin(Stdio::null()));
    assert_eq!(r.code, 0, "never breaks a session: {}", r.stderr);
    assert!(r.stderr.contains("development build"), "{}", r.stderr);
    assert!(before == files(), "the default store was opened");
    // named, the same file opens
    let r = on_store(&home, &db, &["test", "read"], true);
    assert_eq!(r.code, 0, "{}", r.stderr);
}

/// The status line reads `--store` as the commands do.
#[test]
fn the_status_line_uses_the_store_it_is_given() {
    let home = tmp("loc-status");
    let (named, other) = (home.join("a.db"), home.join("b.db"));
    let r = run(cmd(
        &home,
        &["status-line", &format!("--store={}", named.display())],
    )
    .env("ANVIL_STORE", &other)
    .stdin(Stdio::null()));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!((named.exists(), other.exists()), (true, false));
    let r = run(cmd(&home, &["status-line", "--store", ""])
        .env("ANVIL_STORE", &other)
        .stdin(Stdio::null()));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains("--store is empty"), "{}", r.stderr);
    assert!(!other.exists());
}

#[test]
fn help_and_version_need_no_store() {
    let home = tmp("loc-help");
    for args in [&["--help"][..], &["--version"], &["module", "--help"]] {
        let r = run(&mut unnamed(&home, args));
        assert_eq!(r.code, 0, "{args:?}: {}", r.stderr);
    }
}

/// The code index sits beside the selected store, `--store` included.
#[test]
fn code_index_follows_the_store() {
    let home = tmp("loc-index");
    let repo = home.join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
    std::fs::write(repo.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
    agents::git(&repo, &["init", "-q"]);
    agents::git(&repo, &["add", "."]);
    let store = home.join("chosen/a.db");
    let s = store.display().to_string();
    let r = anvil(
        &home,
        &["module", "enable", "--module", "code", "--store", &s],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let other = home.join("other/b.db");
    let r = run(cmd(&home, &["code", "map", "--store", &s])
        .env("ANVIL_STORE", &other)
        .current_dir(&repo));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(home.join("chosen/code-index.sqlite").exists());
    assert!(!home.join("other").exists());
    assert!(!default_under(&home).parent().unwrap().exists());
}

#[test]
fn env_location() {
    // Row 2.
    let home = tmp("loc-env");
    let a = home.join("a.db");
    let r = run(cmd(&home, &["test", "write", "--key", "k"]).env("ANVIL_STORE", &a));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(a.exists());
    assert!(!default_under(&home).exists());
}

#[test]
fn option_beats_env() {
    // Row 3.
    let home = tmp("loc-option");
    let (a, b) = (home.join("a.db"), home.join("b.db"));
    let b_text = b.display().to_string();
    let r = run(cmd(
        &home,
        &["test", "write", "--key", "k", "--store", b_text.as_str()],
    )
    .env("ANVIL_STORE", &a));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(b.exists());
    assert!(!a.exists());
}

#[test]
fn relative_path_from_current_directory() {
    let home = tmp("loc-relative");
    let r =
        run(cmd(&home, &["test", "write", "--key", "k", "--store", "rel.db"]).current_dir(&home));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(home.join("rel.db").exists());
}

#[cfg(unix)]
#[test]
fn uncreatable_directory() {
    // Row 4: read-only parent.
    use std::os::unix::fs::PermissionsExt;
    let home = tmp("loc-readonly");
    let ro = home.join("ro");
    std::fs::create_dir(&ro).unwrap();
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::create_dir(ro.join("probe")).is_ok() {
        eprintln!("running as root: permissions not enforced, case skipped");
        return;
    }
    let target = ro.join("x/a.db").display().to_string();
    let r = anvil(
        &home,
        &["test", "read", "--store", target.as_str(), "--json"],
    );
    let created = ro.join("x").exists();
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(failure(&doc(&r)).2, "storage_unavailable");
    assert!(!created);
}

#[test]
fn no_home() {
    // Row 5.
    let home = tmp("loc-no-home");
    let r = run(unnamed(&home, &["test", "read", "--json"]).env_remove("HOME"));
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(failure(&doc(&r)).2, "no_default_store");
}

#[test]
fn same_data_across_processes() {
    // Row 6.
    let home = tmp("loc-shared");
    let a = home.join("shared.db");
    let r = run(cmd(&home, &["test", "write", "--key", "k1"]).env("ANVIL_STORE", &a));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let r = run(cmd(&home, &["test", "read", "--json"]).env("ANVIL_STORE", &a));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(success(&doc(&r))["keys"], serde_json::json!(["k1"]));
}
