//! The terminal routes through `routes::handle` (ST-51 RG-ST51-2.1; matrix rows 22 to 26, 56, 57):
//! order of checks, one refusal each, and that a refused request calls no action. The dispatcher
//! is a spy that answers `agents.terminal.open` with a real `sleep` to run.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use arbitre_core::{
    ActionDescriptor, ActionError, Author, Lock, Store, Value, state_change, state_record,
};
use arbitre_sqlite::{Options, SqliteStore};

use super::presence::Presence;
use super::routes::{Ctx, Handled, Req, handle};
use super::terminal::{Registry, Timing};
use crate::cli::Outcome;
use crate::modules::{self, Modules};
use crate::store::block_on;

const PORT: u16 = 8406;
const ORIGIN: &str = "http://localhost:8406";
const ID_A: &str = "00000000000000000000000000000001";

static CALLS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn spy(a: &ActionDescriptor, input: Value, _: Author, _: &Modules, _: &SqliteStore) -> Outcome {
    let text = |k: &str| match &input {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(s)) => s.clone(),
            _ => String::new(),
        },
        _ => String::new(),
    };
    let s = |v: &str| Value::Str(v.into());
    CALLS.lock().unwrap().push((
        a.name.clone(),
        format!("{}|{}", text("session"), text("reason")),
    ));
    if a.name == "agents.terminal.open" {
        if text("session") == "s-stopped" {
            return Err(ActionError::refusal(
                "terminal_session_invalid",
                "the session is stopped",
            ));
        }
        let id = format!("{:032x}", NEXT.fetch_add(1, Ordering::SeqCst));
        return Ok(Value::Object(
            [
                ("terminal".to_string(), s(&id)),
                ("session".into(), s(&text("session"))),
                ("program".into(), s("/bin/sh")),
                (
                    "args".into(),
                    Value::List(vec![s("-c"), s("printf ready; sleep 30")]),
                ),
                ("cwd".into(), s("/tmp")),
            ]
            .into(),
        ));
    }
    Ok(Value::Object(Default::default()))
}

static NEXT: AtomicU64 = AtomicU64::new(0x1000);

fn calls_for(session: &str) -> usize {
    CALLS
        .lock()
        .unwrap()
        .iter()
        .filter(|(n, a)| n == "agents.terminal.open" && a.starts_with(&format!("{session}|")))
        .count()
}

struct Fx {
    ctx: Ctx,
    modules: Modules,
}

fn fx(tag: &str, window: bool) -> Fx {
    let d = std::env::temp_dir().join(format!("arbitre-term-routes-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("a.db");
    let store = SqliteStore::open(&path, &Options::default()).unwrap();
    let device = crate::store::wait(store.device()).unwrap();
    let change = arbitre_core::LocalChange {
        record: state_record(device),
        change: state_change("agents", true),
        author: Author::System,
    };
    block_on(store.apply_local(1_768_485_900_000, &[change]))
        .unwrap()
        .unwrap();
    drop(store);
    let mut ctx = Ctx::new(PORT, path, d.join("web"));
    ctx.presence = Presence::new(Box::new(|| 1_768_485_900_000), Box::new(|| Lock::Unlocked));
    if window {
        ctx.presence.open(15);
    }
    ctx.terminals = Registry::with_timing(Timing {
        idle: Duration::from_secs(60),
        heartbeat: Duration::from_millis(100),
        poll: Duration::from_millis(30),
        kill_grace: Duration::from_millis(300),
    });
    Fx {
        ctx,
        modules: modules::all(),
    }
}

enum Out {
    Doc(u16, serde_json::Value, Option<&'static str>),
    Stream,
}

fn req(method: &str, url: &str) -> Req {
    Req {
        method: method.into(),
        url: url.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        content_length: None,
        last_event_ids: vec![],
    }
}

fn run(fx: &Fx, r: Req, body: &str) -> Out {
    match handle(&fx.ctx, &r, &mut body.as_bytes(), &fx.modules, spy) {
        Handled::Reply(r) => Out::Doc(
            r.status,
            serde_json::from_slice(&r.body).unwrap_or(serde_json::Value::Null),
            r.refused.map(|x| x.rule),
        ),
        Handled::Stream { .. } => Out::Stream,
        Handled::Park { .. } => panic!("parked"),
    }
}

fn doc(o: Out) -> (u16, String, Option<&'static str>) {
    let Out::Doc(s, j, r) = o else {
        panic!("a stream")
    };
    (
        s,
        j["error"]["id"].as_str().unwrap_or_default().to_string(),
        r,
    )
}

fn open_body(session: &str) -> String {
    format!(r#"{{"session":"{session}","cols":100,"rows":30}}"#)
}

fn open_ok(fx: &Fx, session: &str) -> String {
    let Out::Doc(200, j, None) = run(fx, req("POST", "/api/terminal/open"), &open_body(session))
    else {
        panic!("open {session}")
    };
    j["data"]["terminal"].as_str().expect("an id").to_string()
}

/// The five routes with a good request, for the order-of-checks rows.
fn routes() -> Vec<(&'static str, String, String)> {
    vec![
        ("POST", "/api/terminal/open".into(), open_body("s-order")),
        (
            "POST",
            format!("/api/terminal/{ID_A}/resize"),
            r#"{"cols":90,"rows":20}"#.into(),
        ),
        ("POST", format!("/api/terminal/{ID_A}/close"), String::new()),
        ("GET", format!("/api/terminal/{ID_A}/out"), String::new()),
    ]
}

#[test]
fn a_foreign_origin_or_site_is_refused_before_the_window_is_read() {
    let f = fx("origin", false);
    for (m, url, body) in routes() {
        let mut r = req(m, &url);
        r.origins = vec!["http://evil.example".into()];
        assert_eq!(
            doc(run(&f, r, &body)),
            (403, String::new(), Some("3.2")),
            "{url}"
        );
        // Past ST-35's own rules the route's: POSTs need an own Origin, the stream a same-origin site.
        let mut r = req(m, &url);
        r.origins = if m == "POST" {
            vec![]
        } else {
            vec!["http://evil.example".into()]
        };
        let (status, _, rule) = doc(run(&f, r, &body));
        assert_eq!((status, rule.is_some()), (403, true), "{url}");
        let mut r = req(m, &url);
        r.fetch_sites = if m == "GET" {
            vec![]
        } else {
            vec!["none".into()]
        };
        let (status, _, rule) = doc(run(&f, r, &body));
        assert_eq!((status, rule), (403, Some("51.1")), "{url}");
    }
    assert_eq!(calls_for("s-order"), 0);
}

#[test]
fn every_route_needs_the_window() {
    let f = fx("window", false);
    for (m, url, body) in routes() {
        let (status, id, rule) = doc(run(&f, req(m, &url), &body));
        let want = if m == "GET" {
            (403, "")
        } else {
            (200, "presence_required")
        };
        assert_eq!(
            (status, id.as_str(), rule),
            (want.0, want.1, Some("51.2")),
            "{url}"
        );
    }
    assert_eq!(calls_for("s-order"), 0);
    assert!(f.ctx.terminals.is_empty());
}

#[test]
fn the_stream_takes_a_same_origin_get_with_no_origin_and_nothing_else() {
    let f = fx("stream", true);
    let id = open_ok(&f, "s-stream");
    let url = format!("/api/terminal/{id}/out");
    let mut r = req("GET", &url);
    r.origins = vec![];
    assert!(matches!(run(&f, r, ""), Out::Stream));
    let mut r = req("GET", &url);
    r.origins = vec![];
    r.last_event_ids = vec!["5".into()];
    assert!(matches!(run(&f, r, ""), Out::Stream));
    for m in ["HEAD", "POST"] {
        assert_eq!(doc(run(&f, req(m, &url), "")).0, 405, "{m}");
    }
    for verb in ["resize", "close"] {
        let u = format!("/api/terminal/{id}/{verb}");
        assert_eq!(doc(run(&f, req("GET", &u), "")).0, 405, "GET {verb}");
    }
    assert_eq!(
        doc(run(&f, req("POST", &format!("/api/terminal/{id}/in")), "x")).0,
        404
    );
    close_and_wait(&f, &id);
}

fn close_and_wait(f: &Fx, id: &str) {
    let r = req("POST", &format!("/api/terminal/{id}/close"));
    assert!(matches!(run(f, r, ""), Out::Doc(200, _, None)));
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while f.ctx.terminals.get(id).is_some() {
        assert!(std::time::Instant::now() < until, "still open");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn an_unknown_or_malformed_id_is_terminal_unknown_on_each_route() {
    let f = fx("unknown", true);
    for id in [ID_A, "zz", "..", &"A".repeat(32)] {
        for (m, verb, body) in [
            ("POST", "resize", r#"{"cols":90,"rows":20}"#),
            ("POST", "close", ""),
            ("GET", "out", ""),
        ] {
            let (status, err, rule) =
                doc(run(&f, req(m, &format!("/api/terminal/{id}/{verb}")), body));
            let want = if m == "GET" {
                (404, "")
            } else {
                (200, "terminal_unknown")
            };
            assert_eq!(
                (status, err.as_str(), rule),
                (want.0, want.1, Some("51.3")),
                "{m} {id}"
            );
        }
    }
}

#[test]
fn a_path_with_more_segments_is_no_terminal_route() {
    let f = fx("segments", true);
    for url in [
        "/api/terminal/../../etc/resize",
        "/api/terminal/a/b/out",
        "/api/terminal/x",
    ] {
        assert_eq!(doc(run(&f, req("POST", url), "")).0, 404, "{url}");
    }
}

#[test]
fn open_checks_size_then_caps_then_the_action_and_each_refusal_calls_nothing_it_should_not() {
    let f = fx("open", true);
    // size first
    let bad = r#"{"session":"s-size","cols":19,"rows":30}"#;
    let r = doc(run(&f, req("POST", "/api/terminal/open"), bad));
    assert_eq!(r, (200, "terminal_input_invalid".into(), Some("51.4")));
    let bad = r#"{"session":"s-size","cols":"x"}"#;
    assert_eq!(
        doc(run(&f, req("POST", "/api/terminal/open"), bad)).1,
        "terminal_input_invalid"
    );
    assert_eq!(calls_for("s-size"), 0);
    // the action's own refusal frees the place
    let r = doc(run(
        &f,
        req("POST", "/api/terminal/open"),
        &open_body("s-stopped"),
    ));
    assert_eq!(r.1, "terminal_session_invalid");
    assert!(f.ctx.terminals.is_empty());
    // a second on one session and a third in all are refused with no action call
    let a = open_ok(&f, "s-1");
    let r = doc(run(
        &f,
        req("POST", "/api/terminal/open"),
        &open_body("s-1"),
    ));
    assert_eq!(r, (200, "terminal_limit".into(), Some("51.5")));
    assert_eq!(calls_for("s-1"), 1);
    let b = open_ok(&f, "s-2");
    assert_eq!(
        doc(run(
            &f,
            req("POST", "/api/terminal/open"),
            &open_body("s-3")
        ))
        .1,
        "terminal_limit"
    );
    assert_eq!(calls_for("s-3"), 0);
    // a terminal answers resize (bounds checked) and closes
    let u = format!("/api/terminal/{a}/resize");
    assert!(matches!(
        run(&f, req("POST", &u), r#"{"cols":120,"rows":40}"#),
        Out::Doc(200, _, None)
    ));
    let r = doc(run(&f, req("POST", &u), r#"{"cols":401,"rows":40}"#));
    assert_eq!(r, (200, "terminal_input_invalid".into(), Some("51.4")));
    close_and_wait(&f, &a);
    close_and_wait(&f, &b);
    // the end was written through the close action, with its reason
    let closed = || {
        let c = CALLS.lock().unwrap();
        c.iter()
            .filter(|(n, a)| n == "agents.terminal.close" && a.ends_with("|closed"))
            .count()
    };
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while closed() < 2 {
        assert!(std::time::Instant::now() < until, "ends not written");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_generic_route_cannot_open_a_terminal_and_the_action_is_pilot_only() {
    let f = fx("generic", true);
    let (_, id, rule) = doc(run(
        &f,
        req("POST", "/api/agents.terminal.open"),
        &open_body("s-generic"),
    ));
    assert_eq!((id.as_str(), rule), ("presence_required", Some("3.5")));
    assert_eq!(calls_for("s-generic"), 0);
    let Out::Doc(200, j, _) = run(&f, req("GET", "/api/actions"), "") else {
        panic!("actions")
    };
    let list = &j["data"]["actions"];
    for name in ["agents.terminal.open", "agents.terminal.close"] {
        let a = list
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .expect(name);
        assert_eq!(a["pilot_only"], true, "{name}");
    }
}
