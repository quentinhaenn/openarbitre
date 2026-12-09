//! ST-119: `summarize_with` uses the injected indexer, and `summarize` is `summarize_with(extract_rust)`.

use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::process::Command;

use arbitre_codegraph::extract_rust;
use arbitre_diff::{summarize, summarize_with};

fn git(d: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(d)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn commit(d: &Path) {
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
}

fn repo() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("arbitre-st119-diff-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("src")).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    fs::write(d.join("Cargo.toml"), "[package]\nname = \"fx\"\n").unwrap();
    fs::write(d.join("src/a.rs"), "pub fn f() -> u32 { 1 }\n").unwrap();
    fs::write(d.join("src/b.rs"), "pub fn g() -> u32 { 2 }\n").unwrap();
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    fs::write(d.join("src/a.rs"), "pub fn f() -> u32 { 9 }\n").unwrap();
    commit(&d);
    d
}

/// The radius indexes head a.rs and b.rs, plus base a.rs (the one changed file): 3 calls.
#[test]
fn the_injected_indexer_is_the_radius_indexer() {
    let d = repo();
    let calls = Cell::new(0);
    let counting = |t: &str| {
        calls.set(calls.get() + 1);
        extract_rust(t)
    };
    let with = summarize_with(&d, None, None, &counting).unwrap().summary;
    assert_eq!(calls.get(), 3);
    assert_eq!(with, summarize(&d, None, None).unwrap().summary);
}
