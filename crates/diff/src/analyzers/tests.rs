//! `tests` analyzer (ST-206 RG-ST206-34): Rust tests removed, or with fewer assertions at the head.

use std::collections::BTreeMap;

use super::{by_path, dedupe_ids, observation};
use crate::comparison::{Analyzer, Context, Output};
use crate::model::{Block, Limit, Side};

pub struct Tests;

const ASSERTS: [&str; 6] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
];

/// Assertion macro calls in `text`, matched on whole identifiers.
fn assertions(text: &str) -> usize {
    let b = text.as_bytes();
    let (mut n, mut i) = (0, 0);
    while i < b.len() {
        if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
            let s = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            n += usize::from(b.get(i) == Some(&b'!') && ASSERTS.contains(&&text[s..i]));
        } else {
            i += 1;
        }
    }
    n
}

/// `(first line, last line, assertion count)` of each test symbol of `text`, by symbol id.
fn test_spans(ctx: &Context, text: &str) -> BTreeMap<String, (u32, u32, usize)> {
    (ctx.index)(text)
        .symbols
        .into_iter()
        .filter(|n| n.is_test)
        .map(|n| {
            let body = text.get(n.span.start_byte..n.span.end_byte).unwrap_or("");
            (
                n.symbol_id,
                (
                    n.span.start_line as u32,
                    n.span.end_line as u32,
                    assertions(body),
                ),
            )
        })
        .collect()
}

/// Fragments of `blocks` on `side` whose line is in `span`.
fn inside(blocks: &[&Block], side: Side, span: (u32, u32)) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|b| &b.fragments)
        .filter(|f| f.side == side && (span.0..=span.1).contains(&f.line))
        .map(|f| f.id.clone())
        .collect()
}

impl Analyzer for Tests {
    fn name(&self) -> &'static str {
        "tests"
    }
    fn version(&self) -> &'static str {
        super::indexed_version()
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let (mut obs, mut limits) = (Vec::new(), Vec::new());
        for (path, blocks) in by_path(ctx.blocks)
            .into_iter()
            .filter(|(p, _)| p.ends_with(".rs"))
        {
            let old_path = blocks
                .iter()
                .find_map(|b| b.old_path.as_deref())
                .unwrap_or(path);
            let Some(old) = ctx.text(Side::Old, old_path) else {
                limits.push(Limit {
                    code: "file_unreadable".into(),
                    text: old_path.into(),
                });
                continue;
            };
            let old = test_spans(ctx, &old);
            let new = ctx
                .text(Side::New, path)
                .map(|t| test_spans(ctx, &t))
                .unwrap_or_default();
            for (id, &(start, end, before)) in &old {
                let subject = format!("{path}::{id}");
                match new.get(id) {
                    None => obs.push(observation(
                        "tests",
                        "test-removed",
                        &subject,
                        inside(&blocks, Side::Old, (start, end)),
                        format!("test {subject} removed"),
                        vec![],
                    )),
                    Some(&(ns, ne, after)) if after < before => {
                        let mut fragments = inside(&blocks, Side::Old, (start, end));
                        fragments.extend(inside(&blocks, Side::New, (ns, ne)));
                        obs.push(observation(
                            "tests",
                            "assertions-lowered",
                            &subject,
                            fragments,
                            format!("test {subject}: assertions {before} -> {after}"),
                            vec![],
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
        dedupe_ids(&mut obs);
        Ok(Output {
            observations: obs,
            limits,
        })
    }
}
