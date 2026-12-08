//! Milestone targets and repository ends (ST-86 PR 2, RG-86-5): records `agents/milestone/<text>`
//! (`target`) and `agents/end/<repo>` (`end`). Rules: `.ctdd/stories/ST-86/02_specs.md`.
// ponytail: the end is per repository; a project end once totals per project exist.

use std::collections::HashMap;

use arbitre_core::Status;

use super::epic::CAT as EPIC;
use super::session::lock;
use super::*;

pub const SET: &str = "agents.roadmap.dates.set";
const MILESTONE: &str = "milestone";
const END: &str = "end";

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![ActionDescriptor {
        pilot_only: true,
        ..mutating(action(
            SET,
            "Sets or clears (empty text) a milestone target or a repository end date, YYYY-MM-DD.",
            vec![
                word("milestone", "Milestone text, with target.", false),
                word("target", "Target day, or empty to clear.", false),
                word("repo", "Repository as the epics store it, with end.", false),
                word("end", "End day, or empty to clear.", false),
            ],
            vec![
                word("kind", "milestone or repo.", true),
                word("key", "The milestone or repository.", true),
                word("date", "Stored day, empty after a clear.", true),
            ],
        ))
    }]
}

/// The day when `s` is a real calendar day printed back identically (`2026-1-5` is not).
pub(super) fn parse_date(s: &str) -> Option<String> {
    let d: jiff::civil::Date = s.parse().ok()?;
    (d.to_string() == s).then(|| s.to_string())
}

fn invalid(why: &str) -> ActionError {
    ActionError::refusal("dates_invalid", why)
}

/// Stored dates by key; records that do not parse are counted, not returned.
#[derive(Default)]
pub(super) struct Dates {
    pub targets: HashMap<String, String>,
    pub ends: HashMap<String, String>,
    pub unread: usize,
}

pub(super) async fn read<S: Store>(view: &ModuleStore<'_, S>) -> Result<Dates, ActionError> {
    let mut out = Dates::default();
    for (cat, field) in [(MILESTONE, "target"), (END, "end")] {
        for (key, st) in view.records(cat).await.map_err(map_store)? {
            if st.status != Status::Present {
                continue;
            }
            match st.text(field).and_then(|v| parse_date(&v)) {
                Some(d) if cat == MILESTONE => out.targets.insert(key, d),
                Some(d) => out.ends.insert(key, d),
                None => {
                    out.unread += 1;
                    None
                }
            };
        }
    }
    Ok(out)
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// RG-86-5.1: validate the pair and the day, check the key (not when clearing), write once.
    pub(super) async fn dates_set<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let g = |k| input_text(input, k);
        let (cat, field, key, date, own) = match (g("milestone"), g("target"), g("repo"), g("end"))
        {
            (Some(k), Some(d), None, None) => (MILESTONE, "target", k, d, "milestone"),
            (None, None, Some(k), Some(d)) => (END, "end", k, d, "repo"),
            _ => {
                return Err(invalid(
                    "give exactly one pair: milestone and target, or repo and end",
                ));
            }
        };
        if key.is_empty() {
            return Err(invalid(&format!("{own} is empty")));
        }
        if !date.is_empty() && parse_date(date).is_none() {
            let why = format!("{field}: {date:?} is not a day YYYY-MM-DD");
            return Err(ActionError::refusal("date_invalid", why));
        }
        let _lock = lock(&self.data()?)?;
        let (st, key) = (&ctx.store, key.to_string());
        if !date.is_empty() {
            let epics = st.records(EPIC).await.map_err(map_store)?;
            let known = epics
                .iter()
                .filter(|(_, e)| e.status == Status::Present)
                .any(|(_, e)| e.text(own).as_deref() == Some(key.as_str()));
            if !known {
                let id = if cat == MILESTONE {
                    "milestone_unknown"
                } else {
                    "repo_unknown"
                };
                return Err(ActionError::refusal(id, format!("no epic matches {key:?}")));
            }
        }
        let stored = st.state(cat, &key).await.map_err(map_store)?;
        let stored = stored.filter(|s| s.status == Status::Present);
        let w = if date.is_empty() {
            stored.map(|_| vec![(cat.to_string(), key.clone(), Change::Delete)])
        } else if stored.is_some_and(|s| s.text(field).as_deref() == Some(date)) {
            None
        } else {
            Some(record(cat, &key, vec![(field, date.to_string())]))
        };
        if let Some(w) = w {
            st.apply(&w).await.map_err(map_apply)?;
        }
        Ok(object([
            ("kind", Value::Str(own.into())),
            ("key", Value::Str(key)),
            ("date", Value::Str(date.into())),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_dates_tests.rs"]
mod tests;
