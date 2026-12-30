//! Calendar snapshot (ST-180): the stored events a read answers from. Record
//! `plan/snapshot/calendar`; the fetcher is `wiring/calendar_snapshot.rs`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anvil_core::{
    Clock, Context, Status, Store, Value, decode as decode_value, encode as encode_value,
};

use crate::agenda::{Agenda, AgendaError, Event, Response};
use crate::day;

/// Record category and id of the one merged snapshot (both environments).
pub const CATEGORY: &str = "snapshot";
pub const KEY: &str = "calendar";

/// Canonical JSON of the `Event` fields only.
pub fn encode(events: &[Event]) -> String {
    let rows = events
        .iter()
        .map(|e| {
            let mut o = BTreeMap::new();
            o.insert("id".to_string(), Value::Str(e.id.clone()));
            o.insert("start".to_string(), Value::Int(e.start));
            o.insert("end".to_string(), Value::Int(e.end));
            o.insert("all_day".to_string(), Value::Bool(e.all_day));
            o.insert("response".to_string(), Value::Str(word(e.response).into()));
            o.insert("free".to_string(), Value::Bool(e.free));
            o.insert("own".to_string(), Value::Bool(e.own));
            o.insert("title".to_string(), Value::Str(e.title.clone()));
            if let Some(env) = &e.environment {
                o.insert("environment".to_string(), Value::Str(env.clone()));
            }
            Value::Object(o)
        })
        .collect();
    encode_value(&Value::List(rows))
}

fn word(r: Response) -> &'static str {
    match r {
        Response::Accepted => "accepted",
        Response::Tentative => "tentative",
        Response::NoResponse => "no_response",
        Response::Declined => "declined",
    }
}

fn response(w: &str) -> Option<Response> {
    Some(match w {
        "accepted" => Response::Accepted,
        "tentative" => Response::Tentative,
        "no_response" => Response::NoResponse,
        "declined" => Response::Declined,
        _ => return None,
    })
}

fn row(v: &Value) -> Option<Event> {
    let Value::Object(o) = v else { return None };
    let text = |k: &str| match o.get(k) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    };
    let int = |k: &str| match o.get(k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    };
    let flag = |k: &str| match o.get(k) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    };
    let environment = match o.get("environment") {
        None => None,
        Some(Value::Str(s)) => Some(s.clone()),
        Some(_) => return None,
    };
    Some(Event {
        id: text("id")?,
        start: int("start")?,
        end: int("end")?,
        all_day: flag("all_day")?,
        response: response(&text("response")?)?,
        free: flag("free")?,
        own: flag("own")?,
        title: text("title")?,
        environment,
    })
}

/// Inverse of `encode`; `None` when the text is not one.
pub fn decode(body: &str) -> Option<Vec<Event>> {
    let Value::List(rows) = decode_value(body)? else {
        return None;
    };
    rows.iter().map(row).collect()
}

/// `[start, end)` ms refreshed: local midnight yesterday to local midnight 15 days on.
pub fn window(clock: &dyn Clock) -> Option<(i64, i64)> {
    let tz = clock.timezone();
    let now = jiff::Timestamp::from_millisecond(i64::try_from(clock.now()).ok()?).ok()?;
    let today = now.to_zoned(tz.clone()).date();
    let first = day::day_bounds(&today.yesterday().ok()?.to_string(), &tz)?;
    let last = day::day_bounds(
        &today
            .checked_add(jiff::Span::new().days(14))
            .ok()?
            .to_string(),
        &tz,
    )?;
    Some((first.start, last.end))
}

/// Events overlapping `[from, to)`: the live read for a plain agenda, else the stored snapshot
/// (`AgendaError::Empty` when absent, of other accounts or unreadable). Never calls `events` on a
/// snapshotted agenda.
pub(crate) async fn events<S: Store>(
    ctx: &Context<'_, S>,
    agenda: &dyn Agenda,
    from: i64,
    to: i64,
) -> Result<Vec<Event>, AgendaError> {
    if !agenda.snapshotted() {
        return agenda.events(from, to).await;
    }
    let st = ctx
        .store
        .state(CATEGORY, KEY)
        .await
        .map_err(|_| AgendaError::Empty)?
        .filter(|s| s.status == Status::Present)
        .filter(|s| s.text("account").as_deref() == Some(agenda.account().as_str()))
        .ok_or(AgendaError::Empty)?;
    let mut all = decode(&st.text("body").unwrap_or_default()).ok_or(AgendaError::Empty)?;
    all.retain(|e| e.start < to && e.end > from);
    Ok(all)
}

/// Effective calendar snapshot age in milliseconds on a refresh (ST-249).
pub fn max_age(input: Option<i64>) -> u64 {
    input.and_then(|n| u64::try_from(n).ok()).unwrap_or(120_000)
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    #[test]
    fn zero_refresh_age_is_distinct_from_absent_or_invalid() {
        assert_eq!(max_age(None), 120_000);
        assert_eq!(max_age(Some(-1)), 120_000);
        assert_eq!(max_age(Some(0)), 0);
        assert_eq!(max_age(Some(999)), 999);
    }
}
