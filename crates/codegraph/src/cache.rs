//! Derived blob cache in `code-index.sqlite` (ST-112): `(blob_sha, lang, extractor)` -> `FileIndex`.

use crate::FileIndex;
use std::path::Path;

pub struct Cache {}

impl Cache {
    /// Opens or creates the db at `path`; a different `extractor_version` sees an empty cache.
    pub fn open(_path: &Path, _extractor_version: u32) -> Result<Cache, String> {
        Ok(Cache {})
    }

    /// `None` on a miss, an undecodable row or any db error.
    pub fn get(&self, _blob_sha: &str, _lang: &str) -> Option<FileIndex> {
        None
    }

    /// Best effort: a db error (including `SQLITE_BUSY`) is swallowed.
    pub fn put(&self, _blob_sha: &str, _lang: &str, _index: &FileIndex) {}
}
