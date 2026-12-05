//! Pure graph functions over items and edges (ST-A1 specs RG-STA1-2, 3.1, 3.2).
//! Only non-retired `blocks` edges between two work items count; others are ignored.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::item::{Edge, Item};

/// Active work items with no active blocker and in no loop (RG-STA1-2.1).
pub fn playable(_items: &[Item], _edges: &[Edge]) -> BTreeSet<String> {
    todo!("T-3: playable, RG-STA1-2.1")
}

/// Active work items reachable from `id` (itself excluded) (RG-STA1-2.2).
pub fn unblocks(_items: &[Item], _edges: &[Edge], _id: &str) -> usize {
    todo!("T-3: unblocks, RG-STA1-2.2")
}

/// Active work items `id` blocks directly (RG-STA1-2.2).
pub fn unblocks_direct(_items: &[Item], _edges: &[Edge], _id: &str) -> usize {
    todo!("T-3: unblocks_direct, RG-STA1-2.2")
}

/// Every loop (strongly connected group of 2+ items, or a self-edge), members sorted,
/// loops sorted (RG-STA1-2.3, 2.5).
pub fn cycles(_items: &[Item], _edges: &[Edge]) -> Vec<Vec<String>> {
    todo!("T-3: cycles, RG-STA1-2.3")
}

/// Would a new edge `from → to` close a loop: `from = to` or `from` reachable from `to`.
/// Used for add and restore (RG-STA1-2.3, DA F-4).
pub fn would_loop(_items: &[Item], _edges: &[Edge], _from: &str, _to: &str) -> bool {
    todo!("T-3: would_loop, RG-STA1-2.3")
}

/// Active parents whose non-deleted children are all done, sorted (RG-STA1-3.2).
pub fn parents_to_confirm(_items: &[Item]) -> Vec<String> {
    todo!("T-3: parents_to_confirm, RG-STA1-3.2")
}
