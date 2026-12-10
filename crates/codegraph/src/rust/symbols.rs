//! Symbols (T-2): items of one file, structure only (AC-2, AC-4).

use crate::{Kind, Member, Span, SymbolNode, Vis};
use sha2::{Digest, Sha256};
use tree_sitter::Node;

pub(super) fn extract(root: Node, src: &str) -> Vec<SymbolNode> {
    let mut out = Vec::new();
    collect(root, src, &[], false, &mut out);
    out
}

fn text<'a>(n: Node, src: &'a str) -> &'a str {
    &src[n.byte_range()]
}

fn collect(parent: Node, src: &str, scope: &[String], in_test: bool, out: &mut Vec<SymbolNode>) {
    let mut c = parent.walk();
    for n in parent.named_children(&mut c) {
        let kind = match n.kind() {
            "mod_item" => Kind::Module,
            "struct_item" => Kind::Struct,
            "enum_item" => Kind::Enum,
            "trait_item" => Kind::Trait,
            "impl_item" => Kind::Impl,
            "function_item" | "function_signature_item" => Kind::Fn,
            "const_item" => Kind::Const,
            "type_item" => Kind::Type,
            "macro_definition" => Kind::Macro,
            _ => continue,
        };
        let owner = if kind == Kind::Impl {
            n.child_by_field_name("type").map(|t| type_name(t, src))
        } else {
            n.child_by_field_name("name")
                .map(|t| text(t, src).to_string())
        };
        let Some(owner) = owner else { continue };
        let own = if kind == Kind::Impl {
            impl_header(n, src)
        } else {
            owner.clone()
        };
        let lead = lead(n, src);
        let is_test = in_test || lead.test || lead.cfg_test;
        let body = n.child_by_field_name("body");
        let head_end = match (kind, body) {
            (Kind::Module | Kind::Trait | Kind::Impl | Kind::Fn, Some(b)) => b.start_byte(),
            _ => n.end_byte(),
        };
        let mut path = scope.to_vec();
        path.push(own);
        out.push(SymbolNode {
            symbol_id: path.join("::"),
            path,
            kind,
            vis: vis(n, src),
            span: Span {
                start_byte: n.start_byte(),
                end_byte: n.end_byte(),
                start_line: n.start_position().row + 1,
                end_line: n.end_position().row + 1,
            },
            signature_skeleton: src[lead.start..head_end].trim_end().to_string(),
            body_hash: body_hash(body.filter(|_| n.kind() == "function_item"), src),
            is_test,
            tags: if is_test { lead.tags } else { Vec::new() },
            members: members(n, kind, src),
        });
        if let Some(b) = body
            && matches!(kind, Kind::Module | Kind::Trait | Kind::Impl)
        {
            let mut inner = scope.to_vec();
            if kind != Kind::Impl || !owner.is_empty() {
                inner.push(owner);
            }
            collect(b, src, &inner, is_test, out);
        }
    }
}

/// `impl [Trait for] Type`, whitespace collapsed.
fn impl_header(n: Node, src: &str) -> String {
    let ty = n.child_by_field_name("type").map_or("", |t| text(t, src));
    let head = match n.child_by_field_name("trait") {
        Some(t) => format!("impl {} for {ty}", text(t, src)),
        None => format!("impl {ty}"),
    };
    head.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The type an impl is about, without generic arguments.
fn type_name(t: Node, src: &str) -> String {
    let t = if t.kind() == "generic_type" {
        t.child_by_field_name("type").unwrap_or(t)
    } else {
        t
    };
    text(t, src).to_string()
}

fn vis(n: Node, src: &str) -> Vis {
    let mut c = n.walk();
    let v = n
        .children(&mut c)
        .find(|k| k.kind() == "visibility_modifier");
    match v.map(|v| text(v, src)) {
        Some("pub") => Vis::Pub,
        Some("pub(crate)") => Vis::PubCrate,
        _ => Vis::Priv,
    }
}

struct Lead {
    /// First byte of the doc comments and attributes above the item.
    start: usize,
    test: bool,
    cfg_test: bool,
    tags: Vec<String>,
}

/// Attributes and comments directly above `n` (no blank line between).
fn lead(n: Node, src: &str) -> Lead {
    let mut l = Lead {
        start: n.start_byte(),
        test: false,
        cfg_test: false,
        tags: Vec::new(),
    };
    let mut lines: Vec<Vec<String>> = Vec::new();
    let (mut below, mut prev) = (n, n.prev_sibling());
    while let Some(s) = prev {
        if s.end_position().row + 1 < below.start_position().row {
            break;
        }
        let t = text(s, src);
        match s.kind() {
            "attribute_item" => {
                l.start = s.start_byte();
                let a = t.trim_start_matches("#[").trim_end_matches(']').trim();
                let path = a.split(['(', '=', ' ']).next().unwrap_or("");
                l.test |= path == "test" || path.ends_with("::test");
                if let Some(e) = a.strip_prefix("cfg(").and_then(|r| r.strip_suffix(')')) {
                    l.cfg_test |= requires_test(e);
                }
            }
            "line_comment" | "block_comment" if t.starts_with("///") || t.starts_with("/**") => {
                l.start = s.start_byte();
            }
            "line_comment" => {
                if let Some(r) = t
                    .strip_prefix("//")
                    .and_then(|r| r.trim().strip_prefix("CTDD:"))
                {
                    lines.push(law_tags(r));
                }
            }
            "block_comment" => {}
            _ => break,
        }
        (below, prev) = (s, s.prev_sibling());
    }
    l.tags = lines.into_iter().rev().flatten().collect();
    l
}

const TAG_PREFIXES: [&str; 8] = [
    "RG-", "INV-", "REF-", "POL-", "TR-", "TMP-", "PROP-", "DEG-",
];

/// Law ids of the text after `CTDD:`, in the order written.
pub(crate) fn law_tags(r: &str) -> Vec<String> {
    r.split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|w| TAG_PREFIXES.iter().any(|p| w.starts_with(p)))
        .map(str::to_string)
        .collect()
}

/// Fields of a struct (with type text), variants of an enum.
fn members(n: Node, kind: Kind, src: &str) -> Vec<Member> {
    let item = match kind {
        Kind::Struct => "field_declaration",
        Kind::Enum => "enum_variant",
        _ => return Vec::new(),
    };
    let Some(body) = n.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut c = body.walk();
    body.named_children(&mut c)
        .filter(|f| f.kind() == item)
        .filter_map(|f| {
            let name = text(f.child_by_field_name("name")?, src).to_string();
            let ty = f
                .child_by_field_name("type")
                .filter(|_| kind == Kind::Struct)
                .map_or_else(String::new, |t| type_text(text(t, src)));
            Some(Member { name, ty })
        })
        .collect()
}

/// Whitespace collapsed, none around `<`, `>` and before `,`.
fn type_text(t: &str) -> String {
    let mut s = t.split_whitespace().collect::<Vec<_>>().join(" ");
    for (a, b) in [(" <", "<"), ("< ", "<"), (" >", ">"), (" ,", ",")] {
        s = s.replace(a, b);
    }
    s
}

/// True when the `cfg` predicate can only hold in a test build (`test`, `all(test, ..)`, `any(test, ..)` needs all).
pub fn requires_test(e: &str) -> bool {
    let e = e.trim();
    let args = |p: &str| {
        e.strip_prefix(p)
            .and_then(|r| r.strip_suffix(')'))
            .map(split_top)
    };
    if e == "test" {
        true
    } else if let Some(a) = args("all(") {
        a.iter().any(|x| requires_test(x))
    } else if let Some(a) = args("any(") {
        !a.is_empty() && a.iter().all(|x| requires_test(x))
    } else {
        false
    }
}

fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0usize, 0);
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(&s[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    if !s[from..].trim().is_empty() {
        out.push(&s[from..]);
    }
    out
}

/// SHA-256 hex of the body's leaf tokens, comments excluded, joined by one space.
pub(crate) fn body_hash(body: Option<Node>, src: &str) -> String {
    let mut toks = Vec::new();
    if let Some(b) = body {
        leaves(b, src, &mut toks);
    }
    Sha256::digest(toks.join(" ").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn leaves<'a>(n: Node, src: &'a str, out: &mut Vec<&'a str>) {
    if matches!(n.kind(), "line_comment" | "block_comment" | "comment") {
        return;
    }
    if n.child_count() == 0 {
        out.push(text(n, src));
        return;
    }
    let mut c = n.walk();
    for k in n.children(&mut c) {
        leaves(k, src, out);
    }
}
