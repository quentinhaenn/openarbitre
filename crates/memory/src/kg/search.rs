//! Best-first search on the product graph with lazy bucket cursors (`kg-traversal.md` 4).

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{EdgeIndex, StoreError};

use super::automata::{Automaton, State};

/// A reported node: its score and the reason of its cheapest accepting state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub node: String,
    pub cost: u32,
    pub reason: &'static str,
}

/// The `k` cheapest nodes reachable from `seeds` in an accepting state, ties by recency then id.
/// Only buckets whose scope is in `readable` (scope keys) are opened; a stored node is reported as
/// the head of its chain; each node once.
pub async fn search<I: EdgeIndex>(
    index: &I,
    readable: &[String],
    automaton: &Automaton,
    seeds: &[(String, State)],
    k: usize,
) -> Result<Vec<Pick>, StoreError> {
    let _ = (index, readable, automaton, seeds, k);
    todo!()
}
