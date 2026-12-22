//! The shell on real temporary git repositories (T-8, RG-ST22-2.2, 2.9, INV-ST22-16).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_core::{ActionError, Category, Value, encode};
use anvil_diff::check_against;

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-diff-{}-{}-{tag}",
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
            "not inside a git repository: {}; run anvil diff check from your repository",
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
    put(d, ".anvil/invariants.toml", inv);
    check_against(d, None)
}

#[test]
fn invariants_file_is_read_even_when_ignored() {
    let d = repo(
        "ignored-inv",
        &[
            (".gitignore", ".anvil/\n"),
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
    put(&d, ".anvil/invariants.toml", "format = 2\n");
    let e = check_against(&d, None).unwrap_err();
    assert_eq!(e.id(), "invariants_refused", "{}", e.message());
    put(&d, ".anvil/invariants.toml", INV);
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
                ".anvil/invariants.toml: cannot read the file ({reason})"
            )]
        );
    };
    let d = repo("inv-dir", &[("Cargo.toml", PKG)]);
    fs::create_dir_all(d.join(".anvil/invariants.toml")).unwrap();
    want(check_against(&d, None).unwrap_err(), "not a regular file");

    let d = repo("inv-utf8", &[("Cargo.toml", PKG)]);
    put(&d, ".anvil/x", "");
    fs::write(d.join(".anvil/invariants.toml"), [0xff, 0xfe, 0x00]).unwrap();
    want(check_against(&d, None).unwrap_err(), "not valid UTF-8");

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let d = repo("inv-link", &[("Cargo.toml", PKG)]);
        put(&d, "elsewhere.toml", INV);
        fs::create_dir_all(d.join(".anvil")).unwrap();
        symlink(d.join("elsewhere.toml"), d.join(".anvil/invariants.toml")).unwrap();
        want(check_against(&d, None).unwrap_err(), "symbolic link");

        let d = repo("inv-perm", &[("Cargo.toml", PKG)]);
        put(&d, ".anvil/invariants.toml", INV);
        fs::set_permissions(
            d.join(".anvil/invariants.toml"),
            fs::Permissions::from_mode(0o000),
        )
        .unwrap();
        let r = check_against(&d, None);
        fs::set_permissions(
            d.join(".anvil/invariants.toml"),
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
    put(&d, ".anvil/invariants.toml", INV);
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
    put(&d, ".anvil/invariants.toml", INV);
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

/// A committed repository whose config names a `clean`, a `process` and an `fsmonitor` program,
/// each touching `marker`.
#[cfg(unix)]
fn hostile(tag: &str) -> (PathBuf, PathBuf) {
    let d = repo(tag, &[("a.txt", "a\n"), ("b.dat", "b\n"), ("laws/x", "x")]);
    git(&d, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&d, &[&who[..], &["commit", "-qm", "c"]].concat());
    let marker = tmp("marker").join("ran");
    put(
        &d,
        ".git/info/attributes",
        "*.txt filter=c=d\n*.dat filter=p\n",
    );
    let touch = format!("touch '{}'; cat", marker.display());
    // a name with `=`: `-c` could not switch it off
    git(&d, &["config", "filter.c=d.clean", &touch]);
    git(&d, &["config", "filter.p.process", &touch]);
    git(&d, &["config", "filter.p.required", "true"]);
    git(&d, &["config", "core.fsmonitor", &touch]);
    (d, marker)
}

/// Moves the date of `rel`, so that git has to read it again.
#[cfg(unix)]
fn redate(d: &Path, rel: &str) {
    let f = fs::File::options().write(true).open(d.join(rel)).unwrap();
    f.set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
}

#[cfg(unix)]
#[test]
fn clean_runs_no_program_the_repository_names() {
    let (d, marker) = hostile("hostile");
    redate(&d, "a.txt");
    redate(&d, "b.dat");
    assert!(anvil_diff::repo::clean(&d, &["laws"]), "same content");
    assert!(!marker.exists(), "a program ran");
    put(&d, "a.txt", "changed\n");
    assert!(!anvil_diff::repo::clean(&d, &["laws"]), "changed content");
    assert!(!marker.exists(), "a program ran");
    // the fixture is armed: the plain command does run them
    let _ = Command::new("git")
        .current_dir(&d)
        .args(["status", "--porcelain", "--untracked-files=no"])
        .output()
        .unwrap();
    assert!(marker.exists(), "nothing to guard against");
}

#[cfg(unix)]
#[test]
fn clean_sees_untracked_files_under_the_given_paths_only() {
    let (d, _) = hostile("untracked");
    put(&d, "elsewhere/n", "n");
    assert!(anvil_diff::repo::clean(&d, &["laws"]));
    put(&d, "laws/n", "n");
    assert!(!anvil_diff::repo::clean(&d, &["laws"]));
}

#[cfg(unix)]
#[test]
fn a_config_that_cannot_be_read_is_not_clean() {
    let (d, _) = hostile("broken");
    assert!(anvil_diff::repo::clean(&d, &["laws"]));
    put(&d, ".git/config", "[filter\n");
    assert!(!anvil_diff::repo::clean(&d, &["laws"]));
}

#[cfg(unix)]
#[test]
fn clean_runs_no_program_a_submodule_names() {
    let commit = |d: &Path| {
        git(d, &["add", "-A"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(d, &[&who[..], &["commit", "-qm", "c"]].concat());
    };
    let inner = repo("inner", &[("a.txt", "a\n")]);
    commit(&inner);
    let d = repo("outer", &[("laws/x", "x")]);
    let from = inner.to_str().unwrap();
    let allow = ["-c", "protocol.file.allow=always"];
    git(
        &d,
        &[&allow[..], &["submodule", "add", "-q", from, "sub"]].concat(),
    );
    commit(&d);
    let marker = tmp("marker").join("ran");
    let sub = d.join("sub");
    put(
        &d,
        ".git/modules/sub/info/attributes",
        "*.txt filter=mark\n",
    );
    let touch = format!("touch '{}'; cat", marker.display());
    git(&sub, &["config", "filter.mark.clean", &touch]);
    redate(&sub, "a.txt");
    assert!(anvil_diff::repo::clean(&d, &["laws"]));
    assert!(!marker.exists(), "a program of the submodule ran");
}
