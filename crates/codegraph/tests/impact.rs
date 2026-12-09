//! ST-113 T-4: `impact` (AC-4). Red tests, locked: a coder never edits them.

mod common;

use common::{fixture, project};

#[test]
fn changing_a_type_reaches_callers_and_tests() {
    let i = fixture().impact(&["rust:fx::a::Block"]);
    assert_eq!(
        i.symbols,
        [
            "rust:fx::a::helper",
            "rust:fx::a::reconcile",
            "rust:fx::b::run",
            "rust:fx::b::runs"
        ]
    );
    assert_eq!(i.files, ["a.rs", "b.rs"]);
    assert_eq!(i.tests, ["rust:fx::b::runs"]);
    // Wrong case: follow only Calls; `helper` and `reconcile` (UsesType) are missed.
}

#[test]
fn leaf_has_empty_impact() {
    let i = fixture().impact(&["rust:fx::b::runs"]);
    assert_eq!(i.symbols, [] as [String; 0]);
    assert_eq!(i.files, [] as [String; 0]);
    // Wrong case: include the changed symbol itself.
}

#[test]
fn cycles_terminate() {
    let p = project(&[("a.rs", "fn a() { b() }\nfn b() { a() }")]);
    assert_eq!(p.impact(&["rust:fx::a::a"]).symbols, ["rust:fx::a::b"]);
    // Wrong case: no visited set (hangs), or the start symbol listed in its own impact.
}

#[test]
fn unknown_symbol_is_listed() {
    let i = fixture().impact(&["rust:fx::zz"]);
    assert_eq!(i.unknown, ["rust:fx::zz"]);
    assert_eq!(i.symbols, [] as [String; 0]);
    // Wrong case: silently ignore unknown ids.
}

#[test]
fn trait_impl_is_reached_through_implements() {
    let p = project(&[("a.rs", "pub trait T {}\npub struct S;\nimpl T for S {}")]);
    let i = p.impact(&["rust:fx::a::T"]);
    assert_eq!(i.symbols, ["rust:fx::a::impl T for S"]);
    // Wrong case: leave Implements out of the closure.
}
