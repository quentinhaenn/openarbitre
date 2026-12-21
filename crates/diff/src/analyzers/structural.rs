//! `structural` analyzer (ST-206 RG-ST206-35): the extractor's decisions of the pair, on the fragments they sit on.

use super::{dedupe_ids, evidence, observation};
use crate::checkout::read_tree_capped;
use crate::comparison::{Analyzer, Context, Output};
use crate::extract::extract;
use crate::facts::Reader;
use crate::model::{Block, Range, Side};

pub struct Structural;

fn holds(r: Option<Range>, line: u32) -> bool {
    r.is_some_and(|r| (r.start..=r.end).contains(&line))
}

impl Analyzer for Structural {
    fn name(&self) -> &'static str {
        "structural"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let (base, head) = (
            read_tree_capped(ctx.root, ctx.base)?,
            read_tree_capped(ctx.root, ctx.head)?,
        );
        let changed: Vec<String> = ctx
            .blocks
            .iter()
            .flat_map(|b| std::iter::once(&b.path).chain(&b.old_path))
            .cloned()
            .collect();
        let owned = crate::readers_with(ctx.index);
        let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
        let decisions = extract(&base, &head, &changed, &readers)
            .map_err(|e| e.to_string())?
            .decisions;
        let mut obs = Vec::new();
        for d in decisions {
            let hit = |b: &&Block| {
                d.locations.iter().any(|(f, l)| {
                    (*f == b.path || b.old_path.as_deref() == Some(f))
                        && (holds(b.old, *l) || holds(b.new, *l))
                })
            };
            let blocks: Vec<&Block> = ctx.blocks.iter().filter(hit).collect();
            let mut fragments: Vec<String> = blocks
                .iter()
                .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
                .collect();
            fragments.dedup();
            let file = d.files.first().map_or("", String::as_str);
            let at_head = head.paths.iter().any(|p| p == file);
            let side = if at_head { Side::New } else { Side::Old };
            let lines = blocks
                .iter()
                .filter(|b| b.path == file)
                .flat_map(|b| &b.fragments)
                .filter(|f| f.side == side)
                .map(|f| f.line);
            let ev = lines.clone().min().zip(lines.max()).map(|(start, end)| {
                evidence(
                    ("changed", "supports"),
                    (file, if at_head { ctx.head } else { ctx.base }),
                    side,
                    Range { start, end },
                    (if at_head { "after" } else { "before" }).into(),
                    "analyzer structural",
                )
            });
            let subject = d.id.split_once(':').map_or(d.id.as_str(), |(_, s)| s);
            obs.push(observation(
                "structural",
                &d.category.as_str().replace('_', "-"),
                subject,
                fragments,
                d.summary.clone(),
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
