//! tree-sitter walk: modules, `use` trees, code paths, macro bodies, errors (RG-ST22-4.2).

use tree_sitter::{Node, Parser, Range, Tree};

/// Item-position macro bodies are re-parsed down to this depth (plan P-10).
const MACRO_DEPTH: usize = 32;

/// A path written in the file, before resolution; `module` is relative to the file's module.
#[derive(Debug, PartialEq, Eq)]
pub struct RawRef {
    pub at: usize,
    pub module: Vec<String>,
    pub segs: Vec<String>,
    /// Written in code (not `use` / `extern crate`): only counts when it starts at a crate.
    pub code: bool,
}

#[derive(Debug, Default)]
pub struct FileFacts {
    pub refs: Vec<RawRef>,
    /// Inline modules, relative to the file's module.
    pub inline: Vec<Vec<String>>,
    /// First syntax error outside macro bodies: (byte offset, detail).
    pub error: Option<(usize, String)>,
}

pub fn parse_file(text: &str) -> FileFacts {
    let mut parser = Parser::new();
    let lang = tree_sitter_rust::LANGUAGE.into();
    if parser.set_language(&lang).is_err() {
        return FileFacts {
            error: Some((0, "the reader could not start".into())),
            ..FileFacts::default()
        };
    }
    let Some(tree) = parser.parse(text, None) else {
        return FileFacts {
            error: Some((
                0,
                "the reader could not parse this part (unexpected syntax)".into(),
            )),
            ..FileFacts::default()
        };
    };
    let mut w = Walker {
        text,
        parser,
        facts: FileFacts::default(),
    };
    w.walk(&tree, &[], 0);
    w.facts.error = first_error(&tree);
    w.facts
}

fn first_error(tree: &Tree) -> Option<(usize, String)> {
    let root = tree.root_node();
    if !root.has_error() {
        return None;
    }
    let mut best: Option<(usize, String)> = None;
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "token_tree" || !n.has_error() {
            continue;
        }
        if n.is_error() || n.is_missing() {
            let detail = if n.is_missing() {
                format!("missing \"{}\"", n.kind())
            } else {
                "unexpected syntax".to_string()
            };
            if best.as_ref().is_none_or(|b| n.start_byte() < b.0) {
                best = Some((
                    n.start_byte(),
                    format!("the reader could not parse this part ({detail})"),
                ));
            }
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c));
    }
    best
}

enum Action {
    Skip,
    Descend,
    EnterMod(String),
}

struct Walker<'t> {
    text: &'t str,
    parser: Parser,
    facts: FileFacts,
}

fn text_of<'a>(n: Node, src: &'a str) -> &'a str {
    &src[n.start_byte()..n.end_byte()]
}

/// Path segments of a name node; `""` first for a leading `::`. `None`: not a plain path.
fn segments(n: Node, src: &str) -> Option<Vec<String>> {
    match n.kind() {
        "identifier" | "type_identifier" | "crate" | "self" | "super" | "metavariable" => {
            Some(vec![text_of(n, src).to_string()])
        }
        "scoped_identifier" | "scoped_type_identifier" => {
            let mut out = match n.child_by_field_name("path") {
                Some(p) => segments(p, src)?,
                None if text_of(n, src).starts_with("::") => vec![String::new()],
                None => Vec::new(),
            };
            out.extend(segments(n.child_by_field_name("name")?, src)?);
            Some(out)
        }
        "generic_type" | "generic_type_with_turbofish" => {
            segments(n.child_by_field_name("type")?, src)
        }
        _ => None,
    }
}

impl Walker<'_> {
    fn walk(&mut self, tree: &Tree, base: &[String], macro_depth: usize) {
        let mut cur = tree.walk();
        let mut mods: Vec<(usize, String)> = Vec::new();
        let mut depth = 0usize;
        loop {
            while mods.last().is_some_and(|m| m.0 >= depth) {
                mods.pop();
            }
            let module: Vec<String> = base
                .iter()
                .cloned()
                .chain(mods.iter().map(|m| m.1.clone()))
                .collect();
            match self.visit(cur.node(), &module, macro_depth) {
                Action::EnterMod(name) => {
                    mods.push((depth, name));
                    if cur.goto_first_child() {
                        depth += 1;
                        continue;
                    }
                }
                Action::Descend if cur.goto_first_child() => {
                    depth += 1;
                    continue;
                }
                _ => {}
            }
            loop {
                if cur.goto_next_sibling() {
                    break;
                }
                if !cur.goto_parent() {
                    return;
                }
                depth -= 1;
            }
        }
    }

    fn visit(&mut self, n: Node, module: &[String], macro_depth: usize) -> Action {
        match n.kind() {
            "use_declaration" => {
                if let Some(arg) = n.child_by_field_name("argument") {
                    self.use_leaves(arg, &mut Vec::new(), arg.start_byte(), module);
                }
                Action::Skip
            }
            "extern_crate_declaration" => {
                if let Some(name) = n.child_by_field_name("name") {
                    self.push(
                        name.start_byte(),
                        module,
                        vec![text_of(name, self.text).to_string()],
                        false,
                    );
                }
                Action::Skip
            }
            "mod_item" => match (n.child_by_field_name("body"), n.child_by_field_name("name")) {
                (Some(_), Some(name)) => {
                    let name = text_of(name, self.text).to_string();
                    let mut path = module.to_vec();
                    path.push(name.clone());
                    self.facts.inline.push(path);
                    Action::EnterMod(name)
                }
                _ => Action::Skip,
            },
            "macro_definition" | "visibility_modifier" => Action::Skip,
            "macro_invocation" if is_item_position(n) => {
                self.item_macro(n, module, macro_depth);
                Action::Skip
            }
            "token_tree" => {
                if n.parent()
                    .is_some_and(|p| matches!(p.kind(), "macro_invocation" | "attribute"))
                {
                    self.scan_tokens(n, module);
                }
                Action::Skip
            }
            "scoped_identifier" | "scoped_type_identifier" => {
                if n.parent().is_some_and(|p| !p.kind().starts_with("scoped_"))
                    && let Some(segs) = segments(n, self.text)
                {
                    self.push(n.start_byte(), module, segs, true);
                }
                Action::Descend
            }
            _ => Action::Descend,
        }
    }

    fn push(&mut self, at: usize, module: &[String], segs: Vec<String>, code: bool) {
        self.facts.refs.push(RawRef {
            at,
            module: module.to_vec(),
            segs,
            code,
        });
    }

    /// One reference per leaf; a group member's location is the member's first character.
    fn use_leaves(&mut self, n: Node, prefix: &mut Vec<String>, at: usize, module: &[String]) {
        match n.kind() {
            "use_as_clause" | "use_wildcard" => {
                if let Some(p) = n.child_by_field_name("path").or_else(|| n.named_child(0)) {
                    self.use_leaves(p, prefix, at, module);
                }
            }
            "scoped_use_list" => {
                let Some(path) = n
                    .child_by_field_name("path")
                    .map_or(Some(Vec::new()), |p| segments(p, self.text))
                else {
                    return;
                };
                let Some(list) = n.child_by_field_name("list") else {
                    return;
                };
                let keep = prefix.len();
                prefix.extend(path);
                self.use_leaves(list, prefix, at, module);
                prefix.truncate(keep);
            }
            "use_list" => {
                let mut c = n.walk();
                for item in n.named_children(&mut c) {
                    self.use_leaves(item, prefix, item.start_byte(), module);
                }
            }
            _ => {
                let Some(mut segs) = segments(n, self.text) else {
                    return;
                };
                segs.splice(0..0, prefix.iter().cloned());
                if segs.len() > 1 && segs.last().is_some_and(|s| s == "self") {
                    segs.pop();
                }
                self.push(at, module, segs, false);
            }
        }
    }

    /// Re-parses the body as items, in place; skipped when it does not parse (D-14).
    fn item_macro(&mut self, n: Node, module: &[String], macro_depth: usize) {
        let mut c = n.walk();
        let Some(tt) = n.children(&mut c).find(|k| k.kind() == "token_tree") else {
            return;
        };
        let (Some(open), Some(close)) = (tt.child(0), tt.child(tt.child_count().saturating_sub(1)))
        else {
            return;
        };
        if macro_depth >= MACRO_DEPTH
            || close.start_byte() < open.end_byte()
            || tt.child_count() < 2
        {
            return;
        }
        let range = Range {
            start_byte: open.end_byte(),
            end_byte: close.start_byte(),
            start_point: open.end_position(),
            end_point: close.start_position(),
        };
        if self.parser.set_included_ranges(&[range]).is_err() {
            return;
        }
        let tree = self.parser.parse(self.text, None);
        let _ = self.parser.set_included_ranges(&[]);
        if let Some(tree) = tree.filter(|t| !t.root_node().has_error()) {
            self.walk(&tree, module, macro_depth + 1);
        }
    }

    /// `ident :: ident …` runs in a macro or attribute argument; strings stay strings.
    fn scan_tokens(&mut self, tt: Node, module: &[String]) {
        let mut toks: Vec<(&str, usize, &str)> = Vec::new();
        let mut stack = vec![tt];
        while let Some(n) = stack.pop() {
            if matches!(
                n.kind(),
                "string_literal" | "raw_string_literal" | "char_literal"
            ) {
                toks.push(("lit", n.start_byte(), ""));
            } else if n.child_count() == 0 {
                toks.push((n.kind(), n.start_byte(), text_of(n, self.text)));
            } else {
                let mut c = n.walk();
                let kids: Vec<Node> = n.children(&mut c).collect();
                stack.extend(kids.into_iter().rev());
            }
        }
        let word = |k: &str| {
            matches!(
                k,
                "identifier" | "crate" | "self" | "super" | "primitive_type"
            )
        };
        let mut i = 0;
        while i < toks.len() {
            let after_sep = i > 0 && toks[i - 1].2 == "::";
            if !word(toks[i].0) || after_sep {
                i += 1;
                continue;
            }
            let mut segs = vec![toks[i].2.to_string()];
            let mut j = i;
            while toks.get(j + 1).is_some_and(|t| t.2 == "::")
                && toks.get(j + 2).is_some_and(|t| word(t.0))
            {
                segs.push(toks[j + 2].2.to_string());
                j += 2;
            }
            if segs.len() > 1 {
                self.push(toks[i].1, module, segs, true);
            }
            i = j + 1;
        }
    }
}

/// Macro invocation directly in a module body (items), not in an expression or statement.
fn is_item_position(n: Node) -> bool {
    n.parent()
        .is_some_and(|p| matches!(p.kind(), "source_file" | "declaration_list"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segs(src: &str) -> Vec<String> {
        parse_file(src)
            .refs
            .iter()
            .map(|r| r.segs.join("::"))
            .collect()
    }

    #[test]
    fn use_trees() {
        assert_eq!(
            segs("use std::{fmt, collections::{HashMap, self as c}};"),
            ["std::fmt", "std::collections::HashMap", "std::collections"]
        );
        assert_eq!(segs("use std::io::*;"), ["std::io"]);
        assert_eq!(segs("use std::fmt as f;"), ["std::fmt"]);
        assert_eq!(segs("pub use crate::a::B;"), ["crate::a::B"]);
        assert_eq!(segs("extern crate std;"), ["std"]);
        assert_eq!(segs("use super::money::Money;"), ["super::money::Money"]);
        assert_eq!(segs("use ::std::fmt;"), ["::std::fmt"]);
    }
}
