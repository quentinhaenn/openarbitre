//! Pure week plan: window and first-fit placement (ST-12 RG-ST12-1, 3, 4, `.ctdd/stories/ST-12/`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::day::valid_date;
use crate::dayplan::DayCap;

/// Longest window, days.
pub(crate) const MAX_SPAN: u32 = 14;

/// The window `(from, days)`: `from` defaults to `today` and may not be before it; `span` defaults
/// to the days up to the Sunday of `from`'s week, of the next week from a Saturday or Sunday.
pub(crate) fn window(
    today: &str,
    from: Option<&str>,
    span: Option<i64>,
) -> Result<(String, u32), String> {
    let from = from.unwrap_or(today);
    let date = valid_date(from)
        .then(|| from.parse::<jiff::civil::Date>().ok())
        .flatten()
        .ok_or_else(|| format!("from `{from}` is not a date YYYY-MM-DD"))?;
    if from < today {
        return Err(format!("from `{from}` is before today"));
    }
    let n = match span {
        Some(s) => u32::try_from(s)
            .ok()
            .filter(|n| (1..=MAX_SPAN).contains(n))
            .ok_or_else(|| format!("span is 1 to {MAX_SPAN} days"))?,
        None => {
            let wd = i32::from(date.weekday().to_monday_one_offset());
            u32::try_from(8 - wd + if wd >= 6 { 7 } else { 0 }).unwrap_or(7)
        }
    };
    Ok((from.into(), n))
}

/// A valid `due` that `day` (none: no day at all) is after: the item would miss it (ST-12 RG-ST12-3,
/// ST-13 RG-13.3).
pub(crate) fn due_late(due: Option<&str>, day: Option<&str>) -> bool {
    due.filter(|d| valid_date(d))
        .is_some_and(|due| day.is_none_or(|d| d > due))
}

/// An active item of the stack, as the placement sees it; `planned` is its decoded day.
#[derive(Debug, Clone)]
pub(crate) struct Candidate {
    pub id: String,
    pub title: String,
    pub duration: u32,
    pub urgent: bool,
    pub due: Option<String>,
    pub planned: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    pub id: String,
    pub title: String,
    pub duration: u32,
    /// Placed by this plan, not already planned.
    pub new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DayPlan {
    pub date: String,
    pub closed: bool,
    pub capacity: u32,
    pub blocks: u32,
    /// Kept plus new minutes.
    pub load: u64,
    pub items: Vec<Line>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    Urgent,
    TooLong,
    NoRoom,
}

impl Reason {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::TooLong => "too_long",
            Self::NoRoom => "no_room",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unplaced {
    pub line: Line,
    pub reason: Reason,
    /// The day a slipped item had.
    pub from: Option<String>,
    /// Display only, on `Urgent`: never a change.
    pub suggest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeekPlan {
    pub days: Vec<DayPlan>,
    pub unplaced: Vec<Unplaced>,
    /// `(item id, day)` per item whose day is set, in stack order.
    pub changes: Vec<(String, String)>,
}

/// Places the items not planned from `today` on, in stack order, each at the first day of `caps`
/// where it fits whole; the others keep their day (RG-ST12-3, 4).
pub(crate) fn plan_week(today: &str, caps: &[DayCap], items: &[Candidate]) -> WeekPlan {
    let mut rem: Vec<i64> = caps.iter().map(|c| i64::from(c.capacity)).collect();
    let mut load = vec![0u64; caps.len()];
    let mut on: Vec<Vec<(usize, Line)>> = vec![Vec::new(); caps.len()];
    let line = |c: &Candidate, new| Line {
        id: c.id.clone(),
        title: c.title.clone(),
        duration: c.duration,
        new,
    };
    let kept = |c: &Candidate| c.planned.as_deref().is_some_and(|d| d >= today);
    for (k, c) in items.iter().enumerate().filter(|(_, c)| kept(c)) {
        let day = c.planned.as_deref().unwrap_or_default();
        if let Some(i) = caps.iter().position(|x| x.date == day) {
            rem[i] -= i64::from(c.duration);
            load[i] += u64::from(c.duration);
            on[i].push((k, line(c, false)));
        }
    }
    let widest = caps.iter().map(|c| c.capacity).max().unwrap_or(0);
    let open = caps.iter().find(|c| c.capacity > 0).map(|c| c.date.clone());
    let (mut unplaced, mut changes) = (Vec::new(), Vec::new());
    for (k, c) in items.iter().enumerate().filter(|(_, c)| !kept(c)) {
        let first = rem.iter().position(|r| *r >= i64::from(c.duration));
        let late = due_late(c.due.as_deref(), first.map(|i| caps[i].date.as_str()));
        let mut refuse = |reason, suggest| {
            unplaced.push(Unplaced {
                line: line(c, false),
                reason,
                from: c.planned.clone(),
                suggest,
            });
        };
        match first {
            _ if c.urgent || late => {
                let day = first.map(|i| caps[i].date.clone());
                refuse(Reason::Urgent, day.or_else(|| open.clone()));
            }
            Some(i) => {
                rem[i] -= i64::from(c.duration);
                load[i] += u64::from(c.duration);
                on[i].push((k, line(c, true)));
                changes.push((c.id.clone(), caps[i].date.clone()));
            }
            None if widest > 0 && c.duration > widest => refuse(Reason::TooLong, None),
            None => refuse(Reason::NoRoom, None),
        }
    }
    let days = caps
        .iter()
        .zip(load)
        .zip(on)
        .map(|((c, load), mut on)| {
            on.sort_by_key(|(k, _)| *k);
            DayPlan {
                date: c.date.clone(),
                closed: c.closed,
                capacity: c.capacity,
                blocks: c.blocks,
                load,
                items: on.into_iter().map(|(_, l)| l).collect(),
            }
        })
        .collect();
    WeekPlan {
        days,
        unplaced,
        changes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = "2026-01-12";

    /// Days from Monday 2026-01-12 with these capacities; zero is closed.
    fn caps(c: &[u32]) -> Vec<DayCap> {
        c.iter()
            .enumerate()
            .map(|(i, c)| DayCap {
                date: format!("2026-01-{:02}", 12 + i),
                closed: *c == 0,
                capacity: *c,
                blocks: 0,
            })
            .collect()
    }

    const WEEK: [u32; 7] = [360, 360, 360, 360, 360, 0, 0];

    fn item(id: &str, duration: u32) -> Candidate {
        Candidate {
            id: id.into(),
            title: id.into(),
            duration,
            urgent: false,
            due: None,
            planned: None,
        }
    }

    fn planned(mut c: Candidate, day: &str) -> Candidate {
        c.planned = Some(day.into());
        c
    }

    fn due(mut c: Candidate, day: &str) -> Candidate {
        c.due = Some(day.into());
        c
    }

    fn urgent(mut c: Candidate) -> Candidate {
        c.urgent = true;
        c
    }

    fn changes(p: &WeekPlan) -> Vec<String> {
        p.changes.iter().map(|(i, d)| format!("{i}@{d}")).collect()
    }

    fn on(p: &WeekPlan, day: usize) -> Vec<&str> {
        p.days[day].items.iter().map(|l| l.id.as_str()).collect()
    }

    fn win(from: Option<&str>, span: Option<i64>) -> Result<(String, u32), String> {
        window(TODAY, from, span)
    }

    #[test]
    fn the_default_window_ends_on_a_sunday_and_skips_a_closed_weekend() {
        assert_eq!(win(None, None).unwrap().1, 7, "Monday");
        assert_eq!(win(Some("2026-01-16"), None).unwrap().1, 3, "Friday");
        assert_eq!(win(Some("2026-01-17"), None).unwrap().1, 9, "Saturday");
        assert_eq!(win(Some("2026-01-18"), None).unwrap().1, 8, "Sunday");
        assert_eq!(
            win(Some("2026-01-19"), None).unwrap(),
            ("2026-01-19".into(), 7)
        );
        assert_eq!(win(None, Some(14)).unwrap().1, 14);
        assert_eq!(win(None, Some(1)).unwrap().1, 1);
    }

    #[test]
    fn a_window_in_the_past_or_malformed_is_refused() {
        for (from, span) in [
            (Some("2026-01-11"), None),
            (Some("soon"), None),
            (Some("2026-02-30"), None),
            (Some("20260113"), None),
            (None, Some(0)),
            (None, Some(15)),
            (None, Some(-1)),
        ] {
            assert!(win(from, span).is_err(), "{from:?} {span:?}");
        }
    }

    #[test]
    fn case_1_items_fill_a_day_then_the_next() {
        let items = [
            item("a", 120),
            item("b", 120),
            item("c", 120),
            item("d", 60),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(on(&p, 0), ["a", "b", "c"]);
        assert_eq!(on(&p, 1), ["d"]);
        assert_eq!(p.days[0].load, 360);
        assert_eq!(
            changes(&p),
            [
                "a@2026-01-12",
                "b@2026-01-12",
                "c@2026-01-12",
                "d@2026-01-13"
            ]
        );
    }

    #[test]
    fn case_2_first_fit_lets_a_small_later_item_take_an_earlier_day() {
        let items = [
            planned(item("kept", 240), "2026-01-12"),
            item("big", 360),
            item("small", 60),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(changes(&p), ["big@2026-01-13", "small@2026-01-12"]);
        assert_eq!(on(&p, 0), ["kept", "small"], "stack order on a day");
        assert_eq!((p.days[0].load, p.days[1].load), (300, 360));
    }

    #[test]
    fn cases_3_and_4_too_long_when_a_day_could_never_hold_it_else_no_room() {
        let p = plan_week(TODAY, &caps(&WEEK), &[item("x", 480)]);
        assert_eq!(p.unplaced[0].reason, Reason::TooLong);
        assert!(p.changes.is_empty());
        let items = [
            planned(item("k1", 480), "2026-01-12"),
            planned(item("k2", 480), "2026-01-13"),
            item("x", 480),
        ];
        let p = plan_week(TODAY, &caps(&[480, 480]), &items);
        assert_eq!(p.unplaced[0].reason, Reason::NoRoom, "both days full");
        let p = plan_week(TODAY, &caps(&[360, 360]), &[item("x", 361)]);
        assert_eq!(p.unplaced[0].reason, Reason::TooLong, "one over the widest");
    }

    #[test]
    fn items_of_a_day_are_in_stack_order_kept_or_new() {
        let items = [item("new", 60), planned(item("kept", 100), "2026-01-12")];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(on(&p, 0), ["new", "kept"]);
    }

    #[test]
    fn case_5_a_planned_item_keeps_its_day_and_its_minutes_count() {
        let items = [planned(item("k", 360), "2026-01-15"), item("x", 30)];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(p.days[3].load, 360);
        assert_eq!(on(&p, 3), ["k"]);
        assert!(!p.days[3].items[0].new);
        assert_eq!(changes(&p), ["x@2026-01-12"]);
    }

    #[test]
    fn case_6_a_closed_day_takes_nothing() {
        let items: Vec<Candidate> = (0..8).map(|i| item(&format!("i{i}"), 300)).collect();
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(p.changes.len(), 5, "one per open day");
        assert!(on(&p, 5).is_empty() && on(&p, 6).is_empty());
        assert_eq!(p.unplaced.len(), 3);
        assert!(p.days[5].closed);
    }

    #[test]
    fn cases_13_to_16_urgent_and_due_late_items_are_not_placed() {
        let items = [
            urgent(item("m", 60)),
            due(item("ok", 360), "2026-01-13"),
            due(item("fine", 60), "2026-01-16"),
            due(item("junk", 60), "soon"),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        let reasons: Vec<(&str, Reason)> = p
            .unplaced
            .iter()
            .map(|u| (u.line.id.as_str(), u.reason))
            .collect();
        assert_eq!(reasons, [("m", Reason::Urgent)]);
        assert_eq!(
            changes(&p),
            ["ok@2026-01-12", "fine@2026-01-13", "junk@2026-01-13"]
        );
        let items = [item("fill", 360), due(item("late", 60), "2026-01-12")];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(
            p.unplaced[0].reason,
            Reason::Urgent,
            "fits Tuesday, due Monday"
        );
        assert_eq!(p.unplaced[0].suggest.as_deref(), Some("2026-01-13"));
        assert_eq!(changes(&p), ["fill@2026-01-12"]);
    }

    #[test]
    fn case_17_a_slipped_item_is_placed_again_and_keeps_its_old_day_when_not() {
        let items = [
            planned(item("s", 60), "2026-01-09"),
            planned(item("t", 480), "2026-01-09"),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(changes(&p), ["s@2026-01-12"]);
        assert_eq!(p.unplaced[0].from.as_deref(), Some("2026-01-09"));
        assert_eq!(p.unplaced[0].reason, Reason::TooLong);
    }

    #[test]
    fn cases_18_and_19_planned_today_counts_planned_after_the_window_does_not() {
        let items = [
            planned(item("now", 100), "2026-01-12"),
            planned(item("far", 100), "2026-02-01"),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(p.days[0].load, 100);
        assert_eq!(p.days.iter().map(|d| d.load).sum::<u64>(), 100);
        assert!(p.changes.is_empty() && p.unplaced.is_empty());
    }

    #[test]
    fn cases_37_and_38_an_item_fits_exactly_but_never_over() {
        let p = plan_week(TODAY, &caps(&WEEK), &[item("x", 360)]);
        assert_eq!(changes(&p), ["x@2026-01-12"]);
        let p = plan_week(TODAY, &caps(&WEEK), &[item("a", 180), item("b", 181)]);
        assert_eq!(changes(&p), ["a@2026-01-12", "b@2026-01-13"]);
    }

    #[test]
    fn case_39_no_open_day_means_no_room() {
        let p = plan_week(TODAY, &caps(&[0]), &[item("a", 30), item("b", 9999)]);
        let r: Vec<Reason> = p.unplaced.iter().map(|u| u.reason).collect();
        assert_eq!(r, [Reason::NoRoom, Reason::NoRoom], "never too_long");
        assert!(p.changes.is_empty());
    }

    #[test]
    fn case_49_due_wins_over_too_long() {
        let p = plan_week(TODAY, &caps(&WEEK), &[due(item("x", 480), "2026-01-13")]);
        assert_eq!(p.unplaced[0].reason, Reason::Urgent);
    }

    #[test]
    fn case_50_a_marked_item_suggests_the_day_but_writes_nothing() {
        let items = [
            planned(item("k", 300), "2026-01-12"),
            urgent(item("m", 120)),
        ];
        let p = plan_week(TODAY, &caps(&WEEK), &items);
        assert_eq!(p.unplaced[0].suggest.as_deref(), Some("2026-01-13"));
        assert!(p.changes.is_empty());
        assert!(p.days.iter().all(|d| d.items.iter().all(|l| l.id != "m")));
    }

    #[test]
    fn case_51_overdue_with_no_open_day_has_no_suggestion() {
        let p = plan_week(TODAY, &caps(&[0, 0]), &[due(item("x", 30), "2026-01-01")]);
        assert_eq!(p.unplaced[0].reason, Reason::Urgent);
        assert_eq!(p.unplaced[0].suggest, None);
    }

    #[test]
    fn an_urgent_item_without_room_suggests_the_first_open_day() {
        let items = [
            planned(item("k0", 360), "2026-01-12"),
            planned(item("k1", 360), "2026-01-13"),
            urgent(item("m", 300)),
        ];
        let p = plan_week(TODAY, &caps(&[360, 360]), &items);
        assert_eq!(p.unplaced[0].suggest.as_deref(), Some("2026-01-12"));
    }

    #[test]
    fn an_empty_stack_gives_empty_days() {
        let p = plan_week(TODAY, &caps(&WEEK), &[]);
        assert_eq!(p.days.len(), 7);
        assert!(p.days.iter().all(|d| d.load == 0 && d.items.is_empty()));
        assert!(p.changes.is_empty() && p.unplaced.is_empty());
    }
}
