//! Bounded reads of the forge (ST-34 RG-ST34-5.2, T-4): which objects, in what order, how many.

use arbitre_core::{Cited, Facts, Forge, Reading, Settings};

/// Objects to read now: distinct, valid and readable, not read within `max_age`, never-read
/// first then oldest reading first, at most `budget`.
pub fn select(_objects: &[String], _facts: &Facts, _now: u64, _s: &Settings) -> Vec<Cited> {
    todo!("T-4: select, RG-ST34-5.2, PROP-ST34-5")
}

/// Reads `objects` one after the other; stops after an unreachable forge or a rate limit
/// (the failing reading is kept). `now` dates each reading.
pub async fn refresh<F: Forge>(
    _forge: &F,
    _objects: Vec<Cited>,
    _now: impl FnMut() -> u64,
) -> Vec<(String, Reading)> {
    todo!("T-4: refresh, RG-ST34-5.2")
}
