//! Contract of the git adapter on a real temporary repository (ST-33 RG-ST33-5.4, 5.1).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use arbitre_core::{PortError, Repo, ready};
use arbitre_sources::git::{Git, NOT_IMPLEMENTED};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-git-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("LC_ALL", "C")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A repository with one tracked file and one commit.
fn repo(tag: &str) -> PathBuf {
    let d = tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&d, &["config", k, v]);
    }
    std::fs::write(d.join("a.txt"), "one").unwrap();
    git(&d, &["add", "a.txt"]);
    git(&d, &["commit", "-q", "-m", "one"]);
    d
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn head_follows_commits() {
    let d = repo("head");
    let first = ready(Git.head(s(&d))).unwrap();
    assert_eq!(first, git(&d, &["rev-parse", "HEAD"]).trim());
    std::fs::write(d.join("a.txt"), "two").unwrap();
    git(&d, &["commit", "-q", "-am", "two"]);
    let second = ready(Git.head(s(&d))).unwrap();
    assert_eq!(second, git(&d, &["rev-parse", "HEAD"]).trim());
    assert_ne!(first, second);
}

#[test]
fn dirty_tracked_file_is_not_clean_untracked_is() {
    let d = repo("clean");
    std::fs::write(d.join("new.txt"), "x").unwrap();
    assert_eq!(ready(Git.tracked_clean(s(&d))), Ok(true));
    std::fs::write(d.join("a.txt"), "changed").unwrap();
    assert_eq!(ready(Git.tracked_clean(s(&d))), Ok(false));
}

#[test]
fn absent_path_is_not_found_non_repository_fails() {
    let d = tmp("plain");
    assert_eq!(
        ready(Git.head(s(&d.join("missing")))),
        Err(PortError::NotFound)
    );
    assert!(matches!(ready(Git.head(s(&d))), Err(PortError::Failed(_))));
    assert!(matches!(
        ready(Git.tracked_clean(s(&d))),
        Err(PortError::Failed(_))
    ));
}

#[test]
fn awkward_path_is_read_and_never_interpreted() {
    let base = tmp("awkward");
    let d = base.join("a b;touch pwned");
    std::fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&d, &["config", k, v]);
    }
    git(&d, &["commit", "-q", "--allow-empty", "-m", "x"]);
    let head = ready(Git.head(s(&d))).unwrap();
    assert_eq!(head, git(&d, &["rev-parse", "HEAD"]).trim());
    assert!(!base.join("pwned").exists() && !Path::new("pwned").exists());
}

#[test]
fn unimplemented_operations_say_so() {
    let want = || PortError::Failed(NOT_IMPLEMENTED.into());
    assert_eq!(ready(Git.is_ancestor("r", "a", "b")), Err(want()));
    assert_eq!(ready(Git.default_branch("r")), Err(want()));
}
