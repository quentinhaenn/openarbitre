use alloc::collections::{BTreeSet, BinaryHeap};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;

use arbitre_core::{Bucket, Dir, EdgeIndex, Row, Stamp, StoreError};

use super::automata::{Automaton, State};

/// A reported node: its score and the reason of its cheapest accepting state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub node: String,
    pub cost: u32,
    pub reason: &'static str,
}

/// A heap entry: a node to settle in a state, or a bucket cursor at its current row.
enum Entry {
    Node(String, State),
    Cursor(Owned, Row, State),
}

/// Coordinates of a bucket, owned.
struct Owned {
    node: String,
    scope: String,
    rel: &'static str,
    dir: Dir,
    class: &'static str,
}

impl Owned {
    fn bucket(&self) -> Bucket<'_> {
        Bucket {
            node: &self.node,
            scope: &self.scope,
            rel: self.rel,
            dir: self.dir,
            class: self.class,
        }
    }
}

/// Heap key `(cost, newer first, id, seq)`; `seq` indexes the entry and makes keys unique.
type Key = Reverse<(u32, Reverse<Option<Stamp>>, String, usize)>;

#[derive(Default)]
struct Queue {
    heap: BinaryHeap<Key>,
    entries: Vec<Option<Entry>>,
}

impl Queue {
    fn push(&mut self, g: u32, at: Option<Stamp>, id: &str, e: Entry) {
        self.heap
            .push(Reverse((g, Reverse(at), id.into(), self.entries.len())));
        self.entries.push(Some(e));
    }

    fn pop(&mut self) -> Option<(u32, Entry)> {
        let Reverse((g, _, _, seq)) = self.heap.pop()?;
        self.entries[seq].take().map(|e| (g, e))
    }
}

/// The `k` cheapest nodes reachable from `seeds` in an accepting state, ties by recency then id.
/// Only buckets whose scope is in `readable` (scope keys) are opened; a stored node is reported as
/// the head of its chain; each node once. Algorithm 2 of `kg-traversal.md`.
pub async fn search<I: EdgeIndex>(
    index: &I,
    readable: &[String],
    automaton: &Automaton,
    seeds: &[(String, State)],
    k: usize,
) -> Result<Vec<Pick>, StoreError> {
    let mut queue = Queue::default();
    for (x, q) in seeds {
        queue.push(0, None, x, Entry::Node(x.clone(), q));
    }
    let (mut settled, mut seen): (BTreeSet<(String, State)>, BTreeSet<String>) =
        (BTreeSet::new(), BTreeSet::new());
    let mut out = Vec::new();
    while out.len() < k
        && let Some((g, entry)) = queue.pop()
    {
        let (v, q) = match entry {
            Entry::Node(v, q) => (v, q),
            Entry::Cursor(b, row, q) => {
                if let Some(next) = index.next(&b.bucket(), Some(&row)).await? {
                    let (at, other) = (next.at, next.other.clone());
                    queue.push(g, Some(at), &other, Entry::Cursor(b, next, q));
                }
                (row.other, q)
            }
        };
        let v = match index.node_info(&v).await? {
            Some(info) => info.head,
            None => v,
        };
        if !settled.insert((v.clone(), q)) {
            continue;
        }
        if let Some(reason) = automaton.reason(q)
            && seen.insert(v.clone())
        {
            out.push(Pick {
                node: v.clone(),
                cost: g,
                reason,
            });
        }
        for t in automaton.steps.iter().filter(|t| t.from == q) {
            for scope in readable {
                for class in &t.classes {
                    let b = Owned {
                        node: v.clone(),
                        scope: scope.clone(),
                        rel: t.rel.name(),
                        dir: t.dir,
                        class: class.name(),
                    };
                    if let Some(row) = index.next(&b.bucket(), None).await? {
                        let (at, other) = (row.at, row.other.clone());
                        queue.push(g + t.cost, Some(at), &other, Entry::Cursor(b, row, t.to));
                    }
                }
            }
        }
    }
    Ok(out)
}
