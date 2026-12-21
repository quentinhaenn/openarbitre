//! `impact` analyzer (ST-206 RG-ST206-35): untouched callers and tests of each changed Rust symbol.

use super::{by_path, dedupe_ids, evidence, observation};
use crate::checkout::read_tree_capped;
use crate::comparison::{Analyzer, Context, Output};
use crate::model::{Evidence, Range, Side};
use crate::radius::{Site, per_symbol};

pub struct Impact;

/// First line of the site, moved up over the `#[...]` attribute lines right above it (the span starts at `fn`).
fn with_attributes(ctx: &Context, s: &Site) -> u32 {
    let text = ctx.text(Side::New, &s.file).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let mut start = s.start_line;
    while start > 1
        && lines
            .get(start - 2)
            .is_some_and(|l| l.trim_start().starts_with("#["))
    {
        start -= 1;
    }
    start as u32
}

impl Analyzer for Impact {
    fn name(&self) -> &'static str {
        "impact"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let changed: Vec<String> = ctx
            .blocks
            .iter()
            .flat_map(|b| std::iter::once(&b.path).chain(&b.old_path))
            .cloned()
            .collect();
        if !changed.iter().any(|p| p.ends_with(".rs")) {
            return Ok(Output::default());
        }
        let (base, head) = (
            read_tree_capped(ctx.root, ctx.base)?,
            read_tree_capped(ctx.root, ctx.head)?,
        );
        let groups = by_path(ctx.blocks);
        let evidence_of = |sites: &[Site], role: &str, observed: &str| -> Vec<Evidence> {
            sites
                .iter()
                .map(|s| {
                    let start = if role == "test" {
                        with_attributes(ctx, s)
                    } else {
                        s.start_line as u32
                    };
                    evidence(
                        (role, "context"),
                        (&s.file, ctx.head),
                        Side::New,
                        Range {
                            start,
                            end: s.end_line as u32,
                        },
                        format!("{}::{}", s.file, s.symbol),
                        observed,
                    )
                })
                .collect()
        };
        let mut obs = Vec::new();
        for i in per_symbol(&head, &base, &changed, ctx.index) {
            let subject = format!("{}::{}", i.site.file, i.site.symbol);
            let span = (i.site.start_line as u32, i.site.end_line as u32);
            let fragments: Vec<String> = groups
                .get(i.site.file.as_str())
                .into_iter()
                .flatten()
                .flat_map(|b| &b.fragments)
                .filter(|f| {
                    let (s, e) = if f.side == Side::New {
                        Some(span)
                    } else {
                        i.base_lines.map(|(s, e)| (s as u32, e as u32))
                    }
                    .unwrap_or((1, 0));
                    (s..=e).contains(&f.line)
                })
                .map(|f| f.id.clone())
                .collect();
            for (kind, role, sites, scope) in [
                ("callers", "context", &i.callers, "code graph callers"),
                ("tests", "test", &i.tests, "code graph tests"),
            ] {
                if sites.is_empty() {
                    continue;
                }
                obs.push(observation(
                    "impact",
                    kind,
                    &subject,
                    fragments.clone(),
                    format!("{subject} changed: {} untouched {kind}", sites.len()),
                    evidence_of(sites, role, scope),
                ));
            }
        }
        dedupe_ids(&mut obs);
        Ok(Output {
            observations: obs,
            limits: vec![],
        })
    }
}
