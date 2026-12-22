//! RG-ST206-22: the code-graph symbol of each fragment and block, added after segmentation (T-20).

use std::collections::BTreeMap;
use std::path::Path;

use anvil_codegraph::FileIndex;

use crate::checkout::{entry_at, read_at};
use crate::model::{Block, Side};

/// `(symbol id, first line, last line)` of each symbol of one file side.
type Spans = Vec<(String, u32, u32)>;

/// Innermost (smallest) span containing lines `lo..=hi`, as `<path>::<symbol id>`.
fn innermost(spans: &Spans, path: &str, lo: u32, hi: u32) -> Option<String> {
    spans
        .iter()
        .filter(|(_, s, e)| *s <= lo && hi <= *e)
        .min_by_key(|(_, s, e)| e - s)
        .map(|(id, ..)| format!("{path}::{id}"))
}

/// Spans of the `.rs` blob of `path` at `rev`; empty when absent, over `MAX_READ`, not UTF-8 or not Rust.
fn load(root: &Path, rev: &str, path: &str, index: &dyn Fn(&str) -> FileIndex) -> Spans {
    let text = path
        .ends_with(".rs")
        .then(|| entry_at(root, rev, path).ok())
        .flatten()
        .and_then(|b| read_at(root, &b).ok())
        .and_then(|b| String::from_utf8(b).ok());
    text.map(|t| {
        index(&t)
            .symbols
            .iter()
            .map(|n| {
                (
                    n.symbol_id.clone(),
                    n.span.start_line as u32,
                    n.span.end_line as u32,
                )
            })
            .collect()
    })
    .unwrap_or_default()
}

/// Sets `Fragment.symbol` and `Block.symbols` from one index per side and file; unreadable or unparsed files get none.
pub fn annotate(
    root: &Path,
    base: &str,
    head: &str,
    blocks: &mut [Block],
    index: &dyn Fn(&str) -> FileIndex,
) {
    let mut cache: BTreeMap<(bool, String), Spans> = BTreeMap::new();
    for b in blocks.iter_mut().filter(|b| b.unreadable.is_none()) {
        let paths = [
            (
                Side::Old,
                b.old_path.clone().unwrap_or_else(|| b.path.clone()),
                b.old,
            ),
            (Side::New, b.path.clone(), b.new),
        ];
        for (side, path, range) in paths {
            let old = side == Side::Old;
            let spans = cache
                .entry((old, path.clone()))
                .or_insert_with(|| load(root, if old { base } else { head }, &path, index));
            let sym = range.and_then(|r| innermost(spans, &path, r.start, r.end));
            if old {
                b.symbols.old = sym;
            } else {
                b.symbols.new = sym;
            }
            for f in b.fragments.iter_mut().filter(|f| f.side == side) {
                f.symbol = innermost(spans, &path, f.line, f.line);
            }
        }
    }
}
