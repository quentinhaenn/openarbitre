//! Contract of `Git::fingerprints` on a real temporary repository (ST-41 RG-ST41-1.2, A-4).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use arbitre_core::{Place, PortError, Repo, ready};
use arbitre_sources::git::Git;

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-fp-{tag}-{}-{}",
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
        // A clone has no local identity; the global config is /dev/null.
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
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

/// Fingerprint of `path` in the working copy `d`.
fn fp(d: &Path, path: &str) -> Option<String> {
    let paths = [path.to_string()];
    let place = Place::Copy(s(d).into());
    ready(Git.fingerprints(s(d), &place, &paths)).unwrap()[path].clone()
}

#[test]
fn a_file_follows_its_content_even_uncommitted() {
    let d = repo("file");
    let blob = git(&d, &["rev-parse", "HEAD:a.txt"]);
    assert_eq!(fp(&d, "a.txt"), Some(blob.clone()));
    std::fs::write(d.join("a.txt"), "edited").unwrap();
    let edited = fp(&d, "a.txt").unwrap();
    assert_ne!(edited, blob);
    assert_eq!(edited, git(&d, &["hash-object", "a.txt"]));
}

#[test]
fn same_content_in_two_copies_gives_the_same_id() {
    let (a, b) = (repo("copy-a"), repo("copy-b"));
    assert_eq!(fp(&a, "a.txt"), fp(&b, "a.txt"));
    assert!(fp(&a, "a.txt").is_some());
}

#[test]
fn a_deleted_or_unknown_path_is_none() {
    let d = repo("gone");
    std::fs::remove_file(d.join("a.txt")).unwrap();
    assert_eq!(fp(&d, "a.txt"), None);
    assert_eq!(fp(&d, "never/was.rs"), None);
}

#[test]
fn a_folder_changes_only_when_a_file_under_it_does() {
    let d = repo("dir");
    std::fs::create_dir_all(d.join("src/deep")).unwrap();
    std::fs::write(d.join("src/deep/x.rs"), "1").unwrap();
    std::fs::write(d.join("other.rs"), "1").unwrap();
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "tree"]);
    let committed = git(&d, &["rev-parse", "HEAD:src"]);
    assert_eq!(fp(&d, "src"), Some(committed.clone()));
    std::fs::write(d.join("other.rs"), "2").unwrap();
    assert_eq!(fp(&d, "src"), Some(committed.clone()), "unrelated file");
    std::fs::write(d.join("src/deep/x.rs"), "2").unwrap();
    let changed = fp(&d, "src").unwrap();
    assert_ne!(changed, committed);
    std::fs::write(d.join("src/new.rs"), "n").unwrap();
    assert_ne!(fp(&d, "src").unwrap(), changed, "an untracked file counts");
    assert_eq!(
        git(&d, &["diff", "--cached", "--name-only"]),
        "",
        "real index untouched"
    );
}

#[test]
fn the_whole_repository_has_a_tree_id_and_a_squash_changes_nothing() {
    let d = repo("root");
    assert_eq!(fp(&d, ""), Some(git(&d, &["rev-parse", "HEAD^{tree}"])));
    std::fs::write(d.join("b.txt"), "b").unwrap();
    git(&d, &["add", "b.txt"]);
    git(&d, &["commit", "-q", "-m", "two"]);
    std::fs::write(d.join("c.txt"), "c").unwrap();
    git(&d, &["add", "c.txt"]);
    git(&d, &["commit", "-q", "-m", "three"]);
    let (file, whole) = (fp(&d, "b.txt"), fp(&d, ""));
    git(&d, &["reset", "-q", "--soft", "HEAD~2"]);
    git(&d, &["commit", "-q", "-m", "squashed"]);
    assert_eq!((fp(&d, "b.txt"), fp(&d, "")), (file, whole));
}

#[test]
fn the_default_place_reads_the_committed_state_only() {
    let d = repo("default");
    let blob = git(&d, &["rev-parse", "HEAD:a.txt"]);
    std::fs::write(d.join("a.txt"), "dirty").unwrap();
    let paths = ["a.txt".to_string(), "nope".to_string(), String::new()];
    let got = ready(Git.fingerprints(s(&d), &Place::Default, &paths)).unwrap();
    assert_eq!(got["a.txt"], Some(blob));
    assert_eq!(got["nope"], None);
    assert_eq!(got[""], Some(git(&d, &["rev-parse", "HEAD^{tree}"])));
}

#[test]
fn the_default_place_follows_the_remote_default_branch() {
    let origin = repo("origin");
    let clone = tmp("clone");
    git(&clone, &["clone", "-q", s(&origin), "."]);
    std::fs::write(clone.join("local.txt"), "l").unwrap();
    git(&clone, &["add", "local.txt"]);
    git(&clone, &["commit", "-q", "-m", "ahead"]);
    let paths = ["local.txt".to_string(), "a.txt".to_string()];
    let got = ready(Git.fingerprints(s(&clone), &Place::Default, &paths)).unwrap();
    assert_eq!(got["local.txt"], None, "not on the default branch yet");
    assert!(got["a.txt"].is_some());
}

#[test]
fn a_directory_that_is_not_a_repository_fails() {
    let d = tmp("plain");
    std::fs::write(d.join("f"), "x").unwrap();
    let paths = [String::new()];
    let r = ready(Git.fingerprints(s(&d), &Place::Copy(s(&d).into()), &paths));
    assert!(matches!(r, Err(PortError::Failed(_))), "{r:?}");
}
