//! Milestone targets (`agents/milestone/<text>`, `target`) and epic ends (field `end` on
//! `agents/epic/<name>`). Rules: `.ctdd/stories/ST-102/`, `docs/contract/ST-102.md`.
// ponytail: no project end yet; it arrives with per-project totals.

use std::collections::HashMap;

use arbitre_core::Status;

use super::epic::CAT as EPIC;
use super::session::lock;
use super::*;

pub const SET: &str = "agents.roadmap.dates.set";
const MILESTONE: &str = "milestone";

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![ActionDescriptor {
        pilot_only: true,
        ..mutating(action(
            SET,
            "Sets or clears (empty text) a milestone target or an epic end date, YYYY-MM-DD.",
            vec![
                word("milestone", "Milestone text, with target.", false),
                word("target", "Target day, or empty to clear.", false),
                word("epic", "Epic name, with end.", false),
                word("end", "End day, or empty to clear.", false),
                super::scope::project_input(),
            ],
            vec![
                word("kind", "milestone or epic.", true),
                word("key", "The milestone or the epic.", true),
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
    pub unread: usize,
}

pub(super) async fn read<S: Store>(view: &ModuleStore<'_, S>) -> Result<Dates, ActionError> {
    let mut out = Dates::default();
    for (key, st) in view.records(MILESTONE).await.map_err(map_store)? {
        if st.status != Status::Present {
            continue;
        }
        match st.text("target").and_then(|v| parse_date(&v)) {
            Some(d) => out.targets.insert(key, d),
            None => {
                out.unread += 1;
                None
            }
        };
    }
    Ok(out)
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// RG-86-5.1, RG-102-1: validate the pair and the day, check the key, write once.
    pub(super) async fn dates_set<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let g = |k| input_text(input, k);
        let (own, field, key, date) = match (g("milestone"), g("target"), g("epic"), g("end")) {
            (Some(k), Some(d), None, None) => ("milestone", "target", k, d),
            (None, None, Some(k), Some(d)) => ("epic", "end", k, d),
            _ => {
                return Err(invalid(
                    "give exactly one pair: milestone and target, or epic and end",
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
        let w = if own == "epic" {
            epic_end_write(st, &key, date).await?
        } else {
            target_write(st, &key, date).await?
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

type Writes = Option<Vec<(String, String, Change)>>;

/// The milestone target write, `None` when nothing changes.
async fn target_write<S: Store>(
    st: &ModuleStore<'_, S>,
    key: &str,
    date: &str,
) -> Result<Writes, ActionError> {
    if !date.is_empty() {
        let epics = st.records(EPIC).await.map_err(map_store)?;
        let known = epics
            .iter()
            .filter(|(_, e)| e.status == Status::Present)
            .any(|(_, e)| e.text("milestone").as_deref() == Some(key));
        if !known {
            let why = format!("no epic matches {key:?}");
            return Err(ActionError::refusal("milestone_unknown", why));
        }
    }
    let stored = st.state(MILESTONE, key).await.map_err(map_store)?;
    let stored = stored.filter(|s| s.status == Status::Present);
    Ok(if date.is_empty() {
        stored.map(|_| vec![(MILESTONE.to_string(), key.to_string(), Change::Delete)])
    } else if stored.is_some_and(|s| s.text("target").as_deref() == Some(date)) {
        None
    } else {
        Some(record(MILESTONE, key, vec![("target", date.to_string())]))
    })
}

/// The epic end write: the `end` field of the epic record (cleared = empty text).
async fn epic_end_write<S: Store>(
    st: &ModuleStore<'_, S>,
    key: &str,
    date: &str,
) -> Result<Writes, ActionError> {
    let stored = st.state(EPIC, key).await.map_err(map_store)?;
    let Some(stored) = stored.filter(|s| s.status == Status::Present) else {
        if date.is_empty() {
            return Ok(None);
        }
        return Err(ActionError::refusal(
            "epic_unknown",
            format!("no epic {key:?}"),
        ));
    };
    let was = stored.text("end").unwrap_or_default();
    Ok((was != date).then(|| record(EPIC, key, vec![("end", date.to_string())])))
}

#[cfg(test)]
#[path = "agents_dates_tests.rs"]
mod tests;
