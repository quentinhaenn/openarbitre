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
    assert_eq!(ready(Git.default_branch("r")), Err(want()));
}

/// Commit with a file change on the current branch; returns its id.
fn commit(d: &Path, file: &str, text: &str) -> String {
    std::fs::write(d.join(file), text).unwrap();
    git(d, &["add", file]);
    git(d, &["commit", "-q", "-m", text]);
    git(d, &["rev-parse", "HEAD"]).trim().to_string()
}

fn anc(d: &Path, a: &str, b: &str) -> Result<bool, PortError> {
    ready(Git.is_ancestor(s(d), a, b))
}

#[test]
fn is_ancestor_ancestor_equal_descendant_and_unrelated() {
    let d = repo("anc");
    let one = git(&d, &["rev-parse", "HEAD"]).trim().to_string();
    let two = commit(&d, "a.txt", "two");
    assert_eq!(anc(&d, &one, &two), Ok(true));
    assert_eq!(anc(&d, &two, &two), Ok(true));
    assert_eq!(anc(&d, &two, &one), Ok(false));
    git(&d, &["checkout", "-q", "-b", "side", &one]);
    let side = commit(&d, "b.txt", "side");
    assert_eq!(anc(&d, &side, &two), Ok(false));
    assert_eq!(anc(&d, &two, &side), Ok(false));
}

#[test]
fn is_ancestor_with_a_commit_unknown_locally_is_an_error_not_false() {
    let d = repo("anc-unknown");
    let one = git(&d, &["rev-parse", "HEAD"]).trim().to_string();
    let unknown = "1".repeat(40);
    assert!(matches!(anc(&d, &one, &unknown), Err(PortError::Failed(_))));
    assert!(matches!(anc(&d, &unknown, &one), Err(PortError::Failed(_))));
}

#[test]
fn is_ancestor_refuses_anything_that_is_not_a_hex_id_before_calling_git() {
    let d = repo("anc-hex");
    let one = git(&d, &["rev-parse", "HEAD"]).trim().to_string();
    let no = Err(PortError::Failed("not a commit id".into()));
    for bad in ["", "--help", "HEAD", "main", "zz", "abc", "-1234"] {
        assert_eq!(anc(&d, bad, &one), no, "{bad:?}");
        assert_eq!(anc(&d, &one, bad), no, "{bad:?}");
    }
    let gone = Path::new("/nonexistent-dir");
    assert_eq!(anc(gone, &one, &one), Err(PortError::NotFound));
}

/// RG-ST39-4.1 (c): after a squash merge the copy head is not an ancestor of the squash commit;
/// only the review head (recorded from the forge) equals it.
#[test]
fn is_ancestor_squash_fixture_head_is_not_an_ancestor_of_the_squash_commit() {
    let d = repo("squash");
    git(&d, &["checkout", "-q", "-b", "feature"]);
    commit(&d, "f.txt", "feature one");
    let head = commit(&d, "f.txt", "feature two");
    git(&d, &["checkout", "-q", "main"]);
    git(&d, &["merge", "--squash", "feature"]);
    git(&d, &["commit", "-q", "-m", "squash"]);
    let squash = git(&d, &["rev-parse", "HEAD"]).trim().to_string();
    git(&d, &["branch", "-D", "feature"]);
    assert_eq!(anc(&d, &head, &squash), Ok(false));
    assert_eq!(anc(&d, &head, &head), Ok(true));
}

fn canon(p: &str) -> String {
    s(&Path::new(p).canonicalize().unwrap()).to_string()
}

#[test]
fn worktree_add_makes_path_and_branch_at_head_and_a_second_add_fails_clean() {
    let d = repo("wt-add");
    let wt = tmp("wt-add-copy").join("a copy");
    ready(Git.worktree_add(s(&d), s(&wt), "oa/c/s-1")).unwrap();
    assert!(wt.join("a.txt").is_file());
    assert_eq!(
        git(&wt, &["rev-parse", "HEAD"]),
        git(&d, &["rev-parse", "HEAD"])
    );
    assert_eq!(git(&wt, &["branch", "--show-current"]).trim(), "oa/c/s-1");
    let before = git(&d, &["branch", "--list"]);
    assert!(matches!(
        ready(Git.worktree_add(s(&d), s(&wt), "oa/c/s-2")),
        Err(PortError::Failed(_))
    ));
    assert_eq!(git(&d, &["branch", "--list"]), before);
}

#[test]
fn worktree_add_at_starts_at_the_given_commit_not_at_head() {
    let d = repo("wt-at");
    let first = git(&d, &["rev-parse", "HEAD"]).trim().to_string();
    std::fs::write(d.join("a.txt"), "two").unwrap();
    git(&d, &["commit", "-q", "-am", "two"]);
    let wt = tmp("wt-at-copy").join("c");
    ready(Git.worktree_add_at(s(&d), s(&wt), "oa/c/s-1", &first)).unwrap();
    assert_eq!(git(&wt, &["rev-parse", "HEAD"]).trim(), first);
    assert_eq!(std::fs::read_to_string(wt.join("a.txt")).unwrap(), "one");
    assert_eq!(git(&wt, &["branch", "--show-current"]).trim(), "oa/c/s-1");
    // an empty start is `worktree_add`: the head
    let at_head = tmp("wt-at-head").join("c");
    ready(Git.worktree_add_at(s(&d), s(&at_head), "oa/c/s-2", "")).unwrap();
    assert_eq!(
        git(&at_head, &["rev-parse", "HEAD"]),
        git(&d, &["rev-parse", "HEAD"])
    );
}

#[test]
fn worktree_add_at_an_unknown_or_option_like_start_fails_and_leaves_no_branch() {
    let d = repo("wt-at-bad");
    let before = git(&d, &["branch", "--list"]);
    for bad in ["0123456789abcdef0123456789abcdef01234567", "--detach"] {
        let wt = tmp("wt-at-bad-copy").join("c");
        assert!(matches!(
            ready(Git.worktree_add_at(s(&d), s(&wt), "oa/c/s-1", bad)),
            Err(PortError::Failed(_))
        ));
        assert!(!wt.exists());
        assert_eq!(git(&d, &["branch", "--list"]), before);
    }
}

#[test]
fn worktree_add_from_a_detached_head() {
    let d = repo("wt-detached");
    git(&d, &["checkout", "-q", "--detach"]);
    let wt = tmp("wt-detached-copy").join("c");
    ready(Git.worktree_add(s(&d), s(&wt), "oa/c/s-1")).unwrap();
    assert_eq!(
        git(&wt, &["rev-parse", "HEAD"]),
        git(&d, &["rev-parse", "HEAD"])
    );
}

#[test]
fn worktree_remove_refuses_a_modified_copy_and_removes_a_clean_one_with_its_branch() {
    let d = repo("wt-remove");
    let wt = tmp("wt-remove-copy").join("c");
    ready(Git.worktree_add(s(&d), s(&wt), "oa/c/s-1")).unwrap();
    std::fs::write(wt.join("a.txt"), "changed").unwrap();
    assert!(matches!(
        ready(Git.worktree_remove(s(&d), s(&wt))),
        Err(PortError::Failed(_))
    ));
    assert_eq!(
        std::fs::read_to_string(wt.join("a.txt")).unwrap(),
        "changed"
    );
    git(&wt, &["checkout", "-q", "--", "a.txt"]);
    ready(Git.worktree_remove(s(&d), s(&wt))).unwrap();
    assert!(!wt.exists());
    assert!(!git(&d, &["branch", "--list"]).contains("oa/c/s-1"));
}

#[test]
fn worktree_list_is_sorted_and_handles_spaces() {
    let d = repo("wt-list");
    let base = tmp("wt-list-copies");
    let (b, a) = (base.join("b copy"), base.join("a copy"));
    ready(Git.worktree_add(s(&d), s(&b), "oa/c/s-b")).unwrap();
    ready(Git.worktree_add(s(&d), s(&a), "oa/c/s-a")).unwrap();
    let listed = ready(Git.worktree_list(s(&d))).unwrap();
    let mut sorted = listed.clone();
    sorted.sort();
    assert_eq!(listed, sorted);
    let mut want = vec![canon(s(&d)), canon(s(&a)), canon(s(&b))];
    let mut got: Vec<String> = listed.iter().map(|p| canon(p)).collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
}
