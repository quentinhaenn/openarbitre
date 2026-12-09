// ponytail: top-level declarations only (no classes, enums or `export default`), no type inference; method calls stay heuristic (`.name/arity`). Extend when the UI needs them (chantier 6).
mod edges;
mod symbols;

use crate::FileIndex;
use tree_sitter::Parser;

/// Symbols and edges of one `.ts`/`.mts` (`tsx` false) or `.tsx` (`tsx` true) file; `path` tells `*.test.ts(x)`.
pub fn extract_ts(path: &str, text: &str, tsx: bool) -> FileIndex {
    let lang = if tsx {
        tree_sitter_typescript::LANGUAGE_TSX
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT
    };
    let mut parser = Parser::new();
    let tree = parser
        .set_language(&lang.into())
        .ok()
        .and_then(|()| parser.parse(text, None));
    let Some(tree) = tree else {
        return FileIndex {
            error: Some((0, "the reader could not parse this file".into())),
            ..FileIndex::default()
        };
    };
    let root = tree.root_node();
    let test_file = path.contains(".test.");
    let symbols = symbols::extract(root, text, tsx, test_file);
    let edges = edges::extract(root, text, &symbols, test_file);
    FileIndex {
        symbols,
        edges,
        error: crate::rust::parse::first_error(&tree),
        // ST-119: `facts` and `public` feed diff's Rust reader; a TS file has none.
        facts: Default::default(),
        public: Vec::new(),
    }
}
