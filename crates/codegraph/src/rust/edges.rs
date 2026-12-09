//! Edges (T-3): raw edges of one file, `use` aliases resolved, nothing else (AC-3).

use super::parse::FileFacts;
use crate::{CodeEdge, EdgeKind, Kind, SymbolNode};
use std::collections::HashMap;
use tree_sitter::Node;

const PRIMITIVES: [&str; 17] = [
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
    "i128", "isize", "f32", "f64",
];

pub(super) fn extract(
    root: Node,
    src: &str,
    symbols: &[SymbolNode],
    facts: &FileFacts,
) -> Vec<CodeEdge> {
    // ponytail: aliases keyed by name only (module ignored); per-module scopes if collisions appear.
    let aliases: HashMap<&str, &[String]> = facts
        .uses
        .iter()
        .map(|u| (u.name.as_str(), u.segs.as_slice()))
        .collect();
    let resolve = |segs: &[String]| -> String {
        match segs.first().and_then(|f| aliases.get(f.as_str())) {
            Some(full) => full.iter().chain(&segs[1..]).cloned().collect::<Vec<_>>(),
            None => segs.to_vec(),
        }
        .join("::")
    };
    // Innermost symbol whose span holds `at`; "" = file level.
    let owner = |at: usize| -> &str {
        symbols
            .iter()
            .filter(|s| s.kind != Kind::Module && s.span.start_byte <= at && at < s.span.end_byte)
            .min_by_key(|s| s.span.end_byte - s.span.start_byte)
            .map_or("", |s| s.symbol_id.as_str())
    };
    let mut out: Vec<CodeEdge> = Vec::new();
    // ponytail: linear dedup, quadratic on huge files; a set if profiling says so.
    let mut push = |from: &str, to: String, kind| {
        let e = CodeEdge {
            from: from.to_string(),
            to,
            kind,
        };
        if !out.contains(&e) {
            out.push(e);
        }
    };

    let mut method_calls: Vec<(usize, String)> = Vec::new();
    for r in facts.refs.iter().filter(|r| !r.code) {
        push("", r.segs.join("::"), EdgeKind::Imports);
    }
    for c in &facts.calls {
        let from = owner(c.at);
        let to = resolve(&c.segs);
        if symbols.iter().any(|s| s.symbol_id == from && s.is_test) {
            push(&to, from.to_string(), EdgeKind::TestedBy);
        }
        push(from, to, EdgeKind::Calls);
    }
    // Method calls: `.name/arity`, receiver excluded (macro bodies stay out; ponytail: parse them to include).
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
        let Some(f) = (n.kind() == "call_expression")
            .then(|| n.child_by_field_name("function"))
            .flatten()
        else {
            continue;
        };
        let f = if f.kind() == "generic_function" {
            f.child_by_field_name("function").unwrap_or(f)
        } else {
            f
        };
        let (Some(name), Some(args)) = (
            (f.kind() == "field_expression")
                .then(|| f.child_by_field_name("field"))
                .flatten(),
            n.child_by_field_name("arguments"),
        ) else {
            continue;
        };
        let to = format!(".{}/{}", &src[name.byte_range()], args.named_child_count());
        method_calls.push((n.start_byte(), to));
    }
    method_calls.sort();
    for (at, to) in method_calls {
        push(owner(at), to, EdgeKind::Calls);
    }
    for t in &facts.typed {
        if t.segs.len() == 1 && PRIMITIVES.contains(&t.segs[0].as_str()) {
            continue;
        }
        push(owner(t.at), resolve(&t.segs), EdgeKind::UsesType);
    }
    for s in symbols.iter().filter(|s| s.kind == Kind::Impl) {
        let Some(n) = root
            .descendant_for_byte_range(s.span.start_byte, s.span.end_byte)
            .filter(|n| n.kind() == "impl_item")
        else {
            continue;
        };
        for (field, kind) in [
            ("trait", EdgeKind::Implements),
            ("type", EdgeKind::UsesType),
        ] {
            if let Some(p) = n.child_by_field_name(field).and_then(|t| type_path(t, src)) {
                push(&s.symbol_id, resolve(&p), kind);
            }
        }
    }
    out
}

/// Path of a plain or generic type, generics dropped; `None` for `&T`, tuples, etc.
fn type_path(t: Node, src: &str) -> Option<Vec<String>> {
    match t.kind() {
        "generic_type" => type_path(t.child_by_field_name("type")?, src),
        "type_identifier" | "scoped_type_identifier" => Some(
            src[t.byte_range()]
                .split("::")
                .map(str::to_string)
                .collect(),
        ),
        _ => None,
    }
}
