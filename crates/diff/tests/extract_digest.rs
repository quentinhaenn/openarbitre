//! `Decision.digest` (ST-28 RG-ST28-1, cases 33 and 34): literal digests pinned, line-free, summary-free.

use arbitre_diff::Reader;
use arbitre_diff::extract::{Extracted, extract};
use arbitre_diff::facts::Snapshot;
use arbitre_diff::rust::Rust;
use proptest::prelude::*;

fn run(base: &[(&str, &str)], head: &[(&str, &str)], changed: &[&str]) -> Extracted {
    let readers: [&dyn Reader; 1] = [&Rust];
    let changed: Vec<String> = changed.iter().map(|s| (*s).to_string()).collect();
    extract(
        &Snapshot::from_files(base),
        &Snapshot::from_files(head),
        &changed,
        &readers,
    )
    .unwrap()
}

/// `(id, digest)` of each decision.
fn digests(e: &Extracted) -> Vec<(String, String)> {
    e.decisions
        .iter()
        .map(|d| (d.id.clone(), d.digest.clone()))
        .collect()
}

fn one(e: &Extracted) -> String {
    assert_eq!(e.decisions.len(), 1, "{e:?}");
    e.decisions[0].digest.clone()
}

fn manifest(dep: &str) -> String {
    format!("[package]\nname = \"c\"\nversion = \"0.1.0\"\n\n[dependencies]\nregex = {dep}\n")
}

// Expected values: `printf '%s' '<substance>' | shasum -a 256`, prefixed `1:`.
const DEP_2: &str = "1:da7ab2be8e6368a728c0316da26daf9351d1765e1102eaf357bc9155b2144cb8";
const DEP_1: &str = "1:f306dbced9ae3a0cc21d37a83bf3216f1cddb162022245f0e3b26a95ad140f4e";
const EMPTY: &str = "1:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const SQL: &str = "1:e4c908e219c533fa7ad7ea1634398f9bf51637ba20717769ada545bab26d7368";
const YML: &str = "1:16c3c6d78678d53d39ab2c7a5a7bc4596567b46a1a57000a2d707334f779b824";

#[test]
fn case_33_dependency_digest_is_the_specs_of_the_deciding_side() {
    let (b1, b2) = (manifest("\"1\""), manifest("\"2\""));
    let bumped = run(
        &[("Cargo.toml", &b1)],
        &[("Cargo.toml", &b2)],
        &["Cargo.toml"],
    );
    assert_eq!(one(&bumped), DEP_2);
    let other = run(
        &[("Cargo.toml", &b2)],
        &[("Cargo.toml", &b1)],
        &["Cargo.toml"],
    );
    assert_eq!(one(&other), DEP_1);
    // A removal digests the base side.
    let bare = "[package]\nname = \"c\"\nversion = \"0.1.0\"\n";
    let removed = run(
        &[("Cargo.toml", &b2)],
        &[("Cargo.toml", bare)],
        &["Cargo.toml"],
    );
    assert_eq!(one(&removed), DEP_2);
}

#[test]
fn case_33_same_facts_reformatted_or_shifted_keep_the_digest() {
    let (b1, b2) = (manifest("\"1\""), manifest("\"2\""));
    let shifted = format!("# a comment\n\n\n{b2}");
    let plain = run(
        &[("Cargo.toml", &b1)],
        &[("Cargo.toml", &b2)],
        &["Cargo.toml"],
    );
    let moved = run(
        &[("Cargo.toml", &b1)],
        &[("Cargo.toml", &shifted)],
        &["Cargo.toml"],
    );
    assert_ne!(plain.decisions[0].locations, moved.decisions[0].locations);
    assert_eq!(digests(&plain), digests(&moved));
}

#[test]
fn case_33_digest_ignores_the_summary_text() {
    // `regex` 1 -> 2 and 1 -> 3 say the same sentence; the digests differ.
    let b1 = manifest("\"1\"");
    let to2 = run(
        &[("Cargo.toml", &b1)],
        &[("Cargo.toml", &manifest("\"2\""))],
        &["Cargo.toml"],
    );
    let to3 = run(
        &[("Cargo.toml", &b1)],
        &[("Cargo.toml", &manifest("\"3\""))],
        &["Cargo.toml"],
    );
    assert_eq!(to2.decisions[0].summary, to3.decisions[0].summary);
    assert_ne!(one(&to2), one(&to3));
}

const PKG: &str = "[package]\nname = \"c\"\nversion = \"0.1.0\"\n";

fn api_digest(lib: &str) -> String {
    let base = [("Cargo.toml", PKG), ("src/lib.rs", "")];
    let head = [("Cargo.toml", PKG), ("src/lib.rs", lib)];
    one(&run(&base, &head, &["src/lib.rs"]))
}

#[test]
fn case_33_public_api_digest_is_the_signed_items_not_their_lines() {
    let at_top = api_digest("pub fn f(x: u32) {}\n");
    assert_eq!(
        at_top,
        "1:b2490fefd0e0c228f10d0ace5b6e1b8048941e1446b36606c1b52bb81cfb4cf2"
    );
    assert_eq!(at_top, api_digest("\n\n\n// c\npub fn f(x: u32) {}\n"));
    assert_ne!(at_top, api_digest("pub fn f(x: u64) {}\n"));
}

#[test]
fn case_33_module_migration_config_digests() {
    let created = run(
        &[("Cargo.toml", PKG), ("src/lib.rs", "")],
        &[("Cargo.toml", PKG), ("src/lib.rs", ""), ("src/a.rs", "")],
        &["src/a.rs"],
    );
    assert_eq!(one(&created), EMPTY);
    let sql = run(
        &[],
        &[("migrations/1.sql", "-- c\ncreate table a;  \n\n")],
        &["migrations/1.sql"],
    );
    assert_eq!(one(&sql), SQL);
    let yml = run(&[], &[(".github/w.yml", "# c\na: 1\n")], &[".github/w.yml"]);
    assert_eq!(one(&yml), YML);
    // A removal digests the base side.
    let gone = run(
        &[("migrations/1.sql", "create table a;\n")],
        &[],
        &["migrations/1.sql"],
    );
    assert_eq!(one(&gone), SQL);
}

#[test]
fn case_33_cosmetic_change_of_a_file_keeps_its_digest() {
    let a = run(&[("x.yml", "a: 0\n")], &[("x.yml", "a: 1\n")], &["x.yml"]);
    let b = run(
        &[("x.yml", "a: 0\n")],
        &[("x.yml", "# c\n\na: 1   \n")],
        &["x.yml"],
    );
    assert_eq!(one(&a), YML);
    assert_eq!(digests(&a), digests(&b));
}

#[test]
fn case_33_manifest_settings_digest_is_the_head_settings() {
    let b = "[package]\nname = \"c\"\nversion = \"0.1.0\"\n";
    let h = "[package]\nname = \"c\"\nversion = \"0.2.0\"\n";
    let h2 = "[package]\nversion = \"0.2.0\"\n\n# c\nname = \"c\"\n";
    let first = run(&[("Cargo.toml", b)], &[("Cargo.toml", h)], &["Cargo.toml"]);
    let reordered = run(&[("Cargo.toml", b)], &[("Cargo.toml", h2)], &["Cargo.toml"]);
    assert_eq!(digests(&first), digests(&reordered));
    assert_ne!(one(&first), EMPTY);
}

#[test]
fn case_33_toml_config_digest_is_its_canonical_tree() {
    // `printf '%s' '{"a"=1}' | shasum -a 256`
    let want = "1:e9c31797953990a86f52904c8dd1850fcc4eac47002ccb421f7381b378edb59f";
    let a = run(&[], &[("x.toml", "# c\na = 1\n")], &["x.toml"]);
    let b = run(&[], &[("x.toml", "\n\na=1 # c\n")], &["x.toml"]);
    assert_eq!(one(&a), want);
    assert_eq!(one(&b), want);
}

proptest! {
    /// Case 34: blank lines inserted anywhere in the head sources move no digest.
    #[test]
    fn case_34_blank_lines_move_no_digest(at in proptest::collection::vec((0usize..8, 1usize..4), 0..4)) {
        let lib = "pub fn f(x: u32) {}\npub struct S;\n";
        let b = manifest("\"1\"");
        let h = manifest("\"2\"");
        let pad = |text: &str| {
            let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
            for (i, n) in &at {
                let i = (*i).min(lines.len());
                for _ in 0..*n { lines.insert(i, String::new()); }
            }
            lines.join("\n") + "\n"
        };
        let (h_padded, lib_padded) = (pad(&h), pad(lib));
        let base = [("Cargo.toml", b.as_str()), ("src/lib.rs", "")];
        let plain = run(&base, &[("Cargo.toml", &h), ("src/lib.rs", lib)], &["Cargo.toml", "src/lib.rs"]);
        let padded = run(&base, &[("Cargo.toml", &h_padded), ("src/lib.rs", &lib_padded)], &["Cargo.toml", "src/lib.rs"]);
        prop_assert_eq!(digests(&plain), digests(&padded));
    }
}
