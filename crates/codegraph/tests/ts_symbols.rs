//! ST-111 T-2: symbols of one TS/TSX file (AC-2, AC-3 tags). Red tests, locked: a coder never edits them.

use arbitre_codegraph::{FileIndex, Kind, Vis, extract};

const RECONCILE_TS: &str = include_str!("fixtures/ts/reconcile.ts");
const CARD_TSX: &str = include_str!("fixtures/ts/Card.tsx");

fn idx(path: &str, src: &str) -> FileIndex {
    extract(path, src).unwrap()
}

/// (kind, symbol_id, vis, start line, end line) of every symbol.
fn rows(i: &FileIndex) -> Vec<(Kind, &str, Vis, usize, usize)> {
    i.symbols
        .iter()
        .map(|s| {
            (
                s.kind,
                s.symbol_id.as_str(),
                s.vis,
                s.span.start_line,
                s.span.end_line,
            )
        })
        .collect()
}

fn skeleton<'a>(i: &'a FileIndex, id: &str) -> &'a str {
    &i.symbols
        .iter()
        .find(|s| s.symbol_id == id)
        .unwrap()
        .signature_skeleton
}

fn hash_of(src: &str) -> String {
    idx("a.ts", src).symbols[0].body_hash.clone()
}

#[test]
fn symbols_of_a_ts_fixture() {
    let i = idx("reconcile.ts", RECONCILE_TS);
    assert_eq!(
        rows(&i),
        [
            (Kind::Interface, "Item", Vis::Pub, 3, 3),
            (Kind::Type, "Id", Vis::Priv, 4, 4),
            (Kind::Fn, "reconcile", Vis::Pub, 5, 5),
            (Kind::Const, "LIMIT", Vis::Pub, 6, 6),
        ]
    );
    assert_eq!(skeleton(&i, "Item"), "export interface Item { id: number }");
    assert_eq!(skeleton(&i, "Id"), "type Id = string");
    assert_eq!(
        skeleton(&i, "reconcile"),
        "export function reconcile(a: B): number"
    );
    assert_eq!(skeleton(&i, "LIMIT"), "export const LIMIT = 3");
    assert_eq!(i.symbols[2].path, ["reconcile"]);
    assert!(i.symbols.iter().all(|s| !s.is_test && s.tags.is_empty()));
    // Wrong case: no symbols, `export` read as private, the function body kept in the skeleton.
}

#[test]
fn symbols_of_a_tsx_fixture() {
    let i = idx("Card.tsx", CARD_TSX);
    assert_eq!(
        rows(&i),
        [
            (Kind::Component, "Card", Vis::Pub, 2, 2),
            (Kind::Component, "Row", Vis::Priv, 3, 5),
            (Kind::Const, "total", Vis::Pub, 6, 6),
            (Kind::Fn, "Page", Vis::Pub, 7, 7),
        ]
    );
    assert_eq!(skeleton(&i, "Card"), "export const Card = (p: Props) =>");
    assert_eq!(skeleton(&i, "Row"), "const Row = (p: Props) =>");
    assert_eq!(skeleton(&i, "total"), "export const total = (a: number) =>");
    assert_eq!(skeleton(&i, "Page"), "export function Page()");
    // Wrong case: a const arrow without JSX read as a component, or a function declaration returning JSX as one.
}

#[test]
fn component_kind_needs_jsx_and_tsx() {
    let k = |path: &str, src: &str| idx(path, src).symbols[0].kind;
    assert_eq!(
        k("a.tsx", "export const Card = (p: Props) => <div/>;"),
        Kind::Component
    );
    assert_eq!(
        k("a.tsx", "export const Card = (p: Props) => (<div/>);"),
        Kind::Component
    );
    assert_eq!(
        k("a.tsx", "export const Card = () => <></>;"),
        Kind::Component
    );
    assert_eq!(
        k("a.tsx", "export const Card = () => { return <b/>; };"),
        Kind::Component
    );
    assert_eq!(k("a.tsx", "export const n = () => 1;"), Kind::Const);
    assert_eq!(k("a.ts", "export const n = 1;"), Kind::Const);
    // Wrong case: any exported const is a component, or the JSX check skips a parenthesized body.
}

#[test]
fn vis_follows_export() {
    let i = idx(
        "a.ts",
        "export function a() {}\nfunction b() {}\nexport type C = number;\ninterface D {}\nexport const e = 1;\nconst f = 2;",
    );
    let v: Vec<_> = i
        .symbols
        .iter()
        .map(|s| (s.symbol_id.as_str(), s.vis))
        .collect();
    assert_eq!(
        v,
        [
            ("a", Vis::Pub),
            ("b", Vis::Priv),
            ("C", Vis::Pub),
            ("D", Vis::Priv),
            ("e", Vis::Pub),
            ("f", Vis::Priv)
        ]
    );
    // Wrong case: everything public, or `export` read on functions only.
}

#[test]
fn nested_declarations_are_not_symbols() {
    let i = idx(
        "a.ts",
        "export function outer() { const inner = 1; function deep() {} }",
    );
    assert_eq!(rows(&i).len(), 1);
    // Wrong case: locals of a function body indexed as symbols.
}

#[test]
fn body_hash_ignores_comments_and_whitespace() {
    let a = hash_of("function f(){return 1}");
    assert_eq!(a, hash_of("function f() {\n// c\nreturn 1 }"));
    assert_eq!(a, hash_of("function f()  { /* c */ return   1 }"));
    assert_ne!(a, hash_of("function f(){return 2}"));
    assert_eq!(a.len(), 64);
    // Wrong case: hash of the raw text (the comment changes it), or of the signature only (`return 2` collides).
}

#[test]
fn test_blocks_of_a_test_file_are_test_symbols() {
    let src = "import { add } from './a';\n// CTDD: RG-3\ntest('adds', () => { add(1, 2) });\ndescribe('suite', () => {\n  it('works', () => { add(0, 0) });\n});";
    let i = idx("a.test.ts", src);
    let got: Vec<_> = i
        .symbols
        .iter()
        .map(|s| (s.kind, s.symbol_id.as_str(), s.is_test, s.tags.clone()))
        .collect();
    assert_eq!(
        got,
        [
            (Kind::Fn, "adds", true, vec!["RG-3".to_string()]),
            (Kind::Fn, "works", true, vec![]),
        ]
    );
    // Wrong case: test blocks ignored, `describe` indexed as a symbol, or the CTDD tag lost.
}

#[test]
fn test_blocks_outside_a_test_file_are_plain_calls() {
    let i = idx("a.ts", "test('x', () => {});");
    assert!(i.symbols.is_empty(), "{:?}", i.symbols);
    // Wrong case: a test file detected by `.ts` alone.
}

// ST-132 T-1 (red).
#[test]
fn law_tags_are_read_in_ts() {
    let tags = |c: &str| {
        let i = idx("a.test.ts", &format!("{c}\ntest('t', () => {{}});"));
        i.symbols[0].tags.clone()
    };
    assert_eq!(
        tags("// CTDD: REF-04, RG-9-1, INV-01, TMP-2"),
        ["REF-04", "RG-9-1", "INV-01", "TMP-2"]
    );
    assert_eq!(tags("// CTDD: FOO-1"), Vec::<String>::new());
}
