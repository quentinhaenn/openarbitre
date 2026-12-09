//! ST-113 T-1: resolution into one project graph (AC-1, AC-3b). Red tests, locked: a coder never edits them.

mod common;

use arbitre_codegraph::{EdgeKind, Project, Resolution};
use common::{calls_of, edge, fixture, index, project};

const S_RS: &str =
    "pub struct S;\nimpl S { pub fn len(&self) -> usize { 0 } }\npub fn reconcile(x: S) {}";

#[test]
fn ids_are_crate_qualified() {
    let ids = fixture().ids();
    for want in [
        "rust:fx::a::Block",
        "rust:fx::a::reconcile",
        "rust:fx::b::run",
    ] {
        assert!(ids.contains(&want.to_string()), "{want} not in {ids:?}");
    }
    // Wrong case: ids without the crate name (`rust:a::Block`).
}

#[test]
fn module_path_comes_from_the_file_path() {
    let p = Project::build(
        index(&[
            ("src/lib.rs", "pub fn top() {}"),
            ("src/x/mod.rs", "pub fn m() {}"),
            ("src/y.rs", "pub fn n() {}"),
        ]),
        &[("fx", "")],
    );
    let ids = p.ids();
    for want in ["rust:fx::top", "rust:fx::x::m", "rust:fx::y::n"] {
        assert!(ids.contains(&want.to_string()), "{want} not in {ids:?}");
    }
    // Wrong case: keep `src` or `lib` or `mod` in the module path.
}

#[test]
fn calls_resolve_through_use() {
    let p = fixture();
    let e = edge(
        &p,
        "rust:fx::b::run",
        "rust:fx::a::reconcile",
        EdgeKind::Calls,
    )
    .unwrap_or_else(|| panic!("{:?}", p.edges()));
    assert_eq!(e.resolution, Resolution::Exact);
    // Wrong case: leave the target as the path written (`crate::a::reconcile`).
}

#[test]
fn uses_type_resolves_to_the_type() {
    let p = fixture();
    assert!(
        edge(
            &p,
            "rust:fx::a::reconcile",
            "rust:fx::a::Block",
            EdgeKind::UsesType
        )
        .is_some(),
        "{:?}",
        p.edges()
    );
    // Wrong case: drop UsesType edges at resolution.
}

#[test]
fn edge_resolution_kinds_are_literal() {
    let p = project(&[
        ("a.rs", S_RS),
        (
            "b.rs",
            "use crate::a;\nuse crate::a::S;\npub fn run(x: S) { a::reconcile(x); x.len(); }",
        ),
    ]);
    let calls = calls_of(&p, "rust:fx::b::run");
    assert_eq!(calls.len(), 2, "{calls:?}");
    let qualified = calls
        .iter()
        .find(|e| e.to == "rust:fx::a::reconcile")
        .expect("qualified");
    assert_eq!(qualified.resolution.as_str(), "exact");
    let method = calls
        .iter()
        .find(|e| e.to == "rust:fx::a::S::len")
        .expect("method");
    assert_eq!(method.resolution.as_str(), "heuristic");
    assert_eq!(Resolution::Ambiguous.as_str(), "ambiguous");
    // Wrong case: tag the method call "exact", or any other spelling ("Exact", "inferred").
}

#[test]
fn no_type_inference() {
    let two_len = "pub struct P;\nimpl P { pub fn len(&self) -> usize { 0 } }\npub struct Q;\nimpl Q { pub fn len(&self) -> usize { 1 } }\npub fn make() -> P { P }";
    let p = project(&[
        ("a.rs", two_len),
        (
            "b.rs",
            "use crate::a::{P, Q, make};\npub fn run() { let v = make(); v.len(); }",
        ),
    ]);
    let calls = calls_of(&p, "rust:fx::b::run");
    let len = calls
        .iter()
        .find(|e| e.resolution == Resolution::Ambiguous)
        .expect("ambiguous");
    assert_eq!(len.candidates, ["rust:fx::a::P::len", "rust:fx::a::Q::len"]);
    assert_eq!(len.to, ".len");
    // Wrong case: pick `P::len` because `make()` returns `P`.
}

#[test]
fn ambiguous_method_is_flagged() {
    let p = project(&[
        (
            "a.rs",
            "pub struct P;\nimpl P { pub fn len(&self) -> usize { 0 } }\npub struct Q;\nimpl Q { pub fn len(&self) -> usize { 1 } }",
        ),
        (
            "b.rs",
            "use crate::a::{P, Q};\npub fn run(x: P) { x.len(); }",
        ),
    ]);
    let calls = calls_of(&p, "rust:fx::b::run");
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].resolution.as_str(), "ambiguous");
    assert_eq!(
        calls[0].candidates,
        ["rust:fx::a::P::len", "rust:fx::a::Q::len"]
    );
    // Wrong case: keep only the first candidate and call it heuristic.
}

#[test]
fn arity_filters_method_candidates() {
    let p = project(&[
        (
            "a.rs",
            "pub struct P;\nimpl P { pub fn put(&self) {} }\npub struct Q;\nimpl Q { pub fn put(&self, n: u32) {} }",
        ),
        (
            "b.rs",
            "use crate::a::{P, Q};\npub fn run(x: P) { x.put(); }",
        ),
    ]);
    let calls = calls_of(&p, "rust:fx::b::run");
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].to, "rust:fx::a::P::put");
    assert_eq!(calls[0].resolution, Resolution::Heuristic);
    // Wrong case: ignore arity; the call is then ambiguous between P::put and Q::put.
}

#[test]
fn method_of_a_type_that_is_not_imported_is_not_a_candidate() {
    let p = project(&[("a.rs", S_RS), ("b.rs", "pub fn run(x: u8) { x.len(); }")]);
    let calls = calls_of(&p, "rust:fx::b::run");
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].to, "ext:.len");
    // Wrong case: search every method of the project, not the module's imports.
}

#[test]
fn unresolved_target_is_kept_external() {
    let p = project(&[(
        "a.rs",
        "pub fn f() { todo!() }\npub fn g() { std::mem::take(&mut 1); }",
    )]);
    assert!(
        edge(&p, "rust:fx::a::f", "ext:todo", EdgeKind::Calls).is_some(),
        "{:?}",
        p.edges()
    );
    assert!(
        edge(&p, "rust:fx::a::g", "ext:std::mem::take", EdgeKind::Calls).is_some(),
        "{:?}",
        p.edges()
    );
    // Wrong case: drop edges whose target is not in the project.
}

#[test]
fn cross_crate_call_resolves() {
    let p = Project::build(
        index(&[
            ("fx/a.rs", "pub fn reconcile() {}"),
            (
                "gx/lib.rs",
                "use fx::a::reconcile;\npub fn go() { reconcile(); }",
            ),
        ]),
        &[("fx", "fx/"), ("gx", "gx/")],
    );
    let e = edge(&p, "rust:gx::go", "rust:fx::a::reconcile", EdgeKind::Calls)
        .unwrap_or_else(|| panic!("{:?}", p.edges()));
    assert_eq!(e.resolution, Resolution::Exact);
    // Wrong case: resolve inside the caller's crate only.
}

#[test]
fn tested_by_edges_connect_project_ids() {
    let p = fixture();
    assert!(
        edge(
            &p,
            "rust:fx::b::run",
            "rust:fx::b::runs",
            EdgeKind::TestedBy
        )
        .is_some(),
        "{:?}",
        p.edges()
    );
    // Wrong case: keep TestedBy edges unresolved (raw local ids).
}
