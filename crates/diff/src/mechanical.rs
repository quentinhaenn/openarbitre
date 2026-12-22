//! Mechanical blocks (ST-206 RG-ST206-39): computed last, in doubt a block stays unexplained.

use std::path::Path;

use anvil_core::Value;

use crate::blobs::Blobs;
use crate::model::{Block, Comparison, Range};

const LOCKFILES: [&str; 8] = [
    "Cargo.lock",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "poetry.lock",
    "Gemfile.lock",
    "go.sum",
    "composer.lock",
];
const SENSITIVE_EXT: [&str; 13] = [
    "py", "pyx", "yaml", "yml", "mk", "hs", "nim", "coffee", "pug", "haml", "slim", "md", "rst",
];
pub(crate) const SENSITIVE_NAMES: [&str; 3] = ["Makefile", "makefile", "GNUmakefile"];
pub(crate) const SLASH_EXT: [&str; 12] = [
    "rs", "js", "ts", "tsx", "jsx", "java", "c", "h", "cpp", "go", "swift", "kt",
];
pub(crate) const HASH_EXT: [&str; 7] = ["py", "sh", "toml", "yaml", "yml", "mk", "rb"];
const PROTECTED: [&str; 16] = [
    "RG-",
    "INV-",
    "PROP-",
    "AC-",
    "rustfmt",
    "clippy",
    "noqa",
    "eslint",
    "@ts-",
    "nolint",
    "shellcheck",
    "pragma",
    "cfg(",
    "allow(",
    "deny(",
    "ponytail:",
];

/// Sets `Block.mechanical` (`"whitespace"` or `"comment"`) on every eligible block of `c`; run after every analyzer.
pub fn mark(root: &Path, c: &mut Comparison) {
    mark_in(&Blobs::new(root), c);
}

/// `mark` on the reads of a build.
pub(crate) fn mark_in(blobs: &Blobs, c: &mut Comparison) {
    let marks: Vec<Option<&'static str>> = c.blocks.iter().map(|b| reason(blobs, c, b)).collect();
    for (b, m) in c.blocks.iter_mut().zip(marks) {
        b.mechanical = m.map(|s| Value::Str(s.into()));
    }
}

fn cited(c: &Comparison, b: &Block) -> bool {
    c.observations.iter().any(|o| {
        o.fragments
            .iter()
            .any(|f| b.fragments.iter().any(|bf| &bf.id == f))
            || o.id.strip_prefix("o-").is_some_and(|rest| {
                rest.match_indices('-').any(|(i, _)| {
                    let s = &rest[i + 1..];
                    s == b.path
                        || s.strip_prefix(b.path.as_str())
                            .is_some_and(|t| t.starts_with("::"))
                })
            })
    })
}

fn lines_at(blobs: &Blobs, oid: &str, path: &str, r: Option<Range>) -> Option<Vec<String>> {
    let Some(r) = r else { return Some(vec![]) };
    let text = blobs.text(oid, path)?;
    let all: Vec<&str> = text.lines().collect();
    let slice = all.get(r.start.checked_sub(1)? as usize..r.end as usize)?;
    Some(slice.iter().map(|l| l.to_string()).collect())
}

fn reason(blobs: &Blobs, c: &Comparison, b: &Block) -> Option<&'static str> {
    let name = b.path.rsplit('/').next().unwrap_or(&b.path);
    if b.unreadable.is_some() || b.old_path.is_some() || LOCKFILES.contains(&name) || cited(c, b) {
        return None;
    }
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let old = lines_at(blobs, &c.base.resolved, &b.path, b.old)?;
    let new = lines_at(blobs, &c.head, &b.path, b.new)?;
    let sensitive = SENSITIVE_EXT.contains(&ext) || SENSITIVE_NAMES.contains(&name);
    if !sensitive && whitespace_only(&old, &new) {
        return Some("whitespace");
    }
    let prefix = if SLASH_EXT.contains(&ext) {
        "//"
    } else if HASH_EXT.contains(&ext) || SENSITIVE_NAMES.contains(&name) {
        "#"
    } else {
        return None;
    };
    let ok = old.iter().chain(&new).all(|l| {
        let t = l.trim();
        t.starts_with(prefix)
            && !PROTECTED
                .iter()
                .chain(&["://", "]("])
                .any(|p| t.contains(p))
    });
    ok.then_some("comment")
}

fn whitespace_only(old: &[String], new: &[String]) -> bool {
    let keep = |v: &[String]| -> Vec<Vec<String>> {
        v.iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split_whitespace().map(String::from).collect())
            .collect()
    };
    keep(old) == keep(new)
}
