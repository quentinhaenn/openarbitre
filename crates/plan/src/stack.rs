//! Rank keys, stack order, insertion, move, apply (ST-06 RG-ST06-1, 3; `.ctdd/stories/ST-06/`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

/// One item of the stack with its stored rank key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranked {
    pub id: String,
    pub rank: String,
}

/// A key strictly between `lo` and `hi` (`None` = open end). T-2, INV-ST06-1.
pub fn between(lo: Option<&str>, hi: Option<&str>) -> String {
    let lo = lo.unwrap_or("").as_bytes();
    let hi = hi.map(str::as_bytes);
    let digit = |b: &u8| u32::from(b - b'a');
    let mut out = String::new();
    let mut open = hi.is_none();
    let mut i = 0;
    loop {
        let l = lo.get(i).map_or(0, digit);
        let h = if open {
            26
        } else {
            hi.and_then(|h| h.get(i)).map_or(26, digit)
        };
        if h.saturating_sub(l) >= 2 {
            out.push(char::from(b'a' + u8::try_from((l + h) / 2).unwrap_or(0)));
            return out;
        }
        out.push(char::from(b'a' + u8::try_from(l).unwrap_or(0)));
        open |= h > l;
        i += 1;
    }
}

/// `n` increasing keys. T-2.
pub fn spread(n: usize) -> Vec<String> {
    let (mut width, mut cap) = (1, 25);
    while cap < n {
        (width, cap) = (width + 1, cap * 25);
    }
    (0..n)
        .map(|mut k| {
            let mut key = vec![b'b'; width];
            for d in key.iter_mut().rev() {
                *d += u8::try_from(k % 25).unwrap_or(0);
                k /= 25;
            }
            key.into_iter().map(char::from).collect()
        })
        .collect()
}

/// Sort by `(rank, id)`. T-2, INV-ST06-1.
pub fn stack_order(mut v: Vec<Ranked>) -> Vec<Ranked> {
    v.sort_by(|a, b| (&a.rank, &a.id).cmp(&(&b.rank, &b.id)));
    v
}

/// 0-based insertion index (RG-ST06-3.1). T-4, INV-ST06-9.
pub fn insertion_index(
    _scores: &[u32],
    _current: Option<usize>,
    _score: u32,
    _urgent: bool,
) -> usize {
    unimplemented!("T-4: insertion_index")
}

/// The stack with `id` inserted at `idx`. T-4.
pub fn place(_stack: &[Ranked], _idx: usize, _id: &str) -> Vec<Ranked> {
    unimplemented!("T-4: place")
}

/// `(id, rank)` of the entries of `new` that differ from `old`. T-4.
pub fn writes(_old: &[Ranked], _new: &[Ranked]) -> Vec<(String, String)> {
    unimplemented!("T-4: writes")
}

/// First sight of unranked items `(id, urgent)`, in order (RG-ST06-3.2). T-4, INV-ST06-10.
pub fn first_sight(
    _stack: &[Ranked],
    _unranked: &[(String, bool)],
    _scores: &BTreeMap<String, u32>,
    _eligible: &BTreeSet<String>,
) -> Vec<(String, String)> {
    unimplemented!("T-4: first_sight")
}

/// Rank writes that put `id` at 1-based position `to` (RG-ST06-1.3). T-4, INV-ST06-2.
pub fn move_to(_stack: &[Ranked], _id: &str, _to: usize) -> Vec<(String, String)> {
    unimplemented!("T-4: move_to")
}

/// Rank writes that leave the stack in the order `proposed`, and the number of items moved
/// (RG-ST06-2.5). T-4, INV-ST06-8.
pub fn apply_order(_stack: &[Ranked], _proposed: &[String]) -> (Vec<(String, String)>, usize) {
    unimplemented!("T-4: apply_order")
}
