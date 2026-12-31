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
        .filter_map(|r| {
            let (input, cached, output) = (r.figures.input?, r.figures.cached?, r.figures.output?);
            Some(input.saturating_sub(cached) + output)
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
    fn sum_u64(rows: &[Row], f: impl Fn(&Figures) -> Option<u64>) -> Option<u64> {
        let mut acc: Option<u64> = None;
        for r in rows {
            if let Some(v) = f(&r.figures) {
                acc = Some(acc.unwrap_or(0) + v);
            }
        }
        acc
    }
    fn sum_f64(rows: &[Row], f: impl Fn(&Figures) -> Option<f64>) -> Option<f64> {
        let mut acc: Option<f64> = None;
        for r in rows {
            if let Some(v) = f(&r.figures) {
                acc = Some(acc.unwrap_or(0.0) + v);
            }
        }
        acc
    }
    fn lacking(rows: &[Row], f: impl Fn(&Figures) -> bool) -> u64 {
        rows.iter().filter(|r| f(&r.figures)).count() as u64
    }
    // input_not_cached is computed per session: both input and cached must be present.
    let inc = |f: &Figures| match (f.input, f.cached) {
        (Some(i), Some(c)) => Some(i.saturating_sub(c)),
        _ => None,
    };
    let has_inc = |f: &Figures| f.input.is_none() || f.cached.is_none();
    Sum {
        runs: sum_u64(rows, |f| f.runs.map(|v| v as u64)),
        input_not_cached: sum_u64(rows, inc),
        input_cached: sum_u64(rows, |f| f.cached),
        output: sum_u64(rows, |f| f.output),
        cost_usd: sum_f64(rows, |f| f.cost_usd),
        ran_ms: sum_u64(rows, |f| f.ran_ms),
        lacking: Lacking {
            runs: lacking(rows, |f| f.runs.is_none()),
            input_not_cached: lacking(rows, has_inc),
            input_cached: lacking(rows, |f| f.cached.is_none()),
            output: lacking(rows, |f| f.output.is_none()),
            cost_usd: lacking(rows, |f| f.cost_usd.is_none()),
            ran_ms: lacking(rows, |f| f.ran_ms.is_none()),
        },
    }
}
