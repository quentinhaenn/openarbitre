//! The code-graph radius of a change, minus what the PR already changes (ST-118).

use std::collections::{BTreeMap, BTreeSet};

use anvil_codegraph::{FileIndex, Project};
use toml_edit::Document;

use crate::facts::Snapshot;
use crate::summary::{Caller, Radius};

/// `(crate name, directory prefix)` of every `[package]` manifest.
fn crates_of(s: &Snapshot) -> Vec<(String, String)> {
    s.paths
        .iter()
        .filter_map(|p| {
            let dir = p
                .strip_suffix("Cargo.toml")
                .filter(|d| d.is_empty() || d.ends_with('/'))?;
            let doc = Document::parse(s.read(p).ok()?).ok()?;
            let name = doc.as_table().get("package")?.get("name")?.as_str()?;
            Some((name.replace('-', "_"), dir.to_string()))
        })
        .collect()
}

type Texts = BTreeMap<String, String>;

/// Readable `.rs` files of `s` among `only` (all when `None`): texts and indexes.
fn index(
    s: &Snapshot,
    only: Option<&BTreeSet<&str>>,
    indexer: &dyn Fn(&str) -> FileIndex,
) -> (Texts, Vec<(String, FileIndex)>) {
    let mut texts = Texts::new();
    for p in s.paths.iter().filter(|p| p.ends_with(".rs")) {
        if only.is_none_or(|o| o.contains(p.as_str()))
            && let Ok(t) = s.read(p)
        {
            texts.insert(p.clone(), t);
        }
    }
    let files = texts.iter().map(|(p, t)| (p.clone(), indexer(t))).collect();
    (texts, files)
}

/// `None` when the head has no readable Rust file.
pub fn radius(
    head: &Snapshot,
    base: &Snapshot,
    changed: &[String],
    indexer: &dyn Fn(&str) -> FileIndex,
) -> Option<Radius> {
    let owned = crates_of(head);
    let crates: Vec<(&str, &str)> = owned
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    let touched: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let (head_texts, head_files) = index(head, None, indexer);
    if head_files.is_empty() {
        return None;
    }
    let (base_texts, base_files) = index(base, Some(&touched), indexer);
    let (hp, bp) = (
        Project::build(head_files, &crates),
        Project::build(base_files, &crates),
    );
    let text = |texts: &Texts, file: &str, span: &anvil_codegraph::Span| {
        texts
            .get(file)
            .and_then(|t| t.get(span.start_byte..span.end_byte))
            .map(str::to_string)
    };
    let ids = hp.ids();
    let changed_ids: Vec<&str> = ids
        .iter()
        .filter_map(|id| {
            let (file, node) = hp.node_of(id)?;
            if !touched.contains(file) {
                return None;
            }
            let now = text(&head_texts, file, &node.span);
            let before = bp
                .node_of(id)
                .and_then(|(f, n)| text(&base_texts, f, &n.span));
            (now != before).then_some(id.as_str())
        })
        .collect();
    let impact = hp.impact(&changed_ids);
    let untouched = |id: &str| hp.node_of(id).filter(|(f, _)| !touched.contains(f));
    let mut untouched_callers: Vec<Caller> = impact
        .symbols
        .iter()
        .filter_map(|id| {
            let (file, node) = untouched(id)?;
            (!node.is_test).then(|| Caller {
                symbol: id.clone(),
                file: file.to_string(),
            })
        })
        .collect();
    untouched_callers.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    let mut tests: Vec<String> = impact
        .tests
        .into_iter()
        .filter(|id| untouched(id).is_some())
        .collect();
    tests.sort();
    Some(Radius {
        untouched_callers,
        tests,
    })
}

/// A symbol and where it sits (1-based lines, end inclusive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub symbol: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
}

/// One changed head symbol with its own untouched non-test callers and impacted tests (RG-35).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolImpact {
    pub site: Site,
    /// Lines of the same symbol at the base, when it exists there.
    pub base_lines: Option<(usize, usize)>,
    pub callers: Vec<Site>,
    pub tests: Vec<Site>,
}

/// `radius`, one entry per changed symbol (sorted by symbol id) instead of the union; empty when no Rust file is readable.
pub fn per_symbol(
    head: &Snapshot,
    base: &Snapshot,
    changed: &[String],
    _indexer: &dyn Fn(&str) -> FileIndex,
) -> Vec<SymbolImpact> {
    unimplemented!("ST-206 T-12 {} {} {}", head.paths.len(), base.paths.len(), changed.len());
}
