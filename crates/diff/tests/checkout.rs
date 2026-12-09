//! The git shell at a sha on temporary repositories (ST-64 T-4, RG-ST64-8, 9; cases 16, 37, 38).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use arbitre_diff::checkout::{
    blob_at, default_base, has_commit, main_tree, origin_repo, parse_origin, zone_files,
};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "arbitre-checkout-t-{}-{}-{tag}",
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
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A repository with one commit; returns its root and the sha.
fn repo(tag: &str, files: &[(&str, &str)]) -> (PathBuf, String) {
    let d = tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    for (p, t) in files {
        put(&d, p, t);
    }
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "c"]);
    let sha = git(&d, &["rev-parse", "HEAD"]);
    (d, sha)
}

#[test]
fn case37_main_tree_from_a_linked_worktree() {
    let (d, sha) = repo("c37", &[("a", "a")]);
    assert_eq!(main_tree(&d).unwrap(), d);
    let linked = tmp("linked").join("wt");
    git(
        &d,
        &[
            "worktree",
            "add",
            "--detach",
            linked.to_str().unwrap(),
            &sha,
        ],
    );
    assert_eq!(main_tree(&linked).unwrap(), d);
}

#[test]
fn zone_files_are_read_at_the_sha() {
    let (d, sha) = repo(
        "zf",
        &[
            (".ctdd/stories/ST-01/zones.toml", "Full = [\"a\"]\n"),
            (".ctdd/stories/ST-02/zones.toml", "Gen = [\"b\"]\n"),
            (".ctdd/stories/ST-02/other.toml", "x"),
            (".ctdd/stories/ST-03/deep/zones.toml", "x"),
            ("sub/.ctdd/stories/ST-04/zones.toml", "x"),
            (".ctdd/zones.toml", "x"),
        ],
    );
    put(
        &d,
        ".ctdd/stories/ST-01/zones.toml",
        "Gen = [\"changed\"]\n",
    );
    assert_eq!(
        zone_files(&d, &sha).unwrap(),
        [
            (
                ".ctdd/stories/ST-01/zones.toml".to_string(),
                "Full = [\"a\"]\n".to_string()
            ),
            (
                ".ctdd/stories/ST-02/zones.toml".to_string(),
                "Gen = [\"b\"]\n".to_string()
            ),
        ]
    );
    let (e, esha) = repo("zf-none", &[("a", "a")]);
    assert_eq!(zone_files(&e, &esha).unwrap(), []);
    assert!(zone_files(&e, "-x").is_err());
}

#[test]
fn default_base_prefers_origin_main() {
    let d = tmp("base");
    git(&d, &["init", "-q", "-b", "trunk"]);
    git(&d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    assert_eq!(default_base(&d), None);
    git(&d, &["branch", "main"]);
    assert_eq!(default_base(&d).as_deref(), Some("main"));
    git(&d, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(default_base(&d).as_deref(), Some("origin/main"));
}

#[test]
fn origin_urls() {
    let some = |o: &str, r: &str| Some((o.to_string(), r.to_string()));
    for (url, want) in [
        ("git@github.com:O/R.git", some("o", "r")),
        ("https://github.com/o/r", some("o", "r")),
        ("https://GitHub.com/Foo/Bar.git\n", some("foo", "bar")),
        ("ssh://git@github.com/o/r.git", some("o", "r")),
        ("https://github.com/o/r/", some("o", "r")),
        ("https://github.com/o/r.x", some("o", "r.x")),
        ("https://gitlab.com/o/r", None),
        ("https://github.com/o", None),
        ("https://github.com/o/r/extra", None),
        ("https://github.com/../r", None),
        ("https://github.com//r", None),
        ("https://evilgithub.com/o/r", None),
        ("/local/path/o/r", None),
        ("", None),
    ] {
        assert_eq!(parse_origin(url), want, "{url:?}");
    }
}

#[test]
fn origin_repo_reads_the_raw_remote() {
    let (d, _) = repo("origin", &[("a", "a")]);
    assert_eq!(origin_repo(&d), None);
    git(
        &d,
        &["remote", "add", "origin", "https://github.com/Acme/Tool"],
    );
    git(
        &d,
        &[
            "config",
            "url./tmp/bare.insteadOf",
            "https://github.com/Acme/Tool",
        ],
    );
    assert_eq!(origin_repo(&d), Some(("acme".into(), "tool".into())));
}

#[test]
fn has_commit_cases() {
    let (d, sha) = repo("has", &[("a", "a")]);
    assert!(has_commit(&d, &sha));
    assert!(!has_commit(&d, &"f".repeat(40)));
    assert!(!has_commit(&d, "-x"));
    let tree = git(&d, &["rev-parse", "HEAD^{tree}"]);
    assert!(!has_commit(&d, &tree), "a tree is not a commit");
}

#[test]
fn blob_at_reads_the_committed_text_and_none_for_an_absent_path() {
    let (root, sha) = repo("blob", &[("a/b.txt", "one\n")]);
    put(&root, "a/b.txt", "changed in the tree\n");
    assert_eq!(blob_at(&root, &sha, "a/b.txt"), Ok(Some("one\n".into())));
    assert_eq!(blob_at(&root, &sha, "a/none.txt"), Ok(None));
    assert!(blob_at(&root, "-x", "a/b.txt").is_err());
}
