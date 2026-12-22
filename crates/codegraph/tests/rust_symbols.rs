//! ST-110 T-2: symbols of one Rust file (AC-2, AC-4, AC-6). Red tests, locked: a coder never edits them.

use anvil_codegraph::{EXTRACTOR_VERSION, FileIndex, Kind, SymbolNode, Vis, extract_rust};
use sha2::{Digest, Sha256};

/// The symbol whose local path ends with `name`.
fn sym<'a>(idx: &'a FileIndex, name: &str) -> &'a SymbolNode {
    idx.symbols
        .iter()
        .find(|s| s.path.last().is_some_and(|p| p == name))
        .unwrap_or_else(|| panic!("no symbol {name} in {:?}", idx.symbols))
}

fn hash_of(src: &str) -> String {
    extract_rust(src).symbols[0].body_hash.clone()
}

#[test]
fn symbols_of_a_small_file() {
    let idx = extract_rust(
        "pub struct Block { pub id: u32 }\npub fn reconcile(a: &Block) -> u32 { a.id }\nfn helper() {}",
    );
    let got: Vec<_> = idx
        .symbols
        .iter()
        .map(|s| {
            (
                s.kind,
                s.path.join("::"),
                s.vis,
                s.span.start_line,
                s.span.end_line,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (Kind::Struct, "Block".to_string(), Vis::Pub, 1, 1),
            (Kind::Fn, "reconcile".to_string(), Vis::Pub, 2, 2),
            (Kind::Fn, "helper".to_string(), Vis::Priv, 3, 3),
        ]
    );
    assert_eq!(idx.symbols[1].symbol_id, "reconcile");
    // Wrong case: a stub that returns nothing, or lines off by one, fails here.
}

#[test]
fn skeleton_drops_body_keeps_doc() {
    let idx = extract_rust("/// Adds.\npub fn add(a: i32) -> i32 { a + 1 }");
    assert_eq!(
        idx.symbols[0].signature_skeleton,
        "/// Adds.\npub fn add(a: i32) -> i32"
    );
    // Wrong case: keep the body, or drop the doc comment.
}

#[test]
fn struct_skeleton_keeps_fields() {
    let idx = extract_rust("pub struct P { pub x: u8 }");
    assert_eq!(
        idx.symbols[0].signature_skeleton,
        "pub struct P { pub x: u8 }"
    );
    // Wrong case: strip the field list like a fn body.
}

#[test]
fn attributes_are_in_the_skeleton() {
    let idx = extract_rust("#[ignore]\n#[test]\nfn t() {}");
    assert_eq!(
        idx.symbols[0].signature_skeleton,
        "#[ignore]\n#[test]\nfn t()"
    );
    // Wrong case: drop attributes (ST-117 relies on them).
}

#[test]
fn body_hash_ignores_comments_and_spaces() {
    let a = hash_of("fn f() { 1+2 }");
    assert_eq!(a, hash_of("fn  f() {\n // c\n 1 + 2 }"));
    assert_ne!(a, hash_of("fn f() { 1+3 }"));
    // Wrong case: hash the raw text (the first assert fails) or a constant (the second fails).
}

#[test]
fn body_hash_is_64_lowercase_hex() {
    let h = hash_of("fn f() { 1 + 2 }");
    // Token stream = leaf tokens of the `body` field, comments excluded, joined by one space: "{ 1 + 2 }".
    assert_eq!(
        h,
        "274bc232ea22e43391d803ff99cc96ae814590fe3c48dd7eea5be93958b2fb88"
    );
    assert_eq!(h.len(), 64);
    assert!(h.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    // Wrong case: uppercase hex, or another token join.
}

#[test]
fn impl_methods_have_type_scoped_paths() {
    let idx = extract_rust("struct Z;\nimpl Z { pub fn union(&self) {} }");
    let m = idx
        .symbols
        .iter()
        .find(|s| s.kind == Kind::Fn)
        .expect("a Fn symbol");
    assert_eq!(m.path, ["Z", "union"]);
    assert_eq!(m.symbol_id, "Z::union");
    // Wrong case: path ["union"] alone loses the owner.
}

#[test]
fn pub_crate_is_not_pub() {
    let idx = extract_rust("pub(crate) fn g() {}");
    assert_eq!(idx.symbols[0].vis, Vis::PubCrate);
    // Wrong case: treat any `pub(...)` as Pub.
}

#[test]
fn cfg_test_flag_is_exact() {
    let idx = extract_rust(
        "#[cfg(test)] mod t { fn a() {} }\n\
         #[cfg(all(test, unix))] mod u { fn b() {} }\n\
         #[cfg(any(test, unix))] mod w { fn d() {} }\n\
         #[cfg(not(test))] mod v { fn c() {} }\n\
         #[doc = \"cfg(test)\"] fn e() {}",
    );
    let flags: Vec<_> = ["a", "b", "d", "c", "e"]
        .iter()
        .map(|n| sym(&idx, n).is_test)
        .collect();
    assert_eq!(flags, [true, true, false, false, false]);
    // Wrong case: substring match on "cfg(test)" fails on `e`; unknown atoms read as false fail on `d`.
}

#[test]
fn test_attribute_paths() {
    let idx =
        extract_rust("#[test] fn p() {}\n#[tokio::test] async fn q() {}\n#[tested] fn r() {}");
    let flags: Vec<_> = ["p", "q", "r"]
        .iter()
        .map(|n| sym(&idx, n).is_test)
        .collect();
    assert_eq!(flags, [true, true, false]);
    // Wrong case: match the attribute by prefix (`#[tested]`) or only `#[test]` (`q`).
}

#[test]
fn broken_file_keeps_what_parsed() {
    let idx = extract_rust("fn ok() {}\nfn broken( {");
    assert_eq!(sym(&idx, "ok").kind, Kind::Fn);
    // PIN: tree-sitter-rust 0.24.2 puts the ERROR node at byte 11 (the `fn` after `fn ok() {}\n`),
    // observed by running the parser once; the existing `first_error` picks the lowest start byte.
    assert_eq!(
        idx.error,
        Some((
            11,
            "the reader could not parse this part (unexpected syntax)".to_string()
        ))
    );
    // Wrong case: error None, or the offset of the end of file.
}

#[test]
fn extractor_version_is_bound_to_the_output() {
    // ST-119 owner edit (pilot decision, widened): the digest covers the facts and public items `anvil-diff` consumes; version 4 (ST-132: `members`).
    assert_eq!(EXTRACTOR_VERSION, 4);
    let idx =
        extract_rust("use std::fs as f;\n/// Adds.\npub fn add() { f::read(); }\nfn helper() {}");
    let digest: String = Sha256::digest(format!("{idx:?}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    // PIN: digest of the `Debug` form of the hand-built expected `FileIndex` (2 symbols, 2 edges, the facts, 1 public item, no error).
    assert_eq!(
        digest,
        "19a0a30159367d35952175af0b4793a3183cdd99debef2d42b0dc1781339eb80"
    );
    // Wrong case: add a field to the output without bumping EXTRACTOR_VERSION; the digest fails.
}

/// ST-225: stored comparisons are built from cached indexes, so any change of the extractor's output, a grammar
/// upgrade included, must bump `EXTRACTOR_VERSION`. The sample is frozen: never edit it.
#[test]
fn extractor_version_is_bound_to_the_output_of_a_wide_sample() {
    let idx = extract_rust(include_str!("fixtures/rust/wide.rs.txt"));
    let digest: String = Sha256::digest(format!("{idx:?}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        (EXTRACTOR_VERSION, digest.as_str()),
        (
            4,
            "ca96271de8725e9ba7833a021e7d915b9185c896c428ca1aacb5da03f6f48036"
        ),
        "bump EXTRACTOR_VERSION, then pin the new digest"
    );
    assert!(idx.symbols.len() > 25 && idx.error.is_some());
}

// ST-132 T-1 (red).
#[test]
fn struct_members_are_its_fields() {
    let idx = extract_rust("pub struct Quote { pub final_price: u64, cost_price: u64 }");
    let got: Vec<(&str, &str)> = sym(&idx, "Quote")
        .members
        .iter()
        .map(|m| (m.name.as_str(), m.ty.as_str()))
        .collect();
    assert_eq!(got, [("final_price", "u64"), ("cost_price", "u64")]);
    let idx = extract_rust("struct P { a: Vec< u8 >, b: Option<String> }");
    let tys: Vec<&str> = sym(&idx, "P")
        .members
        .iter()
        .map(|m| m.ty.as_str())
        .collect();
    assert_eq!(tys, ["Vec<u8>", "Option<String>"]);
}

#[test]
fn enum_members_are_its_variants() {
    let idx = extract_rust("enum State { Closed, InProgress(u8), ToValidate { x: u8 } }");
    let got: Vec<(&str, &str)> = sym(&idx, "State")
        .members
        .iter()
        .map(|m| (m.name.as_str(), m.ty.as_str()))
        .collect();
    assert_eq!(
        got,
        [("Closed", ""), ("InProgress", ""), ("ToValidate", "")]
    );
    // A fn has no members.
    assert!(sym(&extract_rust("fn f() {}"), "f").members.is_empty());
}

#[test]
fn law_tags_are_read() {
    let tags = |c: &str| {
        let idx = extract_rust(&format!("{c}\n#[test]\nfn t() {{}}"));
        sym(&idx, "t").tags.clone()
    };
    assert_eq!(
        tags("// CTDD: REF-04, RG-9-1, INV-01, TMP-2"),
        ["REF-04", "RG-9-1", "INV-01", "TMP-2"]
    );
    assert_eq!(
        tags("// CTDD: TR-1 PROP-2 POL-3 DEG-4"),
        ["TR-1", "PROP-2", "POL-3", "DEG-4"]
    );
    assert_eq!(tags("// CTDD: FOO-1"), Vec::<String>::new());
}
