//! ST-113 T-1 (extractor side): a method call is a raw Calls edge `.name/arity`, so the project can resolve it
//! by heuristic (Scope rule, AC-3b). Red tests, locked: a coder never edits them.

use arbitre_codegraph::{EdgeKind, extract_rust};

fn calls(src: &str) -> Vec<(String, String)> {
    let mut v: Vec<_> = extract_rust(src)
        .edges
        .into_iter()
        .filter(|e| e.kind == EdgeKind::Calls)
        .map(|e| (e.from, e.to))
        .collect();
    v.sort();
    v
}

#[test]
fn method_call_is_a_dotted_edge_with_arity() {
    assert_eq!(
        calls("fn f(x: u8) { x.len(); x.push(1, 2); }"),
        [
            ("f".into(), ".len/0".into()),
            ("f".into(), ".push/2".into())
        ]
    );
    // Wrong case: no method edge (today's behaviour), or arity counted with the receiver.
}

#[test]
fn chained_method_calls_keep_each_call() {
    assert_eq!(
        calls("fn f() { a.b().c(1); }"),
        [("f".into(), ".b/0".into()), ("f".into(), ".c/1".into())]
    );
    // Wrong case: only the outer call.
}

#[test]
fn turbofish_method_keeps_its_name() {
    assert_eq!(
        calls("fn f() { x.collect::<Vec<_>>(); }"),
        [("f".into(), ".collect/0".into())]
    );
    // Wrong case: name read as `collect::<Vec<_>>`.
}

#[test]
fn method_in_a_test_is_not_tested_by() {
    let idx = extract_rust("#[test]\nfn t() { x.len(); }");
    assert!(
        !idx.edges.iter().any(|e| e.kind == EdgeKind::TestedBy),
        "{:?}",
        idx.edges
    );
    // Wrong case: a TestedBy edge from the pseudo target `.len/0`.
}
