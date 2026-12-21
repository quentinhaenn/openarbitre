//! `files` analyzer (ST-206 RG-ST206-32).

use std::collections::BTreeSet;

use super::{by_path, dedupe_ids, fragment_ids, observation};
use crate::checkout::modes_at;
use crate::comparison::{Analyzer, Context, Output};
use crate::model::{Side, Unreadable};

const LOCKFILES: [&str; 8] = [
    "Cargo.lock",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "poetry.lock",
    "Gemfile.lock",
    "go.sum",
    "uv.lock",
];

pub struct Files;

fn is_generated(ctx: &Context, path: &str) -> bool {
    path.split('/')
        .any(|c| matches!(c, "target" | "node_modules" | "dist"))
        || ctx.text(Side::New, path).is_some_and(|t| {
            t.lines()
                .take(5)
                .any(|l| l.contains("@generated") || l.contains("DO NOT EDIT"))
        })
}

impl Analyzer for Files {
    fn name(&self) -> &'static str {
        "files"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let groups: Vec<_> = by_path(ctx.blocks)
            .into_iter()
            .map(|(p, bs)| {
                let old = bs.iter().find_map(|b| b.old_path.clone());
                (p, bs, old)
            })
            .collect();
        let head_paths: Vec<String> = groups.iter().map(|(p, ..)| p.to_string()).collect();
        let base_paths: Vec<String> = groups
            .iter()
            .map(|(p, _, old)| old.clone().unwrap_or_else(|| p.to_string()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let (base_modes, head_modes) = (
            modes_at(ctx.root, ctx.base, &base_paths)?,
            modes_at(ctx.root, ctx.head, &head_paths)?,
        );
        let mut obs = Vec::new();
        for (path, blocks, old) in &groups {
            let modes = (
                base_modes
                    .get(old.as_deref().unwrap_or(path))
                    .map(String::as_str),
                head_modes.get(*path).map(String::as_str),
            );
            let either = |m: &str| modes.0 == Some(m) || modes.1 == Some(m);
            let name = path.rsplit('/').next().unwrap_or(path);
            let mut kinds: Vec<(&str, String)> = Vec::new();
            if LOCKFILES.contains(&name) {
                kinds.push(("lockfile", format!("{path} is a lockfile")));
            }
            if is_generated(ctx, path) {
                kinds.push(("generated", format!("{path} is generated")));
            }
            if blocks
                .iter()
                .any(|b| b.unreadable == Some(Unreadable::Binary))
            {
                kinds.push(("binary", format!("{path} is binary")));
            }
            if let Some(o) = old {
                kinds.push(("rename", format!("{path} was renamed from {o}")));
            }
            if either("120000") {
                kinds.push(("symlink", format!("{path} is a symlink")));
            }
            if either("160000") {
                kinds.push(("submodule", format!("{path} is a submodule")));
            }
            if let (Some(a @ ("100644" | "100755")), Some(b @ ("100644" | "100755"))) = modes
                && a != b
            {
                kinds.push(("mode", format!("{path} changed mode {a} -> {b}")));
            }
            for (kind, text) in kinds {
                obs.push(observation(
                    "files",
                    kind,
                    path,
                    fragment_ids(blocks),
                    text,
                    vec![],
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
