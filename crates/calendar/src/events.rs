//! `events.list` JSON to `CalEvent` (RG-ST10-1). Pure.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::Value;

use crate::eventid::{event_id, well_formed};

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
    /// Google's `etag`; empty when absent.
    pub etag: String,
    /// The block key, only when `own_key` holds (RG-ST15B-1).
    pub own_key: Option<String>,
    /// The span last written, `[start, end)` epoch ms; `None` when missing or garbled.
    pub written: Option<(i64, i64)>,
}

/// An item Google sent in a shape the mapping refuses; the field is named, never its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatError(pub &'static str);

/// Private extended property marking a block written by the tool.
pub(crate) const OWN_MARK: &str = "openarbitre.block";
/// Private extended property holding `<start>/<end>` epoch ms of the span last written.
pub(crate) const WRITTEN: &str = "openarbitre.written";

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
        etag: item["etag"].as_str().unwrap_or_default().into(),
        own_key: own_key(item),
        written: written(item),
    }))
}

/// The block key when `item` (a list item or a `get`) is an event the tool owns: marker, a
/// well-formed key, `id == event_id(key)`, no recurring instance, organised by the pilot, no
/// other attendee (RG-ST15B-1).
pub fn own_key(item: &Value) -> Option<String> {
    let key = marked_key(item)?;
    let only_me = item["attendees"]
        .as_array()
        .is_none_or(|a| a.iter().all(|x| x["self"] == true));
    (item["recurringEventId"].is_null() && item["organizer"]["self"] == true && only_me)
        .then(|| key.into())
}

/// The marker's key when well formed and `item`'s id is `event_id(key)`.
pub(crate) fn marked_key(item: &Value) -> Option<&str> {
    let key = item["extendedProperties"]["private"][OWN_MARK].as_str()?;
    (well_formed(key) && event_id(key).as_deref() == item["id"].as_str()).then_some(key)
}

/// `<start>/<end>` epoch ms of the stamp, `None` when missing or garbled.
pub fn written(item: &Value) -> Option<(i64, i64)> {
    let (s, e) = item["extendedProperties"]["private"][WRITTEN]
        .as_str()?
        .split_once('/')?;
    Some((s.parse().ok()?, e.parse().ok()?))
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const KEY: &str = "2026-12-08/daily";

    /// An own event as Google lists it; each test spoils one field.
    fn own() -> Value {
        json!({
            "id": event_id(KEY).unwrap(), "etag": "\"e1\"", "summary": "Focus",
            "start": {"dateTime": "2026-12-08T09:00:00Z"}, "end": {"dateTime": "2026-12-08T10:00:00Z"},
            "organizer": {"self": true},
            "extendedProperties": {"private": {OWN_MARK: KEY, WRITTEN: "1796720400000/1796724000000"}},
        })
    }

    fn mapped(item: &Value) -> CalEvent {
        let page = json!({"items": [item]});
        map_page(&page, &TimeZone::UTC).unwrap().remove(0)
    }

    #[test]
    fn an_own_event_gives_key_stamp_and_etag() {
        let e = mapped(&own());
        assert_eq!(e.own_key.as_deref(), Some(KEY));
        assert_eq!(e.written, Some((1_796_720_400_000, 1_796_724_000_000)));
        assert_eq!(e.etag, "\"e1\"");
        assert!(e.own);
        let mut me = own();
        me["attendees"] = json!([{"self": true, "responseStatus": "accepted"}]);
        assert_eq!(own_key(&me).as_deref(), Some(KEY), "the pilot alone");
    }

    #[test]
    fn a_copied_marker_is_marked_but_never_own() {
        let spoil: [(&str, Value); 5] = [
            ("id", json!("someone-elses-meeting")),
            ("recurringEventId", json!("abc")),
            ("organizer", json!({"email": "boss@example.com"})),
            (
                "attendees",
                json!([{"self": true, "responseStatus": "accepted"}, {"email": "x@example.com"}]),
            ),
            ("organizer", Value::Null),
        ];
        for (field, v) in spoil {
            let mut item = own();
            item[field] = v;
            let e = mapped(&item);
            assert_eq!(e.own_key, None, "{field}");
            assert!(e.own, "ST-10 flag unchanged: {field}");
        }
    }

    #[test]
    fn a_bad_key_is_not_own() {
        for key in ["", "2026-13-40/x", "no-slash"] {
            let mut item = own();
            item["extendedProperties"]["private"][OWN_MARK] = json!(key);
            if let Some(id) = event_id(key) {
                item["id"] = json!(id);
            }
            assert_eq!(own_key(&item), None, "{key:?}");
        }
        let mut no_marker = own();
        no_marker["extendedProperties"] = json!({});
        assert_eq!(own_key(&no_marker), None);
    }

    #[test]
    fn a_missing_or_garbled_stamp_is_none() {
        for stamp in [json!("garbled"), json!("1/x"), json!("/5"), json!(7)] {
            let mut item = own();
            item["extendedProperties"]["private"][WRITTEN] = stamp;
            assert_eq!(mapped(&item).written, None);
            assert_eq!(mapped(&item).own_key.as_deref(), Some(KEY));
        }
        let mut item = own();
        item["extendedProperties"]["private"] = json!({OWN_MARK: KEY});
        assert_eq!(mapped(&item).written, None);
    }
}
