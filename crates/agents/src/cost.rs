//! The cost of a work item (ST-253 RG-253-4, 6): the spend against the pilot's budget and
//! the aggregation of the kept figures. Pure: no store, no clock, no tool.

use crate::provider::Figures;

/// One session's kept figures, as the cost read and the spend read them (RG-253-4, 6).
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub id: String,
    pub role: String,
    pub figures: Figures,
}

/// The tokens spent by the item (RG-253-4): `input − cached + output`, saturating, summed
/// over every session whose figures are kept (released and lost included); a session without
/// figures adds nothing. A lower bound: a run still working has written nothing.
/// Stub: the coder sums; 0 is returned whatever the rows.
pub fn spent_of(rows: &[Row]) -> u64 {
    let _ = rows;
    0
}

/// The budget holds (RG-253-4): a budget is set and the spend reaches it. The hold is
/// derived, never stored: raising the budget above the spend clears it.
/// Stub: the coder decides; `false` is returned whatever the arguments.
pub fn budget_hold(budget: Option<u64>, spent: u64) -> bool {
    let _ = (budget, spent);
    false
}

/// How many sessions of a group do not report each of the six figures (RG-253-6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lacking {
    pub runs: u64,
    pub input_not_cached: u64,
    pub input_cached: u64,
    pub output: u64,
    pub cost_usd: u64,
    pub ran_ms: u64,
}

/// The sums of one group of sessions (RG-253-6): each figure absent when none of the group
/// reported it, never 0, plus the `lacking` counts.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sum {
    pub runs: Option<u64>,
    pub input_not_cached: Option<u64>,
    pub input_cached: Option<u64>,
    pub output: Option<u64>,
    pub cost_usd: Option<f64>,
    pub ran_ms: Option<u64>,
    pub lacking: Lacking,
}

/// The aggregation of one group (RG-253-6): per role and in total. `input_not_cached` is
/// summed per session (`input − cached`, saturating), not over the group's totals.
/// Stub: the coder aggregates; every figure is absent and nothing is counted lacking.
pub fn sum_of(rows: &[Row]) -> Sum {
    let _ = rows;
    Sum::default()
}
