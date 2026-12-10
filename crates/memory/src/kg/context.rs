//! `context_for` (`kg-traversal.md` 5): what an agent should know before touching code anchors.

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{EdgeIndex, Store, StoreError};

/// Current hash of a code anchor (`sym:` or `file:` id), from codegraph; `None` if it no longer
/// exists. Implemented by the CLI (ST-122).
pub trait Anchors {
    fn current_hash(&self, anchor: &str) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    /// An anchor's current hash differs from the triple's revision.
    ToRecheck,
    /// An anchor no longer exists.
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextPick {
    pub node: String,
    pub reason: &'static str,
    pub freshness: Freshness,
}

/// Seeds: `symbols` (`sym:` ids), `files` (`file:` ids), `dirs` (`file:<repo>:<dir>`: every indexed
/// file under it, component-wise), `project` (a `project:` id). Freshness of a pick: over its
/// `concerns` anchors, `Unresolved` if one is gone, else `ToRecheck` if one changed, else `Fresh`.
#[allow(clippy::too_many_arguments)]
pub async fn context_for<S: Store + EdgeIndex>(
    store: &S,
    readable: &[String],
    anchors: &dyn Anchors,
    symbols: &[String],
    files: &[String],
    dirs: &[String],
    project: Option<&str>,
    k: usize,
) -> Result<Vec<ContextPick>, StoreError> {
    let _ = (store, readable, anchors, symbols, files, dirs, project, k);
    todo!()
}
