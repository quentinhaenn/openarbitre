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
pub fn spent_of(rows: &[Row]) -> u64 {
    rows.iter()
        .map(|r| {
            let f = &r.figures;
            match (f.input, f.cached, f.output) {
                (Some(i), Some(c), Some(o)) => i.saturating_sub(c).saturating_add(o),
                _ => 0,
            }
        })
        .sum()
}

/// The budget holds (RG-253-4): a budget is set and the spend reaches it. The hold is
/// derived, never stored: raising the budget above the spend clears it.
pub fn budget_hold(budget: Option<u64>, spent: u64) -> bool {
    budget.is_some_and(|b| spent >= b)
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
pub fn sum_of(rows: &[Row]) -> Sum {
    let n = rows.len() as u64;
    let mut lacking = Lacking {
        runs: 0,
        input_not_cached: 0,
        input_cached: 0,
        output: 0,
        cost_usd: 0,
        ran_ms: 0,
    };
    let mut runs_sum: Option<u64> = None;
    let mut inc_sum: Option<u64> = None; // input_not_cached
    let mut cached_sum: Option<u64> = None;
    let mut output_sum: Option<u64> = None;
    let mut cost_sum: Option<f64> = None;
    let mut ran_ms_sum: Option<u64> = None;
    for r in rows {
        let f = &r.figures;
        // runs
        match f.runs {
            Some(v) => runs_sum = Some(runs_sum.unwrap_or(0) + v as u64),
            None => lacking.runs += 1,
        }
        // input_not_cached: requires both input and cached
        match (f.input, f.cached) {
            (Some(i), Some(c)) => {
                inc_sum = Some(inc_sum.unwrap_or(0) + i.saturating_sub(c));
            }
            _ => lacking.input_not_cached += 1,
        }
        // input_cached
        match f.cached {
            Some(v) => cached_sum = Some(cached_sum.unwrap_or(0) + v),
            None => lacking.input_cached += 1,
        }
        // output
        match f.output {
            Some(v) => output_sum = Some(output_sum.unwrap_or(0) + v),
            None => lacking.output += 1,
        }
        // cost_usd
        match f.cost_usd {
            Some(v) => cost_sum = Some(cost_sum.unwrap_or(0.0) + v),
            None => lacking.cost_usd += 1,
        }
        // ran_ms
        match f.ran_ms {
            Some(v) => ran_ms_sum = Some(ran_ms_sum.unwrap_or(0) + v),
            None => lacking.ran_ms += 1,
        }
    }
    let _ = n; // group size is rows.len(), used by the wiring for `lacking`
    Sum {
        runs: runs_sum,
        input_not_cached: inc_sum,
        input_cached: cached_sum,
        output: output_sum,
        cost_usd: cost_sum,
        ran_ms: ran_ms_sum,
        lacking,
    }
}
