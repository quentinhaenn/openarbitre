//! F-476 scratch repository (ST-200). T-1 skeleton: `git` helper is real, the generator is T-2.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

pub struct F476 {
    pub dir: PathBuf,
    pub base: String,
    pub heads: [String; 3],
}

thread_local! {
    static AMBIENT: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Hermetic `git` (no inherited `GIT_*`, no system/global config) plus `envs`; trimmed stdout.
pub fn git_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut c = Command::new("git");
    c.current_dir(dir).args(args);
    AMBIENT.with(|a| {
        for (k, v) in a.borrow().iter() {
            c.env(k, v);
        }
    });
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("GIT_") {
            c.env_remove(k);
        }
    }
    c.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs(envs.iter().copied());
    let out = c.output().expect("f476: git did not start");
    assert!(
        out.status.success(),
        "f476: git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    git_env(dir, args, &[])
}

/// `Err` (one line: missing sha and `git fetch --unshallow --tags`) if a commit is absent.
pub fn require_commits(repo: &Path, shas: &[&str]) -> Result<(), String> {
    for sha in shas {
        let ok = Command::new("git")
            .current_dir(repo)
            .args(["cat-file", "-e", &format!("{sha}^{{commit}}")])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("GIT_DIR")
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            return Err(format!(
                "f476: commit {sha} is missing (shallow clone?): run `git fetch --unshallow --tags`"
            ));
        }
    }
    Ok(())
}

const BASE: &str = "87f4fefef4d40fc95d3ce39610c9751837784e3d";
const H1: &str = "2ee6b93981c80a9d87817f3c5d152ca08e4f4325";
const SUPPORT: &str = "crates/cli/tests/support/conformance.rs";

pub fn build(tag: &str) -> F476 {
    build_ambient(tag, &[])
}

/// `ambient` is applied to the generator's git runs before the sanitisation.
pub fn build_ambient(tag: &str, ambient: &[(&str, &str)]) -> F476 {
    AMBIENT.with(|a| {
        *a.borrow_mut() = ambient
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
    });
    let f = build_inner(tag);
    AMBIENT.with(|a| a.borrow_mut().clear());
    f
}

fn build_inner(tag: &str) -> F476 {
    // Sanitisation wins over ambient `GIT_*` by design (ST-200 AC-11): ambient is dropped.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Err(e) = require_commits(&root, &[BASE, H1]) {
        panic!("{e}");
    }
    let dir = crate::eval_support::tmp(tag);
    let d = dir.as_path();
    let root_s = root.to_str().expect("f476: repository path is not UTF-8");
    let dir_s = d.to_str().expect("f476: scratch path is not UTF-8");
    git(
        &root,
        &[
            "clone",
            "--quiet",
            "--shared",
            "--no-checkout",
            root_s,
            dir_s,
        ],
    );
    git(d, &["remote", "remove", "origin"]);
    for r in git(d, &["for-each-ref", "--format=%(refname)"]).lines() {
        git(d, &["update-ref", "-d", r]);
    }
    git(d, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(d, &["update-ref", "refs/heads/main", BASE]);
    git(d, &["update-ref", "refs/heads/pr-476", H1]);

    // h2: h1 with the `subsets` body turned into `(1..n)`, built with plumbing (no checkout).
    let idx = d.join(".git/f476.index");
    let idx_s = idx.to_str().expect("f476: index path is not UTF-8");
    let ie = [("GIT_INDEX_FILE", idx_s)];
    git_env(d, &["read-tree", H1], &ie);
    let body = git(d, &["show", &format!("{H1}:{SUPPORT}")]);
    assert!(body.contains("(0..n)"), "f476: h1 lacks the `(0..n)` body");
    let blob = d.join(".git/f476.blob");
    std::fs::write(&blob, body.replace("(0..n)", "(1..n)") + "\n").expect("f476: write blob");
    let sha = git(
        d,
        &["hash-object", "-w", blob.to_str().expect("f476: blob path")],
    );
    git_env(
        d,
        &[
            "update-index",
            "--cacheinfo",
            &format!("100644,{sha},{SUPPORT}"),
        ],
        &ie,
    );
    let tree = git_env(d, &["write-tree"], &ie);
    let commit = |tree: &str, parent: &str, msg: &str, date: &str| {
        let e = [
            ("GIT_AUTHOR_NAME", "f476"),
            ("GIT_AUTHOR_EMAIL", "f476@example.invalid"),
            ("GIT_AUTHOR_DATE", date),
            ("GIT_COMMITTER_NAME", "f476"),
            ("GIT_COMMITTER_EMAIL", "f476@example.invalid"),
            ("GIT_COMMITTER_DATE", date),
        ];
        git_env(d, &["commit-tree", tree, "-p", parent, "-m", msg], &e)
    };
    let h2 = commit(
        &tree,
        H1,
        "f476: body turns into (1..n)",
        "2026-12-14T09:00:00+0000",
    );
    // h3: exactly the base tree, child of h2 (whole change reverted).
    let h3 = commit(
        &format!("{BASE}^{{tree}}"),
        &h2,
        "f476: revert the whole change",
        "2026-12-14T10:00:00+0000",
    );
    let _ = std::fs::remove_file(&idx);
    let _ = std::fs::remove_file(&blob);
    F476 {
        dir,
        base: BASE.to_string(),
        heads: [H1.to_string(), h2, h3],
    }
}

/// Writes the hostile configuration into the scratch repository's `.git/config`.
pub fn make_hostile(f: &F476) {
    for (k, v) in [
        ("diff.interHunkContext", "4"),
        ("diff.algorithm", "patience"),
        ("diff.renames", "false"),
        ("diff.noprefix", "true"),
    ] {
        git(&f.dir, &["config", k, v]);
    }
}
