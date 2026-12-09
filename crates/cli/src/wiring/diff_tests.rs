//! ST-119 red tests: `diff.summarize` through the blob cache. Locked: a coder never edits them.
//! Specs: `.ctdd/stories/ST-119/01_story.md`. Fixture: crate `fx`, three files, one PR commit.

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_codegraph::Stats;

use super::summarize_cached;

const A: &str = "pub fn reconcile() -> u32 { 1 }\n";
const A2: &str = "pub fn reconcile() -> u32 { 2 }\n";
const B: &str = "use crate::a::reconcile;\npub fn run() -> u32 { reconcile() }\n";
const B2: &str = "use crate::a::reconcile;\npub fn run() -> u32 { reconcile() + 1 }\n";
const C: &str = "pub fn lone() -> u32 { 3 }\n";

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

fn put(d: &Path, rel: &str, text: &str) {
    std::fs::write(d.join(rel), text).unwrap();
}

fn commit(d: &Path) {
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
}

/// `main` holds a.rs, b.rs, c.rs; branch `pr` changes a.rs. Returns the repository and a cache path.
fn fixture(tag: &str) -> (PathBuf, PathBuf) {
    let d = std::env::temp_dir().join(format!("arbitre-st119-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    put(
        &d,
        "Cargo.toml",
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    );
    for (f, t) in [("a", A), ("b", B), ("c", C)] {
        put(&d, &format!("src/{f}.rs"), t);
    }
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, "src/a.rs", A2);
    commit(&d);
    let db = d.with_extension("sqlite");
    let _ = std::fs::remove_file(&db);
    (d, db)
}

/// Parses in total: every call of the indexer that missed the cache (radius, check, extraction).
fn parsed(s: Stats) -> usize {
    s.parsed
}

/// AC-1: the second call on an unchanged repository parses nothing and gives the same summary.
#[test]
fn second_call_on_an_unchanged_repo_parses_nothing() {
    let (d, db) = fixture("same");
    let (first, s1) = summarize_cached(&d, None, None, &db).unwrap();
    // 4 distinct blobs (a, a2, b, c; base b and c are the head's blobs), parsed once each whatever reads them.
    assert_eq!(parsed(s1), 4);
    let (second, s2) = summarize_cached(&d, None, None, &db).unwrap();
    assert_eq!(parsed(s2), 0);
    assert_eq!(second.summary, first.summary);
    // the radius is real: `run` in the unchanged b.rs depends on the changed `reconcile`.
    let callers = first.summary.impact.expect("impact").untouched_callers;
    assert_eq!(callers.len(), 1);
    assert_eq!(callers[0].file, "src/b.rs");
}

/// AC-2: after one more file changes, exactly that file is parsed (here b.rs, head side).
#[test]
fn a_changed_file_is_the_only_one_parsed() {
    let (d, db) = fixture("one");
    summarize_cached(&d, None, None, &db).unwrap();
    put(&d, "src/b.rs", B2);
    commit(&d);
    // only b2 is a new blob.
    let (_, s) = summarize_cached(&d, None, None, &db).unwrap();
    assert_eq!(parsed(s), 1);
}

/// AC-3: the uncached path (the hook) gives the identical summary.
#[test]
fn the_uncached_path_gives_the_same_summary() {
    let (d, db) = fixture("hook");
    let (cached, _) = summarize_cached(&d, None, None, &db).unwrap();
    let plain =
        arbitre_diff::summarize_with(&d, None, None, &arbitre_codegraph::extract_rust).unwrap();
    assert_eq!(plain.summary, cached.summary);
    assert_eq!(plain.default_base, cached.default_base);
}
