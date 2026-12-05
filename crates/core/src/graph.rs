//! Pure graph functions over items and edges (ST-A1 specs RG-STA1-2.1 to 2.5, 3.2).
//! Only non-retired `blocks` edges between two work items count; others are ignored.
//! `ponytail:` reachability by search from each node, O(n·(n+e)); Tarjan if piles reach thousands.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::item::{Edge, Item, StoredStatus, is_work};

type Adj<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

/// Work items by id, and the live edges between them; `only_active` keeps active items only.
fn live<'a>(
    items: &'a [Item],
    edges: &'a [Edge],
    only_active: bool,
) -> (BTreeSet<&'a str>, Adj<'a>) {
    let nodes: BTreeSet<&str> = items
        .iter()
        .filter(|i| is_work(i) && (!only_active || i.stored == StoredStatus::Active))
        .map(|i| i.id.as_str())
        .collect();
    let mut adj = Adj::new();
    for e in edges.iter().filter(|e| !e.retired && e.name == "blocks") {
        if nodes.contains(e.from.as_str()) && nodes.contains(e.to.as_str()) {
            adj.entry(&e.from).or_default().insert(&e.to);
        }
    }
    (nodes, adj)
}

/// Nodes reachable from `from` in one step or more.
fn reach<'a>(adj: &Adj<'a>, from: &str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut todo: Vec<&str> = alloc::vec![from];
    while let Some(n) = todo.pop() {
        for &m in adj.get(n).into_iter().flatten() {
            if seen.insert(m) {
                todo.push(m);
            }
        }
    }
    seen
}

/// Active work items with no active blocker and in no loop (RG-STA1-2.1).
pub fn playable(items: &[Item], edges: &[Edge]) -> BTreeSet<String> {
    let (_, all) = live(items, edges, false);
    let (active, adj) = live(items, edges, true);
    let blocked: BTreeSet<&str> = adj.values().flatten().copied().collect();
    active
        .into_iter()
        .filter(|id| !blocked.contains(id) && !reach(&all, id).contains(id))
        .map(|id| id.to_string())
        .collect()
}

/// Active work items reachable from `id` (itself excluded) (RG-STA1-2.2).
pub fn unblocks(items: &[Item], edges: &[Edge], id: &str) -> usize {
    let (active, adj) = live(items, edges, true);
    if !active.contains(id) {
        return 0;
    }
    reach(&adj, id).into_iter().filter(|&n| n != id).count()
}

/// Active work items `id` blocks directly (RG-STA1-2.2).
pub fn unblocks_direct(items: &[Item], edges: &[Edge], id: &str) -> usize {
    let (active, adj) = live(items, edges, true);
    if !active.contains(id) {
        return 0;
    }
    adj.get(id)
        .into_iter()
        .flatten()
        .filter(|&&n| n != id)
        .count()
}

/// Every loop (strongly connected group of 2+ items, or a self-edge), members sorted,
/// loops sorted (RG-STA1-2.3, 2.5).
pub fn cycles(items: &[Item], edges: &[Edge]) -> Vec<Vec<String>> {
    let (nodes, adj) = live(items, edges, false);
    let reached: BTreeMap<&str, BTreeSet<&str>> =
        nodes.iter().map(|&n| (n, reach(&adj, n))).collect();
    let mut loops = BTreeSet::new();
    for (&v, rv) in &reached {
        if rv.contains(v) {
            let group = rv
                .iter()
                .filter(|&&u| reached[u].contains(v))
                .map(|u| u.to_string());
            loops.insert(group.collect::<Vec<_>>());
        }
    }
    loops.into_iter().collect()
}

/// Would a new edge `from → to` close a loop: `from = to` or `from` reachable from `to`.
/// Used for add and restore (RG-STA1-2.3, DA F-4).
pub fn would_loop(items: &[Item], edges: &[Edge], from: &str, to: &str) -> bool {
    let (_, adj) = live(items, edges, false);
    from == to || reach(&adj, to).contains(from)
}

/// Active parents with a child, whose non-deleted children are all done, sorted (RG-STA1-3.2).
pub fn parents_to_confirm(items: &[Item]) -> Vec<String> {
    let parents: BTreeSet<&str> = items
        .iter()
        .filter(|p| p.stored == StoredStatus::Active)
        .filter(|p| {
            let mut children = items
                .iter()
                .filter(|c| c.parent.as_deref() == Some(&p.id))
                .peekable();
            children.peek().is_some()
                && children
                    .filter(|c| c.stored != StoredStatus::Deleted)
                    .all(|c| c.stored == StoredStatus::Done)
        })
        .map(|p| p.id.as_str())
        .collect();
    parents.into_iter().map(|p| p.to_string()).collect()
}
