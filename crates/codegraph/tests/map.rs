//! ST-113 T-2: `map` and `symbol` (AC-2). Red tests, locked: a coder never edits them.

mod common;

use common::{fixture, project};

#[test]
fn map_lists_only_pub_skeletons() {
    assert_eq!(
        fixture().map(""),
        "a.rs\n  pub struct Block { pub id: u32 }\n  pub fn reconcile(b: &Block) -> u32\nb.rs\n  pub fn run()\n"
    );
    // Wrong case: list private items (`helper`) or tests (`runs`).
}

#[test]
fn map_prefix_filters() {
    let m = fixture().map("b");
    assert_eq!(m, "b.rs\n  pub fn run()\n");
    // Wrong case: ignore the prefix.
}

#[test]
fn symbol_ranks_prefix_before_substring() {
    let p = project(&[("a.rs", "fn arun() {}\nfn runner() {}\nfn run() {}")]);
    assert_eq!(
        p.symbol("run"),
        ["rust:fx::a::run", "rust:fx::a::runner", "rust:fx::a::arun"]
    );
    // Wrong case: sort by id only (`arun` would come first).
}

#[test]
fn symbol_is_case_insensitive() {
    assert_eq!(fixture().symbol("BLOCK"), ["rust:fx::a::Block"]);
    // Wrong case: case-sensitive compare.
}

#[test]
fn symbol_matches_the_name_not_the_id() {
    // `fx` is in every id; it must not match.
    assert_eq!(fixture().symbol("fx"), [] as [String; 0]);
    // Wrong case: substring match on the whole id.
}

#[test]
fn symbol_caps_at_20() {
    let src: String = (1..=30).map(|i| format!("fn f{i}() {{}}\n")).collect();
    let p = project(&[("f.rs", &src)]);
    assert_eq!(p.symbol("f").len(), 20);
    // Wrong case: no cap (30) or a cap of 21.
}
