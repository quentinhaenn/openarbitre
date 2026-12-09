//! Public items of a Rust file (ST-119): bare `pub`, `#[cfg(test)]` skipped.

use crate::PublicItem;
use tree_sitter::Node;

/// Items of the tree a `pub` makes public; none when the tree has a syntax error.
pub(super) fn public_items(root: Node, src: &str) -> Vec<PublicItem> {
    let mut out = Vec::new();
    if !root.has_error() {
        Walk { src }.items(root, "", &mut out);
    }
    out
}

struct Walk<'a> {
    src: &'a str,
}

fn is_pub(n: Node, src: &str) -> bool {
    let mut c = n.walk();
    n.children(&mut c)
        .any(|k| k.kind() == "visibility_modifier" && &src[k.byte_range()] == "pub")
}

impl Walk<'_> {
    fn items(&self, parent: Node, scope: &str, out: &mut Vec<PublicItem>) {
        let mut cfg_test = false;
        let mut c = parent.walk();
        for n in parent.children(&mut c) {
            match n.kind() {
                "attribute_item" => {
                    let attr = self.src[n.byte_range()]
                        .trim()
                        .strip_prefix("#[")
                        .and_then(|a| a.strip_suffix(']'))
                        .map(str::trim);
                    let inner = attr
                        .and_then(|a| a.strip_prefix("cfg("))
                        .and_then(|a| a.strip_suffix(')'));
                    cfg_test |= inner.is_some_and(super::parse::requires_test);
                }
                "line_comment" | "block_comment" => {}
                kind => {
                    let skip = std::mem::take(&mut cfg_test);
                    if !skip {
                        self.item(kind, n, scope, out);
                    }
                }
            }
        }
    }

    fn item(&self, kind: &str, n: Node, scope: &str, out: &mut Vec<PublicItem>) {
        let name = n
            .child_by_field_name("name")
            .map(|x| self.src[x.byte_range()].to_string());
        let body = n.child_by_field_name("body");
        let join = |last: &str| {
            if scope.is_empty() {
                last.to_string()
            } else {
                format!("{scope}::{last}")
            }
        };
        match (kind, name) {
            ("use_declaration", _) => {
                if is_pub(n, self.src) {
                    let arg = n
                        .child_by_field_name("argument")
                        .map_or_else(String::new, |a| self.signature(a, usize::MAX));
                    let sig = self.signature(n, usize::MAX);
                    self.push(out, "use", join(&arg), sig, n);
                }
            }
            ("mod_item", Some(name)) => {
                let path = join(&name);
                if is_pub(n, self.src) {
                    let sig = self.signature(n, body.map_or(usize::MAX, |b| b.start_byte()));
                    self.push(out, "mod", path.clone(), sig, n);
                }
                if let Some(b) = body {
                    self.items(b, &path, out);
                }
            }
            ("trait_item", Some(name)) if is_pub(n, self.src) => {
                let path = join(&name);
                let sig = self.signature(n, body.map_or(usize::MAX, |b| b.start_byte()));
                self.push(out, "trait", path.clone(), sig, n);
                if let Some(b) = body {
                    self.members(b, &path, false, out);
                }
            }
            ("impl_item", _) if n.child_by_field_name("trait").is_none() => {
                if let (Some(b), Some(ty)) = (body, n.child_by_field_name("type")) {
                    let ty = self.signature(ty, usize::MAX);
                    self.members(b, &join(&ty), true, out);
                }
            }
            (
                "function_item" | "struct_item" | "enum_item" | "union_item" | "type_item"
                | "const_item" | "static_item",
                Some(name),
            ) if is_pub(n, self.src) => {
                let stop = body
                    .filter(|_| kind == "function_item")
                    .map_or(usize::MAX, |b| b.start_byte());
                let label = match kind {
                    "function_item" => "fn",
                    "struct_item" => "struct",
                    "enum_item" => "enum",
                    "union_item" => "union",
                    "type_item" => "type",
                    "const_item" => "const",
                    _ => "static",
                };
                self.push(out, label, join(&name), self.signature(n, stop), n);
            }
            _ => {}
        }
    }

    /// Members of an inherent impl (need their own `pub`) or of a public trait (public by it).
    fn members(&self, body: Node, owner: &str, need_pub: bool, out: &mut Vec<PublicItem>) {
        let mut c = body.walk();
        for m in body.children(&mut c) {
            let label = match m.kind() {
                "function_item" | "function_signature_item" => "fn",
                "const_item" => "const",
                "associated_type" => "type",
                _ => continue,
            };
            let Some(name) = m.child_by_field_name("name") else {
                continue;
            };
            if need_pub && !is_pub(m, self.src) {
                continue;
            }
            let stop = m
                .child_by_field_name("body")
                .map_or(usize::MAX, |b| b.start_byte());
            let path = format!("{owner}::{}", &self.src[name.byte_range()]);
            self.push(out, label, path, self.signature(m, stop), m);
        }
    }

    fn push(
        &self,
        out: &mut Vec<PublicItem>,
        kind: &str,
        path: String,
        signature: String,
        n: Node,
    ) {
        out.push(PublicItem {
            kind: kind.to_string(),
            path,
            signature,
            line: u32::try_from(n.start_position().row + 1).unwrap_or(u32::MAX),
        });
    }

    /// The item's tokens before byte `stop`, comments dropped, one space between tokens.
    fn signature(&self, n: Node, stop: usize) -> String {
        let mut toks: Vec<&str> = Vec::new();
        self.tokens(n, stop, &mut toks);
        toks.join(" ")
    }

    fn tokens<'s>(&'s self, n: Node, stop: usize, out: &mut Vec<&'s str>) {
        if n.start_byte() >= stop || matches!(n.kind(), "line_comment" | "block_comment") {
            return;
        }
        if n.child_count() == 0 {
            out.push(&self.src[n.byte_range()]);
        } else {
            let mut c = n.walk();
            for k in n.children(&mut c) {
                self.tokens(k, stop, out);
            }
        }
    }
}
