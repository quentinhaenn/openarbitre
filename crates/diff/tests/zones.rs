//! The zones convention (ST-64 T-2, RG-ST64-3; cases 5-9, glob table of `scripts/lib/test_ci.py` T-9).

use std::fs;
use std::path::Path;

use arbitre_diff::zones::{Zone, Zones, covered_zone, glob, parse, summarize, zone_of};

fn zones(texts: &[&str]) -> Zones {
    let files: Vec<(String, &str)> = texts
        .iter()
        .enumerate()
        .map(|(i, t)| (format!(".ctdd/stories/ST-{i:02}/zones.toml"), *t))
        .collect();
    parse(&files).unwrap()
}

fn paths(p: &[&str]) -> Vec<String> {
    p.iter().map(|x| x.to_string()).collect()
}

const G1: &str = "Full = [\"core/**\"]\nStd = [\"app/**\"]\nGen = [\"docs/**\"]\n";

#[test]
fn glob_table_matches_the_judge() {
    let table = [
        ("crates/*/x.rs", "crates/a/b/x.rs", false),
        ("crates/*/x.rs", "crates/a/x.rs", true),
        ("crates/**/x.rs", "crates/x.rs", true),
        ("crates/cli/src/**", "crates/cli/src/a/b/main.rs", true),
        ("crates/core/src/hlc.rs", "crates/core/src/hlc.rs", true),
        ("crates/core/src/hlc.rs", "crates/core/src/merge.rs", false),
        ("a/**", "a", false),
        ("**", "a/b", true),
        ("a/**/b", "a/c/d/b", true),
        ("a/**/b", "a/b", true),
        ("a*b", "a/b", false),
        ("a*b", "ab", true),
        ("?x", "ax", true),
        ("?x", "x", false),
        ("?x", "a/x", false),
        ("**x", "a/bx", false),
        ("**x", "bx", true),
    ];
    for (p, s, want) in table {
        assert_eq!(glob(p, s), want, "{p} vs {s}");
    }
}

#[test]
fn case5_order_and_dedup() {
    let z = zones(&[G1]);
    let changed = paths(&["docs/a.md", "app/x.rs", "core/y.rs", "core/z.rs"]);
    assert_eq!(summarize(&z, &changed), [Zone::Full, Zone::Std, Zone::Gen]);
}

#[test]
fn case6_no_zones_file_gives_nothing() {
    let none: [(&str, &str); 0] = [];
    let z = parse(&none).unwrap();
    assert_eq!(summarize(&z, &paths(&["core/a.rs"])), []);
    assert_eq!(zone_of("core/a.rs", &z), Zone::Full);
    assert_eq!(summarize(&zones(&[G1]), &[]), []);
}

#[test]
fn case7_uncovered_is_full() {
    let z = zones(&[G1]);
    assert_eq!(zone_of("scripts/x.sh", &z), Zone::Full);
    assert_eq!(summarize(&z, &paths(&["scripts/x.sh"])), [Zone::Full]);
}

#[test]
fn case8_strictest_wins() {
    let z = zones(&["Gen = [\"core/**\"]\n", "Full = [\"core/money.rs\"]\n"]);
    assert_eq!(zone_of("core/money.rs", &z), Zone::Full);
    assert_eq!(zone_of("core/other.rs", &z), Zone::Gen);
    assert_eq!(summarize(&z, &paths(&["core/money.rs"])), [Zone::Full]);
}

#[test]
fn strictest_of_base_and_head_cannot_lower_a_zone() {
    let base = zones(&["Full = [\"core/**\"]\n"]);
    let head = zones(&["Gen = [\"core/**\"]\n"]);
    assert_eq!(zone_of("core/a.rs", &head), Zone::Gen);
    let both = base.strictest(&head);
    assert_eq!(zone_of("core/a.rs", &both), Zone::Full);
    assert_eq!(zone_of("core/a.rs", &head.strictest(&base)), Zone::Full);
    let none: [(&str, &str); 0] = [];
    let empty = parse(&none).unwrap();
    assert_eq!(summarize(&empty.strictest(&empty), &paths(&["a"])), []);
    assert_eq!(
        summarize(&empty.strictest(&head), &paths(&["core/a.rs"])),
        [Zone::Full],
        "an undeclared side counts as all Full (ST-115 AC-1)"
    );
}

#[test]
fn case9_bad_files_name_the_file() {
    for (text, why) in [
        ("Fast = [\"a\"]\n", "unknown key"),
        ("Full = \"a\"\n", "list of patterns"),
        ("Full = [1]\n", "list of patterns"),
        ("Full = [\"a[bc]\"]\n", "bracket"),
        ("Full = [\n", "unreadable TOML"),
    ] {
        let e = parse(&[("x/zones.toml", text)]).unwrap_err();
        assert!(e.0.starts_with("x/zones.toml: "), "{}", e.0);
        assert!(e.0.contains(why), "{} lacks {why}", e.0);
    }
}

#[test]
fn the_repositorys_own_zones_files_parse() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.ctdd/stories");
    let files: Vec<(String, String)> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path().join("zones.toml");
            p.exists()
                .then(|| (p.display().to_string(), fs::read_to_string(p).unwrap()))
        })
        .collect();
    assert!(!files.is_empty());
    parse(&files).unwrap();
}

#[test]
fn covered_zone_is_none_when_no_pattern_covers_the_path() {
    let z = zones(&[G1]);
    assert_eq!(covered_zone("app/x.rs", &z), Some(Zone::Std));
    assert_eq!(covered_zone("docs/a/b.md", &z), Some(Zone::Gen));
    assert_eq!(covered_zone("other/x.rs", &z), None);
    assert_eq!(zone_of("other/x.rs", &z), Zone::Full);
}
