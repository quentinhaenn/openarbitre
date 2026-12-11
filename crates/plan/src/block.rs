//! Recurring blocks: routines that take minutes from a day (ST-12 RG-ST12-5, `.ctdd/stories/ST-12/`).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{Change, RecordState};
use jiff::civil::Weekday;

pub const MAX_MINUTES: u32 = 1440;
pub const MAX_TITLE: usize = 120;
/// Weekday words, Monday first: bit `i` of a day set is `WORDS[i]`.
pub(crate) const WORDS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const WEEKDAYS: u8 = 0b001_1111;
const DAILY: u8 = 0b111_1111;

/// A block name: `[a-z0-9-]{1,32}`.
pub fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A day set from `weekdays`, `daily` or a comma-separated list of weekday words.
pub fn parse_days(text: &str) -> Option<u8> {
    match text {
        "weekdays" => Some(WEEKDAYS),
        "daily" => Some(DAILY),
        list => list.split(',').try_fold(0, |set, w| {
            WORDS.iter().position(|x| *x == w).map(|i| set | 1 << i)
        }),
    }
}

/// The canonical text of a day set: its words in week order.
pub fn days_text(set: u8) -> String {
    let words: Vec<&str> = (0..7)
        .filter(|i| set & 1 << i != 0)
        .map(|i| WORDS[i])
        .collect();
    words.join(",")
}

/// A recurring block: `minutes` taken on each weekday of `days`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurring {
    pub title: String,
    pub minutes: u32,
    pub days: u8,
    /// `employer` or `personal`.
    pub environment: String,
}

impl Recurring {
    /// The block `plan.block.set` declares; `Err(reason)` when an input is invalid.
    pub fn new(
        name: &str,
        title: Option<&str>,
        minutes: Option<i64>,
        days: Option<&str>,
    ) -> Result<Self, String> {
        if !valid_name(name) {
            return Err(format!("name `{name}` is not 1 to 32 of a-z, 0-9, -"));
        }
        let title = title.unwrap_or(name);
        if title.is_empty() || title.chars().count() > MAX_TITLE {
            return Err(format!("title is 1 to {MAX_TITLE} characters"));
        }
        let minutes = minutes
            .and_then(|m| u32::try_from(m).ok())
            .filter(|m| (1..=MAX_MINUTES).contains(m))
            .ok_or_else(|| format!("minutes is 1 to {MAX_MINUTES}"))?;
        let days = days.unwrap_or("weekdays");
        let days = parse_days(days).ok_or_else(|| {
            format!("days `{days}` is weekdays, daily or a list of mon,tue,wed,thu,fri,sat,sun")
        })?;
        Ok(Self {
            title: title.into(),
            minutes,
            days,
            environment: "employer".into(),
        })
    }

    /// The record fields that store it.
    pub fn changes(&self) -> Vec<Change> {
        vec![
            Change::field("title", self.title.as_bytes()),
            Change::field("minutes", self.minutes.to_string().as_bytes()),
            Change::field("days", days_text(self.days).as_bytes()),
            Change::field("environment", self.environment.as_bytes()),
        ]
    }

    /// The block stored in a record; `Err("field: value")` for the first field that does not decode.
    pub fn decode(st: &RecordState) -> Result<Self, String> {
        let field = |k: &str| st.text(k).ok_or_else(|| format!("{k}: missing"));
        let title = field("title")?;
        if title.is_empty() || title.chars().count() > MAX_TITLE {
            return Err(format!("title: {title}"));
        }
        let m = field("minutes")?;
        let minutes = m
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=MAX_MINUTES).contains(n))
            .ok_or_else(|| format!("minutes: {m}"))?;
        let d = field("days")?;
        let days = parse_days(&d).ok_or_else(|| format!("days: {d}"))?;
        let environment = st.text("environment").unwrap_or_else(|| "employer".into());
        if !["employer", "personal"].contains(&environment.as_str()) {
            return Err(format!("environment: {environment}"));
        }
        Ok(Self {
            title,
            minutes,
            days,
            environment,
        })
    }

    fn on(&self, weekday: Weekday) -> bool {
        self.days & 1 << weekday.to_monday_zero_offset() != 0
    }
}

/// Minutes the blocks take on a `weekday` whose calendar leaves `cal`: never more than `cal`, so
/// a closed day (`cal` 0) takes nothing.
pub fn taken(blocks: &[Recurring], weekday: Weekday, cal: u32) -> u32 {
    let sum: u64 = blocks
        .iter()
        .filter(|b| b.on(weekday))
        .map(|b| u64::from(b.minutes))
        .sum();
    cal.min(u32::try_from(sum).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(minutes: u32, days: &str) -> Recurring {
        Recurring {
            title: "t".into(),
            minutes,
            days: parse_days(days).unwrap(),
            environment: "employer".into(),
        }
    }

    #[test]
    fn days_grammar() {
        assert_eq!(
            days_text(parse_days("weekdays").unwrap()),
            "mon,tue,wed,thu,fri"
        );
        assert_eq!(
            days_text(parse_days("daily").unwrap()),
            "mon,tue,wed,thu,fri,sat,sun"
        );
        assert_eq!(days_text(parse_days("sun,mon,mon").unwrap()), "mon,sun");
        for bad in ["", "monday", "mon,", "mon, tue", "Mon", "weekday", ",mon"] {
            assert_eq!(parse_days(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn names_are_lowercase_words_up_to_32() {
        assert!(valid_name("a"));
        assert!(valid_name("lunch-1"));
        assert!(valid_name(&"a".repeat(32)));
        for bad in ["", "Lunch", "a b", "a_b", "é", &"a".repeat(33)] {
            assert!(!valid_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn new_checks_every_input() {
        let ok = Recurring::new("lunch", None, Some(60), None).unwrap();
        assert_eq!(
            (ok.title.as_str(), ok.minutes, days_text(ok.days).as_str()),
            ("lunch", 60, "mon,tue,wed,thu,fri")
        );
        assert!(Recurring::new("lunch", Some("Lunch"), Some(1), Some("daily")).is_ok());
        assert!(Recurring::new("lunch", None, Some(1440), Some("sat")).is_ok());
        for minutes in [None, Some(0), Some(1441), Some(-1), Some(i64::MAX)] {
            assert!(
                Recurring::new("lunch", None, minutes, None).is_err(),
                "{minutes:?}"
            );
        }
        assert!(Recurring::new("Lunch", None, Some(5), None).is_err());
        assert!(Recurring::new("lunch", None, Some(5), Some("mon,xyz")).is_err());
        assert!(Recurring::new("lunch", Some(""), Some(5), None).is_err());
        assert!(Recurring::new("lunch", Some(&"é".repeat(121)), Some(5), None).is_err());
        assert!(Recurring::new("lunch", Some(&"é".repeat(120)), Some(5), None).is_ok());
    }

    #[test]
    fn taken_is_the_sum_for_the_weekday_capped_by_the_calendar() {
        let wd = [block(30, "weekdays")];
        assert_eq!(taken(&wd, Weekday::Monday, 360), 30);
        assert_eq!(taken(&wd, Weekday::Friday, 360), 30);
        assert_eq!(taken(&wd, Weekday::Saturday, 360), 0, "not a block day");
        let sat = [block(60, "sat")];
        assert_eq!(
            taken(&sat, Weekday::Saturday, 0),
            0,
            "closed day takes nothing"
        );
        let many = [block(200, "mon"), block(200, "mon")];
        assert_eq!(taken(&many, Weekday::Monday, 360), 360, "400 > 360");
        assert_eq!(taken(&many, Weekday::Monday, 400), 400, "exactly the cap");
        assert_eq!(taken(&many, Weekday::Tuesday, 360), 0);
        assert_eq!(taken(&[], Weekday::Monday, 360), 0);
    }
}
