//! Pure rules of the day: slipped, later, fit to capacity, tomorrow (ST-59 specs RG-ST59-1 to 5,
//! `.ctdd/stories/ST-59/`).

use alloc::string::{String, ToString};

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
/// first task longer than the day is kept, never pushed alone.
pub fn fits(minutes: &[u32], capacity: u32) -> usize {
    let mut load = 0u64;
    let n = minutes
        .iter()
        .take_while(|m| {
            load += u64::from(**m);
            load <= u64::from(capacity)
        })
        .count();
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
