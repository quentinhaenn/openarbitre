//! `TextIndex` port: ranked text search inside one partition (ST-41 archi decision 3).
//! The partition is filtered inside the query, never after it, so pages stay complete.

use alloc::string::String;
use alloc::vec::Vec;

use crate::store::StoreError;

/// One match; a lower `score` ranks better, ties by `id`.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: String,
    pub score: f64,
}

/// A search of `text` (words, OR-ed) among the entries of `partition`.
#[derive(Debug, Clone, PartialEq)]
pub struct TextQuery<'a> {
    pub partition: &'a str,
    pub text: &'a str,
    pub include_withdrawn: bool,
    pub limit: usize,
    /// Last hit of the previous page: the page starts strictly after it.
    pub after: Option<&'a Hit>,
}

/// Derived, rebuildable from the store (INV-ST41-2; PROP-ST41-2).
#[allow(async_fn_in_trait)]
pub trait TextIndex {
    /// At most `limit` hits ordered by `(score, id)`; an empty `text` lists the partition by id.
    async fn search(&self, q: &TextQuery<'_>) -> Result<Vec<Hit>, StoreError>;
}
