//! Usage readings, pure (ST-43). Specs: `.ctdd/stories/ST-43/02_specs.md`.

use serde_json::Value;

use crate::refusal::{Refusal, USAGE_INVALID};

/// Alert threshold of the 5-hour window, percent, inclusive.
pub const THETA: f64 = 80.0;
/// A reading older than this is marked old.
pub const A_USAGE_MS: u64 = 15 * 60_000;
/// An unchanged reading younger than this is not written again.
pub const REWRITE_MS: u64 = 60_000;
/// Longest report accepted, bytes.
pub const MAX_REPORT_BYTES: usize = 262_144;
const MAX_AHEAD_MS: u64 = 8 * 86_400_000;

/// One window as the tool gave it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub pct: f64,
    pub resets_at_ms: u64,
}

/// A stored reading and the time (ms) it was stored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stored {
    pub reading: Reading,
    pub at_ms: u64,
}

/// What a report gives; a window it does not give, or gives badly, is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Report {
    pub five_hour: Option<Reading>,
    pub seven_day: Option<Reading>,
}

fn invalid(reason: &str) -> Refusal {
    Refusal::new(USAGE_INVALID, "json", reason)
}

/// Each window is judged alone: `0 <= used_percentage <= 100` and an integer `resets_at` (s)
/// in `(now, now + 8 d]`. Other fields are ignored.
pub fn parse_usage(json: &str, now_ms: u64) -> Result<Report, Refusal> {
    if json.len() > MAX_REPORT_BYTES {
        return Err(invalid("report too long"));
    }
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(json) else {
        return Err(invalid("not a JSON object"));
    };
    let window = |name: &str| {
        let w = root.get("rate_limits")?.get(name)?;
        let pct = w.get("used_percentage")?.as_f64()?;
        let resets_at_ms = w.get("resets_at")?.as_u64()?.checked_mul(1000)?;
        let ahead = resets_at_ms.checked_sub(now_ms).filter(|a| *a > 0)?;
        ((0.0..=100.0).contains(&pct) && ahead <= MAX_AHEAD_MS).then_some(Reading {
            // `-0` reads as `0`
            pct: if pct == 0.0 { 0.0 } else { pct },
            resets_at_ms,
        })
    };
    Ok(Report {
        five_hour: window("five_hour"),
        seven_day: window("seven_day"),
    })
}

/// Whether `new` is written over `stored`: never over a later window, and an unchanged reading
/// not before `REWRITE_MS`.
pub fn should_store(stored: Option<Stored>, new: Reading, now_ms: u64) -> bool {
    let Some(s) = stored else { return true };
    if new.resets_at_ms < s.reading.resets_at_ms {
        return false;
    }
    new != s.reading || now_ms.saturating_sub(s.at_ms) >= REWRITE_MS
}

/// What the interface shows for a window; a percentage exists only in `Value`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gauge {
    Unavailable,
    Reset {
        resets_at_ms: u64,
    },
    Value {
        pct: f64,
        resets_at_ms: u64,
        read_at_ms: u64,
        old: bool,
    },
}

pub fn gauge(stored: Option<Stored>, now_ms: u64) -> Gauge {
    match stored {
        None => Gauge::Unavailable,
        Some(s) if s.reading.resets_at_ms <= now_ms => Gauge::Reset {
            resets_at_ms: s.reading.resets_at_ms,
        },
        Some(s) => Gauge::Value {
            pct: s.reading.pct,
            resets_at_ms: s.reading.resets_at_ms,
            read_at_ms: s.at_ms,
            old: now_ms.saturating_sub(s.at_ms) > A_USAGE_MS,
        },
    }
}

pub fn high_usage(pct: f64) -> bool {
    pct >= THETA
}

/// `<provider>-five_hour-<resets_at in s>`: one alert per window.
pub fn alert_key(provider: &str, resets_at_ms: u64) -> String {
    format!("{provider}-five_hour-{}", resets_at_ms / 1000)
}
