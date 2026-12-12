//! Pure rules of the day: slipped, later, fit to capacity, tomorrow (ST-59 specs RG-ST59-1 to 5,
//! `.ctdd/stories/ST-59/`).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::agenda::{Event, Response};

/// Capacity of a day without a setting: 6 h.
pub const DEFAULT_CAPACITY: u32 = 360;
/// Longest capacity: a whole day.
pub const MAX_CAPACITY: u32 = 1440;

/// A valid calendar date written `YYYY-MM-DD`.
pub fn valid_date(s: &str) -> bool {
    s.len() == 10 && s.parse::<jiff::civil::Date>().is_ok()
}

/// Active and planned for a day before `today`.
pub fn slipped(planned: Option<&str>, active: bool, today: &str) -> bool {
    active && planned.is_some_and(|d| d < today)
}

/// Active and planned for a day after `today`.
pub fn later(planned: Option<&str>, active: bool, today: &str) -> bool {
    active && planned.is_some_and(|d| d > today)
}

/// Length of the longest prefix of `minutes` within `capacity`; at least 1 when not empty, so a
/// first task longer than the day is kept, never pushed alone. A day with no capacity keeps none.
pub fn fits(minutes: &[u32], capacity: u32) -> usize {
    let mut load = 0u64;
    let n = minutes
        .iter()
        .take_while(|m| {
            load += u64::from(**m);
            load <= u64::from(capacity)
        })
        .count();
    if capacity == 0 {
        return 0;
    }
    n.max(minutes.len().min(1))
}

/// The day after `today` (`YYYY-MM-DD`); `None` when `today` is not a date.
pub fn tomorrow(today: &str) -> Option<String> {
    let d: jiff::civil::Date = today.parse().ok()?;
    Some(d.tomorrow().ok()?.to_string())
}

/// Capacity from its stored text; `Err(text)` outside 1 to 1440.
pub fn decode_capacity(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(m @ 1..=MAX_CAPACITY) => Ok(m),
        _ => Err(text.to_string()),
    }
}

/// Capacity of one weekday from its stored text; `Err(text)` outside 0 to 1440 (0 = closed).
pub fn decode_day_capacity(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(m) if m <= MAX_CAPACITY => Ok(m),
        _ => Err(text.to_string()),
    }
}

/// A span of epoch milliseconds, end excluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
}

/// What the calendar says about one date (ST-09 RG-ST09-2, 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayCalendar {
    pub date: String,
    /// Minutes: the base minus the busy time; 0 on a closed day.
    pub capacity: u32,
    /// A base of 0, or an absence overlaps the day.
    pub closed: bool,
    /// Merged counted events, clipped to the day.
    pub busy: Vec<Interval>,
    /// The day minus `busy`; empty on a closed day.
    pub free: Vec<Interval>,
}

/// The local day of `date` in `tz`: 23 or 25 hours on a DST change.
pub fn day_bounds(date: &str, tz: &jiff::tz::TimeZone) -> Option<Interval> {
    let d: jiff::civil::Date = date.parse().ok()?;
    let ms = |d: jiff::civil::Date| Some(d.to_zoned(tz.clone()).ok()?.timestamp().as_millisecond());
    Some(Interval {
        start: ms(d)?,
        end: ms(d.tomorrow().ok()?)?,
    })
}

fn available(e: &Event) -> bool {
    !e.own && !e.free && e.response != Response::Declined
}

/// An event that takes time from the day.
fn counted(e: &Event) -> bool {
    available(e) && !e.all_day
}

/// Capacity, busy and free intervals of `date` (`base` minutes, 0 = closed), from the events
/// overlapping it (any others are ignored). `None` when `date` is not a date.
pub fn calendar_day(
    base: u32,
    date: &str,
    tz: &jiff::tz::TimeZone,
    events: &[Event],
) -> Option<DayCalendar> {
    let win = day_bounds(date, tz)?;
    let overlaps = |e: &&Event| e.start < e.end && e.start < win.end && e.end > win.start;
    let closed = base == 0
        || events
            .iter()
            .filter(overlaps)
            .any(|e| available(e) && e.all_day);
    let mut spans: Vec<Interval> = events
        .iter()
        .filter(overlaps)
        .filter(|e| counted(e))
        .map(|e| Interval {
            start: e.start.max(win.start),
            end: e.end.min(win.end),
        })
        .collect();
    spans.sort_by_key(|i| i.start);
    let mut busy: Vec<Interval> = Vec::new();
    for i in spans {
        match busy.last_mut() {
            Some(last) if i.start <= last.end => last.end = last.end.max(i.end),
            _ => busy.push(i),
        }
    }
    let taken: i64 = busy.iter().map(|i| i.end - i.start).sum();
    let minutes = u32::try_from((taken + 59_999) / 60_000).unwrap_or(u32::MAX);
    let mut free = Vec::new();
    if !closed {
        let mut from = win.start;
        for i in &busy {
            if i.start > from {
                free.push(Interval {
                    start: from,
                    end: i.start,
                });
            }
            from = i.end;
        }
        if from < win.end {
            free.push(Interval {
                start: from,
                end: win.end,
            });
        }
    }
    Some(DayCalendar {
        date: date.to_string(),
        capacity: if closed {
            0
        } else {
            base.saturating_sub(minutes)
        },
        closed,
        busy,
        free,
    })
}

/// Up to `n` consecutive dates from `from`; none when `from` is not a date.
fn dates(from: &str, n: u32) -> Vec<String> {
    let mut dates = Vec::new();
    let mut d: Option<jiff::civil::Date> = from.parse().ok();
    for _ in 0..n {
        let Some(cur) = d else { break };
        dates.push(cur.to_string());
        d = cur.tomorrow().ok();
    }
    dates
}

/// Capacity of each weekday, Monday first.
pub type WeekCaps = [u32; 7];

/// The capacity of `date`'s weekday; `None` when `date` is not a date.
pub(crate) fn base_of(bases: &WeekCaps, date: &str) -> Option<u32> {
    let d: jiff::civil::Date = date.parse().ok()?;
    Some(bases[d.weekday().to_monday_zero_offset().unsigned_abs() as usize])
}

/// Minutes of a date, by date: they replace the weekday capacity.
pub type DayOverrides = BTreeMap<String, u32>;

/// The base of `date`: its override, else its weekday's capacity.
fn base_on(bases: &WeekCaps, overrides: &DayOverrides, date: &str) -> Option<u32> {
    overrides
        .get(date)
        .copied()
        .or_else(|| base_of(bases, date))
}

/// The `n` days from `from` on no events: the weekday capacities.
pub(crate) fn bare_days(
    bases: &WeekCaps,
    overrides: &DayOverrides,
    tz: &jiff::tz::TimeZone,
    from: &str,
    n: u32,
) -> Vec<DayCalendar> {
    dates(from, n)
        .iter()
        .filter_map(|d| calendar_day(base_on(bases, overrides, d)?, d, tz, &[]))
        .collect()
}

/// The `[start, end)` ms covering `n` dates from `from`; `None` when none.
pub fn days_window(from: &str, n: u32, tz: &jiff::tz::TimeZone) -> Option<(i64, i64)> {
    let dates = dates(from, n);
    let (a, b) = (
        day_bounds(dates.first()?, tz)?,
        day_bounds(dates.last()?, tz)?,
    );
    Some((a.start, b.end))
}

/// The calendar of `n` dates from `from` over `events`; with `env`, the events of the other
/// environment are left out.
pub fn days_of(
    mut events: Vec<Event>,
    bases: &WeekCaps,
    overrides: &DayOverrides,
    tz: &jiff::tz::TimeZone,
    from: &str,
    n: u32,
    env: Option<&str>,
) -> Vec<DayCalendar> {
    if let Some(e) = env {
        events.retain(|v| v.environment.as_deref().is_none_or(|x| x == e));
    }
    dates(from, n)
        .iter()
        .filter_map(|d| calendar_day(base_on(bases, overrides, d)?, d, tz, &events))
        .collect()
}

/// `n` consecutive dates from `from`, one live agenda read for all of them.
pub async fn read_days(
    agenda: &dyn crate::agenda::Agenda,
    bases: &WeekCaps,
    overrides: &DayOverrides,
    tz: &jiff::tz::TimeZone,
    from: &str,
    n: u32,
    env: Option<&str>,
) -> Result<Vec<DayCalendar>, crate::agenda::AgendaError> {
    let Some((start, end)) = days_window(from, n, tz) else {
        return Ok(Vec::new());
    };
    let events = agenda.events(start, end).await?;
    Ok(days_of(events, bases, overrides, tz, from, n, env))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slipped_is_active_and_strictly_before_today() {
        let t = "2026-01-15";
        assert!(slipped(Some("2026-01-14"), true, t));
        assert!(!slipped(Some("2026-01-15"), true, t));
        assert!(!slipped(Some("2026-01-14"), false, t));
        assert!(!slipped(None, true, t));
    }

    #[test]
    fn later_is_active_and_strictly_after_today() {
        let t = "2026-01-15";
        assert!(later(Some("2026-01-16"), true, t));
        assert!(!later(Some("2026-01-15"), true, t));
        assert!(!later(Some("2026-01-16"), false, t));
        assert!(!later(None, true, t));
    }

    #[test]
    fn fits_is_the_longest_prefix_within_capacity() {
        assert_eq!(fits(&[], 60), 0);
        assert_eq!(fits(&[30, 30], 60), 2, "load = capacity fits");
        assert_eq!(
            fits(&[30, 30, 1], 60),
            2,
            "one minute over: the last one goes"
        );
        assert_eq!(fits(&[30, 45, 5], 60), 1, "a prefix, not a best packing");
        assert_eq!(
            fits(&[90, 5], 60),
            1,
            "the first task stays even when too long"
        );
        assert_eq!(fits(&[35], 0), 0, "a day off keeps nothing");
    }

    #[test]
    fn tomorrow_crosses_month_and_year() {
        assert_eq!(tomorrow("2026-12-31").as_deref(), Some("2027-01-01"));
        assert_eq!(tomorrow("2026-02-28").as_deref(), Some("2026-03-01"));
        assert_eq!(tomorrow("soon"), None);
    }

    #[test]
    fn capacity_is_one_to_a_day() {
        assert_eq!(decode_capacity("1"), Ok(1));
        assert_eq!(decode_capacity("1440"), Ok(1440));
        assert_eq!(decode_capacity("0"), Err("0".into()));
        assert_eq!(decode_capacity("1441"), Err("1441".into()));
        assert_eq!(decode_capacity("six"), Err("six".into()));
    }

    #[test]
    fn a_date_is_ten_characters_and_real() {
        assert!(valid_date("2026-02-28"));
        assert!(!valid_date("2026-02-30"));
        assert!(!valid_date("20260228"));
        assert!(!valid_date("2026-2-8"));
    }
}
