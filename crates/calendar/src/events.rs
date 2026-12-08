//! `events.list` JSON to `CalEvent` (RG-ST10-1). Pure.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalResponse {
    Accepted,
    Tentative,
    NoResponse,
    Declined,
}

/// Same eight fields as the port's `Event`; `end` excluded, epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalEvent {
    pub id: String,
    /// Google's summary, cleaned (`clean_title`); empty when Google sends none.
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    pub response: CalResponse,
    pub free: bool,
    pub own: bool,
}

/// An item Google sent in a shape the mapping refuses; the field is named, never its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatError(pub &'static str);

/// Private extended property marking a block written by the tool.
const OWN_MARK: &str = "openarbitre.block";

/// Events of one `events.list` response; cancelled items are dropped.
pub fn map_page(body: &Value, zone: &TimeZone) -> Result<Vec<CalEvent>, FormatError> {
    let items = match body.get("items") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(a)) => a,
        Some(_) => return Err(FormatError("items")),
    };
    let mut out = Vec::new();
    for item in items {
        out.extend(map_item(item, zone)?);
    }
    Ok(out)
}

fn map_item(item: &Value, zone: &TimeZone) -> Result<Option<CalEvent>, FormatError> {
    if item["status"] == "cancelled" {
        return Ok(None);
    }
    let id = item["id"].as_str().ok_or(FormatError("id"))?;
    let (start, end, all_day) = span(item, zone)?;
    Ok(Some(CalEvent {
        id: id.into(),
        title: clean_title(item["summary"].as_str().unwrap_or_default()),
        start,
        end,
        all_day,
        response: response(item)?,
        free: item["transparency"] == "transparent" || item["eventType"] == "workingLocation",
        own: !item["extendedProperties"]["private"][OWN_MARK].is_null(),
    }))
}

/// Longest title kept, in characters.
const TITLE_MAX: usize = 200;

/// Control characters dropped, 200 characters at most.
fn clean_title(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .take(TITLE_MAX)
        .collect()
}

/// `(start, end, all_day)`: instants as given, or local midnights of `zone` for dates.
fn span(item: &Value, zone: &TimeZone) -> Result<(i64, i64, bool), FormatError> {
    let (s, e) = (&item["start"], &item["end"]);
    let (start, end, all_day) = match (s["dateTime"].as_str(), e["dateTime"].as_str()) {
        (Some(a), Some(b)) => (instant(a)?, instant(b)?, false),
        (None, None) => match (s["date"].as_str(), e["date"].as_str()) {
            (Some(a), Some(b)) => (midnight(a, zone)?, midnight(b, zone)?, true),
            _ => return Err(FormatError("start")),
        },
        _ => return Err(FormatError("start")),
    };
    if end <= start {
        return Err(FormatError("end"));
    }
    Ok((start, end, all_day))
}

fn instant(s: &str) -> Result<i64, FormatError> {
    let t: Timestamp = s.parse().map_err(|_| FormatError("dateTime"))?;
    Ok(t.as_millisecond())
}

fn midnight(s: &str, zone: &TimeZone) -> Result<i64, FormatError> {
    let d: Date = s.parse().map_err(|_| FormatError("date"))?;
    let z = d.to_zoned(zone.clone()).map_err(|_| FormatError("date"))?;
    Ok(z.timestamp().as_millisecond())
}

/// The pilot's own answer: the attendee with `self`; none means the pilot's own event.
fn response(item: &Value) -> Result<CalResponse, FormatError> {
    let attendees = match &item["attendees"] {
        Value::Null => return Ok(CalResponse::Accepted),
        Value::Array(a) => a,
        _ => return Err(FormatError("attendees")),
    };
    let Some(me) = attendees.iter().find(|a| a["self"] == true) else {
        return Ok(CalResponse::Accepted);
    };
    match me["responseStatus"].as_str() {
        Some("accepted") => Ok(CalResponse::Accepted),
        Some("tentative") => Ok(CalResponse::Tentative),
        Some("declined") => Ok(CalResponse::Declined),
        Some("needsAction") => Ok(CalResponse::NoResponse),
        _ => Err(FormatError("responseStatus")),
    }
}
