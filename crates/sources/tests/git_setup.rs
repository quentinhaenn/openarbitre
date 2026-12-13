//! The git reads of the exhaustive setup on a real temporary repository (ST-196 RG-196-10, 14, 24).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use anvil_sources::git::Git;

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-gitsetup-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn git(dir: &Path, date: Option<&str>, args: &[&str]) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(dir).args(args);
    c.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("LC_ALL", "C");
    if let Some(d) = date {
        c.env("GIT_COMMITTER_DATE", d).env("GIT_AUTHOR_DATE", d);
    }
    let out = c.output().expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn commit(d: &Path, date: Option<&str>, files: &[(&str, &str)], subject: &str) -> String {
    for (p, body) in files {
        let full = d.join(p);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, body).unwrap();
    }
    git(d, date, &["add", "-A"]);
    git(d, date, &["commit", "-q", "-m", subject]);
    git(d, None, &["rev-parse", "HEAD"]).trim().to_string()
}

fn repo(tag: &str) -> PathBuf {
    let d = tmp(tag);
    git(&d, None, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&d, None, &["config", k, v]);
    }
    d
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

// RG-196-14
#[test]
fn the_log_has_the_sha_the_time_the_subject_and_the_files_newest_first() {
    let d = repo("log");
    let a = commit(
        &d,
        None,
        &[("crates/x/a.rs", "1"), ("docs/n.md", "1")],
        "ST-1: first",
    );
    let b = commit(&d, None, &[("crates/x/a.rs", "2")], "ST-2: second");
    let log = Git::log_files(s(&d), "12 months ago", ".").unwrap();
    let lines: Vec<&str> = log.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 5, "{log}");
    let head = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        (
            f[0].to_string(),
            f[1].parse::<u64>().is_ok(),
            f[2].to_string(),
        )
    };
    assert_eq!(
        head(lines[0]),
        (format!("@{b}"), true, "ST-2: second".into())
    );
    assert_eq!(lines[1], "M\tcrates/x/a.rs");
    assert_eq!(
        head(lines[2]),
        (format!("@{a}"), true, "ST-1: first".into())
    );
    assert!(lines[3..].contains(&"A\tcrates/x/a.rs") && lines[3..].contains(&"A\tdocs/n.md"));
}

#[test]
fn the_log_is_limited_to_the_scope_and_to_the_period() {
    let d = repo("scope");
    commit(
        &d,
        Some("2020-01-01T00:00:00"),
        &[("crates/x/old.rs", "1")],
        "old",
    );
    commit(
        &d,
        None,
        &[("crates/x/a.rs", "1"), ("docs/n.md", "1")],
        "new",
    );
    let log = Git::log_files(s(&d), "12 months ago", "crates/x").unwrap();
    assert!(
        log.contains("a.rs") && !log.contains("n.md") && !log.contains("old.rs"),
        "{log}"
    );
    let all = Git::log_files(s(&d), "20 years ago", ".").unwrap();
    assert!(all.contains("old.rs"));
    // a repository that is not a directory is an error, not an empty log
    assert!(Git::log_files("/no/such/dir", "12 months ago", ".").is_err());
}

// RG-196-10
#[test]
fn a_commit_prefix_of_7_hex_or_more_exists_and_nothing_else_does() {
    let d = repo("exists");
    let c = commit(&d, None, &[("a.txt", "x")], "one");
    let tree = git(&d, None, &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_string();
    let blob = git(&d, None, &["rev-parse", "HEAD:a.txt"])
        .trim()
        .to_string();
    assert!(Git::object_exists(s(&d), &c));
    assert!(Git::object_exists(s(&d), &c[..7]));
    // wrong cases: a tree id, a blob id, 6 characters, an absent id, a name, an option
    assert!(!Git::object_exists(s(&d), &tree));
    assert!(!Git::object_exists(s(&d), &blob));
    assert!(!Git::object_exists(s(&d), &c[..6]));
    assert!(!Git::object_exists(s(&d), "deadbeefdeadbeef"));
    assert!(!Git::object_exists(s(&d), "HEAD"));
    assert!(!Git::object_exists(s(&d), "--all"));
    assert!(!Git::object_exists(s(&d), &format!("{c}0")));
    assert!(!Git::object_exists("/no/such/dir", &c));
}

// RG-196-24
#[test]
fn the_blob_id_of_a_path_at_a_revision() {
    let d = repo("blob");
    let first = commit(&d, None, &[("docs/a.md", "one")], "one");
    commit(&d, None, &[("docs/a.md", "two")], "two");
    let want = |body: &str| {
        let f = d.join("tmp.txt");
        std::fs::write(&f, body).unwrap();
        let id = git(&d, None, &["hash-object", "tmp.txt"])
            .trim()
            .to_string();
        std::fs::remove_file(f).unwrap();
        id
    };
    assert_eq!(
        Git::rev_parse(s(&d), &first, "docs/a.md"),
        Some(want("one"))
    );
    assert_eq!(
        Git::rev_parse(s(&d), "HEAD", "docs/a.md"),
        Some(want("two"))
    );
    assert_ne!(
        Git::rev_parse(s(&d), &first, "docs/a.md"),
        Git::rev_parse(s(&d), "HEAD", "docs/a.md")
    );
    // absent path, absent revision, a folder (not a blob), an option-looking rev or path
    assert_eq!(Git::rev_parse(s(&d), "HEAD", "docs/gone.md"), None);
    assert_eq!(Git::rev_parse(s(&d), "deadbeef", "docs/a.md"), None);
    assert_eq!(Git::rev_parse(s(&d), "HEAD", "docs"), None);
    assert_eq!(Git::rev_parse(s(&d), "--all", "docs/a.md"), None);
    assert_eq!(Git::rev_parse(s(&d), "HEAD", "--x"), None);
    assert_eq!(Git::rev_parse("/no/such/dir", "HEAD", "docs/a.md"), None);
}
