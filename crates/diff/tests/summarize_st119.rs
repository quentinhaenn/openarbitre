//! ST-119 (widened): `anvil-diff` consumes codegraph's per-file result through the one injected
//! indexer, for the radius, the invariant check and the decision extraction alike.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_codegraph::{FileIndex, extract_rust};
use anvil_diff::summarize_with;
use anvil_diff::summary::State;

const INV: &str = "format = 1\n[[invariant]]\nname = \"r\"\ndescription = \"d\"\nfrom = \"rust:fx::core\"\nnever_imports = [\"rust:std::fs\"]\n";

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
    let p = d.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn commit(d: &Path) {
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
}

/// `main` is clean; `pr` makes `core::bad` import `std::fs` (rule `r` violated) and changes `a::f`,
/// which `b::g` (a file the PR does not change) calls.
fn repo(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-st119-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    put(&d, "Cargo.toml", "[package]\nname = \"fx\"\n");
    put(&d, ".anvil/invariants.toml", INV);
    put(&d, "src/lib.rs", "pub mod core;\npub mod a;\npub mod b;\n");
    put(&d, "src/core/mod.rs", "mod bad;\n");
    put(&d, "src/core/bad.rs", "use std::fmt;\n");
    put(&d, "src/a.rs", "pub fn f() -> u32 { 1 }\n");
    put(
        &d,
        "src/b.rs",
        "use crate::a::f;\npub fn g() -> u32 { f() }\n",
    );
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    put(&d, "src/core/bad.rs", "use std::fs;\n");
    put(&d, "src/a.rs", "pub fn f() -> u64 { 9 }\n");
    commit(&d);
    d
}

/// The real index: rule `r` violated, `b::g` in the radius.
#[test]
fn the_real_index_gives_violation_and_radius() {
    let d = repo("real");
    let s = summarize_with(&d, None, None, &extract_rust)
        .unwrap()
        .summary;
    assert_eq!(s.rules[0].state, State::Violated);
    let callers = s.impact.clone().expect("impact").untouched_callers;
    assert_eq!(callers.len(), 1);
    assert_eq!(callers[0].symbol, "rust:fx::b::g");
}

/// An indexer with no facts: the invariant check (reader) AND the radius both see nothing, so both
/// consume the injected indexer; a reader that parses on its own would still see the violation.
#[test]
fn the_reader_and_the_radius_consume_the_injected_indexer() {
    let d = repo("empty");
    let nothing = |_: &str| FileIndex::default();
    let s = summarize_with(&d, None, None, &nothing).unwrap().summary;
    assert_eq!(s.rules[0].state, State::Ok);
    assert_eq!(s.impact.expect("impact").untouched_callers, []);
}

/// PIN (green before and after C4): what the checkout-based `summarize` gave on this fixture, literally;
/// the in-memory tree reader must give the same rules, decisions and radius.
#[test]
fn the_summary_is_the_one_the_checkout_reader_gave() {
    let d = repo("golden");
    let s = summarize_with(&d, None, None, &extract_rust)
        .unwrap()
        .summary;
    let rules: Vec<_> = s
        .rules
        .iter()
        .map(|r| (r.name.as_str(), r.state, r.violations))
        .collect();
    assert_eq!(rules, [("r", State::Violated, 1)]);
    assert_eq!(
        (
            s.zones.len(),
            s.zones_lowered.len(),
            s.decisions_error.clone()
        ),
        (0, 0, None)
    );
    let ds = s.decisions.expect("decisions");
    assert_eq!(ds.len(), 1);
    assert_eq!(ds[0].id, "public_api:src/a.rs");
    assert_eq!(
        ds[0].summary,
        "changes the public API of src/a.rs: adds 0, removes 0, changes 1"
    );
    assert_eq!(ds[0].locations, [("src/a.rs".to_string(), 1)]);
    let impact = s.impact.expect("impact");
    assert_eq!(impact.untouched_callers.len(), 1);
    assert_eq!(impact.untouched_callers[0].symbol, "rust:fx::b::g");
    assert_eq!(impact.tests, Vec::<String>::new());
}

/// Without a cache behind the indexer, each distinct text is still indexed once per summary.
#[test]
fn a_summary_indexes_each_distinct_text_once() {
    let d = repo("once");
    let seen = std::cell::RefCell::new(Vec::new());
    let index = |text: &str| {
        seen.borrow_mut().push(text.to_string());
        extract_rust(text)
    };
    summarize_with(&d, None, None, &index).unwrap();
    let mut got = seen.into_inner();
    got.sort();
    // head: 5 files; base: the 2 the change touches
    let mut want = [
        "mod bad;\n",
        "pub fn f() -> u32 { 1 }\n",
        "pub fn f() -> u64 { 9 }\n",
        "pub mod core;\npub mod a;\npub mod b;\n",
        "use crate::a::f;\npub fn g() -> u32 { f() }\n",
        "use std::fmt;\n",
        "use std::fs;\n",
    ];
    want.sort();
    assert_eq!(got, want);
}
