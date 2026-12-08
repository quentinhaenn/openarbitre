//! Writing own blocks to `primary` (RG-ST15B-1, 3 to 6, `docs/contract/ST-15b.md`): guard, `If-Match`, no mail.

use std::sync::PoisonError;

use serde_json::{Map, Value, json};

use super::{CALENDARS_URL, CalError, Google};
use crate::eventid::{event_id, well_formed};
use crate::events::{OWN_MARK, WRITTEN, marked_key, own_key};
use crate::http::{Method, Request, pct};

/// The only calendar ever written.
const TARGET: &str = "primary";
const FOCUS_REFUSED: &str = "malformedFocusTimeEvent";

/// What an event was written as: `focusTime` where the account accepts it, else a busy event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    FocusTime,
    Busy,
}

pub struct NewBlock<'a> {
    pub key: &'a str,
    pub title: &'a str,
    /// Epoch ms, `end` excluded; written in whole seconds.
    pub start: i64,
    pub end: i64,
}

/// `None` leaves a field; a span also re-arms the stamp.
#[derive(Default)]
pub struct Change<'a> {
    pub title: Option<&'a str>,
    pub span: Option<(i64, i64)>,
}

/// Whole seconds, rounded down.
fn whole(ms: i64) -> i64 {
    ms.div_euclid(1000) * 1000
}

fn instant(ms: i64) -> Result<Value, CalError> {
    Ok(json!({ "dateTime": super::rfc3339(ms)? }))
}

fn reason_is(body: &Value, reason: &str) -> bool {
    body["error"]["errors"]
        .as_array()
        .is_some_and(|l| l.iter().any(|e| e["reason"] == reason))
}

fn ok(status: u16) -> Result<(), CalError> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(CalError::Refused)
    }
}

impl Google {
    /// The kind of the last block written, `None` before any.
    pub fn kind(&self) -> Option<Kind> {
        *self.kind.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_kind(&self, k: Kind) {
        *self.kind.lock().unwrap_or_else(PoisonError::into_inner) = Some(k);
    }

    /// One call on `primary`; the statuses the flows read are answers, the rest map as reads do.
    fn write_call(
        &self,
        method: Method,
        path: &str,
        json: Option<String>,
        etag: Option<&str>,
        deadline: u64,
    ) -> Result<(u16, Value), CalError> {
        let token = self.access_token(deadline)?;
        let sep = if path.contains('?') { '&' } else { '?' };
        let mail = if method == Method::Get {
            ""
        } else {
            &format!("{sep}sendUpdates=none")
        };
        let req = Request {
            url: format!("{CALENDARS_URL}/{TARGET}/events{path}{mail}"),
            method,
            bearer: Some(&token),
            json,
            headers: etag.map(|e| ("If-Match", e)).into_iter().collect(),
            ..Default::default()
        };
        let r = self.exchange(req, deadline).map_err(|(e, _)| e)?;
        if (200..300).contains(&r.status) || [400, 404, 409, 410, 412].contains(&r.status) {
            let body = serde_json::from_str(&r.body).unwrap_or(Value::Null);
            return Ok((r.status, body));
        }
        Err(super::classify(&r).err().unwrap_or(CalError::Refused))
    }

    /// The event as Google holds it (cancelled ones included); `None` when unknown (404, 410).
    pub fn get(&self, id: &str) -> Result<Option<Value>, CalError> {
        self.fetch(id, self.deadline())
    }

    fn fetch(&self, id: &str, deadline: u64) -> Result<Option<Value>, CalError> {
        let (status, v) =
            self.write_call(Method::Get, &format!("/{}", pct(id)), None, None, deadline)?;
        match status {
            404 | 410 => Ok(None),
            200 => Ok(Some(v)),
            _ => Err(CalError::Refused),
        }
    }

    /// The ownership guard: a live own event, with its etag (RG-ST15B-1).
    fn own_etag(v: &Value, id: &str) -> Result<String, CalError> {
        let etag = v["etag"].as_str().filter(|e| !e.is_empty());
        match (own_key(v), etag) {
            (Some(_), Some(e)) if v["id"] == id && v["status"] != "cancelled" => Ok(e.into()),
            _ => Err(CalError::Refused),
        }
    }

    /// Writes a block; `409` restores a cancelled own event (RG-ST15B-4), never a live or foreign one.
    pub fn insert(&self, b: &NewBlock<'_>) -> Result<(String, Kind), CalError> {
        let (start, end) = (whole(b.start), whole(b.end));
        let id = event_id(b.key)
            .filter(|_| well_formed(b.key) && end > start)
            .ok_or(CalError::Refused)?;
        let deadline = self.deadline();
        let mut body = json!({
            "id": id, "summary": b.title,
            "start": instant(start)?, "end": instant(end)?,
            "transparency": "opaque",
            "reminders": { "useDefault": false },
            "extendedProperties": { "private": { OWN_MARK: b.key, WRITTEN: format!("{start}/{end}") } },
        });
        let mut kind = if self.kind() == Some(Kind::Busy) {
            Kind::Busy
        } else {
            Kind::FocusTime
        };
        let post = |body: &Value| {
            self.write_call(Method::Post, "", Some(body.to_string()), None, deadline)
        };
        if kind == Kind::FocusTime {
            body["eventType"] = json!("focusTime");
        }
        let mut r = post(&body)?;
        if kind == Kind::FocusTime && r.0 == 400 && reason_is(&r.1, FOCUS_REFUSED) {
            self.set_kind(Kind::Busy);
            kind = Kind::Busy;
            body.as_object_mut().map(|o| o.remove("eventType"));
            r = post(&body)?;
        }
        match r.0 {
            409 => self.restore(&id, b.key, body, deadline),
            s => {
                ok(s)?;
                self.set_kind(kind);
                Ok((id, kind))
            }
        }
    }

    /// The id exists: restore it when it is a cancelled event carrying this key's marker.
    fn restore(
        &self,
        id: &str,
        key: &str,
        mut body: Value,
        deadline: u64,
    ) -> Result<(String, Kind), CalError> {
        let v = self.fetch(id, deadline)?.ok_or(CalError::Refused)?;
        let etag = v["etag"].as_str().filter(|e| !e.is_empty());
        let (Some(etag), true) = (
            etag,
            v["status"] == "cancelled" && marked_key(&v) == Some(key),
        ) else {
            return Err(CalError::Refused);
        };
        let obj = body.as_object_mut().ok_or(CalError::Refused)?;
        obj.remove("id");
        obj.remove("eventType");
        obj.insert("status".into(), json!("confirmed"));
        let path = format!("/{}", pct(id));
        let (s, _) = self.write_call(
            Method::Patch,
            &path,
            Some(body.to_string()),
            Some(etag),
            deadline,
        )?;
        ok(s)?;
        let kind = if v["eventType"] == "focusTime" {
            Kind::FocusTime
        } else {
            Kind::Busy
        };
        Ok((id.into(), kind))
    }

    /// Patches an own, live event; anything else is `Refused` before any write.
    pub fn patch(&self, id: &str, c: &Change<'_>) -> Result<(), CalError> {
        let mut body = Map::new();
        if let Some(t) = c.title {
            body.insert("summary".into(), json!(t));
        }
        if let Some((s, e)) = c.span {
            let (s, e) = (whole(s), whole(e));
            if e <= s {
                return Err(CalError::Refused);
            }
            body.insert("start".into(), instant(s)?);
            body.insert("end".into(), instant(e)?);
            body.insert(
                "extendedProperties".into(),
                json!({ "private": { WRITTEN: format!("{s}/{e}") } }),
            );
        }
        let deadline = self.deadline();
        let v = self.fetch(id, deadline)?.ok_or(CalError::Refused)?;
        let etag = Self::own_etag(&v, id)?;
        let json = Some(Value::Object(body).to_string());
        let (s, _) = self.write_call(
            Method::Patch,
            &format!("/{}", pct(id)),
            json,
            Some(&etag),
            deadline,
        )?;
        ok(s)
    }

    /// Deletes an own event; already gone (404, 410 or cancelled with this id's marker) sends nothing.
    pub fn delete(&self, id: &str) -> Result<(), CalError> {
        let deadline = self.deadline();
        let Some(v) = self.fetch(id, deadline)? else {
            return Ok(());
        };
        if v["status"] == "cancelled" {
            let ours = v["id"] == id && marked_key(&v).is_some();
            return ours.then_some(()).ok_or(CalError::Refused);
        }
        let etag = Self::own_etag(&v, id)?;
        let (s, _) = self.write_call(
            Method::Delete,
            &format!("/{}", pct(id)),
            None,
            Some(&etag),
            deadline,
        )?;
        if [404, 410].contains(&s) {
            Ok(())
        } else {
            ok(s)
        }
    }
}
