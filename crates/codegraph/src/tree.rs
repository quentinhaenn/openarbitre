use crate::cache::Cache;
use crate::{FileIndex, extract, lang_of};
use sha1::{Digest, Sha1};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub parsed: usize,
    pub hits: usize,
}

/// `sha1("blob <len>\0" + bytes)` as 40 lowercase hex: the output of `git hash-object`.
pub fn blob_sha(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(format!("blob {}\0", bytes.len()).as_bytes());
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Indexes `files` (paths relative to `root`, `lang_of` accepts) through the cache at `db`; results in input order.
/// Never fails on the cache: an unopenable or busy db means parsing everything.
pub fn index_tree(
    root: &Path,
    files: &[&str],
    db: &Path,
    extractor_version: u32,
) -> (Vec<(String, FileIndex)>, Stats) {
    let cache = Cache::open(db, extractor_version).ok();
    let mut stats = Stats::default();
    let mut out = Vec::with_capacity(files.len());
    for &path in files {
        let Some(lang) = lang_of(path) else {
            continue;
        };
        let Ok(bytes) = std::fs::read(root.join(path)) else {
            continue;
        };
        let sha = blob_sha(&bytes);
        let cached = cache.as_ref().and_then(|c| c.get(&sha, lang));
        let idx = match cached {
            Some(idx) => {
                stats.hits += 1;
                idx
            }
            None => {
                let idx = extract(path, &String::from_utf8_lossy(&bytes)).unwrap_or_default();
                if let Some(c) = &cache {
                    c.put(&sha, lang, &idx);
                }
                stats.parsed += 1;
                idx
            }
        };
        out.push((path.to_string(), idx));
    }
    (out, stats)
}
