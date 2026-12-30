//! Usage readings, pure (ST-43). Specs: `.ctdd/stories/ST-43/02_specs.md`.

use serde_json::Value;

use crate::key::id;
use crate::launcher::Read;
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

/// A usage-limit rejection read from a transcript (ST-43 US-3): the window, the lift time (s)
/// and the time of the line (ms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitFact {
    pub kind: String,
    pub resets_at_s: u64,
    pub at_ms: u64,
}

const LIFT_BEHIND_MS: u64 = 3_600_000;
const MAX_KIND: usize = 32;

fn is_conversation(v: &Value) -> bool {
    matches!(
        v.get("type").and_then(Value::as_str),
        Some("assistant" | "user")
    ) && v.get("isSidechain") != Some(&Value::Bool(true))
}

fn fact_of(v: &Value) -> Option<LimitFact> {
    let q = v.get("quotaLimits")?;
    let kind = q.get("rateLimitType")?.as_str()?;
    let at_ms = iso_ms(v.get("timestamp")?.as_str()?)?;
    let resets_at_s = q.get("resetsAt")?.as_u64().filter(|r| *r > 0)?;
    let lift_ms = resets_at_s.checked_mul(1000)?;
    let kind_ok = (1..=MAX_KIND).contains(&kind.len())
        && kind
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    let fact = v.get("error")?.as_str()? == "rate_limit"
        && v.get("apiErrorStatus")?.as_u64()? == 429
        && q.get("status")?.as_str()? == "rejected"
        && kind_ok
        && lift_ms >= at_ms.saturating_sub(LIFT_BEHIND_MS)
        && lift_ms <= at_ms + MAX_AHEAD_MS;
    fact.then(|| LimitFact {
        kind: kind.into(),
        resets_at_s,
        at_ms,
    })
}

/// The fact of one transcript line; `None` for anything that is not a strict rejection.
pub fn parse_limit(line: &str) -> Option<LimitFact> {
    fact_of(&serde_json::from_str(line).ok()?)
}

/// The fact of the last conversation line of a transcript tail. A line that is not JSON before
/// one is found (half written, or cut) leaves the answer unread, never "no fact".
pub fn limit_in_tail(tail: &str) -> Read<Option<LimitFact>> {
    for line in tail.lines().rev().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            return Read::Unread;
        };
        if is_conversation(&v) {
            return Read::Seen(fact_of(&v));
        }
    }
    Read::Unread
}

/// `lim-<16 hex>` of the session, the window and the lift time: one id per event.
pub fn event_key(session: &str, kind: &str, resets_at_s: u64) -> String {
    id("lim-", &format!("{session}\0{kind}\0{resets_at_s}"))
}

/// `YYYY-MM-DDTHH:MM:SS[.fff]Z` as ms since the epoch; any other shape is `None`.
pub(crate) fn iso_ms(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    let sep = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];
    if b.len() < 20 || b[b.len() - 1] != b'Z' || sep.iter().any(|(i, c)| b[*i] != *c) {
        return None;
    }
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        t.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| t.parse().ok())?
    };
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, sec) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    let rest = &s[19..s.len() - 1];
    let frac = match rest.strip_prefix('.') {
        _ if rest.is_empty() => 0,
        Some(f) if !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()) => {
            format!("{f:0<3}")[..3].parse::<i64>().ok()?
        }
        _ => return None,
    };
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 59 {
        return None;
    }
    // days since 1970-01-01, civil calendar with a March-based year
    let y = if mo <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from(((days * 24 + h) * 60 + mi) * 60_000 + sec * 1000 + frac).ok()
}

/// `YYYY-MM-DD HH:MM UTC`.
pub fn utc_text(ms: u64) -> String {
    let (days, rem) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    let (h, m) = (rem / 3_600_000, rem / 60_000 % 60);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02} UTC")
}
