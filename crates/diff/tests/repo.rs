//! The shell on real temporary git repositories (T-8, RG-ST22-2.2, 2.9, INV-ST22-16).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use arbitre_core::{ActionError, Category, Value, encode};
use arbitre_diff::check_against;

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "arbitre-diff-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn repo(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = tmp(tag);
    git(&d, &["init", "-q"]);
    for (p, t) in files {
        put(&d, p, t);
    }
    d
}

const INV: &str = "format = 1\n[[invariant]]\nname = \"no-std\"\ndescription = \"d\"\nfrom = \"rust:demo\"\nnever_imports = [\"rust:std\"]\n";
const PKG: &str = "[package]\nname = \"demo\"\n";

fn data(e: &ActionError) -> String {
    encode(e.data().expect("data"))
}

fn problems(e: &ActionError) -> Vec<String> {
    match e.data() {
        Some(Value::Object(o)) => match &o["problems"] {
            Value::List(l) => l
                .iter()
                .map(|v| match v {
                    Value::Str(s) => s.clone(),
                    _ => unreachable!(),
                })
                .collect(),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

#[test]
fn outside_a_repository_is_exit_3_even_without_invariants() {
    let d = tmp("outside");
    let e = check_against(&d, None).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "not_a_repository")
    );
    assert_eq!(
        e.message(),
        format!(
            "not inside a git repository: {}; run arbitre diff check from your repository",
            d.display()
        )
    );
}

#[test]
fn no_invariants_file_is_a_note_and_reads_nothing() {
    let d = repo(
        "none",
        &[("Cargo.toml", PKG), ("src/lib.rs", "use std::fmt;\n")],
    );
    let v = check_against(&d, None).unwrap();
    assert!(
        encode(&v).contains("no invariant declared"),
        "{}",
        encode(&v)
    );
    assert!(encode(&v).contains("\"checked_files\":0"));
}

#[test]
fn ignored_files_are_absent_untracked_ones_present_and_subdirectories_see_the_root() {
    let d = repo(
        "listing",
        &[
            (".gitignore", "target/\n"),
            ("Cargo.toml", PKG),
            ("src/lib.rs", "use std::fmt;\n"),
            ("target/junk.rs", "use std::fs;\n"),
            ("tools/gen.py", "x"),
            ("run.sh", "x"),
        ],
    );
    let e = check_with(&d, INV).unwrap_err();
    assert_eq!(e.id(), "check_failed");
    let json = data(&e);
    assert!(json.contains("\"at\":\"src/lib.rs:1:5\""), "{json}");
    assert!(!json.contains("junk.rs"));
    assert!(
        !json.contains(d.to_str().unwrap()),
        "absolute path in the report"
    );
    assert!(
        json.contains("\"not_checked\":[\"tools/gen.py\"]"),
        "{json}"
    );
    assert!(json.contains("\"checked_files\":1"), "{json}");
    assert_eq!(
        data(&check_against(&d.join("src"), None).unwrap_err()),
        json
    );
}

fn check_with(d: &Path, inv: &str) -> Result<Value, ActionError> {
    put(d, ".arbitre/invariants.toml", inv);
    check_against(d, None)
}

#[test]
fn invariants_file_is_read_even_when_ignored() {
    let d = repo(
        "ignored-inv",
        &[
            (".gitignore", ".arbitre/\n"),
            ("Cargo.toml", PKG),
            ("src/lib.rs", "use std::fmt;\n"),
        ],
    );
    assert_eq!(check_with(&d, INV).unwrap_err().id(), "check_failed");
}

#[test]
fn refused_file_wins_over_unlistable_repository_and_valid_file_does_not() {
    let d = repo("corrupt", &[("Cargo.toml", PKG), ("src/lib.rs", "")]);
    git(&d, &["add", "."]);
    fs::write(d.join(".git/index"), b"garbage garbage garbage").unwrap();
    put(&d, ".arbitre/invariants.toml", "format = 2\n");
    let e = check_against(&d, None).unwrap_err();
    assert_eq!(e.id(), "invariants_refused", "{}", e.message());
    put(&d, ".arbitre/invariants.toml", INV);
    let e = check_against(&d, None).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "repository_unreadable")
    );
}

#[test]
fn invariants_file_read_errors_have_fixed_reasons() {
    let want = |e: ActionError, reason: &str| {
        assert_eq!(e.id(), "invariants_refused");
        assert_eq!(
            problems(&e),
            [format!(
                ".arbitre/invariants.toml: cannot read the file ({reason})"
            )]
        );
    };
    let d = repo("inv-dir", &[("Cargo.toml", PKG)]);
    fs::create_dir_all(d.join(".arbitre/invariants.toml")).unwrap();
    want(check_against(&d, None).unwrap_err(), "not a regular file");

    let d = repo("inv-utf8", &[("Cargo.toml", PKG)]);
    put(&d, ".arbitre/x", "");
    fs::write(d.join(".arbitre/invariants.toml"), [0xff, 0xfe, 0x00]).unwrap();
    want(check_against(&d, None).unwrap_err(), "not valid UTF-8");

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let d = repo("inv-link", &[("Cargo.toml", PKG)]);
        put(&d, "elsewhere.toml", INV);
        fs::create_dir_all(d.join(".arbitre")).unwrap();
        symlink(d.join("elsewhere.toml"), d.join(".arbitre/invariants.toml")).unwrap();
        want(check_against(&d, None).unwrap_err(), "symbolic link");

        let d = repo("inv-perm", &[("Cargo.toml", PKG)]);
        put(&d, ".arbitre/invariants.toml", INV);
        fs::set_permissions(
            d.join(".arbitre/invariants.toml"),
            fs::Permissions::from_mode(0o000),
        )
        .unwrap();
        let r = check_against(&d, None);
        fs::set_permissions(
            d.join(".arbitre/invariants.toml"),
            fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        want(r.unwrap_err(), "permission denied");
    }
}

#[cfg(unix)]
#[test]
fn symlinked_source_is_unreadable_not_followed() {
    let d = repo(
        "symlink",
        &[("Cargo.toml", PKG), ("other.txt", "use std::fmt;\n")],
    );
    fs::create_dir_all(d.join("src")).unwrap();
    std::os::unix::fs::symlink(d.join("other.txt"), d.join("src/lib.rs")).unwrap();
    let json = data(&check_with(&d, INV).unwrap_err());
    assert!(json.contains("\"at\":\"src/lib.rs:1:1\""), "{json}");
    assert!(json.contains("symbolic link, not followed"), "{json}");
    assert!(json.contains("\"violations\":[]"), "{json}");
}

#[cfg(unix)]
#[test]
fn repository_config_programs_never_run_and_nothing_is_written() {
    let d = repo(
        "fsmonitor",
        &[("Cargo.toml", PKG), ("src/lib.rs", "fn f() {}\n")],
    );
    let marker = d.join("..").canonicalize().unwrap().join(format!(
        "marker-{}",
        d.file_name().unwrap().to_string_lossy()
    ));
    let hook = d.join("hook.sh");
    fs::write(&hook, format!("#!/bin/sh\ntouch {}\n", marker.display())).unwrap();
    git(
        &d,
        &["config", "core.fsmonitor", &hook.display().to_string()],
    );
    git(&d, &["config", "core.untrackedCache", "true"]);
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    put(&d, ".arbitre/invariants.toml", INV);
    let before = git(&d, &["status", "--porcelain"]);
    let index = fs::metadata(d.join(".git/index"))
        .ok()
        .and_then(|m| m.modified().ok());
    // `git status` itself runs the program: clear its trace before the check.
    let _ = fs::remove_file(&marker);
    check_against(&d, None).unwrap();
    assert!(!marker.exists(), "fsmonitor program ran");
    assert_eq!(git(&d, &["status", "--porcelain"]), before);
    assert_eq!(
        fs::metadata(d.join(".git/index"))
            .ok()
            .and_then(|m| m.modified().ok()),
        index
    );
}

#[test]
fn repository_unreadable_names_git_first_line() {
    let d = repo("odd", &[("Cargo.toml", PKG)]);
    fs::write(d.join(".git/index"), b"garbage garbage garbage").unwrap();
    put(&d, ".arbitre/invariants.toml", INV);
    let e = check_against(&d, None).unwrap_err();
    assert!(
        e.message()
            .starts_with("cannot list the repository files: "),
        "{}",
        e.message()
    );
    assert!(
        e.message().to_lowercase().contains("index"),
        "{}",
        e.message()
    );
}
