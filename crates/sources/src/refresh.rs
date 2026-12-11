//! Bounded reads of the forge (ST-34 RG-ST34-5.2, T-4): which objects, in what order, how many.

use std::collections::BTreeSet;

use arbitre_core::{Cited, Facts, Forge, PortError, Reading, Settings};

/// Objects to read now: distinct, valid and readable, not read within `max_age`, never-read
/// first then oldest reading first, at most `budget`.
pub fn select(objects: &[String], facts: &Facts, now: u64, s: &Settings) -> Vec<Cited> {
    let mut seen = BTreeSet::new();
    let mut due: Vec<(Option<u64>, Cited)> = objects
        .iter()
        .filter_map(|t| Cited::parse(t).ok().flatten())
        .filter(|c| seen.insert(c.key()))
        .filter_map(|c| {
            let at = facts.readings.get(&c.key()).map(|r| r.at);
            at.is_none_or(|at| now.saturating_sub(at) > s.max_age)
                .then_some((at, c))
        })
        .collect();
    due.sort_by_key(|(at, _)| *at);
    due.into_iter().take(s.budget).map(|(_, c)| c).collect()
}

/// Reads `objects` one after the other; stops after an unreachable forge or a rate limit
/// (the failing reading is kept). `now` dates each reading.
pub async fn refresh<F: Forge + ?Sized>(
    forge: &F,
    objects: Vec<Cited>,
    mut now: impl FnMut() -> u64,
) -> Vec<(String, Reading)> {
    let mut out = Vec::new();
    for c in objects {
        let result = forge.read(c.kind, &c.locator).await;
        let stop = match &result {
            Err(PortError::Unreachable) => true,
            Err(PortError::Failed(m)) => m.starts_with("rate limit"),
            _ => false,
        };
        out.push((c.key(), Reading { at: now(), result }));
        if stop {
            break;
        }
    }
    out
}
