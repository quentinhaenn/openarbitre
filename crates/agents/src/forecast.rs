//! Forecast (ST-86 PR 3): pure schedule, slack, verdicts and wording over day indexes and
//! minutes; the cli wiring maps dates to indexes. Rules: `.ctdd/stories/ST-86/02_specs_pr3.md`.

use crate::cycle::Size;

/// Work hours, minutes after local midnight (as the `plan` draw).
pub const WORK_START: u32 = 540;
pub const WORK_END: u32 = 1080;
/// Days looked at from today.
pub const HORIZON: usize = 366;
/// Finished stories of one zone and size needed before their durations replace the plan.
pub const SAMPLES_MIN: usize = 3;
/// One pilot day (7 h 30 minus meetings, `CADRAGE.md`): no learned duration is longer.
const LEARNED_CAP: f64 = 450.0;

/// Plan minutes of a story: S 1.25 h, M 2.75 h, L 4 h.
pub fn plan_minutes(size: Size) -> f64 {
    match size {
        Size::S => 75.0,
        Size::M => 165.0,
        Size::L => 240.0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estimate {
    Plan,
    Learned(usize),
}

/// Minutes of a story of `size` and where they come from; `spans` are the measured minutes of the
/// finished stories of the same zone and size (those <= 0 are ignored).
pub fn estimate(size: Size, spans: &[f64]) -> (f64, Estimate) {
    let mut v: Vec<f64> = spans.iter().copied().filter(|s| *s > 0.0).collect();
    if v.len() < SAMPLES_MIN {
        return (plan_minutes(size), Estimate::Plan);
    }
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    let median = if v.len() % 2 == 1 {
        v[mid]
    } else {
        (v[mid - 1] + v[mid]) / 2.0
    };
    (median.min(LEARNED_CAP), Estimate::Learned(v.len()))
}

/// What a story still costs: its `minutes` times its open steps over all its steps (no steps
/// known: all of it).
pub fn remaining(minutes: f64, open: usize, all: usize) -> f64 {
    if all == 0 {
        minutes
    } else {
        minutes * open as f64 / all as f64
    }
}

/// The share of day 0 still to come at local minute `now` of the day.
pub fn day0_share(now: u32) -> f64 {
    (f64::from(WORK_END) - f64::from(now)).clamp(0.0, f64::from(WORK_END - WORK_START))
        / f64::from(WORK_END - WORK_START)
}

/// What one environment offers: minutes per weekday (Monday first), the weekday of day 0 (0 is
/// Monday) and the share of day 0 left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pool {
    pub week: [f64; 7],
    pub weekday0: usize,
    pub day0_share: f64,
}

impl Pool {
    fn cap(&self, d: usize) -> f64 {
        let c = self.week[(self.weekday0 + d) % 7];
        if d == 0 { c * self.day0_share } else { c }
    }

    fn capacity_until(&self, last: i64) -> f64 {
        let n = usize::try_from(last + 1).unwrap_or(0);
        (0..n).map(|d| self.cap(d)).sum()
    }
}

/// `(start, finish)` day of each story, working through `minutes` in order against the pool; `None`
/// from the first story that does not end within `horizon` days.
pub fn spans(minutes: &[f64], pool: &Pool, horizon: usize) -> Vec<Option<(usize, usize)>> {
    let mut out = Vec::with_capacity(minutes.len());
    let (mut d, mut left) = (0, pool.cap(0));
    for &m in minutes {
        let mut m = m;
        let mut start = None;
        loop {
            if m <= left {
                left -= m;
                out.push(Some((start.unwrap_or(d), d)));
                break;
            }
            if left > 0.0 && start.is_none() {
                start = Some(d);
            }
            m -= left;
            d += 1;
            if d >= horizon {
                out.resize(minutes.len(), None);
                return out;
            }
            left = pool.cap(d);
        }
    }
    out
}

/// Day index each story ends on (see `spans`).
pub fn finish_days(minutes: &[f64], pool: &Pool, horizon: usize) -> Vec<Option<usize>> {
    spans(minutes, pool, horizon)
        .into_iter()
        .map(|s| s.map(|(_, f)| f))
        .collect()
}

/// `order` (indexes in priority order) with each story after its `deps` that are in `order`: the
/// first story whose dependencies are placed goes next. A cycle keeps the rest in priority order.
pub fn place(order: &[usize], deps: &[Vec<usize>]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(order.len());
    let mut rest = order.to_vec();
    while !rest.is_empty() {
        let ready = |i: &usize| {
            deps[*i]
                .iter()
                .all(|d| out.contains(d) || !order.contains(d))
        };
        let at = rest.iter().position(ready).unwrap_or(0);
        out.push(rest.remove(at));
    }
    out
}

/// The stories on a cycle of `deps` (`deps[i]` are the stories `i` waits for), if any.
pub fn find_cycle(deps: &[Vec<usize>]) -> Option<Vec<usize>> {
    fn walk(i: usize, deps: &[Vec<usize>], mark: &mut [u8], path: &mut Vec<usize>) -> bool {
        mark[i] = 1;
        path.push(i);
        for &d in &deps[i] {
            if mark[d] == 1 {
                let at = path.iter().position(|&p| p == d).unwrap_or(0);
                path.drain(..at);
                return true;
            }
            if mark[d] == 0 && walk(d, deps, mark, path) {
                return true;
            }
        }
        path.pop();
        mark[i] = 2;
        false
    }
    let mut mark = vec![0u8; deps.len()];
    (0..deps.len()).find_map(|i| {
        let mut path = vec![];
        (mark[i] == 0 && walk(i, deps, &mut mark, &mut path)).then_some(path)
    })
}

/// Critical path (CPM) of the stories `members`: the chain of dependencies with the greatest total
/// `minutes` ending at one of them, first dependency first. Ties keep the lowest index. `deps`
/// must have no cycle.
pub fn critical_chain(minutes: &[f64], deps: &[Vec<usize>], members: &[usize]) -> Vec<usize> {
    fn len(
        i: usize,
        m: &[f64],
        deps: &[Vec<usize>],
        memo: &mut [Option<(f64, Option<usize>)>],
    ) -> f64 {
        if let Some((l, _)) = memo[i] {
            return l;
        }
        let mut best: Option<(f64, usize)> = None;
        for &d in &deps[i] {
            let l = len(d, m, deps, memo);
            if best.is_none_or(|(b, _)| l > b) {
                best = Some((l, d));
            }
        }
        let l = m[i] + best.map_or(0.0, |(l, _)| l);
        memo[i] = Some((l, best.map(|(_, d)| d)));
        l
    }
    let mut memo = vec![None; minutes.len()];
    let mut end: Option<(f64, usize)> = None;
    for &i in members {
        let l = len(i, minutes, deps, &mut memo);
        if end.is_none_or(|(b, _)| l > b) {
            end = Some((l, i));
        }
    }
    let mut chain = vec![];
    let mut at = end.map(|(_, i)| i);
    while let Some(i) = at {
        chain.push(i);
        at = memo[i].and_then(|(_, d)| d);
    }
    chain.reverse();
    chain
}

/// Minutes of `work` the pool cannot do between day 0 and `target_day` (negative: past).
pub fn short_minutes(work: f64, pool: &Pool, target_day: i64) -> f64 {
    (work - pool.capacity_until(target_day)).max(0.0)
}

/// Working days (Monday to Friday) in `(from, to]` when `from < to`, minus those in `(to, from]`
/// when `to < from`; `weekday0` is the weekday of day 0 (0 is Monday).
pub fn working_slack(finish: i64, target: i64, weekday0: usize) -> i64 {
    let working = |lo: i64, hi: i64| {
        (lo + 1..=hi)
            .filter(|d| (weekday0 as i64 + d).rem_euclid(7) < 5)
            .count() as i64
    };
    if target >= finish {
        working(finish, target)
    } else {
        -working(target, finish)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Ahead,
    OnTime,
    Late,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ahead => "ahead",
            Self::OnTime => "on_time",
            Self::Late => "late",
        }
    }
}

/// `slack` in working days: 2 or more is ahead, 0 or 1 on time, below 0 late.
pub fn verdict(slack: i64) -> Verdict {
    match slack {
        i64::MIN..=-1 => Verdict::Late,
        0 | 1 => Verdict::OnTime,
        _ => Verdict::Ahead,
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `At this pace: around 22 Dec (plan sizes, weekday capacity, meetings not counted)`.
pub fn pace_line(month: u8, day: u8, learned: bool) -> String {
    let sizes = if learned {
        "learned durations"
    } else {
        "plan sizes"
    };
    let m = MONTHS[usize::from(month).clamp(1, 12) - 1];
    format!("At this pace: around {day} {m} ({sizes}, weekday capacity, meetings not counted)")
}

fn plural(n: i64) -> String {
    format!("{n} day{}", if n == 1 { "" } else { "s" })
}

/// `likely late by 2 days`.
pub fn late_words(slack: i64) -> String {
    format!("likely late by {}", plural(-slack))
}

/// `7.5 h`, `2 h`: minutes in hours, one decimal at most.
pub fn hours_text(minutes: f64) -> String {
    let h = (minutes / 6.0).round() / 10.0;
    format!("{h} h")
}

/// `Cockpit is likely late by 3 days; ST-52 blocks it; needs 7.5 h more than your capacity before 2026-12-20.`
pub fn late_digest(
    name: &str,
    slack: i64,
    blocking: Option<&str>,
    short: f64,
    target: &str,
) -> String {
    let mut s = format!("{name} is {}", late_words(slack));
    if let Some(b) = blocking {
        s += &format!("; {b} blocks it");
    }
    if short > 0.0 {
        s += &format!(
            "; needs {} more than your capacity before {target}",
            hours_text(short)
        );
    }
    s + "."
}

#[cfg(test)]
mod tests {
    use super::*;

    const TUE: usize = 1;
    const FRI: usize = 4;

    fn pool(per_day: f64, weekday0: usize) -> Pool {
        Pool {
            week: [per_day, per_day, per_day, per_day, per_day, 0.0, 0.0],
            weekday0,
            day0_share: 1.0,
        }
    }

    #[test]
    fn one_small_story_ends_today_and_the_verdict_follows_the_target() {
        let p = pool(150.0, TUE);
        assert_eq!(finish_days(&[75.0], &p, HORIZON), [Some(0)]);
        // target Thu 10 Dec: Wed and Thu are slack
        assert_eq!(working_slack(0, 2, TUE), 2);
        assert_eq!(verdict(2), Verdict::Ahead);
        // target Mon 7 Dec: Tuesday is late
        assert_eq!(working_slack(0, -1, TUE), -1);
        assert_eq!(verdict(-1), Verdict::Late);
    }

    #[test]
    fn slack_counts_working_days_so_friday_to_monday_is_one() {
        assert_eq!(working_slack(0, 3, FRI), 1);
        assert_eq!(verdict(working_slack(0, 3, FRI)), Verdict::OnTime);
        assert_eq!(working_slack(0, 2, FRI), 0);
        assert_eq!(working_slack(3, 0, FRI), -1);
        assert_eq!(working_slack(0, 0, FRI), 0);
        assert_eq!(working_slack(0, 10, FRI), 6);
    }

    #[test]
    fn verdict_boundaries() {
        let v = |s| verdict(s).as_str();
        assert_eq!(
            (v(2), v(1), v(0), v(-1)),
            ("ahead", "on_time", "on_time", "late")
        );
    }

    #[test]
    fn stories_queue_one_after_the_other_and_spill_over_days() {
        let p = pool(120.0, TUE);
        assert_eq!(
            finish_days(&[165.0, 120.0], &p, HORIZON),
            [Some(1), Some(2)]
        );
        assert_eq!(finish_days(&[], &p, HORIZON), []);
    }

    #[test]
    fn the_weekend_gives_nothing() {
        let p = pool(150.0, FRI);
        assert_eq!(finish_days(&[200.0], &p, HORIZON), [Some(3)]);
    }

    #[test]
    fn the_horizon_and_a_pool_with_no_capacity_end_nothing() {
        let p = pool(100.0, TUE);
        assert_eq!(finish_days(&[250.0], &p, 3), [Some(2)]);
        assert_eq!(finish_days(&[350.0, 10.0], &p, 3), [None, None]);
        assert_eq!(finish_days(&[10.0], &pool(0.0, TUE), HORIZON), [None]);
    }

    #[test]
    fn day_zero_offers_only_what_is_left_of_the_working_day() {
        assert_eq!(day0_share(810), 0.5);
        assert_eq!(day0_share(500), 1.0);
        assert_eq!(day0_share(1100), 0.0);
        let p = Pool {
            day0_share: day0_share(810),
            ..pool(300.0, TUE)
        };
        assert_eq!(finish_days(&[150.0], &p, HORIZON), [Some(0)]);
        assert_eq!(finish_days(&[151.0], &p, HORIZON), [Some(1)]);
    }

    #[test]
    fn a_story_is_estimated_from_the_plan_until_three_samples_then_the_median() {
        assert_eq!(estimate(Size::M, &[]), (165.0, Estimate::Plan));
        assert_eq!(estimate(Size::S, &[60.0, 120.0]), (75.0, Estimate::Plan));
        assert_eq!(
            estimate(Size::M, &[60.0, 120.0, 0.0, -5.0]),
            (165.0, Estimate::Plan)
        );
        assert_eq!(
            estimate(Size::M, &[180.0, 60.0, 120.0]),
            (120.0, Estimate::Learned(3))
        );
        assert_eq!(
            estimate(Size::L, &[100.0, 400.0, 200.0, 300.0]),
            (250.0, Estimate::Learned(4))
        );
        assert_eq!(
            estimate(Size::L, &[30.0, 600.0, 500.0]),
            (450.0, Estimate::Learned(3))
        );
        assert_eq!(plan_minutes(Size::L), 240.0);
    }

    #[test]
    fn open_steps_scale_the_cost() {
        assert_eq!(remaining(165.0, 2, 4), 82.5);
        assert_eq!(remaining(165.0, 0, 0), 165.0);
    }

    #[test]
    fn short_minutes_is_the_work_the_capacity_before_the_target_cannot_do() {
        let p = pool(150.0, TUE);
        assert_eq!(short_minutes(600.0, &p, 3), 0.0);
        assert_eq!(short_minutes(600.0, &p, 2), 150.0);
        assert_eq!(short_minutes(600.0, &p, -1), 600.0);
        assert_eq!(short_minutes(100.0, &p, 0), 0.0);
    }

    #[test]
    fn wording() {
        assert_eq!(
            pace_line(12, 22, false),
            "At this pace: around 22 Dec (plan sizes, weekday capacity, meetings not counted)"
        );
        assert!(pace_line(1, 5, true).contains("5 Jan (learned durations"));
        assert_eq!(late_words(-2), "likely late by 2 days");
        assert_eq!(late_words(-1), "likely late by 1 day");
        assert_eq!(hours_text(450.0), "7.5 h");
        assert_eq!(hours_text(120.0), "2 h");
        assert_eq!(
            late_digest("Cockpit", -3, Some("ST-52"), 150.0, "2026-12-20"),
            "Cockpit is likely late by 3 days; ST-52 blocks it; needs 2.5 h more than your capacity before 2026-12-20."
        );
        assert_eq!(
            late_digest("M", -1, None, 0.0, "d"),
            "M is likely late by 1 day."
        );
    }

    #[test]
    fn spans_give_start_and_finish_day() {
        let p = pool(150.0, TUE);
        assert_eq!(
            spans(&[150.0, 75.0], &p, HORIZON),
            [Some((0, 0)), Some((1, 1))]
        );
        assert_eq!(spans(&[300.0], &p, HORIZON), [Some((0, 1))]);
        assert_eq!(
            spans(&[100.0, 100.0], &p, HORIZON),
            [Some((0, 0)), Some((0, 1))]
        );
        assert_eq!(spans(&[10.0], &p, 1)[0], Some((0, 0)));
        assert_eq!(spans(&[300.0], &p, 1), [None]);
    }

    #[test]
    fn place_puts_a_story_after_its_dependency() {
        // 0 waits for 1; 2 is free
        let deps = vec![vec![1], vec![], vec![]];
        assert_eq!(place(&[0, 1, 2], &deps), [1, 0, 2]);
        // a dependency outside the pool is ignored
        assert_eq!(place(&[0, 2], &deps), [0, 2]);
        // a cycle keeps priority order
        assert_eq!(place(&[0, 1], &[vec![1], vec![0]]), [0, 1]);
    }

    #[test]
    fn a_cycle_is_found_and_named() {
        assert_eq!(find_cycle(&[vec![1], vec![0], vec![]]), Some(vec![0, 1]));
        assert_eq!(find_cycle(&[vec![1], vec![2], vec![]]), None);
        assert_eq!(find_cycle(&[vec![0]]), Some(vec![0]));
    }

    #[test]
    fn critical_chain_is_the_longest_by_minutes() {
        // A(180) and B(60) feed C(60); D(500) is alone
        let m = [180.0, 60.0, 60.0, 500.0];
        let deps = vec![vec![], vec![], vec![0, 1], vec![]];
        assert_eq!(critical_chain(&m, &deps, &[2]), [0, 2]);
        assert_eq!(critical_chain(&m, &deps, &[2, 3]), [3]);
        // tie: the lowest index wins
        assert_eq!(
            critical_chain(&[60.0, 60.0, 1.0], &[vec![], vec![], vec![0, 1]], &[2]),
            [0, 2]
        );
        assert_eq!(critical_chain(&m, &deps, &[]), Vec::<usize>::new());
    }
}
