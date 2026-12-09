//! Whole-file item locking (ST-117 T-2): one hashed entry per top-level item.

use sha2::{Digest, Sha256};
use tree_sitter::{Node, Parser};

/// A top-level item: `key` names it, `hash` is the SHA-256 (hex) of its token stream, attributes included.
/// `test` is true when an outer attribute is `#[test]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    pub hash: String,
    pub test: bool,
}

/// Every top-level item of `text`: fns, macros, consts, `use` (key = bound name), inner attributes (key = their text).
/// Source order; comments and whitespace do not change a hash.
pub fn top_level_items(text: &str) -> Vec<Item> {
    let mut parser = Parser::new();
    let tree = parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()
        .and_then(|()| parser.parse(text, None));
    let Some(tree) = tree else {
        return Vec::new();
    };
    let src = text.as_bytes();
    let mut items = Vec::new();
    let mut attrs: Vec<Node> = Vec::new();
    let mut cur = tree.root_node().walk();
    for node in tree.root_node().named_children(&mut cur) {
        match node.kind() {
            "line_comment" | "block_comment" => continue,
            "attribute_item" => {
                attrs.push(node);
                continue;
            }
            _ => {}
        }
        let mut tokens = Vec::new();
        for n in attrs.iter().chain([&node]) {
            leaves(*n, src, &mut tokens);
        }
        let hash = sha256_hex(tokens.join(" ").as_bytes());
        let test = attrs.iter().any(|a| is_test_attr(*a, src));
        for key in keys(node, src) {
            items.push(Item {
                key,
                hash: hash.clone(),
                test,
            });
        }
        attrs.clear();
    }
    items
}

/// Lowercase hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn txt<'a>(n: Node, src: &'a [u8]) -> &'a str {
    n.utf8_text(src).unwrap_or("")
}

fn leaves<'a>(n: Node, src: &'a [u8], out: &mut Vec<&'a str>) {
    if matches!(n.kind(), "line_comment" | "block_comment") {
        return;
    }
    if n.child_count() == 0 {
        out.push(txt(n, src));
    }
    let mut cur = n.walk();
    for c in n.children(&mut cur) {
        leaves(c, src, out);
    }
}

fn is_test_attr(n: Node, src: &[u8]) -> bool {
    let t: String = txt(n, src).split_whitespace().collect();
    t == "#[test]" || t.ends_with("::test]")
}

fn keys(n: Node, src: &[u8]) -> Vec<String> {
    let name = |n: Node| {
        n.child_by_field_name("name")
            .map(|x| txt(x, src).to_string())
    };
    match n.kind() {
        "inner_attribute_item" => vec![txt(n, src).split_whitespace().collect()],
        "use_declaration" => {
            let mut out = Vec::new();
            if let Some(arg) = n.child_by_field_name("argument") {
                use_names(arg, src, &mut out);
            }
            if out.is_empty() {
                out.push(txt(n, src).to_string());
            }
            out
        }
        "impl_item" => {
            let end = n
                .child_by_field_name("body")
                .map_or(n.end_byte(), |b| b.start_byte());
            let head = std::str::from_utf8(&src[n.start_byte()..end]).unwrap_or("");
            vec![head.split_whitespace().collect::<Vec<_>>().join(" ")]
        }
        "function_item" | "macro_definition" | "const_item" | "static_item" | "struct_item"
        | "enum_item" | "trait_item" | "type_item" | "mod_item" => {
            vec![name(n).unwrap_or_else(|| n.kind().to_string())]
        }
        k => vec![k.to_string()],
    }
}

/// Names a `use` argument binds; a glob is its own text.
fn use_names(n: Node, src: &[u8], out: &mut Vec<String>) {
    match n.kind() {
        "identifier" | "self" | "crate" | "super" | "use_wildcard" => {
            out.push(txt(n, src).to_string())
        }
        "scoped_identifier" => {
            if let Some(x) = n.child_by_field_name("name") {
                out.push(txt(x, src).to_string());
            }
        }
        "use_as_clause" => {
            if let Some(x) = n.child_by_field_name("alias") {
                out.push(txt(x, src).to_string());
            }
        }
        "scoped_use_list" => {
            if let Some(l) = n.child_by_field_name("list") {
                use_names(l, src, out);
            }
        }
        "use_list" => {
            let mut cur = n.walk();
            for c in n.named_children(&mut cur) {
                use_names(c, src, out);
            }
        }
        _ => {}
    }
}
