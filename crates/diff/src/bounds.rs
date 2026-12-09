//! `verify_task_bounds` (ST-117): what a coder may change; the exact form of `tests-first-coder.md` decision 4.
//! Rust only: TypeScript tests cannot be locked. Not wired anywhere yet (chantier 4).

use crate::zones::glob;
use arbitre_codegraph::rust::items::{Item, sha256_hex, top_level_items};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed { from: String },
}

/// One changed path of the diff; `before`/`after` are the file texts when they exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub kind: ChangeKind,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// A locked Rust file: every top-level item by key and hash (`top_level_items`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedFile {
    pub file: String,
    pub items: Vec<Item>,
}

/// A locked non-Rust fixture: SHA-256 (hex) of its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedBytes {
    pub file: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Locked {
    Items(LockedFile),
    Bytes(LockedBytes),
}

/// A refusal. `name` is the item key, or `<file>` for a locked fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    Outside { path: String },
    BadPath { path: String },
    LockedChanged { file: String, name: String },
    LockedRemoved { file: String, name: String },
    LockedFileMoved { file: String },
}

impl fmt::Display for Bound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Bound::Outside { path } => write!(f, "file not allowed for this task: {path}"),
            Bound::BadPath { path } => write!(f, "path not allowed: {path}"),
            Bound::LockedChanged { file, name } => write!(f, "locked test changed: {file}::{name}"),
            Bound::LockedRemoved { file, name } => write!(f, "locked test removed: {file}::{name}"),
            Bound::LockedFileMoved { file } => write!(f, "locked test file moved: {file}"),
        }
    }
}

impl Bound {
    fn sort_key(&self) -> (&str, &str) {
        match self {
            Bound::Outside { path } | Bound::BadPath { path } => (path, ""),
            Bound::LockedChanged { file, name } | Bound::LockedRemoved { file, name } => {
                (file, name)
            }
            Bound::LockedFileMoved { file } => (file, ""),
        }
    }
}

fn scope(path: &str, allowed: &[&str], out: &mut Vec<Bound>) {
    let path = path.to_string();
    if path.starts_with('/') || path.split('/').any(|s| s == "..") {
        out.push(Bound::BadPath { path });
    } else if !allowed.iter().any(|g| glob(g, &path)) {
        out.push(Bound::Outside { path });
    }
}

/// Multiset compare of the lock against the file after the change; a new `#[test]` fn is free.
fn lock_items(lock: &LockedFile, after: &str, out: &mut Vec<Bound>) {
    let file = &lock.file;
    let mut now: HashMap<(String, String), usize> = HashMap::new();
    let now_items = top_level_items(after);
    for i in &now_items {
        *now.entry((i.key.clone(), i.hash.clone())).or_default() += 1;
    }
    let mut keys_left: HashMap<&str, usize> = HashMap::new();
    for i in &now_items {
        *keys_left.entry(&i.key).or_default() += 1;
    }
    let mut locked_keys: HashMap<&str, usize> = HashMap::new();
    for i in &lock.items {
        *locked_keys.entry(&i.key).or_default() += 1;
        let slot = now.get_mut(&(i.key.clone(), i.hash.clone()));
        match slot {
            Some(n) if *n > 0 => *n -= 1,
            _ if keys_left.contains_key(i.key.as_str()) => out.push(Bound::LockedChanged {
                file: file.clone(),
                name: i.key.clone(),
            }),
            _ => out.push(Bound::LockedRemoved {
                file: file.clone(),
                name: i.key.clone(),
            }),
        }
    }
    for i in &now_items {
        if !locked_keys.contains_key(i.key.as_str()) && !i.test {
            out.push(Bound::LockedChanged {
                file: file.clone(),
                name: i.key.clone(),
            });
        }
    }
}

/// Ok when every change is inside `allowed_files` (paths or `**` globs) and no locked item moved.
/// Errors are sorted by path.
pub fn verify_task_bounds(
    diff: &[Change],
    allowed_files: &[&str],
    locked_test_body_hashes: &[Locked],
) -> Result<(), Vec<Bound>> {
    let mut out = Vec::new();
    for c in diff {
        scope(&c.path, allowed_files, &mut out);
        if let ChangeKind::Renamed { from } = &c.kind {
            scope(from, allowed_files, &mut out);
        }
    }
    for l in locked_test_body_hashes {
        let file = match l {
            Locked::Items(f) => &f.file,
            Locked::Bytes(b) => &b.file,
        };
        let Some(c) = diff.iter().find(|c| &c.path == file) else {
            if diff
                .iter()
                .any(|c| matches!(&c.kind, ChangeKind::Renamed { from } if from == file))
            {
                out.push(Bound::LockedFileMoved { file: file.clone() });
            }
            continue;
        };
        match l {
            Locked::Items(f) => match (&c.kind, &c.after) {
                (ChangeKind::Deleted, _) | (_, None) => {
                    out.extend(f.items.iter().map(|i| Bound::LockedRemoved {
                        file: file.clone(),
                        name: i.key.clone(),
                    }));
                }
                (_, Some(after)) => lock_items(f, after, &mut out),
            },
            Locked::Bytes(b) => {
                let ok = c
                    .after
                    .as_deref()
                    .is_some_and(|a| sha256_hex(a.as_bytes()) == b.sha256);
                if !ok {
                    out.push(Bound::LockedChanged {
                        file: file.clone(),
                        name: "<file>".into(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    if out.is_empty() { Ok(()) } else { Err(out) }
}
