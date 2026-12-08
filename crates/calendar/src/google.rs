//! Reading the calendars of one account (RG-ST10-2, 3): token refresh and cache, paged
//! `events.list`, error mapping to the port's three kinds.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use crate::credential::Store;
use crate::events::{CalEvent, map_page};
use crate::http::{Request, Response, Transport, TransportError, pct};

mod write;
pub use write::{Change, Kind, NewBlock};

const CALENDARS_URL: &str = "https://www.googleapis.com/calendar/v3/calendars";
const LIST_URL: &str =
    "https://www.googleapis.com/calendar/v3/users/me/calendarList?fields=items(id)";
pub(crate) const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// Keys the mapping reads (`events::map_page`).
const FIELDS: &str = "nextPageToken,items(id,etag,status,summary,start,end,transparency,eventType,\
recurringEventId,organizer(self),attendees(self,responseStatus),extendedProperties/private)";
/// One `events` call, credential read and refresh included (below ST-11's 60 s watchdog).
const BUDGET_MS: u64 = 40_000;
const CALL_MS: u64 = 15_000;
/// ponytail: 10 pages of 250 = 2 500 events per read; beyond it `Refused`, never truncated.
const MAX_PAGES: usize = 10;
/// A token is renewed this long before it expires.
const SKEW_MS: u64 = 60_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalError {
    Unreachable(String),
    CredentialsUnavailable,
    Refused,
}

type Now = Box<dyn Fn() -> u64 + Send + Sync>;

pub struct Google {
    transport: Box<dyn Transport>,
    store: Store,
    account: String,
    /// Calendar ids read (`primary` by default).
    calendars: Vec<String>,
    /// Reads all-day events as local midnights of this zone.
    zone: TimeZone,
    now: Now,
    /// Access token and its expiry (epoch ms); in memory only.
    token: Mutex<Option<(String, u64)>>,
    /// Kind of the last block written; `Busy` once Google refused `focusTime` (D-2).
    kind: Mutex<Option<Kind>>,
}

impl Google {
    pub fn new(
        transport: Box<dyn Transport>,
        store: Store,
        account: &str,
        zone: TimeZone,
        now: Now,
    ) -> Self {
        Self {
            transport,
            store,
            account: account.into(),
            calendars: vec!["primary".into()],
            zone,
            now,
            token: Mutex::new(None),
            kind: Mutex::new(None),
        }
    }

    /// Reads these calendars instead of `primary` (RG-84-2).
    pub fn with_calendars(mut self, calendars: Vec<String>) -> Self {
        self.calendars = calendars;
        self
    }

    /// Events overlapping `[from, to)`, epoch milliseconds, of every selected calendar.
    pub fn events(&self, from: i64, to: i64) -> Result<Vec<CalEvent>, CalError> {
        self.events_until(from, to, self.deadline())
    }

    /// `events` under a deadline (epoch ms) the caller shares; a calendar Google does not
    /// know (404) is skipped, `Refused` only when every selected one is unknown.
    pub fn events_until(
        &self,
        from: i64,
        to: i64,
        deadline: u64,
    ) -> Result<Vec<CalEvent>, CalError> {
        if from >= to {
            return Ok(Vec::new());
        }
        let (min, max) = (rfc3339(from)?, rfc3339(to)?);
        let mut out = Vec::new();
        let mut unknown = 0;
        for cal in &self.calendars {
            match self.calendar_events(cal, &min, &max, deadline) {
                Ok(e) => out.extend(e),
                Err((CalError::Refused, 404)) => unknown += 1,
                Err((e, _)) => return Err(e),
            }
        }
        if unknown > 0 && unknown == self.calendars.len() {
            return Err(CalError::Refused);
        }
        Ok(out)
    }

    /// The end of a read started now (epoch ms): what callers share via `events_until`.
    pub fn deadline(&self) -> u64 {
        (self.now)() + BUDGET_MS
    }

    fn calendar_events(
        &self,
        cal: &str,
        min: &str,
        max: &str,
        deadline: u64,
    ) -> Result<Vec<CalEvent>, (CalError, u16)> {
        let mut out: Vec<CalEvent> = Vec::new();
        let mut seen = HashSet::new();
        let mut page: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let token = self.access_token(deadline).map_err(|e| (e, 0))?;
            let mut url = format!(
                "{CALENDARS_URL}/{}/events?singleEvents=true&timeMin={}&timeMax={}&maxResults=250&fields={}",
                pct(cal),
                pct(min),
                pct(max),
                pct(FIELDS)
            );
            if let Some(p) = &page {
                url += &format!("&pageToken={}", pct(p));
            }
            let req = Request {
                url,
                bearer: Some(&token),
                form: vec![],
                timeout_ms: 0,
                ..Default::default()
            };
            let body = self.call_status(req, deadline)?;
            let evs = map_page(&body, &self.zone).map_err(|_| (CalError::Refused, 0))?;
            out.extend(evs.into_iter().filter(|e| seen.insert(e.id.clone())));
            match body["nextPageToken"].as_str() {
                Some(t) => page = Some(t.into()),
                None => return Ok(out),
            }
        }
        Err((CalError::Refused, 0))
    }

    /// Ids of the account's calendars: the live probe of ST-84 A-1 (is `calendarList` open to
    /// the `calendar.events` scope?). Not wired to any action.
    pub fn calendar_list(&self) -> Result<Vec<String>, CalError> {
        let deadline = (self.now)() + BUDGET_MS;
        let token = self.access_token(deadline)?;
        let req = Request {
            url: LIST_URL.into(),
            bearer: Some(&token),
            form: vec![],
            timeout_ms: 0,
            ..Default::default()
        };
        let body = self.call(req, deadline)?;
        let items = body["items"].as_array().ok_or(CalError::Refused)?;
        Ok(items
            .iter()
            .filter_map(|i| i["id"].as_str().map(String::from))
            .collect())
    }

    /// One call with its own 15 s, clamped to what the budget leaves; the body parsed.
    fn call(&self, req: Request<'_>, deadline: u64) -> Result<Value, CalError> {
        self.call_status(req, deadline).map_err(|(e, _)| e)
    }

    /// `call`, with the HTTP status beside the error (0 when none was received).
    fn call_status(&self, req: Request<'_>, deadline: u64) -> Result<Value, (CalError, u16)> {
        let r = self.exchange(req, deadline)?;
        classify(&r).map_err(|e| (e, r.status))
    }

    /// The raw answer of one bounded call; transport failures only.
    fn exchange(&self, mut req: Request<'_>, deadline: u64) -> Result<Response, (CalError, u16)> {
        let left = deadline.saturating_sub((self.now)());
        if left == 0 {
            return Err((CalError::Unreachable("time budget spent".into()), 0));
        }
        req.timeout_ms = left.min(CALL_MS);
        self.transport.send(&req).map_err(|e| {
            let e = match e {
                TransportError::Unreachable(m) => CalError::Unreachable(m),
                TransportError::Refused => CalError::Refused,
            };
            (e, 0)
        })
    }

    /// The cached token, or a fresh one from the stored refresh token.
    fn access_token(&self, deadline: u64) -> Result<String, CalError> {
        let mut cache = self.token.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((t, exp)) = &*cache
            && (self.now)() + SKEW_MS < *exp
        {
            return Ok(t.clone());
        }
        let mut cred = match self.store.load(&self.account) {
            Ok(Some(c)) => c,
            _ => return Err(CalError::CredentialsUnavailable),
        };
        let mut form = vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", cred.refresh_token.as_str()),
            ("client_id", cred.client_id.as_str()),
        ];
        if let Some(s) = &cred.client_secret {
            form.push(("client_secret", s));
        }
        let req = Request {
            url: TOKEN_URL.into(),
            bearer: None,
            form,
            timeout_ms: 0,
            ..Default::default()
        };
        let body = self.call(req, deadline)?;
        let token = body["access_token"].as_str().ok_or(CalError::Refused)?;
        let life = body["expires_in"].as_u64().ok_or(CalError::Refused)?;
        // Google may rotate the refresh token; one without a new value keeps the old.
        if let Some(new) = body["refresh_token"]
            .as_str()
            .filter(|n| *n != cred.refresh_token)
        {
            cred.refresh_token = new.into();
            let _ = self.store.save(&self.account, &cred);
        }
        *cache = Some((token.into(), (self.now)() + life * 1000));
        Ok(token.into())
    }
}

fn rfc3339(ms: i64) -> Result<String, CalError> {
    let t = Timestamp::from_millisecond(ms).map_err(|_| CalError::Refused)?;
    Ok(t.to_string())
}

/// RG-ST10-3: the status and Google's error reason decide the port error.
fn classify(r: &Response) -> Result<Value, CalError> {
    let body: Result<Value, _> = serde_json::from_str(&r.body);
    if (200..300).contains(&r.status) {
        return body.map_err(|_| CalError::Refused);
    }
    let body = body.unwrap_or(Value::Null);
    let rate = |b: &Value| {
        b["error"]["errors"].as_array().is_some_and(|l| {
            l.iter().any(|e| {
                [
                    "rateLimitExceeded",
                    "userRateLimitExceeded",
                    "quotaExceeded",
                ]
                .contains(&e["reason"].as_str().unwrap_or_default())
            })
        })
    };
    // The token endpoint answers `{"error": "invalid_grant"}`, the API an object.
    if body["error"] == "invalid_grant" {
        return Err(CalError::CredentialsUnavailable);
    }
    Err(match r.status {
        429 | 500..=599 => CalError::Unreachable(format!("HTTP {}", r.status)),
        403 if rate(&body) => CalError::Unreachable("HTTP 403 rate limit".into()),
        401 | 403 => CalError::CredentialsUnavailable,
        _ => CalError::Refused,
    })
}
