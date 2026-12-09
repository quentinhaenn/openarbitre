#![cfg(feature = "cache")]
//! ST-111 T-4: TS files through `index_tree` and the cache, key (blob sha, lang). Red tests, locked: a coder never edits them.

use arbitre_codegraph::{Kind, Stats, index_tree};
use std::path::PathBuf;

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("st111-tree-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn s(parsed: usize, hits: usize) -> Stats {
    Stats { parsed, hits }
}

#[test]
fn ts_and_tsx_are_indexed_then_cached() {
    let root = dir("cached");
    std::fs::write(root.join("a.ts"), "export const a = 1;\n").unwrap();
    std::fs::write(root.join("b.tsx"), "export const B = () => <i/>;\n").unwrap();
    std::fs::write(root.join("c.rs"), "fn c() {}\n").unwrap();
    let db = root.join("db.sqlite");
    let files = ["a.ts", "b.tsx", "c.rs"];
    let (first, st) = index_tree(&root, &files, &db, 1);
    assert_eq!(st, s(3, 0));
    let got: Vec<_> = first
        .iter()
        .map(|(p, i)| (p.as_str(), i.symbols[0].kind))
        .collect();
    assert_eq!(
        got,
        [
            ("a.ts", Kind::Const),
            ("b.tsx", Kind::Component),
            ("c.rs", Kind::Fn)
        ]
    );
    let (again, st) = index_tree(&root, &files, &db, 1);
    assert_eq!(st, s(0, 3));
    assert_eq!(again, first);
    // Wrong case: `index_tree` keeps filtering on `.rs` (first assert), or TS files are never cached (second).
}

#[test]
fn same_bytes_in_two_languages_are_two_entries() {
    let root = dir("lang");
    std::fs::write(root.join("x.ts"), "export const v = 1;\n").unwrap();
    std::fs::write(root.join("y.tsx"), "export const v = 1;\n").unwrap();
    let db = root.join("db.sqlite");
    let (_, st) = index_tree(&root, &["x.ts", "y.tsx"], &db, 1);
    assert_eq!(st, s(2, 0));
    assert_eq!(index_tree(&root, &["x.ts", "y.tsx"], &db, 1).1, s(0, 2));
    // Wrong case: key without the lang (second file would hit the first one's entry), or a hit across grammars.
}

#[test]
fn declaration_files_and_other_extensions_are_skipped() {
    let root = dir("skip");
    for f in ["a.d.ts", "n.md", "ok.mts"] {
        std::fs::write(root.join(f), "export const a = 1;\n").unwrap();
    }
    let (out, st) = index_tree(
        &root,
        &["a.d.ts", "n.md", "ok.mts"],
        &root.join("db.sqlite"),
        1,
    );
    assert_eq!(
        out.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(),
        ["ok.mts"]
    );
    assert_eq!(st, s(1, 0));
    // Wrong case: `.d.ts` indexed.
}
