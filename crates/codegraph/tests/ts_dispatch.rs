//! ST-111 T-1: language by extension, TSX grammar only for `.tsx` (AC-1, AC-4). Red tests, locked: a coder never edits them.

use arbitre_codegraph::{Kind, extract, lang_of};

#[test]
fn extension_selects_the_language() {
    let got: Vec<_> = [
        "a.rs",
        "a.ts",
        "a.tsx",
        "a.mts",
        "a.d.ts",
        "a.md",
        "x/node_modules/p/a.ts",
        "a.test.ts",
    ]
    .iter()
    .map(|p| lang_of(p))
    .collect();
    assert_eq!(
        got,
        [
            Some("rust"),
            Some("ts"),
            Some("tsx"),
            Some("ts"),
            None,
            None,
            None,
            Some("ts")
        ]
    );
    // Wrong case: `.d.ts` read as `ts`, `node_modules` indexed, or `.mts` ignored.
}

#[test]
fn extract_follows_the_language() {
    assert!(extract("a.d.ts", "export const a = 1;").is_none());
    assert!(extract("a.md", "# x").is_none());
    let rs = extract("a.rs", "fn a() {}").unwrap();
    assert_eq!(
        (rs.symbols[0].kind, rs.symbols[0].symbol_id.as_str()),
        (Kind::Fn, "a")
    );
    let ts = extract("a.ts", "export const a = 1;").unwrap();
    assert_eq!(
        (ts.symbols[0].kind, ts.symbols[0].symbol_id.as_str()),
        (Kind::Const, "a")
    );
    // Wrong case: a Rust-only dispatch (today's behaviour).
}

#[test]
fn tsx_jsx_parses_only_with_tsx_grammar() {
    let src = "const A = () => <div/>;";
    assert_eq!(extract("a.tsx", src).unwrap().error, None);
    assert!(extract("a.ts", src).unwrap().error.is_some());
    // Wrong case: the TS grammar for `.tsx` (first assert fails), or the TSX one for `.ts` (second).
}

#[test]
fn broken_file_keeps_what_parsed() {
    let idx = extract("a.ts", "export function ok() {}\nexport function broken( {").unwrap();
    assert!(idx.error.is_some());
    assert!(
        idx.symbols.iter().any(|s| s.symbol_id == "ok"),
        "{:?}",
        idx.symbols
    );
    // Wrong case: an empty index on a syntax error.
}
