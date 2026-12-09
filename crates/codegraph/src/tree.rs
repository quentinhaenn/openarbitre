//! `index_tree`: read each file once, key it by its git blob sha, parse only on a miss (ST-112).

use crate::FileIndex;
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub parsed: usize,
    pub hits: usize,
}

/// `sha1("blob <len>\0" + bytes)` as 40 lowercase hex: the output of `git hash-object`.
pub fn blob_sha(_bytes: &[u8]) -> String {
    String::new()
}

/// Indexes `files` (paths relative to `root`, `.rs` only) through the cache at `db`; results in input order.
/// Never fails on the cache: an unopenable or busy db means parsing everything.
pub fn index_tree(
    _root: &Path,
    _files: &[&str],
    _db: &Path,
    _extractor_version: u32,
) -> (Vec<(String, FileIndex)>, Stats) {
    (Vec::new(), Stats::default())
}
