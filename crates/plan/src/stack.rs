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

/// Longest stored key; past it the insertion re-spreads every rank (RG-ST06-3.1).
const MAX_KEY: usize = 64;

/// 0-based insertion index (RG-ST06-3.1). `scores` in stack order, `current` = index of the
/// current gesture. T-4, INV-ST06-9.
pub fn insertion_index(scores: &[u32], current: Option<usize>, score: u32, urgent: bool) -> usize {
    let by_score = scores
        .iter()
        .position(|&s| s < score)
        .unwrap_or(scores.len());
    match (current, urgent) {
        (Some(c), false) => by_score.max(c + 1),
        (Some(c), true) => by_score.min(c),
        (None, _) => by_score,
    }
}

/// The stack with `id` inserted at `idx`; every rank is re-spread when no key fits between the
/// neighbours (a merge tie) or the key would pass `MAX_KEY`. T-4.
pub fn place(stack: &[Ranked], idx: usize, id: &str) -> Vec<Ranked> {
    let idx = idx.min(stack.len());
    let lo = idx.checked_sub(1).map(|i| stack[i].rank.as_str());
    let hi = stack.get(idx).map(|r| r.rank.as_str());
    let room = lo.zip(hi).is_none_or(|(l, h)| l < h);
    let key = room.then(|| between(lo, hi)).filter(|k| k.len() <= MAX_KEY);
    let mut out = stack.to_vec();
    let new = Ranked {
        id: id.into(),
        rank: key.clone().unwrap_or_default(),
    };
    out.insert(idx, new);
    if key.is_none() {
        for (r, k) in out.iter_mut().zip(spread(stack.len() + 1)) {
            r.rank = k;
        }
    }
    out
}

/// `(id, rank)` of the entries of `new` that differ from `old`. T-4.
pub fn writes(old: &[Ranked], new: &[Ranked]) -> Vec<(String, String)> {
    new.iter()
        .filter(|n| !old.iter().any(|o| o == *n))
        .map(|n| (n.id.clone(), n.rank.clone()))
        .collect()
}

/// First sight of unranked items `(id, urgent)`, in order, each seeing the previous ones
/// (RG-ST06-3.2). `scores` covers every member, `eligible` = playable non-questions. T-4,
/// INV-ST06-10.
pub fn first_sight(
    stack: &[Ranked],
    unranked: &[(String, bool)],
    scores: &BTreeMap<String, u32>,
    eligible: &BTreeSet<String>,
) -> Vec<(String, String)> {
    let mut cur = stack.to_vec();
    for (id, urgent) in unranked {
        let current = cur.iter().position(|r| eligible.contains(&r.id));
        let s: Vec<u32> = cur
            .iter()
            .map(|r| scores.get(&r.id).copied().unwrap_or(0))
            .collect();
        let idx = insertion_index(&s, current, scores.get(id).copied().unwrap_or(0), *urgent);
        cur = place(&cur, idx, id);
    }
    writes(stack, &cur)
}

/// Rank writes that put `id` at 1-based position `to` (RG-ST06-1.3); none when it is there.
/// T-4, INV-ST06-2.
pub fn move_to(stack: &[Ranked], id: &str, to: usize) -> Vec<(String, String)> {
    if stack.get(to.wrapping_sub(1)).is_some_and(|r| r.id == id) {
        return Vec::new();
    }
    let rest: Vec<Ranked> = stack.iter().filter(|r| r.id != id).cloned().collect();
    writes(stack, &place(&rest, to.saturating_sub(1), id))
}

/// Rank writes that leave the stack in the order `proposed`, and the number of items moved
/// (RG-ST06-2.5). T-4, INV-ST06-8.
pub fn apply_order(stack: &[Ranked], proposed: &[String]) -> (Vec<(String, String)>, usize) {
    let moved = proposed
        .iter()
        .enumerate()
        .filter(|(i, id)| stack.get(*i).map(|r| &r.id) != Some(id))
        .count();
    if moved == 0 {
        return (Vec::new(), 0);
    }
    let new: Vec<Ranked> = proposed
        .iter()
        .zip(spread(proposed.len()))
        .map(|(id, rank)| Ranked {
            id: id.clone(),
            rank,
        })
        .collect();
    (writes(stack, &new), moved)
}
