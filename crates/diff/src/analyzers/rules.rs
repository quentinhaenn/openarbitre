//! `rules` analyzer (ST-206 RG-ST206-33): rule ids that leave the code while the spec still states them.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::{by_path, dedupe_ids, evidence, observation};
use crate::comparison::{Analyzer, Context, Output};
use crate::model::{Evidence, Limit, Range, Side};

pub struct Rules;

fn digits_end(b: &[u8], from: usize) -> usize {
    from + b[from.min(b.len())..]
        .iter()
        .take_while(|c| c.is_ascii_digit())
        .count()
}

/// Rule ids `RG-ST<[A-Z0-9]+>-<digits>(.<digits>)*` of `line`, with the offset where each ends.
pub(crate) fn rule_ids(line: &str) -> Vec<(&str, usize)> {
    let b = line.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while let Some(p) = line[i..].find("RG-ST") {
        let s = i + p;
        i = s + 5;
        if s > 0 && b[s - 1].is_ascii_alphanumeric() {
            continue;
        }
        let story = b[i..]
            .iter()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            .count();
        let j = i + story;
        if story == 0 || b.get(j) != Some(&b'-') {
            continue;
        }
        let mut k = digits_end(b, j + 1);
        if k == j + 1 {
            continue;
        }
        while b.get(k) == Some(&b'.') && digits_end(b, k + 1) > k + 1 {
            k = digits_end(b, k + 1);
        }
        out.push((&line[s..k], k));
        i = k;
    }
    out
}

/// Text of 1-based line `n`.
fn line_of<'a>(lines: &[&'a str], n: u32) -> Option<&'a str> {
    lines.get((n as usize).checked_sub(1)?).copied()
}

/// `N` of the first `item N` right after the id that ends at `end` in `line`.
fn item_after(line: &str, end: usize) -> Option<u32> {
    let rest = line[end..].trim_start().strip_prefix("item ")?.trim_start();
    rest[..digits_end(rest.as_bytes(), 0)].parse().ok()
}

/// Spec lines `h..=item` (1-based) the removed id points to; `None` when heading or item is missing.
fn spec_range(spec: &str, id: &str, item: Option<u32>) -> Option<Range> {
    let lines: Vec<&str> = spec.lines().collect();
    let h = lines.iter().position(|l| {
        l.strip_prefix("**").is_some_and(|r| {
            r.starts_with(id) && rule_ids(r).first().is_some_and(|(f, _)| *f == id)
        })
    })?;
    let end = match item {
        None => h,
        Some(n) => {
            let prefix = format!("{n}. ");
            lines[h + 1..]
                .iter()
                .take_while(|l| !l.starts_with("**RG-"))
                .position(|l| l.starts_with(&prefix))
                .map(|p| h + 1 + p)?
        }
    };
    Some(Range {
        start: h as u32 + 1,
        end: end as u32 + 1,
    })
}

/// The spec path of rule `id`: `.ctdd/stories/ST-<story>/02_specs.md`.
fn spec_path(id: &str) -> String {
    let story: String = id[5..]
        .chars()
        .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        .collect();
    format!(".ctdd/stories/ST-{story}/02_specs.md")
}

impl Analyzer for Rules {
    fn name(&self) -> &'static str {
        "rules"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let mut specs: HashMap<String, Option<String>> = HashMap::new();
        let (mut obs, mut limits) = (Vec::new(), Vec::new());
        for (path, blocks) in by_path(ctx.blocks) {
            let old_path = blocks
                .iter()
                .find_map(|b| b.old_path.as_deref())
                .unwrap_or(path);
            let (Some(old), new) = (ctx.text(Side::Old, old_path), ctx.text(Side::New, path))
            else {
                if blocks
                    .iter()
                    .flat_map(|b| &b.fragments)
                    .any(|f| f.side == Side::Old)
                {
                    limits.push(Limit {
                        code: "file_unreadable".into(),
                        text: old_path.into(),
                    });
                }
                continue;
            };
            let (old_lines, new_lines): (Vec<&str>, Vec<&str>) = (
                old.lines().collect(),
                new.as_deref().unwrap_or("").lines().collect(),
            );
            let fragments = || blocks.iter().flat_map(|b| &b.fragments);
            let added: BTreeSet<&str> = fragments()
                .filter(|f| f.side == Side::New)
                .filter_map(|f| line_of(&new_lines, f.line))
                .flat_map(|l| rule_ids(l).into_iter().map(|(id, _)| id))
                .collect();
            // id -> (removed fragments naming it, item number of its first mention)
            let mut removed: BTreeMap<&str, (Vec<String>, Option<u32>)> = BTreeMap::new();
            for f in fragments().filter(|f| f.side == Side::Old) {
                let Some(line) = line_of(&old_lines, f.line) else {
                    continue;
                };
                let mut here = BTreeSet::new();
                for (id, end) in rule_ids(line) {
                    if added.contains(id) || !here.insert(id) {
                        continue;
                    }
                    let e = removed
                        .entry(id)
                        .or_insert_with(|| (vec![], item_after(line, end)));
                    e.0.push(f.id.clone());
                }
            }
            for (id, (frags, item)) in removed {
                let sp = spec_path(id);
                let spec = specs
                    .entry(sp.clone())
                    .or_insert_with(|| ctx.text(Side::New, &sp));
                let range = spec.as_deref().and_then(|s| spec_range(s, id, item));
                let evid: Vec<Evidence> = range
                    .map(|r| {
                        let claim = match item {
                            Some(n) => format!("{id} item {n} is still required by the spec"),
                            None => format!("{id} is still defined in the spec"),
                        };
                        evidence(
                            ("spec", "contradicts"),
                            (&sp, ctx.head),
                            Side::New,
                            r,
                            claim,
                            "rule id removed from the code, rule still in the spec",
                        )
                    })
                    .into_iter()
                    .collect();
                if evid.is_empty() {
                    limits.push(Limit {
                        code: "rule_not_in_spec".into(),
                        text: format!("{id} removed from {path}: no matching text in {sp}"),
                    });
                }
                obs.push(observation(
                    "rules",
                    "rule-removed",
                    id,
                    frags,
                    format!("{id} removed from {path}"),
                    evid,
                ));
            }
        }
        dedupe_ids(&mut obs);
        Ok(Output {
            observations: obs,
            limits,
        })
    }
}
