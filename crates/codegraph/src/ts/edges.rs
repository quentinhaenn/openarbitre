use crate::{CodeEdge, EdgeKind, SymbolNode};
use std::collections::HashMap;
use tree_sitter::Node;

/// Imports, calls and type uses. Exact: import aliases, namespace-qualified calls. Heuristic: `.name/arity`.
pub(super) fn extract(
    root: Node,
    src: &str,
    symbols: &[SymbolNode],
    test_file: bool,
) -> Vec<CodeEdge> {
    let text = |n: Node| &src[n.byte_range()];
    let mut out: Vec<CodeEdge> = Vec::new();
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
    // local name -> `<module>::<name>`; namespace local name -> `<module>`.
    let (mut named, mut spaces): (HashMap<&str, String>, HashMap<&str, &str>) =
        (HashMap::new(), HashMap::new());
    let mut c = root.walk();
    for imp in root
        .named_children(&mut c)
        .filter(|n| n.kind() == "import_statement")
    {
        let Some(module) = imp
            .child_by_field_name("source")
            .map(|s| text(s).trim_matches(['\'', '"']))
        else {
            continue;
        };
        let mut k = imp.walk();
        let Some(clause) = imp
            .named_children(&mut k)
            .find(|n| n.kind() == "import_clause")
        else {
            continue;
        };
        let mut k = clause.walk();
        for part in clause.named_children(&mut k) {
            match part.kind() {
                "identifier" => {
                    named.insert(text(part), format!("{module}::default"));
                    push("", format!("{module}::default"), EdgeKind::Imports);
                }
                "namespace_import" => {
                    if let Some(id) = part.named_child(0) {
                        spaces.insert(text(id), module);
                    }
                    push("", format!("{module}::*"), EdgeKind::Imports);
                }
                "named_imports" => {
                    let mut s = part.walk();
                    for spec in part.named_children(&mut s) {
                        let Some(name) = spec.child_by_field_name("name") else {
                            continue;
                        };
                        let local = spec.child_by_field_name("alias").unwrap_or(name);
                        let to = format!("{module}::{}", text(name));
                        named.insert(text(local), to.clone());
                        push("", to, EdgeKind::Imports);
                    }
                }
                _ => {}
            }
        }
    }
    let resolve = |name: &str| named.get(name).cloned().unwrap_or_else(|| name.to_string());
    // (symbol_id, is_test) of the innermost symbol around `at`; ("", false) at file level.
    let owner = |at: usize| -> (&str, bool) {
        symbols
            .iter()
            .filter(|s| s.span.start_byte <= at && at < s.span.end_byte)
            .min_by_key(|s| s.span.end_byte - s.span.start_byte)
            .map_or(("", false), |s| (s.symbol_id.as_str(), s.is_test))
    };

    let mut stack = vec![root];
    let mut nodes = Vec::new();
    while let Some(n) = stack.pop() {
        nodes.push(n);
        if n.kind() == "nested_type_identifier" {
            continue;
        }
        let mut c = n.walk();
        stack.extend(n.named_children(&mut c));
    }
    nodes.sort_by_key(|n| n.start_byte());
    for n in nodes {
        let (from, from_test) = owner(n.start_byte());
        match n.kind() {
            "call_expression" => {
                let (Some(f), Some(args)) = (
                    n.child_by_field_name("function"),
                    n.child_by_field_name("arguments"),
                ) else {
                    continue;
                };
                let to = match f.kind() {
                    "identifier" => resolve(text(f)),
                    "member_expression" => {
                        let (Some(obj), Some(prop)) = (
                            f.child_by_field_name("object"),
                            f.child_by_field_name("property"),
                        ) else {
                            continue;
                        };
                        match spaces.get(text(obj)) {
                            Some(m) if obj.kind() == "identifier" => format!("{m}::{}", text(prop)),
                            _ => format!(".{}/{}", text(prop), args.named_child_count()),
                        }
                    }
                    _ => continue,
                };
                if test_file && matches!(to.as_str(), "test" | "it" | "describe") {
                    continue;
                }
                // A method pseudo target (`.name/arity`, no `::`) is never "tested by".
                if from_test && (!to.starts_with('.') || to.contains("::")) {
                    push(&to, from.to_string(), EdgeKind::TestedBy);
                }
                push(from, to, EdgeKind::Calls);
            }
            "type_identifier"
                if !n.parent().is_some_and(|p| {
                    matches!(
                        p.kind(),
                        "interface_declaration" | "type_alias_declaration" | "type_parameter"
                    )
                }) =>
            {
                push(from, resolve(text(n)), EdgeKind::UsesType);
            }
            "nested_type_identifier" => {
                let (Some(m), Some(t)) = (
                    n.child_by_field_name("module"),
                    n.child_by_field_name("name"),
                ) else {
                    continue;
                };
                let to = match spaces.get(text(m)) {
                    Some(module) => format!("{module}::{}", text(t)),
                    None => text(n).to_string(),
                };
                push(from, to, EdgeKind::UsesType);
            }
            _ => {}
        }
    }
    out
}
