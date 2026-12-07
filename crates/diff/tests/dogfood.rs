//! OpenArbitre checks itself (RG-ST22-5.2, matrix US-5 rows 2 and 3): the real listing, with one
//! file's content overridden through the snapshot. The checkout itself is never edited.

use std::path::{Path, PathBuf};

use arbitre_diff::facts::{Reader, Snapshot};
use arbitre_diff::repo;
use arbitre_diff::{Report, check_snapshot, readers};

const CORE_LIB: &str = "crates/core/src/lib.rs";
const DIFF_LIB: &str = "crates/diff/src/lib.rs";

/// The rule the follow-up PR adds to `.arbitre/invariants.toml`, inline so this test does not
/// depend on it.
const NEVER_EXITS: &str = "format = 1\n\n[[invariant]]\nname = \"diff-never-exits\"\ndescription = \"The diff check never ends the process itself.\"\nfrom = \"rust:arbitre_diff\"\nnever_calls = [\"rust:std::process::exit\"]\n";

fn root() -> PathBuf {
    repo::root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("tests run inside the checkout")
}

fn check_with(append: &str) -> (Report, usize) {
    let inv = repo::read_invariants(&root())
        .unwrap()
        .expect("invariants file");
    check_in(&inv, CORE_LIB, append)
}

/// Checks the real listing against `inv`, with `append` added to `file`.
fn check_in(inv: &str, file: &str, append: &str) -> (Report, usize) {
    let root = root();
    let original = repo::read_file(&root, file).unwrap();
    let probe_line = original.lines().count() + 1;
    let paths = repo::list(&root).unwrap();
    let snap = Snapshot::new(paths, |p| {
        let text = repo::read_file(&root, p)?;
        Ok(if p == file {
            format!("{text}{append}")
        } else {
            text
        })
    });
    let owned = readers();
    let rs: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    (
        check_snapshot(&snap, Some(inv), &rs).expect("invariants accepted"),
        probe_line,
    )
}

#[test]
fn main_is_green() {
    let (r, _) = check_with("");
    assert!(!r.failed(), "{:?} {:?}", r.violations, r.unreadable);
    assert_eq!(
        (r.invariants, r.suspect.len(), r.unreadable.len()),
        (declared().len(), 0, 0)
    );
}

/// Names of the `[[invariant]]` entries written in the real file.
fn declared() -> Vec<String> {
    let text = repo::read_invariants(&root()).unwrap().unwrap();
    let names: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("name = \""))
        .map(|n| n.trim_end_matches('"').to_string())
        .collect();
    assert_eq!(names.len(), text.matches("[[invariant]]").count());
    names
}

#[test]
fn core_rules_are_declared() {
    let names = declared();
    for n in ["core-stays-alone", "core-no-std"] {
        assert!(names.iter().any(|d| d == n), "{n} missing from {names:?}");
    }
}

#[test]
fn exit_probe_breaks_diff_never_exits_at_the_right_place() {
    let probe = "fn probe() {\n    std::process::exit(1);\n}\n";
    let (r, line) = check_in(NEVER_EXITS, DIFF_LIB, probe);
    assert_eq!(r.violations.len(), 1, "{:?}", r.violations);
    let v = &r.violations[0];
    assert_eq!(v.invariant, "diff-never-exits");
    assert_eq!(v.rule, "never_calls");
    assert_eq!(v.at, format!("{DIFF_LIB}:{}:5", line + 1));
    assert_eq!(v.found, "rust:std::process::exit");
    assert!(check_in(NEVER_EXITS, DIFF_LIB, "").0.violations.is_empty());
}

#[test]
fn std_probe_breaks_core_no_std_at_the_right_place() {
    let (r, line) = check_with("use std::collections::BTreeMap;\n");
    assert_eq!(r.violations.len(), 1, "{:?}", r.violations);
    let v = &r.violations[0];
    assert_eq!(v.invariant, "core-no-std");
    assert_eq!(v.at, format!("{CORE_LIB}:{line}:5"));
    assert_eq!(
        v.imports.as_deref(),
        Some("rust:std::collections::BTreeMap")
    );
}

#[test]
fn sibling_crate_probe_breaks_core_stays_alone() {
    let (r, line) = check_with("use arbitre_sqlite::SqliteStore;\n");
    assert_eq!(r.violations.len(), 1, "{:?}", r.violations);
    assert_eq!(r.violations[0].invariant, "core-stays-alone");
    assert_eq!(r.violations[0].at, format!("{CORE_LIB}:{line}:5"));
}
