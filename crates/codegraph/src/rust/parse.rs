//! tree-sitter walk: modules, `use` trees, code paths, macro bodies, errors (RG-ST22-4.2).

use tree_sitter::{Node, Parser, Range, Tree};

pub use super::symbols::requires_test;

// ponytail: known limits: a macro is checked at its definition, not its use; #[path] modules; FFI; cross-file re-exports.
/// Item-position macro bodies are re-parsed down to this depth (plan P-10).
const MACRO_DEPTH: usize = 32;

/// A path written in the file, before resolution; `module` is relative to the file's module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRef {
    pub at: usize,
    pub module: Vec<String>,
    pub segs: Vec<String>,
    /// Written in code (not `use` / `extern crate`): only counts when it starts at a crate.
    pub code: bool,
}

/// A call before resolution; `module` is relative to the file's module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawCall {
    pub at: usize,
    pub module: Vec<String>,
    pub segs: Vec<String>,
    /// `name!(…)`: a bare name may be a prelude macro.
    pub is_macro: bool,
}

/// A `use` leaf: `name` (alias or last segment) stands for `segs` in `module`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawUse {
    pub at: usize,
    pub module: Vec<String>,
    pub name: String,
    pub segs: Vec<String>,
}

/// A type leaf of the declared type of binding `name`, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawTyped {
    pub at: usize,
    pub module: Vec<String>,
    pub name: String,
    pub segs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileFacts {
    pub refs: Vec<RawRef>,
    pub calls: Vec<RawCall>,
    pub uses: Vec<RawUse>,
    pub typed: Vec<RawTyped>,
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

pub(crate) fn first_error(tree: &Tree) -> Option<(usize, String)> {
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

/// How a `use` leaf binds its name.
enum Bind {
    Name,
    Alias(String),
    Glob,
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
        self.call_or_binding(n, module);
        match n.kind() {
            "use_declaration" => {
                if let Some(arg) = n.child_by_field_name("argument") {
                    self.use_leaves(arg, &mut Vec::new(), arg.start_byte(), module, &Bind::Name);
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
            "visibility_modifier" => Action::Skip,
            "macro_invocation" if is_item_position(n) => {
                self.item_macro(n, module, macro_depth);
                Action::Skip
            }
            "token_tree" => {
                if n.parent().is_some_and(|p| {
                    matches!(p.kind(), "macro_invocation" | "macro_rule" | "attribute")
                }) {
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

    /// Records the call, or the typed binding, that `n` is (ST-23); nothing else.
    fn call_or_binding(&mut self, n: Node, module: &[String]) {
        match n.kind() {
            "call_expression" => {
                let f = n.child_by_field_name("function").map(|f| match f.kind() {
                    "generic_function" => f.child_by_field_name("function").unwrap_or(f),
                    _ => f,
                });
                self.call(f, module, false);
            }
            "macro_invocation" => self.call(n.child_by_field_name("macro"), module, true),
            "field_declaration" | "const_item" | "static_item" => {
                self.typed(
                    n.child_by_field_name("name"),
                    n.child_by_field_name("type"),
                    module,
                );
            }
            "let_declaration" => {
                self.typed(
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("type"),
                    module,
                );
            }
            "parameter" if n.parent().is_some_and(|p| p.kind() == "parameters") => {
                self.typed(
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("type"),
                    module,
                );
            }
            "function_item" | "function_signature_item" => {
                self.typed(
                    n.child_by_field_name("name"),
                    n.child_by_field_name("return_type"),
                    module,
                );
            }
            _ => {}
        }
    }

    fn call(&mut self, path: Option<Node>, module: &[String], is_macro: bool) {
        if let Some(p) = path
            && let Some(segs) = segments(p, self.text)
        {
            self.facts.calls.push(RawCall {
                at: p.start_byte(),
                module: module.to_vec(),
                segs,
                is_macro,
            });
        }
    }

    /// One `RawTyped` per type leaf of `ty`, when `name` is a plain identifier.
    fn typed(&mut self, name: Option<Node>, ty: Option<Node>, module: &[String]) {
        let (Some(name), Some(ty)) = (name, ty) else {
            return;
        };
        if !matches!(name.kind(), "identifier" | "field_identifier") {
            return;
        }
        let name = text_of(name, self.text).to_string();
        let mut stack = vec![ty];
        while let Some(n) = stack.pop() {
            let segs = match n.kind() {
                "primitive_type" => Some(vec![text_of(n, self.text).to_string()]),
                "type_identifier" | "scoped_type_identifier" => segments(n, self.text),
                _ => None,
            };
            if let Some(segs) = segs {
                self.facts.typed.push(RawTyped {
                    at: n.start_byte(),
                    module: module.to_vec(),
                    name: name.clone(),
                    segs,
                });
            } else {
                let mut c = n.walk();
                stack.extend(n.named_children(&mut c));
            }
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
    fn use_leaves(
        &mut self,
        n: Node,
        prefix: &mut Vec<String>,
        at: usize,
        module: &[String],
        bind: &Bind,
    ) {
        match n.kind() {
            "use_as_clause" | "use_wildcard" => {
                let bind = match (n.kind(), n.child_by_field_name("alias")) {
                    ("use_wildcard", _) => Bind::Glob,
                    (_, Some(a)) => Bind::Alias(text_of(a, self.text).to_string()),
                    _ => Bind::Name,
                };
                if let Some(p) = n.child_by_field_name("path").or_else(|| n.named_child(0)) {
                    self.use_leaves(p, prefix, at, module, &bind);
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
                self.use_leaves(list, prefix, at, module, bind);
                prefix.truncate(keep);
            }
            "use_list" => {
                let mut c = n.walk();
                for item in n.named_children(&mut c) {
                    self.use_leaves(item, prefix, item.start_byte(), module, bind);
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
                let name = match bind {
                    Bind::Alias(a) => Some(a.clone()),
                    Bind::Name => segs.last().cloned(),
                    Bind::Glob => None,
                };
                if let Some(name) = name {
                    self.facts.uses.push(RawUse {
                        at,
                        module: module.to_vec(),
                        name,
                        segs: segs.clone(),
                    });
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
            let after_sep = i >= 2
                && toks[i - 1].2 == "::"
                && (word(toks[i - 2].0) || toks[i - 2].0 == "metavariable");
            let after_dollar = i > 0 && toks[i - 1].2 == "$";
            if !word(toks[i].0) || after_sep || after_dollar {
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
            let prev = i.checked_sub(1).map(|k| toks[k].2);
            let next = toks.get(j + 1).map(|t| t.2);
            if !matches!(prev, Some("." | "fn")) && matches!(next, Some("(" | "!")) {
                self.facts.calls.push(RawCall {
                    at: toks[i].1,
                    module: module.to_vec(),
                    segs: segs.clone(),
                    is_macro: next == Some("!"),
                });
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

    fn calls(src: &str) -> Vec<(usize, String, bool)> {
        let mut v: Vec<_> = parse_file(src)
            .calls
            .iter()
            .map(|c| (c.at, c.segs.join("::"), c.is_macro))
            .collect();
        v.sort();
        v
    }

    fn call(at: usize, p: &str, m: bool) -> (usize, String, bool) {
        (at, p.to_string(), m)
    }

    #[test]
    fn path_turbofish_and_bare_calls() {
        assert_eq!(
            calls("fn f() { std::process::exit(1); }"),
            [call(9, "std::process::exit", false)]
        );
        assert_eq!(
            calls("fn f() { std::mem::take::<u8>(&mut x); }"),
            [call(9, "std::mem::take", false)]
        );
        assert_eq!(calls("fn f() { exit(1); }"), [call(9, "exit", false)]);
    }

    #[test]
    fn macro_calls_and_method_calls() {
        assert_eq!(
            calls("fn f() { dbg!(x); std::dbg!(x); }"),
            [call(9, "dbg", true), call(18, "std::dbg", true)]
        );
        assert_eq!(calls("fn f() { x.exit(); }"), []);
    }

    #[test]
    fn calls_inside_macro_arguments() {
        assert_eq!(
            calls("fn f() { println!(\"{}\", std::process::exit(1)); }"),
            [
                call(9, "println", true),
                call(24, "std::process::exit", false)
            ]
        );
        assert_eq!(
            calls("fn f() { println!(\"{}\", exit(1)); }"),
            [call(9, "println", true), call(24, "exit", false)]
        );
        assert_eq!(
            calls("fn f() { println!(\"{}\", dbg!(1)); }"),
            [call(9, "println", true), call(24, "dbg", true)]
        );
        // A method call or a definition inside a macro argument is no call.
        assert_eq!(
            calls("fn f() { println!(\"{}\", x.exit()); }"),
            [call(9, "println", true)]
        );
        assert_eq!(calls("fn f() { m!(fn exit() {}); }"), [call(9, "m", true)]);
    }

    #[test]
    fn use_names_with_aliases_and_no_glob() {
        let f = parse_file("use std::process::{self, exit as quit}; use std::io::*;");
        let u: Vec<_> = f
            .uses
            .iter()
            .map(|u| (u.at, u.name.as_str(), u.segs.join("::")))
            .collect();
        assert_eq!(
            u,
            [
                (19, "process", "std::process".to_string()),
                (25, "quit", "std::process::exit".to_string()),
            ]
        );
    }

    fn typed(src: &str) -> Vec<(usize, String, String)> {
        let mut v: Vec<_> = parse_file(src)
            .typed
            .iter()
            .map(|t| (t.at, t.name.clone(), t.segs.join("::")))
            .collect();
        v.sort();
        v
    }

    fn ty(at: usize, name: &str, t: &str) -> (usize, String, String) {
        (at, name.to_string(), t.to_string())
    }

    #[test]
    fn typed_leaves_of_a_field() {
        assert_eq!(typed("struct I { amount: f64 }"), [ty(19, "amount", "f64")]);
        assert_eq!(
            typed("struct I { amount: Option<f64> }"),
            [ty(19, "amount", "Option"), ty(26, "amount", "f64")]
        );
        assert_eq!(
            typed("struct I { amount: std::primitive::f64 }"),
            [ty(19, "amount", "std::primitive::f64")]
        );
        assert_eq!(
            typed("enum E { V { amount: &f64 } }"),
            [ty(22, "amount", "f64")]
        );
    }

    #[test]
    fn typed_bindings_of_every_kind() {
        assert_eq!(
            typed("fn pay(amount: f64) -> f64 { let total: f64 = 1.0; total }"),
            [
                ty(15, "amount", "f64"),
                ty(23, "pay", "f64"),
                ty(40, "total", "f64")
            ]
        );
        assert_eq!(
            typed("const AMOUNT: f64 = 1.0; static P: f64 = 1.0;"),
            [ty(14, "AMOUNT", "f64"), ty(35, "P", "f64")]
        );
        assert_eq!(
            typed("trait T { fn amount(&self) -> f64; }"),
            [ty(30, "amount", "f64")]
        );
    }

    #[test]
    fn bindings_that_are_not_read() {
        for src in [
            "struct P(f64);",
            "fn f() { let c = |amount: f64| amount; }",
            "fn f((amount, b): (f64, f64)) {}",
            "fn f() { m!(let amount: f64 = 1.0;); }",
            "fn f() { let amount = 1.5; }",
        ] {
            assert_eq!(typed(src), [], "{src}");
        }
    }
}
