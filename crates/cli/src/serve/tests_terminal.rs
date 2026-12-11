//! The terminal route through `routes::handle` (ST-51): order of checks, the directories a shell may
//! open in, and a real round trip. The dispatcher is a spy that lists one project repository and one
//! session copy.

use std::time::{Duration, Instant};

use arbitre_core::{
    ActionDescriptor, Author, Lock, Principal, Store, Value, decode, state_change, state_record,
};
use arbitre_sqlite::{Options, SqliteStore};

use super::presence::Presence;
use super::routes::{Ctx, Handled, Req, handle};
use super::webauthn::b64url_decode;
use crate::cli::Outcome;
use crate::modules::{self, Modules};
use crate::store::block_on;

const PORT: u16 = 8406;
const ORIGIN: &str = "http://localhost:8406";

fn spy(a: &ActionDescriptor, _: Value, _: Principal, _: &Modules, _: &SqliteStore) -> Outcome {
    let json = match a.name.as_str() {
        "arbitre.project.list" => r#"{"projects":[{"name":"p","repos":["/tmp"]}]}"#,
        "agents.session.list" => r#"{"sessions":[{"id":"s","copy":"/var"}]}"#,
        _ => "{}",
    };
    Ok(decode(json).unwrap())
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
    ctx.shell = "/bin/sh".into();
    Fx {
        ctx,
        modules: modules::all(),
    }
}

fn req(method: &str, url: &str) -> Req {
    Req {
        presence: vec![],
        method: method.into(),
        url: url.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        content_length: None,
    }
}

/// `(status, error id or "", refusal rule, data)`.
fn run(fx: &Fx, r: Req, body: &str) -> (u16, String, Option<&'static str>, serde_json::Value) {
    let Handled::Reply(r) = handle(&fx.ctx, &r, &mut body.as_bytes(), &fx.modules, spy) else {
        panic!("parked")
    };
    let j: serde_json::Value = serde_json::from_slice(&r.body).unwrap_or_default();
    let id = j["error"]["id"].as_str().unwrap_or_default().to_string();
    (r.status, id, r.refused.map(|x| x.rule), j["data"].clone())
}

fn post(fx: &Fx, path: &str, body: &str) -> (u16, String, Option<&'static str>, serde_json::Value) {
    let mut r = req("POST", &format!("/api/terminal/{path}"));
    r.presence = fx.ctx.presence.secret().into_iter().collect();
    run(fx, r, body)
}

fn post_with(fx: &Fx, path: &str, body: &str, secret: &str) -> String {
    let mut r = req("POST", &format!("/api/terminal/{path}"));
    r.presence = vec![secret.into()];
    run(fx, r, body).1
}

const OPEN: &str = r#"{"dir":"/tmp","cols":80,"rows":24}"#;

#[test]
fn only_the_interface_reaches_it() {
    let f = fx("origin", true);
    let mut no_origin = req("POST", "/api/terminal/open");
    no_origin.origins = vec![];
    let mut no_site = req("POST", "/api/terminal/open");
    no_site.fetch_sites = vec![];
    let mut foreign = req("POST", "/api/terminal/open");
    foreign.origins = vec!["http://evil.example".into()];
    for r in [no_origin, no_site, foreign] {
        let (status, _, rule, _) = run(&f, r, OPEN);
        assert_eq!((status, rule.is_some()), (403, true));
    }
    assert_eq!(run(&f, req("GET", "/api/terminal/open"), "").0, 405);
    // never an action: absent from the catalogue an agent session is given
    let (_, _, _, data) = run(&f, req("GET", "/api/actions"), "");
    let all = data.to_string();
    assert!(
        all.contains("arbitre.project.list") && !all.contains("terminal"),
        "{all}"
    );
}

#[test]
fn opening_needs_the_window_and_a_known_directory() {
    let f = fx("gate", false);
    assert_eq!(post(&f, "open", OPEN).1, "presence_required");
    let f = fx("dir", true);
    for dir in ["/etc", "/tmp/..", "", "/tmp/"] {
        let body = format!(r#"{{"dir":"{dir}","cols":80,"rows":24}}"#);
        assert_eq!(post(&f, "open", &body).1, "terminal_dir_invalid", "{dir:?}");
    }
    let (status, id, _, _) = post(&f, "open", r#"{"dir":"/tmp","cols":5,"rows":24}"#);
    assert_eq!((status, id.as_str()), (400, "input_invalid"));
    assert_eq!(
        post(&f, "00000000000000000000000000000000/in", r#"{"data":"x"}"#).1,
        "terminal_unknown"
    );
}

#[test]
fn a_shell_opens_in_a_project_repository_or_a_session_copy_and_runs_a_command() {
    let f = fx("trip", true);
    for dir in ["/tmp", "/var"] {
        let body = format!(r#"{{"dir":"{dir}","cols":80,"rows":24}}"#);
        let (status, _, _, data) = post(&f, "open", &body);
        assert_eq!(status, 200, "{dir}");
        let id = data["terminal"].as_str().unwrap().to_string();
        assert_eq!(
            post(&f, &format!("{id}/in"), r#"{"data":"echo ok-$((6*7))\n"}"#).0,
            200
        );
        let until = Instant::now() + Duration::from_secs(10);
        let mut from = 0;
        let mut seen = String::new();
        while !seen.contains("ok-42") {
            assert!(Instant::now() < until, "timeout: {seen:?}");
            let (_, _, _, d) = post(&f, &format!("{id}/out"), &format!(r#"{{"from":{from}}}"#));
            seen += &String::from_utf8_lossy(&b64url_decode(d["data"].as_str().unwrap()).unwrap());
            from = d["next"].as_i64().unwrap();
            std::thread::sleep(Duration::from_millis(20));
        }
        // the end is reported, then forgotten
        assert_eq!(post(&f, &format!("{id}/close"), "").0, 200);
        loop {
            let (_, _, _, d) = post(&f, &format!("{id}/out"), &format!(r#"{{"from":{from}}}"#));
            if d["ended"] == "closed" {
                break;
            }
            assert!(Instant::now() < until, "not ended");
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(
            post(&f, &format!("{id}/out"), &format!(r#"{{"from":{from}}}"#)).1,
            "terminal_unknown"
        );
    }
}

#[test]
fn every_route_needs_the_window_secret() {
    let f = fx("secret", true);
    let id = post(&f, "open", OPEN).3["terminal"]
        .as_str()
        .unwrap()
        .to_string();
    let secret = f.ctx.presence.secret().unwrap();
    let routes = [
        ("open".to_string(), OPEN),
        (format!("{id}/in"), r#"{"data":"x"}"#),
        (format!("{id}/size"), r#"{"cols":90,"rows":20}"#),
        (format!("{id}/out"), r#"{"from":0}"#),
    ];
    for (path, body) in &routes {
        let (status, err, rule, _) = run(&f, req("POST", &format!("/api/terminal/{path}")), body);
        assert_eq!(
            (status, err.as_str(), rule),
            (200, "presence_secret", Some("5.5")),
            "{path}"
        );
        assert_eq!(
            post_with(&f, path, body, "wrong"),
            "presence_secret",
            "{path}"
        );
        assert_eq!(post_with(&f, path, body, &secret), "", "{path}");
    }
    let close = format!("{id}/close");
    assert_eq!(
        run(&f, req("POST", &format!("/api/terminal/{close}")), "").1,
        "presence_secret"
    );
    assert_eq!(post(&f, &close, "").1, "");
}

#[test]
fn a_closed_window_refuses_every_route_and_ends_the_shell() {
    let f = fx("window", true);
    let id = post(&f, "open", OPEN).3["terminal"]
        .as_str()
        .unwrap()
        .to_string();
    let secret = f.ctx.presence.secret().unwrap();
    f.ctx.presence.close();
    for (path, body) in [
        (format!("{id}/in"), r#"{"data":"x"}"#),
        (format!("{id}/size"), r#"{"cols":90,"rows":20}"#),
        (format!("{id}/out"), r#"{"from":0}"#),
        (format!("{id}/close"), ""),
    ] {
        assert_eq!(
            post_with(&f, &path, body, &secret),
            "presence_required",
            "{path}"
        );
    }
    let until = Instant::now() + Duration::from_secs(10);
    while f
        .ctx
        .terminals
        .get(&id)
        .is_some_and(|t| t.out(0).ended.is_none())
    {
        assert!(Instant::now() < until, "not ended");
        std::thread::sleep(Duration::from_millis(50));
    }
}

// ---- ST-144: `wait` on `out` -----------------------------------------------------------------

fn handled(fx: &Fx, path: &str, body: &str) -> Handled {
    let mut r = req("POST", &format!("/api/terminal/{path}"));
    r.presence = fx.ctx.presence.secret().into_iter().collect();
    handle(&fx.ctx, &r, &mut body.as_bytes(), &fx.modules, spy)
}

#[test]
fn an_out_with_a_wait_is_parked() {
    let f = fx("wait-park", true);
    let id = post(&f, "open", OPEN).3["terminal"]
        .as_str()
        .unwrap()
        .to_string();
    match handled(&f, &format!("{id}/out"), r#"{"from":3,"wait":25000}"#) {
        Handled::Wait {
            id: got,
            from,
            wait,
        } => {
            assert_eq!(
                (got.as_str(), from, wait),
                (id.as_str(), 3, Duration::from_millis(25_000))
            );
        }
        _ => panic!("not parked"),
    }
    assert!(matches!(
        handled(&f, &format!("{id}/out"), r#"{"from":0,"wait":0}"#),
        Handled::Reply(_)
    ));
    assert!(matches!(
        handled(&f, &format!("{id}/out"), r#"{"from":0}"#),
        Handled::Reply(_)
    ));
    assert_eq!(post(&f, &format!("{id}/close"), "").0, 200);
}

#[test]
fn a_wait_out_of_bounds_is_input_invalid() {
    let f = fx("wait-bounds", true);
    let id = post(&f, "open", OPEN).3["terminal"]
        .as_str()
        .unwrap()
        .to_string();
    for body in [
        r#"{"from":0,"wait":25001}"#,
        r#"{"from":0,"wait":-1}"#,
        r#"{"from":0,"wait":"5"}"#,
    ] {
        let (status, err, _, _) = post(&f, &format!("{id}/out"), body);
        assert_eq!((status, err.as_str()), (400, "input_invalid"), "{body}");
    }
    assert_eq!(post(&f, &format!("{id}/close"), "").0, 200);
}

#[test]
fn a_wait_needs_the_window_secret() {
    let f = fx("wait-secret", true);
    let id = post(&f, "open", OPEN).3["terminal"]
        .as_str()
        .unwrap()
        .to_string();
    let (status, err, rule, _) = run(
        &f,
        req("POST", &format!("/api/terminal/{id}/out")),
        r#"{"from":0,"wait":1000}"#,
    );
    assert_eq!(
        (status, err.as_str(), rule),
        (200, "presence_secret", Some("5.5"))
    );
    assert_eq!(post(&f, &format!("{id}/close"), "").0, 200);
}

#[test]
fn a_wait_on_an_unknown_terminal_is_refused_at_once() {
    let f = fx("wait-unknown", true);
    let (_, err, _, _) = post(
        &f,
        "00000000000000000000000000000000/out",
        r#"{"from":0,"wait":1000}"#,
    );
    assert_eq!(err, "terminal_unknown");
}
