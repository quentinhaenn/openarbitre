//! ST-111 T-4: TS files in `Project`: relative imports resolved to ids `ts:<path>::<symbol>`, `impact`, `map`, `symbol`.
//! Red tests, locked: a coder never edits them. Exact for imports and qualified calls; no type inference.

use arbitre_codegraph::{EdgeKind, Project, Resolution, extract, extract_rust};

const A_TS: &str =
    "export interface Item { id: number }\nexport function norm(x: Item): number { return x.id }";
const CARD_TSX: &str = "import { norm, Item } from '../a';\nimport { rowId } from './row';\nexport const Card = (p: Item) => <div>{norm(p)}{rowId()}</div>;";
const ROW_TS: &str = "export function rowId(): number { return 1 }";
const A_TEST_TS: &str = "import { norm } from './a';\ntest('norms', () => { norm({ id: 1 }) });";

fn project(files: &[(&str, &str)]) -> Project {
    let idx = files
        .iter()
        .map(|(p, s)| (p.to_string(), extract(p, s).unwrap()))
        .collect();
    Project::build(idx, &[])
}

fn fixture() -> Project {
    project(&[
        ("src/a.ts", A_TS),
        ("src/ui/Card.tsx", CARD_TSX),
        ("src/ui/row/index.ts", ROW_TS),
        ("src/a.test.ts", A_TEST_TS),
    ])
}

fn has(p: &Project, from: &str, to: &str, kind: EdgeKind) -> bool {
    p.edges().iter().any(|e| {
        e.from == from && e.to == to && e.kind == kind && e.resolution == Resolution::Exact
    })
}

#[test]
fn ts_symbols_get_path_ids() {
    assert_eq!(
        fixture().ids(),
        [
            "ts:src/a.test.ts::norms",
            "ts:src/a.ts::Item",
            "ts:src/a.ts::norm",
            "ts:src/ui/Card.tsx::Card",
            "ts:src/ui/row/index.ts::rowId",
        ]
    );
    // Wrong case: TS files left out because they sit under no crate prefix.
}

#[test]
fn relative_imports_resolve_to_ids() {
    let p = fixture();
    let card = "ts:src/ui/Card.tsx::Card";
    // `../a` (parent dir, `.ts`), `./row` (`/index.ts`).
    assert!(
        has(&p, card, "ts:src/a.ts::norm", EdgeKind::Calls),
        "{:?}",
        p.edges()
    );
    assert!(
        has(&p, card, "ts:src/ui/row/index.ts::rowId", EdgeKind::Calls),
        "{:?}",
        p.edges()
    );
    assert!(
        has(&p, card, "ts:src/a.ts::Item", EdgeKind::UsesType),
        "{:?}",
        p.edges()
    );
    // Wrong case: `../` not normalized, or `/index.ts` not tried (edge to `ext:./row::rowId`).
}

#[test]
fn tsx_target_and_unresolved_import() {
    let p = project(&[
        ("src/x.tsx", "export const X = () => <i/>;"),
        (
            "src/y.ts",
            "import { X } from './x';\nimport { z } from './nope';\nexport function y() { X(); z() }",
        ),
    ]);
    assert!(
        has(&p, "ts:src/y.ts::y", "ts:src/x.tsx::X", EdgeKind::Calls),
        "{:?}",
        p.edges()
    );
    assert!(
        has(&p, "ts:src/y.ts::y", "ext:./nope::z", EdgeKind::Calls),
        "{:?}",
        p.edges()
    );
    // Wrong case: only `.ts` tried (X is ext), or an unknown module silently dropped.
}

#[test]
fn local_calls_stay_in_the_file() {
    let p = project(&[("src/a.ts", "function h() {}\nexport function g() { h() }")]);
    assert!(
        has(&p, "ts:src/a.ts::g", "ts:src/a.ts::h", EdgeKind::Calls),
        "{:?}",
        p.edges()
    );
    // Wrong case: `h` left as `ext:h`.
}

#[test]
fn tested_by_links_symbols() {
    let p = fixture();
    assert!(
        has(
            &p,
            "ts:src/a.ts::norm",
            "ts:src/a.test.ts::norms",
            EdgeKind::TestedBy
        ),
        "{:?}",
        p.edges()
    );
    // Wrong case: a TestedBy edge aimed at `ext:./a::norm`.
}

#[test]
fn impact_of_a_ts_function_reaches_callers_and_tests() {
    let i = fixture().impact(&["ts:src/a.ts::norm"]);
    assert_eq!(
        i.symbols,
        ["ts:src/a.test.ts::norms", "ts:src/ui/Card.tsx::Card"]
    );
    assert_eq!(i.files, ["src/a.test.ts", "src/ui/Card.tsx"]);
    assert_eq!(i.tests, ["ts:src/a.test.ts::norms"]);
    let i = fixture().impact(&["ts:src/a.ts::Item"]);
    assert_eq!(
        i.symbols,
        [
            "ts:src/a.test.ts::norms",
            "ts:src/a.ts::norm",
            "ts:src/ui/Card.tsx::Card"
        ]
    );
    // Wrong case: edges left unresolved, so no caller is reached.
}

#[test]
fn map_and_symbol_cover_ts() {
    let p = fixture();
    assert_eq!(
        p.map("src/"),
        "src/a.ts\n  export interface Item { id: number }\n  export function norm(x: Item): number\nsrc/ui/Card.tsx\n  export const Card = (p: Item) =>\nsrc/ui/row/index.ts\n  export function rowId(): number\n"
    );
    assert_eq!(
        p.map("src/ui/row"),
        "src/ui/row/index.ts\n  export function rowId(): number\n"
    );
    assert_eq!(
        p.symbol("norm"),
        ["ts:src/a.ts::norm", "ts:src/a.test.ts::norms"]
    );
    // Wrong case: TS skeletons missing, or the test symbol `norms` listed in the map.
}

#[test]
fn rust_and_ts_live_in_one_project() {
    let rs = ("a.rs".to_string(), extract_rust("pub fn r() {}"));
    let ts = (
        "web/a.ts".to_string(),
        extract("web/a.ts", "export function t() {}").unwrap(),
    );
    let p = Project::build(vec![rs, ts], &[("fx", "")]);
    assert_eq!(p.ids(), ["rust:fx::a::r", "ts:web/a.ts::t"]);
    // Wrong case: a TS file placed in the Rust crate (`rust:fx::web::a::t`).
}
