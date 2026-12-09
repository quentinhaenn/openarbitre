//! Structure facts of the Rust reader: dependencies, public items, file modules (ST-26 RG-ST26-3 to 5).

use std::collections::{BTreeMap, BTreeSet};

use arbitre_codegraph::FileIndex;
use toml_edit::{Document, Item, Table, TableLike};

use super::{cargo, qname};
use crate::extract::paths::{canon_item, canon_table, file_name, is_manifest};
use crate::facts::{Dependency, Location, Manifest, Module, PublicItem, Snapshot, Structure};

const DEP_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

pub fn structure(
    snapshot: &Snapshot,
    index: &dyn Fn(&str) -> FileIndex,
    files: &[String],
) -> Structure {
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
                public_items(
                    index,
                    (path, &name.to_string()),
                    &text,
                    &mut out.public_items,
                );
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

/// The public items codegraph found in `text`, as diff facts of `file` in `module`.
fn public_items(
    index: &dyn Fn(&str) -> FileIndex,
    (file, module): (&str, &str),
    text: &str,
    out: &mut Vec<PublicItem>,
) {
    out.extend(index(text).public.into_iter().map(|p| PublicItem {
        file: file.to_string(),
        module: module.to_string(),
        kind: KINDS.into_iter().find(|k| *k == p.kind).unwrap_or("item"),
        path: p.path,
        signature: p.signature,
        line: p.line,
    }));
}

const KINDS: [&str; 10] = [
    "use", "mod", "trait", "fn", "struct", "enum", "union", "type", "const", "static",
];
