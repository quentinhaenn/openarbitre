//! RG-ST10-2, 3 and 8 (cases 20 to 27, 34, 54, 55) on a fake transport and a fake clock.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use arbitre_calendar::http::{Request, Response, Transport, TransportError};
use arbitre_calendar::{CalError, Credential, Google, Store};
use jiff::tz::TimeZone;

const FROM: i64 = 1_796_601_600_000; // 2026-12-07T00:00:00Z
const TO: i64 = 1_796_688_000_000; // 2026-12-08T00:00:00Z

fn fixture(name: &str) -> String {
    let p = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(p).expect("fixture")
}

#[derive(Clone, Debug)]
struct Seen {
    url: String,
    bearer: Option<String>,
    form: Vec<(String, String)>,
    timeout_ms: u64,
}

type Answer = Result<(u16, String), TransportError>;

struct Fake {
    seen: Arc<Mutex<Vec<Seen>>>,
    clock: Arc<AtomicU64>,
    /// Time one call takes; a call whose timeout is shorter ends at its timeout, unreachable.
    cost: u64,
    answer: Box<dyn Fn(&Seen) -> Answer + Send + Sync>,
}

impl Transport for Fake {
    fn send(&self, r: &Request<'_>) -> Result<Response, TransportError> {
        let s = Seen {
            url: r.url.clone(),
            bearer: r.bearer.map(String::from),
            form: r
                .form
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            timeout_ms: r.timeout_ms,
        };
        self.seen.lock().unwrap().push(s.clone());
        if self.cost > r.timeout_ms {
            self.clock.fetch_add(r.timeout_ms, Ordering::SeqCst);
            return Err(TransportError::Unreachable("timeout".into()));
        }
        self.clock.fetch_add(self.cost, Ordering::SeqCst);
        (self.answer)(&s).map(|(status, body)| Response { status, body })
    }
}

struct Rig {
    google: Google,
    seen: Arc<Mutex<Vec<Seen>>>,
    clock: Arc<AtomicU64>,
    store: Store,
}

fn cred(refresh: &str) -> Credential {
    Credential {
        client_id: "cid.example".into(),
        client_secret: Some("csecret".into()),
        refresh_token: refresh.into(),
    }
}

fn rig(account: &str, cost: u64, answer: impl Fn(&Seen) -> Answer + Send + Sync + 'static) -> Rig {
    let store = Store::memory();
    store.save("a@example.com", &cred("RT-a")).unwrap();
    store.save("b@example.com", &cred("RT-b")).unwrap();
    rig_on(store, account, cost, answer)
}

fn rig_on(
    store: Store,
    account: &str,
    cost: u64,
    answer: impl Fn(&Seen) -> Answer + Send + Sync + 'static,
) -> Rig {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let clock = Arc::new(AtomicU64::new(1_000_000));
    let fake = Fake {
        seen: seen.clone(),
        clock: clock.clone(),
        cost,
        answer: Box::new(answer),
    };
    let c = clock.clone();
    let google = Google::new(
        Box::new(fake),
        store.clone(),
        account,
        TimeZone::UTC,
        Box::new(move || c.load(Ordering::SeqCst)),
    );
    Rig {
        google,
        seen,
        clock,
        store,
    }
}

/// Token endpoint answers `token.json`; the events endpoint answers `events(url)`.
fn route(events: impl Fn(&Seen) -> Answer + Send + Sync + 'static) -> impl Fn(&Seen) -> Answer {
    move |s| {
        if s.url.starts_with("https://oauth2.googleapis.com/token") {
            Ok((200, fixture("token")))
        } else {
            events(s)
        }
    }
}

fn events_calls(r: &Rig) -> Vec<Seen> {
    let all = r.seen.lock().unwrap().clone();
    all.into_iter()
        .filter(|s| s.url.contains("/events?"))
        .collect()
}

fn token_calls(r: &Rig) -> Vec<Seen> {
    let all = r.seen.lock().unwrap().clone();
    all.into_iter()
        .filter(|s| s.url.contains("/token"))
        .collect()
}

fn pages() -> impl Fn(&Seen) -> Answer {
    route(|s| {
        if s.url.contains("pageToken=") {
            Ok((200, fixture("page2")))
        } else {
            Ok((200, fixture("page1")))
        }
    })
}

#[test]
fn cases_20_24_pages_are_followed_and_a_repeated_id_is_returned_once() {
    let r = rig("a@example.com", 0, pages());
    let ids: Vec<_> = r
        .google
        .events(FROM, TO)
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, ["a1", "a2", "a3"]);
    let calls = events_calls(&r);
    assert_eq!(calls.len(), 2);
    assert!(!calls[0].url.contains("pageToken"));
    assert!(
        calls[1].url.ends_with("&pageToken=tok%202%2F%2B"),
        "{}",
        calls[1].url
    );
}

#[test]
fn case_21_the_eleventh_page_is_refused_not_truncated() {
    let r = rig("a@example.com", 0, route(|_| Ok((200, fixture("page1")))));
    assert_eq!(r.google.events(FROM, TO), Err(CalError::Refused));
    assert_eq!(events_calls(&r).len(), 10);
}

#[test]
fn case_22_the_request_is_the_primary_calendar_single_events_for_the_window() {
    let r = rig("a@example.com", 0, route(|_| Ok((200, "{}".into()))));
    r.google.events(FROM, TO).unwrap();
    let call = &events_calls(&r)[0];
    let (base, query) = call.url.split_once('?').unwrap();
    assert_eq!(
        base,
        "https://www.googleapis.com/calendar/v3/calendars/primary/events"
    );
    let q: Vec<&str> = query.split('&').collect();
    for want in [
        "singleEvents=true",
        "timeMin=2026-12-07T00%3A00%3A00Z",
        "timeMax=2026-12-08T00%3A00%3A00Z",
        "maxResults=250",
    ] {
        assert!(q.contains(&want), "{want} in {q:?}");
    }
    assert_eq!(call.bearer.as_deref(), Some("at-1"));
}

#[test]
fn case_23_an_empty_or_reversed_window_makes_no_call() {
    let r = rig("a@example.com", 0, route(|_| Ok((200, "{}".into()))));
    assert_eq!(r.google.events(FROM, FROM), Ok(vec![]));
    assert_eq!(r.google.events(TO, FROM), Ok(vec![]));
    assert!(r.seen.lock().unwrap().is_empty());
}

#[test]
fn case_24b_the_budget_ends_the_read_at_40_seconds_not_150() {
    let r = rig("a@example.com", 15_000, pages());
    let start = r.clock.load(Ordering::SeqCst);
    assert!(matches!(
        r.google.events(FROM, TO),
        Err(CalError::Unreachable(_))
    ));
    assert_eq!(r.clock.load(Ordering::SeqCst) - start, 40_000);
    let timeouts: Vec<u64> = r
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|s| s.timeout_ms)
        .collect();
    // token and first page at 15 s each, the second page clamped to the 10 s left.
    assert_eq!(timeouts, [15_000, 15_000, 10_000]);
}

fn read(status: u16, body: &str) -> Result<usize, CalError> {
    let body = body.to_string();
    let r = rig(
        "a@example.com",
        0,
        route(move |_| Ok((status, body.clone()))),
    );
    r.google.events(FROM, TO).map(|e| e.len())
}

fn reason(r: &str) -> String {
    format!("{{\"error\": {{\"code\": 403, \"errors\": [{{\"reason\": \"{r}\"}}]}}}}")
}

#[test]
fn case_25_each_row_of_the_error_table() {
    let unreachable = |r: Result<usize, CalError>| matches!(r, Err(CalError::Unreachable(_)));
    assert!(unreachable(read(500, "")));
    assert!(unreachable(read(503, "{}")));
    assert!(unreachable(read(429, "{}")));
    for why in [
        "rateLimitExceeded",
        "userRateLimitExceeded",
        "quotaExceeded",
    ] {
        assert!(unreachable(read(403, &reason(why))), "{why}");
    }
    assert_eq!(read(401, "{}"), Err(CalError::CredentialsUnavailable));
    for why in ["insufficientPermissions", "accessNotConfigured"] {
        assert_eq!(
            read(403, &reason(why)),
            Err(CalError::CredentialsUnavailable),
            "{why}"
        );
    }
    for s in [400, 404, 410] {
        assert_eq!(read(s, "{}"), Err(CalError::Refused), "{s}");
    }
    assert_eq!(read(200, "<html>"), Err(CalError::Refused));
    let bad_item = r#"{"items": [{"id": "x", "start": {"dateTime": "2026-12-07T10:00:00Z"}}]}"#;
    assert_eq!(read(200, bad_item), Err(CalError::Refused));
    assert_eq!(read(200, r#"{"items": []}"#), Ok(0));
}

#[test]
fn case_25_transport_failures_and_credentials_that_cannot_be_read() {
    let down = rig("a@example.com", 0, |_| {
        Err(TransportError::Unreachable("curl exited with 7".into()))
    });
    assert_eq!(
        down.google.events(FROM, TO),
        Err(CalError::Unreachable("curl exited with 7".into()))
    );
    let refused = rig("a@example.com", 0, |_| Err(TransportError::Refused));
    assert_eq!(refused.google.events(FROM, TO), Err(CalError::Refused));
    // the index names nobody: no credential, no call
    let none = rig("ghost@example.com", 0, route(|_| Ok((200, "{}".into()))));
    assert_eq!(
        none.google.events(FROM, TO),
        Err(CalError::CredentialsUnavailable)
    );
    assert!(none.seen.lock().unwrap().is_empty());
}

#[test]
fn case_26_invalid_grant_is_credentials_and_keeps_the_credential() {
    let revoked = Arc::new(Mutex::new(true));
    let flag = revoked.clone();
    let r = rig("a@example.com", 0, move |s| {
        if s.url.contains("/token") && *flag.lock().unwrap() {
            return Ok((400, r#"{"error": "invalid_grant", "error_description": "Token has been expired or revoked."}"#.into()));
        }
        route(|_| Ok((200, "{}".into())))(s)
    });
    assert_eq!(
        r.google.events(FROM, TO),
        Err(CalError::CredentialsUnavailable)
    );
    assert_eq!(r.store.list().unwrap(), ["a@example.com", "b@example.com"]);
    *revoked.lock().unwrap() = false;
    assert_eq!(r.google.events(FROM, TO), Ok(vec![]));
}

#[test]
fn case_34_the_token_is_cached_until_a_minute_before_it_expires() {
    let r = rig("a@example.com", 0, route(|_| Ok((200, "{}".into()))));
    r.google.events(FROM, TO).unwrap();
    r.clock.fetch_add(10_000, Ordering::SeqCst);
    r.google.events(FROM, TO).unwrap();
    assert_eq!(token_calls(&r).len(), 1);
    // expires_in 3599 s: 3 540 s later fewer than 60 s remain
    r.clock.fetch_add(3_540_000, Ordering::SeqCst);
    r.google.events(FROM, TO).unwrap();
    assert_eq!(token_calls(&r).len(), 2);
}

#[test]
fn a_rotated_refresh_token_replaces_the_stored_one_and_none_keeps_it() {
    let n = Arc::new(AtomicU64::new(0));
    let c = n.clone();
    let r = rig("a@example.com", 0, move |s| {
        if s.url.contains("/token") {
            let k = c.fetch_add(1, Ordering::SeqCst);
            let body = if k == 0 {
                r#"{"access_token": "t0", "expires_in": 10, "refresh_token": "RT-new"}"#
            } else {
                r#"{"access_token": "t1", "expires_in": 3599}"#
            };
            return Ok((200, body.into()));
        }
        Ok((200, "{}".into()))
    });
    for _ in 0..3 {
        r.google.events(FROM, TO).unwrap();
        r.clock.fetch_add(100_000, Ordering::SeqCst);
    }
    let tokens: Vec<String> = token_calls(&r)
        .iter()
        .map(|s| form(s, "refresh_token"))
        .collect();
    // the 2nd refresh uses the rotated token; the 3rd answer had none, token t1 is still cached
    assert_eq!(tokens, ["RT-a", "RT-new"]);
}

fn form(s: &Seen, key: &str) -> String {
    s.form
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

#[test]
fn case_55_a_read_requests_with_that_accounts_refresh_token() {
    for (account, want) in [("a@example.com", "RT-a"), ("b@example.com", "RT-b")] {
        let r = rig(account, 0, route(|_| Ok((200, "{}".into()))));
        r.google.events(FROM, TO).unwrap();
        let t = &token_calls(&r)[0];
        assert_eq!(form(t, "refresh_token"), want);
        assert_eq!(form(t, "grant_type"), "refresh_token");
        assert_eq!(form(t, "client_id"), "cid.example");
        assert_eq!(form(t, "client_secret"), "csecret");
    }
}

#[test]
fn a_client_without_secret_sends_none() {
    let store = Store::memory();
    let mut c = cred("RT-a");
    c.client_secret = None;
    store.save("a@example.com", &c).unwrap();
    let r = rig_on(store, "a@example.com", 0, route(|_| Ok((200, "{}".into()))));
    r.google.events(FROM, TO).unwrap();
    assert!(
        token_calls(&r)[0]
            .form
            .iter()
            .all(|(k, _)| k != "client_secret")
    );
}
fn with_calendars(mut r: Rig, ids: &[&str]) -> Rig {
    let g = r.google;
    r.google = g.with_calendars(ids.iter().map(|s| s.to_string()).collect());
    r
}

/// One event `id` whose summary is `title`, as an `events.list` page.
fn page_of(id: &str, title: &str) -> String {
    format!(
        r#"{{"items":[{{"id":"{id}","status":"confirmed","summary":"{title}","start":{{"dateTime":"2026-12-07T09:00:00Z"}},"end":{{"dateTime":"2026-12-07T10:00:00Z"}}}}]}}"#
    )
}

#[test]
fn st84_each_selected_calendar_is_read_and_the_id_is_encoded() {
    let answer = route(|s| {
        let id = if s.url.contains("/calendars/team%40x.com/") {
            "t1"
        } else {
            "same"
        };
        Ok((200, page_of(id, "Dentist")))
    });
    let r = with_calendars(rig("a@example.com", 0, answer), &["primary", "team@x.com"]);
    let ids: Vec<_> = r
        .google
        .events(FROM, TO)
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, ["same", "t1"]);
    let urls: Vec<String> = events_calls(&r).into_iter().map(|c| c.url).collect();
    assert!(
        urls[0].starts_with("https://www.googleapis.com/calendar/v3/calendars/primary/events?")
    );
    assert!(
        urls[1]
            .starts_with("https://www.googleapis.com/calendar/v3/calendars/team%40x.com/events?")
    );
}

#[test]
fn st84_an_unknown_calendar_is_skipped_unless_every_one_is() {
    let answer = |gone: &'static [&'static str]| {
        route(move |s| {
            if gone
                .iter()
                .any(|g| s.url.contains(&format!("/calendars/{g}/")))
            {
                Ok((404, "{}".into()))
            } else {
                Ok((200, page_of("e1", "Dentist")))
            }
        })
    };
    let one_gone = with_calendars(
        rig("a@example.com", 0, answer(&["old%40x.com"])),
        &["primary", "old@x.com"],
    );
    assert_eq!(one_gone.google.events(FROM, TO).unwrap().len(), 1);
    let all_gone = with_calendars(
        rig("a@example.com", 0, answer(&["old%40x.com"])),
        &["old@x.com"],
    );
    assert_eq!(all_gone.google.events(FROM, TO), Err(CalError::Refused));
}

#[test]
fn st84_a_shared_deadline_ends_the_read_whatever_the_calendars() {
    let r = rig("a@example.com", 0, route(|_| Ok((200, page_of("e1", "x")))));
    let spent = r.clock.load(Ordering::SeqCst);
    assert!(matches!(
        r.google.events_until(FROM, TO, spent),
        Err(CalError::Unreachable(_))
    ));
}

#[test]
fn st84_the_same_event_id_in_two_calendars_gives_two_events() {
    let r = with_calendars(
        rig(
            "a@example.com",
            0,
            route(|_| Ok((200, page_of("e1", "Dentist")))),
        ),
        &["primary", "other@x.com"],
    );
    assert_eq!(r.google.events(FROM, TO).unwrap().len(), 2);
}

#[test]
fn st84_the_title_is_the_summary_and_empty_without_one() {
    let body = r#"{"items":[
      {"id":"a","summary":"Dentist","start":{"dateTime":"2026-12-07T09:00:00Z"},"end":{"dateTime":"2026-12-07T10:00:00Z"}},
      {"id":"b","start":{"dateTime":"2026-12-07T11:00:00Z"},"end":{"dateTime":"2026-12-07T12:00:00Z"}}]}"#;
    let r = rig("a@example.com", 0, route(move |_| Ok((200, body.into()))));
    let titles: Vec<_> = r
        .google
        .events(FROM, TO)
        .unwrap()
        .into_iter()
        .map(|e| e.title)
        .collect();
    assert_eq!(titles, ["Dentist", ""]);
    assert!(
        events_calls(&r)[0].url.contains("summary"),
        "FIELDS asks for the summary"
    );
}

#[test]
fn st84_a_title_loses_control_characters_and_is_cut_at_200() {
    let long = "é".repeat(300);
    let r = rig(
        "a@example.com",
        0,
        route(move |_| Ok((200, page_of("a", &format!("A\\nB\\u0007{long}"))))),
    );
    let t = r.google.events(FROM, TO).unwrap().remove(0).title;
    assert_eq!(t.chars().count(), 200);
    assert!(t.starts_with("ABé"));
}
