//! ST-111 T-3: edges of one TS/TSX file (AC-3). Red tests, locked: a coder never edits them.
//! Exact: imports with aliases, namespace-qualified calls. Heuristic: `.name/arity` method calls. No type inference.

use arbitre_codegraph::{CodeEdge, EdgeKind, extract};

const RECONCILE_TS: &str = include_str!("fixtures/ts/reconcile.ts");
const CARD_TSX: &str = include_str!("fixtures/ts/Card.tsx");

type Edges = Vec<(String, String, EdgeKind)>;

fn edges(path: &str, src: &str) -> Edges {
    let i = extract(path, src).unwrap();
    i.edges
        .into_iter()
        .map(|CodeEdge { from, to, kind }| (from, to, kind))
        .collect()
}

fn has(e: &Edges, from: &str, to: &str, kind: EdgeKind) -> bool {
    e.contains(&(from.to_string(), to.to_string(), kind))
}

/// Sorted `(from, to)` of one kind.
fn of_kind(e: &Edges, kind: EdgeKind) -> Vec<(&str, &str)> {
    let mut v: Vec<_> = e
        .iter()
        .filter(|x| x.2 == kind)
        .map(|x| (x.0.as_str(), x.1.as_str()))
        .collect();
    v.sort();
    v
}

#[test]
fn named_alias_import() {
    let e = edges("a.ts", "import { A as B } from './a';\nfunction f(x: B) {}");
    assert!(has(&e, "", "./a::A", EdgeKind::Imports), "{e:?}");
    assert!(has(&e, "f", "./a::A", EdgeKind::UsesType), "{e:?}");
    // Wrong case: `as` resolved to the alias ("./a::B").
}

#[test]
fn plain_and_type_named_imports() {
    let e = edges(
        "a.ts",
        "import { A, B as C } from './a';\nimport type { T } from './t';",
    );
    assert_eq!(
        of_kind(&e, EdgeKind::Imports),
        [("", "./a::A"), ("", "./a::B"), ("", "./t::T")]
    );
    // Wrong case: only the first specifier, or `import type` dropped.
}

#[test]
fn default_and_namespace_import() {
    let e = edges("a.ts", "import D from './d';\nimport * as N from './n';");
    assert!(has(&e, "", "./d::default", EdgeKind::Imports), "{e:?}");
    assert!(has(&e, "", "./n::*", EdgeKind::Imports), "{e:?}");
    // Wrong case: default read as its local name, namespace as `./n`.
}

#[test]
fn call_edge() {
    let e = edges("a.ts", "function g(){ foo() }");
    assert!(has(&e, "g", "foo", EdgeKind::Calls), "{e:?}");
    // Wrong case: no Calls edge, or owned by "" instead of `g`.
}

#[test]
fn calls_follow_import_aliases() {
    let e = edges(
        "a.ts",
        "import { a as b } from './m';\nimport * as N from './n';\nfunction f() { b(); N.go(1); }",
    );
    assert_eq!(
        of_kind(&e, EdgeKind::Calls),
        [("f", "./m::a"), ("f", "./n::go")]
    );
    // Wrong case: alias name kept ("b"), or a namespace-qualified call read as a method call `.go/1`.
}

#[test]
fn method_calls_are_name_and_arity() {
    let e = edges(
        "a.ts",
        "function f(x: Y) { x.len(); x.push(1, 2); a.b().c(1); this.d(); }",
    );
    assert_eq!(
        of_kind(&e, EdgeKind::Calls),
        [
            ("f", ".b/0"),
            ("f", ".c/1"),
            ("f", ".d/0"),
            ("f", ".len/0"),
            ("f", ".push/2")
        ]
    );
    // Wrong case: receiver in the name, arity counted with the receiver, or only the outer call of a chain.
}

#[test]
fn arrow_const_owns_its_calls() {
    let e = edges("a.ts", "export const f = () => foo();");
    assert!(has(&e, "f", "foo", EdgeKind::Calls), "{e:?}");
    // Wrong case: call owned by the file ("").
}

#[test]
fn type_uses_skip_primitives() {
    let e = edges(
        "a.ts",
        "import { Block } from './b';\nexport function f(x: number, y: Block): Promise<Block> { return g(y) }\ntype T = { k: string; v: Other };",
    );
    assert_eq!(
        of_kind(&e, EdgeKind::UsesType),
        [("T", "Other"), ("f", "./b::Block"), ("f", "Promise")]
    );
    // Wrong case: `number`/`string` reported, or the generic argument or the object type member dropped.
}

#[test]
fn fixture_ts_edges() {
    let e = edges("reconcile.ts", RECONCILE_TS);
    assert_eq!(
        of_kind(&e, EdgeKind::Imports),
        [("", "./block::Block"), ("", "./util::*")]
    );
    assert_eq!(
        of_kind(&e, EdgeKind::UsesType),
        [("reconcile", "./block::Block")]
    );
    assert_eq!(
        of_kind(&e, EdgeKind::Calls),
        [("reconcile", "./util::norm")]
    );
    // Wrong case: an edge from `a.id` (a property is not a call), or the alias `B` kept.
}

#[test]
fn fixture_tsx_edges() {
    let e = edges("Card.tsx", CARD_TSX);
    assert_eq!(of_kind(&e, EdgeKind::Imports), [("", "./props::Props")]);
    assert_eq!(
        of_kind(&e, EdgeKind::UsesType),
        [("Card", "./props::Props"), ("Row", "./props::Props")]
    );
    assert!(of_kind(&e, EdgeKind::Calls).is_empty(), "{e:?}");
    // Wrong case: JSX tags read as calls, or the component's props type lost.
}

#[test]
fn test_file_tested_by() {
    let e = edges(
        "a.test.ts",
        "import { add } from './a';\ntest('adds', () => { add() })",
    );
    assert!(has(&e, "./a::add", "adds", EdgeKind::TestedBy), "{e:?}");
    assert!(has(&e, "adds", "./a::add", EdgeKind::Calls), "{e:?}");
    // Wrong case: no TestedBy edge, or the call owned by "".
}

#[test]
fn tested_by_inside_describe_and_it() {
    let e = edges(
        "a.test.tsx",
        "import { add } from './a';\ndescribe('s', () => { it('works', () => { add(); x.len(); }) })",
    );
    assert_eq!(of_kind(&e, EdgeKind::TestedBy), [("./a::add", "works")]);
    // Wrong case: a TestedBy edge for the method pseudo target `.len/0`, or the owner named after `describe`.
}

#[test]
fn no_tested_by_outside_a_test_file() {
    let e = edges(
        "a.ts",
        "import { add } from './a';\ntest('adds', () => { add() })",
    );
    assert!(of_kind(&e, EdgeKind::TestedBy).is_empty(), "{e:?}");
    // Wrong case: `test(...)` recognized in any file.
}
