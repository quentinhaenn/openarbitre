//! ST-115 red tests (T-1 algebra, T-2 full-paths, T-3 glob). "wrong case" = the mutation that must fail it;
//! "PIN" = already true with the stubs, kept to stop a regression. See `.ctdd/stories/ST-115/06_red.md`.

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use anvil_diff::zones::{Zone, Zones, glob, lowered, parse, summarize, zone_of};

fn zones(text: &str) -> Zones {
    parse(&[("z/zones.toml", text)]).unwrap()
}

fn paths(p: &[&str]) -> Vec<String> {
    p.iter().map(|x| x.to_string()).collect()
}

/// Base side then head side; "" is an undeclared side.
fn strictest(base: &str, head: &str) -> Zones {
    let side = |t: &str| {
        if t.is_empty() {
            Zones::default()
        } else {
            zones(t)
        }
    };
    side(base).strictest(&side(head))
}

#[test]
fn head_cannot_lower_an_uncovered_path() {
    // wrong case: concatenate the patterns, docs/a.md becomes Gen
    let z = strictest(
        "Std = [\"crates/**\"]\n",
        "Std = [\"crates/**\"]\nGen = [\"docs/**\"]\n",
    );
    assert_eq!(zone_of("docs/a.md", &z), Zone::Full);
    assert_eq!(zone_of("crates/a.rs", &z), Zone::Std);
}

#[test]
fn head_cannot_lower_a_covered_path() {
    // PIN: already true with the old concatenation
    let z = strictest("Std = [\"a/**\"]\n", "Gen = [\"a/**\"]\n");
    assert_eq!(zone_of("a/x.rs", &z), Zone::Std);
}

#[test]
fn head_can_raise() {
    // PIN: already true with the old concatenation
    let z = strictest("Gen = [\"a/**\"]\n", "Full = [\"a/**\"]\n");
    assert_eq!(zone_of("a/x.rs", &z), Zone::Full);
}

#[test]
fn first_zones_file_in_a_pr_cannot_lower() {
    // wrong case: an undeclared base is "no opinion", a.rs becomes Gen
    let z = strictest("", "Gen = [\"**\"]\n");
    assert_eq!(zone_of("a.rs", &z), Zone::Full);
    assert_eq!(summarize(&z, &paths(&["a.rs"])), [Zone::Full]);
}

#[test]
fn deleted_zones_file_raises_to_full() {
    // wrong case: ignore the undeclared head side, a/x.rs stays Gen
    let z = strictest("Gen = [\"a/**\"]\n", "");
    assert_eq!(zone_of("a/x.rs", &z), Zone::Full);
}

#[test]
fn neither_declared_is_unrated() {
    // PIN: `[]` today and after
    assert_eq!(summarize(&strictest("", ""), &paths(&["a"])), []);
}

#[test]
fn three_sides_chain() {
    // wrong case: only the last two sides count, a/x.rs becomes Gen
    let tip = zones("Std = [\"a/**\"]\n");
    let lenient = zones("Gen = [\"a/**\"]\n");
    let z = lenient.strictest(&lenient).strictest(&tip);
    assert_eq!(zone_of("a/x.rs", &z), Zone::Std);
    let z = tip.strictest(&lenient).strictest(&lenient);
    assert_eq!(zone_of("a/x.rs", &z), Zone::Std);
}

const LOCK: &str = "Full = [\"crates/x/lock.rs\"]\n";

#[test]
fn full_paths_win_over_zones_toml() {
    // wrong case: ignore the list, lock.rs becomes Gen
    let z = zones("Gen = [\"crates/x/**\"]\n").with_full_paths(Some(LOCK));
    assert_eq!(zone_of("crates/x/lock.rs", &z), Zone::Full);
    assert_eq!(zone_of("crates/x/o.rs", &z), Zone::Gen);
}

#[test]
fn full_paths_survive_the_strictest_merge() {
    // wrong case: drop the list when merging sides
    let base = zones("Gen = [\"crates/x/**\"]\n").with_full_paths(Some(LOCK));
    let head = zones("Gen = [\"crates/x/**\"]\n");
    let p = "crates/x/lock.rs";
    assert_eq!(zone_of(p, &base.strictest(&head)), Zone::Full);
    assert_eq!(zone_of(p, &head.strictest(&base)), Zone::Full);
}

#[test]
fn unreadable_full_paths_makes_everything_full() {
    // wrong case: ignore a malformed list, a.rs stays Gen
    let all = zones("Gen = [\"**\"]\n");
    let z = all.clone().with_full_paths(Some("Full = [\n"));
    assert_eq!(zone_of("a.rs", &z), Zone::Full);
    let z = all.with_full_paths(Some("Gen = [\"a.rs\"]\n"));
    assert_eq!(
        zone_of("a.rs", &z),
        Zone::Full,
        "only the Full key is allowed"
    );
}

#[test]
fn absent_full_paths_changes_nothing() {
    // PIN
    let z = zones("Gen = [\"**\"]\n").with_full_paths(None);
    assert_eq!(zone_of("a.rs", &z), Zone::Gen);
}

#[test]
fn gate_files_are_full() {
    // wrong case: drop one gate file from scripts/full-paths.toml (the real file, read here)
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/full-paths.toml");
    let list = fs::read_to_string(file).unwrap();
    let z = zones("Gen = [\"crates/cli/**\", \"crates/diff/**\", \"scripts/**\"]\n")
        .with_full_paths(Some(&list));
    for p in [
        "crates/diff/src/zones.rs",
        "crates/diff/src/checkout.rs",
        "crates/diff/src/lib.rs",
        "crates/diff/src/summary.rs",
        "crates/diff/src/bounds.rs",
        "scripts/full-paths.toml",
        "crates/agents/src/launcher.rs",
        "crates/cli/tests/conformance.rs",
        "crates/cli/tests/support/network.rs",
    ] {
        assert_eq!(zone_of(p, &z), Zone::Full, "{p}");
    }
    assert_eq!(zone_of("crates/diff/src/rust/x.rs", &z), Zone::Gen);
}

#[test]
fn lowered_lists_what_the_head_lowers() {
    // wrong case: the stub returns []
    let base = zones("Std = [\"b/**\"]\n");
    let head = zones("Std = [\"b/**\"]\nGen = [\"a/**\"]\n");
    let files = paths(&["b/y.rs", "a/z.rs", "a/x.rs", "c.rs"]);
    assert_eq!(lowered(&base, &head, &files), ["a/x.rs", "a/z.rs"]);
    assert!(
        lowered(&head, &base, &files).is_empty(),
        "raising lists nothing"
    );
}

#[test]
fn lowered_ignores_a_pattern_under_a_stricter_one() {
    // PIN: strictest within a side, so a Gen pattern under a Std one lowers nothing
    let base = zones("Std = [\"crates/**\"]\n");
    let head = zones("Std = [\"crates/**\"]\nGen = [\"crates/agents/**\"]\n");
    let files = paths(&["crates/agents/src/launcher.rs"]);
    assert!(lowered(&base, &head, &files).is_empty());
}

#[test]
fn lowered_sees_a_trimmed_full_paths() {
    // wrong case: the stub returns []
    let std = "Std = [\"crates/**\"]\n";
    let base = zones(std).with_full_paths(Some(LOCK));
    let head = zones(std).with_full_paths(Some("Full = []\n"));
    let files = paths(&["crates/x/lock.rs", "crates/x/o.rs"]);
    assert_eq!(lowered(&base, &head, &files), ["crates/x/lock.rs"]);
}

// ---- T-3 glob

/// `None` when `f` has not answered within a second (its thread dies with the test process).
fn answers_fast(f: impl FnOnce() -> bool + Send + 'static) -> Option<bool> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(1)).ok()
}

#[test]
fn many_double_stars_are_fast() {
    // wrong case: keep the recursion, no answer within a second
    let pattern = format!("{}x", "**/".repeat(12));
    let path = format!("{}y", "a/".repeat(60));
    assert_eq!(answers_fast(move || glob(&pattern, &path)), Some(false));
}

#[test]
fn many_stars_in_a_segment_are_fast() {
    // wrong case: keep the recursion, no answer within a second
    let path = "a".repeat(60);
    let got = answers_fast(move || glob("*a*a*a*a*a*a*a*a*a*a*b", &path));
    assert_eq!(got, Some(false));
}

#[test]
fn double_star_edges() {
    // PIN: true with the old recursion; a "one or more segments" `**` breaks the first three
    for (p, s, want) in [
        ("a/**/**/b", "a/b", true),
        ("**/**", "a", true),
        ("**/x", "x", true),
        ("a/**/**/b", "a/c/d/b", true),
        ("**/**", "a/b/c", true),
        ("a/**/**/b", "a", false),
    ] {
        assert_eq!(glob(p, s), want, "{p} vs {s}");
    }
}

#[test]
fn trailing_slash_means_the_files_under_the_directory() {
    // wrong case: split on '/' as is, the empty last segment matches nothing
    assert!(glob("scripts/ci.d/", "scripts/ci.d/10-fmt.sh"));
    assert!(glob("scripts/ci.d/", "scripts/ci.d/sub/20-x.sh"));
    assert!(!glob("scripts/ci.d/", "scripts/ci.sh"));
    assert!(!glob("scripts/ci.d/", "scripts/ci.d"));
    assert!(!glob("scripts/ci.d/", "other/scripts/ci.d/10-fmt.sh"));
}
