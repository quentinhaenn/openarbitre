//! ST-115 red tests through `summarize` on real git repositories (T-1 wiring, T-2 wiring).
//! "wrong case" = the mutation that must fail it; "PIN" = already true with the stubs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use arbitre_codegraph::extract_rust;
use arbitre_diff::summarize_with;
use arbitre_diff::zones::Zone;

const ZONES: &str = ".ctdd/stories/ST-01/zones.toml";
const STORY: &str = ".ctdd/stories/ST-02/zones.toml";
const FULL_PATHS: &str = "scripts/full-paths.toml";

fn repo(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-zones-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let d = d.canonicalize().unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// `(zones, zones_lowered)` of `head` against `base` (default base when `None`).
fn run(dir: &Path, head: &str, base: Option<&str>) -> (Vec<Zone>, Vec<String>) {
    let s = summarize_with(dir, Some(head), base, &extract_rust)
        .unwrap()
        .summary;
    (s.zones, s.zones_lowered)
}

#[test]
fn summary_zones_of_a_lowering_pr() {
    // wrong case: concatenate base and head patterns, docs/a.md becomes Gen
    let d = repo("lowering");
    put(&d, ZONES, "Std = [\"crates/**\"]\n");
    put(&d, "docs/a.md", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, STORY, "Gen = [\"docs/**\"]\n");
    put(&d, "docs/a.md", "2\n");
    let head = commit(&d);
    assert_eq!(run(&d, &head, None).0, [Zone::Full]);
}

#[test]
fn base_tip_is_the_third_side() {
    // wrong case: only base and head count, a caller-chosen lenient base gives Gen
    let d = repo("tip");
    put(&d, ZONES, "Gen = [\"a/**\"]\n");
    put(&d, "a/x.rs", "1\n");
    let lenient = commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, "a/x.rs", "2\n");
    let head = commit(&d);
    git(&d, &["checkout", "-q", "main"]);
    put(&d, ZONES, "Std = [\"a/**\"]\n");
    commit(&d);
    assert_eq!(run(&d, &head, Some(&lenient)).0, [Zone::Std]);
}

#[test]
fn zones_lowered_new_story_file() {
    // wrong case: zones_lowered is always []
    let d = repo("new-story");
    put(&d, ZONES, "Std = [\"crates/other/**\"]\n");
    put(&d, "crates/agents/src/launcher.rs", "1\n");
    put(&d, "crates/other/o.rs", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, STORY, "Gen = [\"crates/agents/**\"]\n");
    let head = commit(&d);
    let (_, lowered) = run(&d, &head, None);
    assert_eq!(lowered, ["crates/agents/src/launcher.rs"]);
}

#[test]
fn zones_lowered_trimmed_full_paths() {
    // wrong case: zones_lowered is always []
    let d = repo("trimmed");
    put(&d, ZONES, "Std = [\"crates/**\"]\n");
    put(&d, FULL_PATHS, "Full = [\"crates/x/lock.rs\"]\n");
    put(&d, "crates/x/lock.rs", "1\n");
    put(&d, "crates/x/o.rs", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, FULL_PATHS, "Full = []\n");
    let head = commit(&d);
    assert_eq!(run(&d, &head, None).1, ["crates/x/lock.rs"]);
}

#[test]
fn zones_lowered_empty_when_raising() {
    // PIN: empty today and after
    let d = repo("raising");
    put(&d, ZONES, "Gen = [\"a/**\"]\n");
    put(&d, "a/x.rs", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, ZONES, "Full = [\"a/**\"]\n");
    let head = commit(&d);
    assert!(run(&d, &head, None).1.is_empty());
}

#[test]
fn head_full_paths_edit_is_ignored() {
    // wrong case: read the list on the head, lock.rs becomes Gen
    let d = repo("head-list");
    put(&d, ZONES, "Gen = [\"crates/x/**\"]\n");
    put(&d, FULL_PATHS, "Full = [\"crates/x/lock.rs\"]\n");
    put(&d, "crates/x/lock.rs", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, FULL_PATHS, "Full = []\n");
    put(&d, "crates/x/lock.rs", "2\n");
    let head = commit(&d);
    assert_eq!(run(&d, &head, None).0, [Zone::Full]);
}

#[test]
fn base_full_paths_win_over_zones_toml() {
    // wrong case: ignore the base list in zones_at, lock.rs becomes Gen
    let d = repo("base-list");
    put(&d, ZONES, "Gen = [\"crates/x/**\"]\n");
    put(&d, FULL_PATHS, "Full = [\"crates/x/lock.rs\"]\n");
    put(&d, "crates/x/lock.rs", "1\n");
    put(&d, "crates/x/o.rs", "1\n");
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, "crates/x/lock.rs", "2\n");
    let head = commit(&d);
    assert_eq!(run(&d, &head, None).0, [Zone::Full]);
}
