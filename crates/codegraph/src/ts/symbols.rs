use crate::rust::symbols::body_hash;
use crate::{Kind, Span, SymbolNode, Vis};
use tree_sitter::Node;

pub(super) fn extract(root: Node, src: &str, tsx: bool, test_file: bool) -> Vec<SymbolNode> {
    let mut out = Vec::new();
    let mut c = root.walk();
    for n in root.named_children(&mut c) {
        let (decl, vis) = match (n.kind(), n.child_by_field_name("declaration")) {
            ("export_statement", Some(d)) => (d, Vis::Pub),
            _ => (n, Vis::Priv),
        };
        match decl.kind() {
            "function_declaration" => {
                let body = decl.child_by_field_name("body");
                push(&mut out, n, decl, src, vis, Kind::Fn, body, body);
            }
            "interface_declaration" => {
                push(&mut out, n, decl, src, vis, Kind::Interface, None, None)
            }
            "type_alias_declaration" => push(&mut out, n, decl, src, vis, Kind::Type, None, None),
            "lexical_declaration" => {
                let mut k = decl.walk();
                for d in decl.named_children(&mut k) {
                    let value = d.child_by_field_name("value");
                    let arrow = value.filter(|v| v.kind() == "arrow_function");
                    let body = arrow.and_then(|a| a.child_by_field_name("body"));
                    let kind = match arrow {
                        Some(a) if tsx && returns_jsx(a) => Kind::Component,
                        _ => Kind::Const,
                    };
                    push(&mut out, n, d, src, vis, kind, body, body.or(value));
                }
            }
            _ => {}
        }
    }
    if test_file {
        test_blocks(root, src, &mut out);
    }
    out.sort_by_key(|s| s.span.start_byte);
    out
}

/// Symbol of `item` (name from `named`); the skeleton stops at `head_end`'s start, else keeps the whole text.
#[allow(clippy::too_many_arguments)]
fn push(
    out: &mut Vec<SymbolNode>,
    item: Node,
    named: Node,
    src: &str,
    vis: Vis,
    kind: Kind,
    head_end: Option<Node>,
    hashed: Option<Node>,
) {
    let Some(name) = named.child_by_field_name("name") else {
        return;
    };
    let name = src[name.byte_range()].to_string();
    let skeleton = match head_end {
        Some(b) => &src[item.start_byte()..b.start_byte()],
        None => &src[item.byte_range()],
    };
    out.push(node(
        item,
        vec![name],
        kind,
        vis,
        skeleton.trim_end().trim_end_matches(';').trim_end(),
        body_hash(hashed, src),
        (false, Vec::new()),
    ));
}

fn node(
    n: Node,
    path: Vec<String>,
    kind: Kind,
    vis: Vis,
    skeleton: &str,
    body_hash: String,
    (is_test, tags): (bool, Vec<String>),
) -> SymbolNode {
    SymbolNode {
        symbol_id: path.join("::"),
        path,
        kind,
        vis,
        span: Span {
            start_byte: n.start_byte(),
            end_byte: n.end_byte(),
            start_line: n.start_position().row + 1,
            end_line: n.end_position().row + 1,
        },
        signature_skeleton: skeleton.to_string(),
        body_hash,
        is_test,
        tags,
        members: Vec::new(), // ST-132 T-1
    }
}

/// True when the arrow's body is JSX, directly, parenthesized, or returned from a block.
fn returns_jsx(arrow: Node) -> bool {
    fn jsx(n: Node) -> bool {
        match n.kind() {
            "jsx_element" | "jsx_self_closing_element" | "jsx_fragment" => true,
            "parenthesized_expression" => n.named_child(0).is_some_and(jsx),
            _ => false,
        }
    }
    let Some(body) = arrow.child_by_field_name("body") else {
        return false;
    };
    if body.kind() != "statement_block" {
        return jsx(body);
    }
    let mut c = body.walk();
    body.named_children(&mut c)
        .any(|s| s.kind() == "return_statement" && s.named_child(0).is_some_and(jsx))
}

/// `test('title', cb)` / `it(...)` anywhere (also inside `describe`) become `Fn` test symbols.
fn test_blocks(n: Node, src: &str, out: &mut Vec<SymbolNode>) {
    if n.kind() == "call_expression"
        && let Some(f) = n.child_by_field_name("function")
        && matches!(&src[f.byte_range()], "test" | "it")
        && let Some(args) = n.child_by_field_name("arguments")
        && let Some(title) = args.named_child(0).filter(|t| t.kind() == "string")
    {
        let title_text = src[title.byte_range()]
            .trim_matches(['\'', '"'])
            .to_string();
        let skeleton = format!("{}({})", &src[f.byte_range()], &src[title.byte_range()]);
        let stmt = n.parent().filter(|p| p.kind() == "expression_statement");
        let mut tags = tags_above(stmt.unwrap_or(n), src);
        tags.reverse();
        out.push(node(
            n,
            vec![title_text],
            Kind::Fn,
            Vis::Priv,
            &skeleton,
            body_hash(args.named_child(1), src),
            (true, tags),
        ));
        return;
    }
    let mut c = n.walk();
    for k in n.named_children(&mut c) {
        test_blocks(k, src, out);
    }
}

/// `RG-n` ids of the `// CTDD:` comments directly above `n` (nearest first).
fn tags_above(n: Node, src: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let (mut below, mut prev) = (n, n.prev_sibling());
    while let Some(s) = prev.filter(|s| s.kind() == "comment") {
        if s.end_position().row + 1 < below.start_position().row {
            break;
        }
        if let Some(r) = src[s.byte_range()]
            .strip_prefix("//")
            .and_then(|r| r.trim().strip_prefix("CTDD:"))
        {
            tags.extend(
                r.split(|c: char| !(c.is_alphanumeric() || c == '-'))
                    .filter(|w| w.starts_with("RG-"))
                    .map(str::to_string),
            );
        }
        (below, prev) = (s, s.prev_sibling());
    }
    tags
}
