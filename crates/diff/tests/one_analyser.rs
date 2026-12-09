//! ST-119 guard: `arbitre-diff` runs no Rust parse of its own. Reads the real sources.

use std::fs;
use std::path::{Path, PathBuf};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn sources() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    files
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, fs::read_to_string(&p).unwrap())
        })
        .collect()
}

/// wrong case: put back a `tree_sitter::Parser` or a `parse_file` call in any file under `src/`.
#[test]
fn no_tree_sitter_and_no_parse_file_in_diff() {
    let bad: Vec<_> = sources()
        .into_iter()
        .filter(|(_, t)| t.contains("tree_sitter") || t.contains("parse_file("))
        .map(|(p, _)| p)
        .collect();
    assert_eq!(bad, Vec::<String>::new());
}

/// The uncached default indexer `extract_rust` appears only where the hook path installs it.
#[test]
fn extract_rust_is_only_the_uncached_default() {
    let mut users: Vec<_> = sources()
        .into_iter()
        .filter(|(_, t)| t.contains("extract_rust"))
        .map(|(p, _)| p)
        .collect();
    users.sort();
    assert_eq!(users, ["lib.rs", "rust/mod.rs"]);
}

#[test]
fn the_manifest_drops_tree_sitter() {
    let toml =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(!toml.contains("tree-sitter"), "{toml}");
}
