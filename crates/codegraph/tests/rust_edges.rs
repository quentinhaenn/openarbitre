//! ST-110 T-3: edges of one Rust file (AC-3). Red tests, locked: a coder never edits them.
//! `macro_rules!` bodies are not scanned here: ST-116 T-2 is the single place of that parse change.

use arbitre_codegraph::{CodeEdge, EdgeKind, FileIndex, extract_rust};

fn has(idx: &FileIndex, from: &str, to: &str, kind: EdgeKind) -> bool {
    idx.edges.contains(&CodeEdge {
        from: from.into(),
        to: to.into(),
        kind,
    })
}

#[test]
fn alias_import_is_resolved() {
    let idx = extract_rust("use a::b::C as D;\nfn f(x: D) {}");
    assert!(
        has(&idx, "", "a::b::C", EdgeKind::Imports),
        "{:?}",
        idx.edges
    );
    assert!(
        has(&idx, "f", "a::b::C", EdgeKind::UsesType),
        "{:?}",
        idx.edges
    );
    // Wrong case: resolve `as` to the alias ("D").
}

#[test]
fn macro_invocation_is_a_call() {
    let idx = extract_rust("macro_rules! m { () => {} }\nfn f() { m!() }");
    assert!(has(&idx, "f", "m", EdgeKind::Calls), "{:?}", idx.edges);
    // Wrong case: ignore macro invocations.
}

#[test]
fn trait_impl_edge() {
    let idx = extract_rust("impl Display for P {}");
    assert!(
        has(&idx, "impl Display for P", "Display", EdgeKind::Implements),
        "{:?}",
        idx.edges
    );
    assert!(
        has(&idx, "impl Display for P", "P", EdgeKind::UsesType),
        "{:?}",
        idx.edges
    );
    // Wrong case: drop the Implements edge for trait impls.
}

#[test]
fn tested_by_and_tags() {
    let idx = extract_rust("fn add() {}\n// CTDD: RG-12\n#[test]\nfn adds() { add(); }");
    assert!(
        has(&idx, "add", "adds", EdgeKind::TestedBy),
        "{:?}",
        idx.edges
    );
    let t = idx
        .symbols
        .iter()
        .find(|s| s.symbol_id == "adds")
        .expect("adds");
    assert_eq!(t.tags, ["RG-12"]);
    // Wrong case: edge in the other direction, or tags read from a comment not directly above.
}

#[test]
fn non_test_caller_is_not_tested_by() {
    let idx = extract_rust("fn add() {}\nfn run() { add(); }");
    assert!(has(&idx, "run", "add", EdgeKind::Calls), "{:?}", idx.edges);
    assert!(
        !idx.edges.iter().any(|e| e.kind == EdgeKind::TestedBy),
        "{:?}",
        idx.edges
    );
    // Wrong case: emit TestedBy for every caller.
}

fn calls(idx: &FileIndex) -> Vec<(&str, &str)> {
    idx.edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls)
        .map(|e| (e.from.as_str(), e.to.as_str()))
        .collect()
}

#[test]
fn macro_rules_body_call_is_a_codegraph_edge() {
    let idx = extract_rust("macro_rules! m { () => { helper() } }\nfn helper() {}");
    assert_eq!(calls(&idx), [("m", "helper")], "{:?}", idx.edges);
    // Wrong case: `macro_definition` stays `Skip` -> no edge.
}

#[test]
fn macro_metavariable_call_is_no_edge() {
    let idx = extract_rust("macro_rules! n { ($x:expr) => { $x() } }");
    assert_eq!(calls(&idx), [] as [(&str, &str); 0], "{:?}", idx.edges);
    // Wrong case: `$x(` read as the call `x` -> edge n -> x. Pin: passes before the change.
}

#[test]
fn leading_colons_in_a_macro_body_is_an_edge() {
    let idx = extract_rust("macro_rules! d { () => { ::std::process::exit(1) } }");
    assert_eq!(
        calls(&idx),
        [("d", "std::process::exit")],
        "{:?}",
        idx.edges
    );
    // Wrong case: the word after a leading `::` dropped -> no edge.
}
