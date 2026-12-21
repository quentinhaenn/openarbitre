//! `laws` analyzer (ST-206 RG-ST206-35): changed `.law` files; nothing is executed.

use super::{by_path, dedupe_ids, evidence, fragment_ids, observation};
use crate::checkout::entry_at;
use crate::comparison::{Analyzer, Context, Output};
use crate::model::{Range, Side};

pub struct Laws;

impl Analyzer for Laws {
    fn name(&self) -> &'static str {
        "laws"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let mut obs = Vec::new();
        for (path, blocks) in by_path(ctx.blocks)
            .into_iter()
            .filter(|(p, _)| p.ends_with(".law"))
        {
            let lines: Vec<u32> = blocks
                .iter()
                .flat_map(|b| &b.fragments)
                .filter(|f| f.side == Side::New)
                .map(|f| f.line)
                .collect();
            let range = match (lines.iter().min(), lines.iter().max()) {
                (Some(&start), Some(&end)) => Range { start, end },
                _ => Range {
                    start: 1,
                    end: ctx
                        .text(Side::New, path)
                        .map_or(1, |t| t.lines().count().max(1) as u32),
                },
            };
            let at_head = entry_at(ctx.root, ctx.head, path).is_ok();
            let ev = at_head.then(|| {
                evidence(
                    ("changed", "supports"),
                    (path, ctx.head),
                    Side::New,
                    range,
                    "after".into(),
                    "analyzer laws",
                )
            });
            obs.push(observation(
                "laws",
                "law-changed",
                path,
                fragment_ids(&blocks),
                format!("law file {path} changed"),
                ev.into_iter().collect(),
            ));
        }
        dedupe_ids(&mut obs);
        Ok(Output {
            observations: obs,
            limits: vec![],
        })
    }
}
