//! Reading the primary calendar of one account (RG-ST10-2, 3): token refresh and cache, paged
//! `events.list`, error mapping to the port's three kinds.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use crate::credential::Store;
use crate::events::{CalEvent, map_page};
use crate::http::{Request, Response, Transport, TransportError, pct};

const EVENTS_URL: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";
pub(crate) const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// Keys the mapping reads (`events::map_page`).
const FIELDS: &str = "nextPageToken,items(id,status,start,end,transparency,eventType,\
attendees(self,responseStatus),extendedProperties/private)";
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
    /// Reads all-day events as local midnights of this zone.
    zone: TimeZone,
    now: Now,
    /// Access token and its expiry (epoch ms); in memory only.
    token: Mutex<Option<(String, u64)>>,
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
            zone,
            now,
            token: Mutex::new(None),
        }
    }

    /// Events overlapping `[from, to)`, epoch milliseconds.
    pub fn events(&self, from: i64, to: i64) -> Result<Vec<CalEvent>, CalError> {
        if from >= to {
            return Ok(Vec::new());
        }
        let deadline = (self.now)() + BUDGET_MS;
        let (min, max) = (rfc3339(from)?, rfc3339(to)?);
        let mut out: Vec<CalEvent> = Vec::new();
        let mut seen = HashSet::new();
        let mut page: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let token = self.access_token(deadline)?;
            let mut url = format!(
                "{EVENTS_URL}?singleEvents=true&timeMin={}&timeMax={}&maxResults=250&fields={}",
                pct(&min),
                pct(&max),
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
            };
            let body = self.call(req, deadline)?;
            let evs = map_page(&body, &self.zone).map_err(|_| CalError::Refused)?;
            out.extend(evs.into_iter().filter(|e| seen.insert(e.id.clone())));
            match body["nextPageToken"].as_str() {
                Some(t) => page = Some(t.into()),
                None => return Ok(out),
            }
        }
        Err(CalError::Refused)
    }

    /// One call with its own 15 s, clamped to what the budget leaves; the body parsed.
    fn call(&self, mut req: Request<'_>, deadline: u64) -> Result<Value, CalError> {
        let left = deadline.saturating_sub((self.now)());
        if left == 0 {
            return Err(CalError::Unreachable("time budget spent".into()));
        }
        req.timeout_ms = left.min(CALL_MS);
        let r = self.transport.send(&req).map_err(|e| match e {
            TransportError::Unreachable(m) => CalError::Unreachable(m),
            TransportError::Refused => CalError::Refused,
        })?;
        classify(&r)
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
