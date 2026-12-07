//! OpenArbitre checks itself (RG-ST22-5.2, matrix US-5 rows 2 and 3): the real listing, with one
//! file's content overridden through the snapshot. The checkout itself is never edited.

use std::path::{Path, PathBuf};

use arbitre_diff::facts::{Reader, Snapshot};
use arbitre_diff::repo;
use arbitre_diff::{Report, check_snapshot, readers};

const CORE_LIB: &str = "crates/core/src/lib.rs";

fn root() -> PathBuf {
    repo::root(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("tests run inside the checkout")
}

fn check_with(append: &str) -> (Report, usize) {
    let root = root();
    let inv = repo::read_invariants(&root)
        .unwrap()
        .expect("invariants file");
    let original = repo::read_file(&root, CORE_LIB).unwrap();
    let probe_line = original.lines().count() + 1;
    let paths = repo::list(&root).unwrap();
    let snap = Snapshot::new(paths, |p| {
        let text = repo::read_file(&root, p)?;
        Ok(if p == CORE_LIB {
            format!("{text}{append}")
        } else {
            text
        })
    });
    let owned = readers();
    let rs: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    (
        check_snapshot(&snap, Some(&inv), &rs).expect("invariants accepted"),
        probe_line,
    )
}

#[test]
fn main_is_green() {
    let (r, _) = check_with("");
    assert!(!r.failed(), "{:?} {:?}", r.violations, r.unreadable);
    assert_eq!(
        (r.invariants, r.suspect.len(), r.unreadable.len()),
        (2, 0, 0)
    );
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
