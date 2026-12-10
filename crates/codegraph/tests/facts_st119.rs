//! ST-119: `FileIndex` carries the facts `arbitre-diff` reads (one analyser). Locked: a coder never edits them.

use arbitre_codegraph::rust::parse::parse_file;
use arbitre_codegraph::{EXTRACTOR_VERSION, extract_rust};

const SRC: &str = "use crate::a::reconcile as r;\npub fn f() -> u32 { r() }\n#[cfg(test)]\nmod t { pub fn g() {} }\n";

/// The facts are the ones `parse_file` gives: same file, one parse.
#[test]
fn the_index_carries_the_parse_facts() {
    let idx = extract_rust(SRC);
    assert_eq!(idx.facts, parse_file(SRC));
    assert_eq!(idx.facts.uses.len(), 1);
    assert_eq!(idx.facts.uses[0].name, "r");
    assert_eq!(idx.facts.uses[0].segs, ["crate", "a", "reconcile"]);
    assert_eq!(idx.facts.calls[0].segs, ["r"]);
    assert_eq!(idx.facts.inline, [["t"]]);
}

/// Public items: bare `pub`, signature tokens joined by one space, `#[cfg(test)]` skipped.
#[test]
fn the_index_carries_the_public_items() {
    let idx = extract_rust(SRC);
    let got: Vec<_> = idx
        .public
        .iter()
        .map(|p| {
            (
                p.kind.as_str(),
                p.path.as_str(),
                p.signature.as_str(),
                p.line,
            )
        })
        .collect();
    assert_eq!(got, [("fn", "f", "pub fn f ( ) -> u32", 2)]);
}

/// A file that does not parse gives no public item (as the old reader).
#[test]
fn a_broken_file_has_no_public_item() {
    assert_eq!(extract_rust("pub fn f( {").public, []);
}

/// The output changed, so the version moved (old digest test: rewritten, see `06_red.md`).
#[test]
fn the_extractor_version_moved() {
    assert_eq!(EXTRACTOR_VERSION, 4);
}
