//! Structural decisions of a change, read from facts of both snapshots (ST-26). Pure: no file, no process.

pub mod baseline;
pub mod paths;
pub mod risk;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use sha2::{Digest, Sha256};

use crate::facts::{Manifest, Reader, Snapshot, Structure};
use paths::{Class, Status};

/// Above this many changed files nothing is computed (A-4).
pub const MAX_CHANGED_FILES: usize = 1000;

/// Declaration order is the output order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Dependency,
    PublicApi,
    Module,
    Migration,
    Config,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dependency => "dependency",
            Self::PublicApi => "public_api",
            Self::Module => "module",
            Self::Migration => "migration",
            Self::Config => "config",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [
            Self::Dependency,
            Self::PublicApi,
            Self::Module,
            Self::Migration,
            Self::Config,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Structural,
}

/// Filled by the coverage rule; `extract` leaves `Uncovered`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    Respects,
    Violates,
    Uncovered,
}

impl Coverage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Respects => "respects",
            Self::Violates => "violates",
            Self::Uncovered => "uncovered",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Respects, Self::Violates, Self::Uncovered]
            .into_iter()
            .find(|c| c.as_str() == s)
    }
}

/// Filled by the risk rule; `extract` leaves `Unrated`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    High,
    Medium,
    Low,
    Unrated,
}

impl Risk {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Unrated => "unrated",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::High, Self::Medium, Self::Low, Self::Unrated]
            .into_iter()
            .find(|r| r.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// `<category>:<subject key>`: no line, no summary text; opaque to consumers.
    pub id: String,
    pub category: Category,
    pub summary: String,
    /// `1:` + hex SHA-256 of the decision's substance, line-free (ST-28 RG-ST28-1); never parsed.
    pub digest: String,
    pub origin: Origin,
    /// Distinct files of `locations`, sorted.
    pub files: Vec<String>,
    /// `(file, line)`.
    pub locations: Vec<(String, u32)>,
    pub coverage: Coverage,
    pub risk: Risk,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extracted {
    pub decisions: Vec<Decision>,
    /// `no structural decision in N changed files` exactly when `decisions` is empty.
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractError {
    ChangeTooLarge { files: usize, limit: usize },
}

impl fmt::Display for ExtractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::ChangeTooLarge { files, limit } = self;
        write!(f, "change too large ({files} changed files, limit {limit})")
    }
}

/// Versioned digest of a substance; a change to any substance bumps the prefix (ST-28 RG-ST28-1).
// ponytail: SHA-256 for identity, no collision handling; the prefix is the upgrade path.
fn digest(substance: &str) -> String {
    let hex: String = Sha256::digest(substance.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("1:{hex}")
}

fn decision(
    category: Category,
    subject: &str,
    summary: String,
    substance: &str,
    at: &[(&str, u32)],
) -> Decision {
    let locations: Vec<(String, u32)> = at.iter().map(|(f, l)| ((*f).to_string(), *l)).collect();
    let files: BTreeSet<&str> = at.iter().map(|(f, _)| *f).collect();
    Decision {
        id: format!("{}:{subject}", category.as_str()),
        category,
        summary,
        digest: digest(substance),
        origin: Origin::Structural,
        files: files.into_iter().map(str::to_string).collect(),
        locations,
        coverage: Coverage::Uncovered,
        risk: Risk::Unrated,
    }
}

/// Excluded paths dropped, sorted, deduplicated, limit checked.
fn prepare(changed: &[String]) -> Result<Vec<String>, ExtractError> {
    let mut paths: Vec<String> = changed
        .iter()
        .filter(|p| !paths::excluded(p))
        .cloned()
        .collect();
    paths.sort();
    paths.dedup();
    if paths.len() > MAX_CHANGED_FILES {
        return Err(ExtractError::ChangeTooLarge {
            files: paths.len(),
            limit: MAX_CHANGED_FILES,
        });
    }
    Ok(paths)
}

/// Category, then first file, then id; the note when nothing is decided.
fn finish(mut decisions: Vec<Decision>, changed: usize) -> Extracted {
    decisions
        .sort_by(|a, b| (a.category, &a.files[0], &a.id).cmp(&(b.category, &b.files[0], &b.id)));
    let note = decisions
        .is_empty()
        .then(|| format!("no structural decision in {changed} changed files"));
    Extracted { decisions, note }
}

fn path_set<'a>(s: &'a Snapshot<'_>) -> BTreeSet<&'a str> {
    s.paths.iter().map(String::as_str).collect()
}

pub fn extract(
    base: &Snapshot,
    head: &Snapshot,
    changed: &[String],
    readers: &[&dyn Reader],
) -> Result<Extracted, ExtractError> {
    let paths = prepare(changed)?;
    let (in_base, in_head) = (path_set(base), path_set(head));
    let status = |p: &str| paths::status(in_base.contains(p), in_head.contains(p));
    let mut out = Vec::new();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for r in readers {
        let (b, h) = (r.structure(base, &paths), r.structure(head, &paths));
        let (module_decisions, own_files) = modules(&b, &h);
        out.extend(module_decisions);
        out.extend(public_api(&b, &h, &own_files));
        out.extend(manifests(&b, &h, &own_files));
        taken.extend(
            b.manifests
                .iter()
                .chain(&h.manifests)
                .map(|m| m.path.clone()),
        );
        taken.extend(paths.iter().filter(|p| r.handles(p)).cloned());
    }
    for p in paths.iter().filter(|p| !taken.contains(*p)) {
        if let Some(d) = status(p).and_then(|s| by_path(p, s, base, head)) {
            out.push(d);
        }
    }
    Ok(finish(out, paths.len()))
}

/// Module name set difference; the sub-modules of a created or removed crate follow it.
fn modules(b: &Structure, h: &Structure) -> (Vec<Decision>, BTreeSet<String>) {
    let name = |m: &crate::facts::Module| m.name.to_string();
    let root = |m: &crate::facts::Module| {
        let mut q = m.name.clone();
        q.segments.truncate(1);
        q.to_string()
    };
    let (bm, hm): (BTreeMap<String, _>, BTreeMap<String, _>) = (
        b.modules.iter().map(|m| (name(m), m)).collect(),
        h.modules.iter().map(|m| (name(m), m)).collect(),
    );
    let mut out = Vec::new();
    let mut own = BTreeSet::new();
    for (verb, only, other) in [("creates", &hm, &bm), ("removes", &bm, &hm)] {
        for (n, m) in only.iter().filter(|(n, _)| !other.contains_key(*n)) {
            own.insert(m.file.clone());
            let own_root = root(m);
            let root_moves = only.contains_key(&own_root) && !other.contains_key(&own_root);
            if n != &own_root && root_moves {
                continue;
            }
            out.push(decision(
                Category::Module,
                n,
                format!("{verb} module {n}"),
                "",
                &[(&m.file, 1)],
            ));
        }
    }
    (out, own)
}

/// One decision per file whose public items were added, removed or changed.
fn public_api(b: &Structure, h: &Structure, own_files: &BTreeSet<String>) -> Vec<Decision> {
    let key = |i: &crate::facts::PublicItem| (i.module.clone(), i.kind, i.path.clone());
    let bm: BTreeMap<_, _> = b.public_items.iter().map(|i| (key(i), i)).collect();
    let hm: BTreeMap<_, _> = h.public_items.iter().map(|i| (key(i), i)).collect();
    // file -> (adds, removes, changes, first line); substance lines per file.
    let mut files: BTreeMap<String, [u32; 4]> = BTreeMap::new();
    let mut lines: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut note = |sign: char, i: &crate::facts::PublicItem, slot: usize| {
        if own_files.contains(&i.file) {
            return;
        }
        let e = files.entry(i.file.clone()).or_insert([0, 0, 0, u32::MAX]);
        e[slot] += 1;
        e[3] = e[3].min(i.line);
        lines
            .entry(i.file.clone())
            .or_default()
            .insert(format!("{sign} {} {}: {}", i.kind, i.path, i.signature));
    };
    for (k, hi) in &hm {
        match bm.get(k) {
            None => note('+', hi, 0),
            Some(bi) if bi.signature != hi.signature => note('~', hi, 2),
            Some(_) => {}
        }
    }
    for bi in bm
        .iter()
        .filter(|(k, _)| !hm.contains_key(*k))
        .map(|(_, i)| i)
    {
        note('-', bi, 1);
    }
    files
        .into_iter()
        .map(|(file, [a, r, c, line])| {
            let substance = lines[&file].iter().cloned().collect::<Vec<_>>().join("\n");
            decision(
                Category::PublicApi,
                &file,
                format!("changes the public API of {file}: adds {a}, removes {r}, changes {c}"),
                &substance,
                &[(&file, line)],
            )
        })
        .collect()
}

/// Dependency decisions of modified manifests; the residual `config`; added or deleted manifests.
fn manifests(b: &Structure, h: &Structure, own_files: &BTreeSet<String>) -> Vec<Decision> {
    let by_path = |s: &'_ Structure| -> BTreeMap<String, Manifest> {
        s.manifests
            .iter()
            .map(|m| (m.path.clone(), m.clone()))
            .collect()
    };
    let (bm, hm) = (by_path(b), by_path(h));
    let mut out = Vec::new();
    for (path, bman) in &bm {
        let Some(hman) = hm.get(path) else { continue };
        let settings_decision = || {
            let head_settings = hman.settings.as_deref().unwrap_or_default();
            decision(
                Category::Config,
                path,
                format!("changes build settings of {path}"),
                head_settings,
                &[(path, 1)],
            )
        };
        let (Some(bs), Some(hs)) = (&bman.settings, &hman.settings) else {
            out.push(settings_decision());
            continue;
        };
        let before = out.len();
        out.extend(dependencies(path, b, h));
        if out.len() == before && bs != hs {
            out.push(settings_decision());
        }
    }
    for (verb, only, other) in [("adds", &hm, &bm), ("removes", &bm, &hm)] {
        for path in only.keys().filter(|p| !other.contains_key(*p)) {
            let dir = path.strip_suffix("Cargo.toml").unwrap_or(path);
            if !own_files.iter().any(|f| f.starts_with(dir)) {
                let settings = only[path].settings.as_deref().unwrap_or_default();
                out.push(decision(
                    Category::Config,
                    path,
                    format!("{verb} configuration {path}"),
                    settings,
                    &[(path, 1)],
                ));
            }
        }
    }
    out
}

fn dependencies(manifest: &str, b: &Structure, h: &Structure) -> Vec<Decision> {
    let of = |s: &'_ Structure| -> BTreeMap<String, crate::facts::Dependency> {
        s.dependencies
            .iter()
            .filter(|d| d.manifest == manifest)
            .map(|d| (d.name.clone(), d.clone()))
            .collect()
    };
    let (bd, hd) = (of(b), of(h));
    let names: BTreeSet<&String> = bd.keys().chain(hd.keys()).collect();
    names
        .into_iter()
        .filter_map(|n| {
            let (summary, d) = match (bd.get(n), hd.get(n)) {
                (None, Some(d)) => (format!("adds dependency \"{n}\" to {manifest}"), d),
                (Some(d), None) => (format!("removes dependency \"{n}\" from {manifest}"), d),
                (Some(x), Some(d)) if x.specs != d.specs => {
                    (format!("changes dependency \"{n}\" in {manifest}"), d)
                }
                _ => return None,
            };
            Some(decision(
                Category::Dependency,
                &format!("{manifest}:{n}"),
                summary,
                &d.specs.join("\n"),
                &[(manifest, d.line)],
            ))
        })
        .collect()
}

/// Migration or configuration file: added, deleted, or modified in more than comments and blanks.
fn by_path(path: &str, status: Status, base: &Snapshot, head: &Snapshot) -> Option<Decision> {
    let class = paths::class(path)?;
    let (verb, differs) = match status {
        Status::Added => ("adds", true),
        Status::Deleted => ("removes", true),
        Status::Modified => ("changes", !same_content(class, path, base, head)),
    };
    let (category, noun) = match class {
        Class::Migration => (Category::Migration, "migration"),
        Class::Config => (Category::Config, "configuration"),
    };
    // The side that has the file; an unreadable one gives the empty substance.
    let side = if status == Status::Deleted {
        base
    } else {
        head
    };
    let substance = side
        .read(path)
        .map(|t| paths::normalised(class, path, &t))
        .unwrap_or_default();
    differs.then(|| {
        decision(
            category,
            path,
            format!("{verb} {noun} {path}"),
            &substance,
            &[(path, 1)],
        )
    })
}

/// An unreadable side (binary, not UTF-8) counts as different.
fn same_content(class: Class, path: &str, base: &Snapshot, head: &Snapshot) -> bool {
    let (Ok(a), Ok(b)) = (base.read(path), head.read(path)) else {
        return false;
    };
    match class {
        Class::Migration => paths::same_text(&a, &b, Some("--")),
        Class::Config if path.ends_with(".toml") => paths::same_toml(&a, &b),
        Class::Config if path.ends_with(".yml") || path.ends_with(".yaml") => {
            paths::same_text(&a, &b, Some("#"))
        }
        Class::Config => paths::same_text(&a, &b, None),
    }
}
