//! ST-113 T-3: `slice` (AC-3). Red tests, locked: a coder never edits them.

mod common;

use arbitre_codegraph::QueryError;
use common::{A_RS, B_RS, fixture};

fn read(path: &str) -> Option<String> {
    match path {
        "a.rs" => Some(A_RS.to_string()),
        "b.rs" => Some(B_RS.to_string()),
        _ => None,
    }
}

#[test]
fn slice_of_reconcile() {
    let s = fixture()
        .slice(&["rust:fx::a::reconcile"], 1, 10_000, &read)
        .unwrap();
    assert_eq!(s.body, "pub fn reconcile(b: &Block) -> u32 { helper(b) }");
    assert_eq!(
        s.skeletons,
        [
            "pub struct Block { pub id: u32 }",
            "fn helper(b: &Block) -> u32"
        ]
    );
    assert_eq!(s.callers, ["rust:fx::b::run"]);
    assert_eq!(s.tests, ["rust:fx::b::runs"]);
    assert!(s.notes.is_empty() && s.rules.is_empty());
    assert!(!s.truncated);
    // Wrong case: whole-file body, callees' bodies instead of skeletons, or tests limited to direct TestedBy edges.
}

#[test]
fn slice_depth_0_has_no_skeletons() {
    let s = fixture()
        .slice(&["rust:fx::a::reconcile"], 0, 10_000, &read)
        .unwrap();
    assert_eq!(s.skeletons, [] as [String; 0]);
    assert_eq!(s.body, "pub fn reconcile(b: &Block) -> u32 { helper(b) }");
    // Wrong case: ignore depth.
}

#[test]
fn slice_unknown_symbol_is_an_error() {
    let e = fixture()
        .slice(&["rust:fx::a::nope"], 1, 10_000, &read)
        .unwrap_err();
    assert_eq!(e, QueryError::Unknown("rust:fx::a::nope".to_string()));
    // Wrong case: an empty slice instead of an error.
}

#[test]
fn slice_cap_truncates() {
    let s = fixture()
        .slice(&["rust:fx::a::reconcile"], 1, 20, &read)
        .unwrap();
    assert!(s.truncated);
    assert!(s.body.len() <= 20, "{}", s.body.len());
    // Wrong case: ignore the cap or forget the flag.
}

#[test]
fn slice_joins_several_targets() {
    let s = fixture()
        .slice(&["rust:fx::a::helper", "rust:fx::b::run"], 0, 10_000, &read)
        .unwrap();
    assert_eq!(
        s.body,
        "fn helper(b: &Block) -> u32 { b.id }\npub fn run() { reconcile(&todo) }"
    );
    // Wrong case: sort the targets or keep only the first.
}
