//! ST-114: `locate` and `ids_in_file`. Red tests, locked: a coder never edits them.

mod common;

use arbitre_codegraph::{Kind, Location};
use common::fixture;

#[test]
fn locate_gives_kind_file_and_line() {
    assert_eq!(
        fixture().locate("rust:fx::a::reconcile"),
        Some(Location {
            id: "rust:fx::a::reconcile".into(),
            kind: Kind::Fn,
            file: "a.rs".into(),
            line: 2,
        })
    );
    assert_eq!(
        fixture().locate("rust:fx::a::Block").unwrap().kind,
        Kind::Struct
    );
    // Wrong case: a 0-based line, or the line of the doc comment.
}

#[test]
fn locate_unknown_is_none() {
    assert_eq!(fixture().locate("rust:fx::a::nope"), None);
}

#[test]
fn ids_in_file_are_sorted_and_scoped() {
    assert_eq!(
        fixture().ids_in_file("b.rs"),
        ["rust:fx::b::run", "rust:fx::b::runs"]
    );
    assert_eq!(fixture().ids_in_file("zz.rs"), [] as [String; 0]);
    // Wrong case: ids of every file.
}
