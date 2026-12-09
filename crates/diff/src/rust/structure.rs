//! Structure facts of the Rust reader: dependencies, public items, file modules (ST-26 RG-ST26-3 to 5).

use std::collections::{BTreeMap, BTreeSet};

use toml_edit::{Document, Item, Table, TableLike};
use tree_sitter::{Node, Parser};

use super::{cargo, qname};
use crate::extract::paths::{canon_item, canon_table, file_name, is_manifest};
use crate::facts::{Dependency, Location, Manifest, Module, PublicItem, Snapshot, Structure};

const DEP_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

pub fn structure(snapshot: &Snapshot, files: &[String]) -> Structure {
    let have: BTreeSet<&str> = snapshot.paths.iter().map(String::as_str).collect();
    let wanted: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let mut out = Structure::default();
    for path in wanted
        .iter()
        .filter(|p| is_manifest(p) && have.contains(*p))
    {
        let (settings, deps) = match snapshot.read(path) {
            Ok(text) => manifest(path, &text).map_or((None, Vec::new()), |(s, d)| (Some(s), d)),
            Err(_) => (None, Vec::new()),
        };
        out.manifests.push(Manifest {
            path: (*path).to_string(),
            settings,
        });
        out.dependencies.extend(deps);
    }
    for krate in &cargo::layout(snapshot).crates {
        for (path, module) in &krate.files {
            let segments: Vec<String> = std::iter::once(krate.name.clone())
                .chain(module.iter().cloned())
                .collect();
            let name = qname(segments);
            out.modules.push(Module {
                name: name.clone(),
                file: path.clone(),
            });
            // ponytail: bare `pub` only, no reachability from the crate root, no trait impls; reachability if `public_api` precision shows it.
            if krate.lib
                && wanted.contains(path.as_str())
                && file_name(path) != "main.rs"
                && let Ok(text) = snapshot.read(path)
            {
                public_items(path, &name.to_string(), &text, &mut out.public_items);
            }
        }
    }
    out
}

/// Canonical settings and dependency facts; `None` when the manifest does not parse.
fn manifest(path: &str, text: &str) -> Option<(String, Vec<Dependency>)> {
    let doc = Document::parse(text).ok()?;
    let root = doc.as_table();
    let mut found: BTreeMap<String, (BTreeSet<String>, u32)> = BTreeMap::new();
    for (section, table) in dependency_sections(root) {
        for (name, item) in table.iter() {
            let line = table
                .get_key_value(name)
                .and_then(|(k, _)| k.span())
                .map_or(1, |s| Location::at(path, text, s.start).line);
            let e = found
                .entry(name.to_string())
                .or_insert((BTreeSet::new(), line));
            e.0.insert(format!("{section}={}", canon_item(item)));
            e.1 = e.1.min(line);
        }
    }
    let deps = found
        .into_iter()
        .map(|(name, (specs, line))| Dependency {
            manifest: path.to_string(),
            name,
            specs: specs.into_iter().collect(),
            line,
        })
        .collect();
    Some((settings(root), deps))
}

fn dependency_sections(root: &Table) -> Vec<(String, &dyn TableLike)> {
    let mut out: Vec<(String, &dyn TableLike)> = Vec::new();
    for k in DEP_TABLES {
        if let Some(t) = root.get(k).and_then(Item::as_table_like) {
            out.push((k.to_string(), t));
        }
    }
    if let Some(t) = root
        .get("workspace")
        .and_then(Item::as_table_like)
        .and_then(|w| w.get("dependencies"))
        .and_then(Item::as_table_like)
    {
        out.push(("workspace.dependencies".to_string(), t));
    }
    if let Some(targets) = root.get("target").and_then(Item::as_table_like) {
        for (cfg, item) in targets.iter() {
            for k in DEP_TABLES {
                if let Some(t) = item.get(k).and_then(Item::as_table_like) {
                    out.push((format!("target.{cfg}.{k}"), t));
                }
            }
        }
    }
    out
}

/// The manifest's tree without its dependency tables, canonical.
fn settings(root: &Table) -> String {
    let mut root = root.clone();
    for k in DEP_TABLES {
        root.remove(k);
    }
    if let Some(ws) = root.get_mut("workspace").and_then(Item::as_table_like_mut) {
        ws.remove("dependencies");
    }
    if let Some(targets) = root.get_mut("target").and_then(Item::as_table_like_mut) {
        for (_, t) in targets.iter_mut() {
            if let Some(t) = t.as_table_like_mut() {
                for k in DEP_TABLES {
                    t.remove(k);
                }
            }
        }
    }
    canon_table(&root)
}

/// Items of `text` that a `pub` makes public, `#[cfg(test)]` modules skipped; none when it does not parse.
fn public_items(file: &str, module: &str, text: &str, out: &mut Vec<PublicItem>) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .is_err()
    {
        return;
    }
    let Some(tree) = parser.parse(text, None) else {
        return;
    };
    if tree.root_node().has_error() {
        return;
    }
    let w = Walk {
        src: text,
        file,
        module,
    };
    w.items(tree.root_node(), "", out);
}

struct Walk<'a> {
    src: &'a str,
    file: &'a str,
    module: &'a str,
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
                    cfg_test |= inner.is_some_and(arbitre_codegraph::cfg_requires_test);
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
        kind: &'static str,
        path: String,
        signature: String,
        n: Node,
    ) {
        out.push(PublicItem {
            file: self.file.to_string(),
            module: self.module.to_string(),
            kind,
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
