//! ST-15b RG-1, 3 to 6: the write client on a recording transport (no network).

use std::sync::{Arc, Mutex};

use arbitre_calendar::eventid::event_id;
use arbitre_calendar::google::{Change, Kind, NewBlock};
use arbitre_calendar::http::{Method, Request, Response, Transport, TransportError};
use arbitre_calendar::{CalError, Credential, Google, Store};
use jiff::tz::TimeZone;
use serde_json::{Value, json};

const KEY: &str = "2026-12-08/daily";
/// 2026-12-08T09:00:00Z, with 999 ms of excess.
const START: i64 = 1_796_720_400_999;
const END: i64 = 1_796_724_000_500;

#[derive(Clone, Debug)]
struct Seen {
    method: Method,
    url: String,
    if_match: Option<String>,
    body: Value,
}

type Answer = (u16, String);

struct Fake {
    seen: Arc<Mutex<Vec<Seen>>>,
    answer: Box<dyn Fn(&Seen) -> Answer + Send + Sync>,
}

impl Transport for Fake {
    fn send(&self, r: &Request<'_>) -> Result<Response, TransportError> {
        if r.url.contains("/token") {
            let body = r#"{"access_token":"t","expires_in":3600}"#;
            return Ok(Response {
                status: 200,
                body: body.into(),
            });
        }
        let s = Seen {
            method: r.method,
            url: r.url.clone(),
            if_match: r
                .headers
                .iter()
                .find(|h| h.0 == "If-Match")
                .map(|h| h.1.to_string()),
            body: r
                .json
                .as_deref()
                .map_or(Value::Null, |j| serde_json::from_str(j).unwrap()),
        };
        self.seen.lock().unwrap().push(s.clone());
        let (status, body) = (self.answer)(&s);
        Ok(Response { status, body })
    }
}

struct Rig {
    google: Google,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Rig {
    fn calls(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
    fn writes(&self) -> Vec<Seen> {
        self.calls()
            .into_iter()
            .filter(|s| s.method != Method::Get)
            .collect()
    }
}

fn rig(answer: impl Fn(&Seen) -> Answer + Send + Sync + 'static) -> Rig {
    let store = Store::memory();
    let cred = Credential {
        client_id: "c".into(),
        client_secret: None,
        refresh_token: "r".into(),
    };
    store.save("a@example.com", &cred).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let fake = Fake {
        seen: seen.clone(),
        answer: Box::new(answer),
    };
    let google = Google::new(
        Box::new(fake),
        store,
        "a@example.com",
        TimeZone::UTC,
        Box::new(|| 1_000_000),
    );
    Rig { google, seen }
}

fn block() -> NewBlock<'static> {
    NewBlock {
        key: KEY,
        title: "Focus",
        start: START,
        end: END,
    }
}

fn id() -> String {
    event_id(KEY).unwrap()
}

/// An own, live event as `get` returns it; each test spoils one field.
fn own() -> Value {
    json!({
        "id": id(), "etag": "\"e1\"", "status": "confirmed", "summary": "Focus",
        "organizer": {"self": true},
        "extendedProperties": {"private": {"openarbitre.block": KEY}},
    })
}

fn err(reason: &str) -> String {
    json!({"error": {"errors": [{"reason": reason}]}}).to_string()
}

fn ok_body() -> Answer {
    (200, json!({"id": id()}).to_string())
}

/// `get` answers `event`, every write answers `write`.
fn with_event(event: Value, write: Answer) -> Rig {
    rig(move |s| {
        if s.method == Method::Get {
            (200, event.to_string())
        } else {
            write.clone()
        }
    })
}

#[test]
fn insert_sends_one_whole_second_busy_looking_block_without_mail() {
    let r = rig(|_| ok_body());
    assert_eq!(r.google.insert(&block()), Ok((id(), Kind::FocusTime)));
    let w = r.writes();
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].method, Method::Post);
    assert!(
        w[0].url
            .ends_with("/calendars/primary/events?sendUpdates=none"),
        "{}",
        w[0].url
    );
    assert_eq!(
        w[0].body,
        json!({
            "id": id(), "summary": "Focus",
            "start": {"dateTime": "2026-12-08T09:00:00Z"}, "end": {"dateTime": "2026-12-08T10:00:00Z"},
            "transparency": "opaque", "reminders": {"useDefault": false},
            "extendedProperties": {"private": {
                "openarbitre.block": KEY, "openarbitre.written": "1796720400000/1796724000000"}},
            "eventType": "focusTime",
        })
    );
    assert_eq!(r.google.kind(), Some(Kind::FocusTime));
}

#[test]
fn a_focus_time_refusal_retries_once_as_a_plain_event_and_is_remembered() {
    let r = rig(|s| {
        if s.body["eventType"] == "focusTime" {
            (400, err("malformedFocusTimeEvent"))
        } else {
            ok_body()
        }
    });
    assert_eq!(r.google.insert(&block()), Ok((id(), Kind::Busy)));
    assert_eq!(r.writes().len(), 2);
    assert_eq!(r.writes()[1].body["eventType"], Value::Null);
    assert_eq!(r.google.kind(), Some(Kind::Busy));
    assert_eq!(r.google.insert(&block()), Ok((id(), Kind::Busy)));
    assert_eq!(r.writes().len(), 3, "no new focusTime attempt");
}

#[test]
fn another_400_is_refused_without_a_retry() {
    let r = rig(|_| (400, err("invalid")));
    assert_eq!(r.google.insert(&block()), Err(CalError::Refused));
    assert_eq!(r.writes().len(), 1);
}

#[test]
fn a_block_that_cannot_be_written_sends_nothing() {
    let r = rig(|_| ok_body());
    for (key, start, end) in [
        (KEY, END, START),
        (KEY, 5_000, 5_999),
        ("daily", START, END),
        ("", START, END),
    ] {
        let b = NewBlock {
            key,
            title: "x",
            start,
            end,
        };
        assert_eq!(r.google.insert(&b), Err(CalError::Refused), "{key:?}");
    }
    assert!(r.calls().is_empty());
}

#[test]
fn a_409_on_a_live_own_event_or_a_foreign_one_is_refused_and_writes_nothing_more() {
    let mut other_key = own();
    other_key["status"] = json!("cancelled");
    other_key["extendedProperties"]["private"]["openarbitre.block"] = json!("2026-12-09/daily");
    let mut no_marker = own();
    no_marker["status"] = json!("cancelled");
    no_marker["extendedProperties"] = json!({});
    for existing in [own(), other_key, no_marker] {
        let r = rig(move |s| match s.method {
            Method::Post => (409, err("duplicate")),
            _ => (200, existing.to_string()),
        });
        assert_eq!(r.google.insert(&block()), Err(CalError::Refused));
        assert_eq!(r.writes().len(), 1, "only the insert");
    }
}

#[test]
fn a_409_on_a_cancelled_own_event_restores_it_with_its_etag() {
    let mut gone = own();
    gone["status"] = json!("cancelled");
    gone["eventType"] = json!("focusTime");
    let r = rig(move |s| match s.method {
        Method::Post => (409, err("duplicate")),
        Method::Get => (200, gone.to_string()),
        _ => ok_body(),
    });
    assert_eq!(r.google.insert(&block()), Ok((id(), Kind::FocusTime)));
    let w = r.writes();
    assert_eq!(w.len(), 2);
    assert_eq!(w[1].method, Method::Patch);
    assert_eq!(w[1].if_match.as_deref(), Some("\"e1\""));
    assert!(
        w[1].url
            .contains(&format!("/events/{}?sendUpdates=none", id())),
        "{}",
        w[1].url
    );
    assert_eq!(w[1].body["status"], "confirmed");
    assert_eq!(w[1].body["summary"], "Focus");
    assert_eq!(w[1].body["id"], Value::Null);
    assert_eq!(w[1].body["eventType"], Value::Null);
    assert_eq!(
        w[1].body["extendedProperties"]["private"]["openarbitre.block"],
        KEY
    );
}

#[test]
fn a_restore_with_a_stale_etag_is_refused() {
    let mut gone = own();
    gone["status"] = json!("cancelled");
    let r = rig(move |s| match s.method {
        Method::Post => (409, err("duplicate")),
        Method::Get => (200, gone.to_string()),
        _ => (412, err("failedPrecondition")),
    });
    assert_eq!(r.google.insert(&block()), Err(CalError::Refused));
}

/// Events the guard refuses: each is foreign or not live.
fn not_own() -> Vec<(&'static str, Value)> {
    let spoil = |f: &str, v: Value| {
        let mut e = own();
        e[f] = v;
        e
    };
    vec![
        ("foreign id", spoil("id", json!("someone-elses-meeting"))),
        ("recurring", spoil("recurringEventId", json!("abc"))),
        (
            "organizer",
            spoil("organizer", json!({"email": "boss@example.com"})),
        ),
        (
            "attendee",
            spoil(
                "attendees",
                json!([{"self": true}, {"email": "x@example.com"}]),
            ),
        ),
        ("cancelled", spoil("status", json!("cancelled"))),
        ("no etag", spoil("etag", json!(""))),
        ("bad key", {
            let mut e = own();
            e["extendedProperties"]["private"]["openarbitre.block"] = json!("no-slash");
            e
        }),
        ("no marker", spoil("extendedProperties", json!({}))),
    ]
}

#[test]
fn patch_and_delete_refuse_what_is_not_own_with_zero_writes() {
    for (what, event) in not_own() {
        let asked = event["id"].as_str().unwrap().to_string();
        let r = with_event(event, (200, "{}".into()));
        let c = Change {
            title: Some("x"),
            span: None,
        };
        assert_eq!(
            r.google.patch(&asked, &c),
            Err(CalError::Refused),
            "patch {what}"
        );
        // A cancelled event is already gone: only its own marker makes delete a no-op.
        let d = r.google.delete(&asked);
        assert!(
            d == Err(CalError::Refused) || what == "cancelled",
            "delete {what}: {d:?}"
        );
        assert!(r.writes().is_empty(), "{what}");
    }
}

#[test]
fn an_absent_event_is_refused_for_patch_and_done_for_delete() {
    for status in [404, 410] {
        let r = rig(move |_| (status, err("notFound")));
        assert_eq!(
            r.google.patch(&id(), &Change::default()),
            Err(CalError::Refused)
        );
        assert_eq!(r.google.delete(&id()), Ok(()));
        assert!(r.writes().is_empty());
    }
}

#[test]
fn a_cancelled_own_event_is_a_delete_that_sends_nothing() {
    let mut gone = own();
    gone["status"] = json!("cancelled");
    gone["organizer"] = Value::Null;
    let r = with_event(gone, (500, String::new()));
    assert_eq!(r.google.delete(&id()), Ok(()));
    assert!(r.writes().is_empty());
}

#[test]
fn a_title_patch_leaves_the_stamp_and_a_span_patch_rearms_it() {
    let r = with_event(own(), (200, "{}".into()));
    r.google
        .patch(
            &id(),
            &Change {
                title: Some("New"),
                span: None,
            },
        )
        .unwrap();
    r.google
        .patch(
            &id(),
            &Change {
                title: None,
                span: Some((START, END)),
            },
        )
        .unwrap();
    let w = r.writes();
    assert_eq!(w.len(), 2);
    for x in &w {
        assert_eq!(x.method, Method::Patch);
        assert_eq!(x.if_match.as_deref(), Some("\"e1\""));
        assert!(
            x.url
                .ends_with(&format!("/events/{}?sendUpdates=none", id())),
            "{}",
            x.url
        );
    }
    assert_eq!(w[0].body, json!({"summary": "New"}));
    assert_eq!(
        w[1].body,
        json!({
            "start": {"dateTime": "2026-12-08T09:00:00Z"}, "end": {"dateTime": "2026-12-08T10:00:00Z"},
            "extendedProperties": {"private": {"openarbitre.written": "1796720400000/1796724000000"}},
        })
    );
}

#[test]
fn an_empty_span_patch_sends_nothing() {
    let r = with_event(own(), (200, "{}".into()));
    assert_eq!(
        r.google.patch(
            &id(),
            &Change {
                title: None,
                span: Some((END, START))
            }
        ),
        Err(CalError::Refused)
    );
    let same = Change {
        title: None,
        span: Some((START - 900, START - 500)),
    };
    assert_eq!(
        r.google.patch(&id(), &same),
        Err(CalError::Refused),
        "same second"
    );
    assert!(r.calls().is_empty());
}

#[test]
fn delete_of_an_own_event_carries_its_etag_and_no_mail() {
    let r = with_event(own(), (204, String::new()));
    assert_eq!(r.google.delete(&id()), Ok(()));
    let w = r.writes();
    assert_eq!(w.len(), 1);
    assert_eq!(w[0].method, Method::Delete);
    assert_eq!(w[0].if_match.as_deref(), Some("\"e1\""));
    assert!(
        w[0].url
            .ends_with(&format!("/events/{}?sendUpdates=none", id())),
        "{}",
        w[0].url
    );
}

#[test]
fn a_stale_etag_is_refused_whatever_the_reason() {
    for reason in ["failedPrecondition", "conditionNotMet"] {
        let r = with_event(own(), (412, err(reason)));
        assert_eq!(
            r.google.patch(&id(), &Change::default()),
            Err(CalError::Refused),
            "{reason}"
        );
        assert_eq!(r.google.delete(&id()), Err(CalError::Refused), "{reason}");
    }
}

#[test]
fn rate_limits_and_server_errors_stop_the_run_other_errors_do_not() {
    let rate = |status, reason: &str| {
        let body = err(reason);
        let r = with_event(own(), (status, body));
        (
            r.google.insert(&block()),
            r.google.patch(&id(), &Change::default()),
            r.google.delete(&id()),
        )
    };
    for (status, reason) in [
        (403, "rateLimitExceeded"),
        (403, "userRateLimitExceeded"),
        (429, ""),
        (503, ""),
    ] {
        let (a, b, c) = rate(status, reason);
        for got in [a.map(|_| ()), b, c] {
            assert!(
                matches!(got, Err(CalError::Unreachable(_))),
                "{status} {reason}: {got:?}"
            );
        }
    }
    let (a, b, c) = rate(403, "forbidden");
    assert_eq!(a.map(|_| ()), Err(CalError::CredentialsUnavailable));
    assert_eq!(
        (b, c),
        (
            Err(CalError::CredentialsUnavailable),
            Err(CalError::CredentialsUnavailable)
        )
    );
}

#[test]
fn get_returns_a_cancelled_event_whole_and_none_when_unknown() {
    let mut gone = own();
    gone["status"] = json!("cancelled");
    let r = with_event(gone.clone(), (200, "{}".into()));
    assert_eq!(r.google.get(&id()), Ok(Some(gone)));
    let r = rig(|_| (404, err("notFound")));
    assert_eq!(r.google.get(&id()), Ok(None));
}
