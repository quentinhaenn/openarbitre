//! `arbitre serve` through the real binary and raw HTTP (ST-35 T-4a, T-4b, T-5; matrices
//! US-1 to US-6, plan P-12 to P-23). Stores are created by the CLI, never by `serve`.
mod support;

use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};
use support::surfaces::Env;
use support::surfaces::gui::{Resp, Server, page, raw, send};
use support::*;

/// A store created by the CLI, `fake-a` enabled, in its own home.
fn env(tag: &str) -> Env {
    let store = tmp(tag).join("arbitre.db");
    let e = Env {
        store,
        vars: vec![("ARBITRE_TEST_NOW".into(), "1768485900000".into())],
    };
    cli(&e, &["module", "enable", "--module", "fake-a"]);
    e
}

fn cli(e: &Env, args: &[&str]) -> Json {
    let mut a = args.to_vec();
    a.push("--json");
    let r = run(&mut on(&e.store, &e.vars, &a));
    assert_eq!(r.code, 0, "{args:?}: {}", r.stdout);
    success(&doc(&r))
}

fn home(e: &Env) -> PathBuf {
    e.store.parent().unwrap().to_path_buf()
}

fn written(e: &Env) -> usize {
    snapshot(&e.store).0.len()
}

#[track_caller]
fn error_id(r: &Resp) -> String {
    failure(&r.json()).2
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn read(port: u16, action: &str, input: &str) -> Resp {
    page(
        port,
        "GET",
        &format!("/api/{action}?input={}", enc(input)),
        "",
    )
}

fn write(port: u16, action: &str, input: &str) -> Resp {
    page(port, "POST", &format!("/api/{action}"), input)
}

// US-1 -------------------------------------------------------------------------------------

#[test]
fn starts_on_loopback_and_the_printed_port_rules_the_host_check() {
    // rows 1 and 4
    let e = env("serve-start");
    let s = Server::start(&e, &[]);
    assert_eq!(page(s.port, "GET", "/api/actions", "").status, 200);
    let other = format!("localhost:{}", s.port.wrapping_add(1));
    assert_eq!(
        send(s.port, "GET", "/", &[("Host", &other)], "").status,
        421
    );
}

#[test]
fn refuses_non_loopback_connections() {
    // row 2: the one allowed skip, when the host has no other address
    let e = env("serve-lan");
    let s = Server::start(&e, &[]);
    let lan = UdpSocket::bind("0.0.0.0:0")
        .and_then(|u| u.connect("192.0.2.1:9").and_then(|()| u.local_addr()))
        .ok()
        .filter(|a| !a.ip().is_loopback());
    let Some(lan) = lan else {
        eprintln!("skipped: this host has no non-loopback address");
        return;
    };
    assert!(TcpStream::connect((lan.ip(), s.port)).is_err(), "{lan}");
}

#[test]
fn a_taken_port_is_an_explicit_exit_1() {
    // row 3
    let e = env("serve-taken");
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port().to_string();
    let r = run(&mut on(&e.store, &e.vars, &["serve", "--port", &port]));
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains(&port), "{}", r.stderr);
    assert_eq!(r.stdout, "");
}

#[test]
fn an_absent_store_stops_serve_and_is_not_created() {
    // row 5
    let store = tmp("serve-absent").join("missing.db");
    let r = run(&mut on(&store, &[], &["serve", "--port", "0"]));
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no store at"), "{}", r.stderr);
    assert!(
        r.stderr
            .contains("run any arbitre command once to create it")
    );
    assert!(!store.exists());
}

#[test]
fn sigterm_and_sigint_stop_it_with_exit_0_within_2_s() {
    // row 8
    for sig in ["-TERM", "-INT"] {
        let e = env("serve-signal");
        let mut s = Server::start(&e, &[]);
        let pid = s.child.id().to_string();
        let ok = std::process::Command::new("kill")
            .args([sig, &pid])
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(ok.success());
        let t = Instant::now();
        let status = loop {
            if let Some(st) = s.child.try_wait().unwrap() {
                break st;
            }
            assert!(t.elapsed() < Duration::from_secs(2), "{sig}: still running");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(status.code(), Some(0), "{sig}");
    }
}

#[test]
fn the_page_says_how_to_install_when_no_files_are_there() {
    // row 6
    let e = env("serve-nofiles");
    let s = Server::start(&e, &[]);
    let r = page(s.port, "GET", "/", "");
    assert_eq!(r.status, 200);
    assert!(r.body.contains("arbitre serve install"), "{}", r.body);
}

#[test]
fn paths_outside_the_interface_directory_are_never_served() {
    // row 7 and the symlink row (R-10)
    let e = env("serve-traversal");
    let web = home(&e).join("web");
    std::fs::create_dir_all(&web).unwrap();
    std::fs::write(web.join("index.html"), "<p>hi").unwrap();
    std::fs::write(home(&e).join("secret.txt"), "secret").unwrap();
    std::os::unix::fs::symlink(home(&e).join("secret.txt"), web.join("link.txt")).unwrap();
    let s = Server::start(&e, &[]);
    assert_eq!(page(s.port, "GET", "/", "").body, "<p>hi");
    for p in [
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/..%2fsecret.txt",
        "//etc/hosts",
        "/link.txt",
        "/%00",
    ] {
        let r = page(s.port, "GET", p, "");
        assert_eq!(r.status, 404, "{p}: {}", r.body);
        assert!(!r.body.contains("secret"));
    }
}

// US-2 -------------------------------------------------------------------------------------

#[test]
fn a_read_returns_the_cli_document() {
    // row 1
    let e = env("serve-read");
    cli(&e, &["fake-a", "item-add", "--title", "Hello"]);
    let s = Server::start(&e, &[]);
    let r = read(s.port, "arbitre.item.list", "{}");
    assert_eq!(r.status, 200);
    let cli_doc = doc(&run(&mut on(
        &e.store,
        &e.vars,
        &["item", "list", "--json"],
    )));
    assert_eq!(r.json(), cli_doc);
    assert_eq!(r.json()["data"]["items"][0]["title"], "Hello");
}

#[test]
fn a_write_by_post_has_the_effect_and_a_read_sees_it() {
    // US-2 row 3, US-3 row 11
    let e = env("serve-write");
    let s = Server::start(&e, &[]);
    let r = write(s.port, "arbitre.test.write", r#"{"key":"k"}"#);
    assert_eq!((r.status, r.json()["ok"].clone()), (200, json!(true)));
    let r = read(s.port, "arbitre.test.read", "{}");
    assert_eq!(r.json()["data"]["keys"], json!(["k"]));
    // ST-140: a page write without the window secret is the command-line author
    let author = snapshot(&e.store)
        .0
        .last()
        .map(|(_, w)| format!("{:?}", w.author));
    assert_eq!(author.as_deref(), Some("CliUser"));
}

#[test]
fn usage_and_route_errors() {
    // US-2 rows 4 to 7, US-3 row 12
    let e = env("serve-errors");
    let s = Server::start(&e, &[]);
    let before = written(&e);
    let bad = read(s.port, "arbitre.test.read", "{");
    assert_eq!(bad.status, 400);
    assert_eq!(error_id(&bad), "input_invalid");
    assert_eq!(read(s.port, "x.y", "{}").status, 404);
    let get_write = read(s.port, "arbitre.test.write", r#"{"key":"k"}"#);
    assert_eq!(get_write.status, 405);
    assert_eq!(write(s.port, "arbitre.test.read", "{}").status, 405);
    assert_eq!(written(&e), before, "nothing written");
}

#[test]
fn the_input_is_checked_against_the_schema_before_the_call() {
    // P-14: five invalid shapes, nothing executed
    let e = env("serve-input");
    let s = Server::start(&e, &[]);
    let before = written(&e);
    for body in [
        r#"{"key":1}"#,
        r#"{"key":"k","extra":"x"}"#,
        "{}",
        "[1]",
        "not json",
        r#"{"key":"k","fail":"other"}"#,
    ] {
        let r = write(s.port, "arbitre.test.write", body);
        assert_eq!(r.status, 400, "{body}");
        assert_eq!(error_id(&r), "input_invalid", "{body}");
    }
    let twice = format!(
        "/api/arbitre.test.read?input={}&input={}",
        enc("{}"),
        enc("{}")
    );
    let r = page(s.port, "GET", &twice, "");
    assert_eq!((r.status, error_id(&r)), (400, "input_invalid".to_string()));
    assert_eq!(written(&e), before);
}

#[test]
fn a_panicking_action_answers_internal_error_and_the_server_goes_on() {
    // P-15
    let e = env("serve-panic");
    let s = Server::start(&e, &[]);
    let r = write(
        s.port,
        "arbitre.test.write",
        r#"{"key":"k","fail":"panic"}"#,
    );
    assert_eq!(
        (r.status, error_id(&r)),
        (500, "internal_error".to_string())
    );
    assert_eq!(read(s.port, "arbitre.test.read", "{}").status, 200);
}

#[test]
fn the_catalogue_follows_the_store_on_every_request() {
    // P-13: module enabled by the CLI while serve runs, then disabled
    let e = env("serve-catalog");
    cli(&e, &["module", "disable", "--module", "fake-a"]);
    let s = Server::start(&e, &[]);
    let names = |s: &Server| -> Vec<String> {
        let r = page(s.port, "GET", "/api/actions", "");
        let d = r.json();
        let a = d["data"]["actions"].as_array().unwrap().clone();
        a.iter()
            .map(|x| x["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert!(!names(&s).contains(&"fake-a.list".to_string()));
    let r = read(s.port, "fake-a.list", "{}");
    assert_eq!(
        failure(&r.json()),
        ("module_not_enabled".into(), 4, "module_not_enabled".into())
    );
    cli(&e, &["module", "enable", "--module", "fake-a"]);
    assert!(names(&s).contains(&"fake-a.list".to_string()));
    assert_eq!(read(s.port, "fake-a.list", "{}").json()["ok"], true);
    cli(&e, &["module", "disable", "--module", "fake-a"]);
    assert!(!names(&s).contains(&"fake-a.list".to_string()));
}

#[test]
fn the_action_list_carries_pilot_only_actions() {
    // RG-ST35-2.3
    let e = env("serve-list");
    let s = Server::start(&e, &[]);
    let d = page(s.port, "GET", "/api/actions", "").json();
    let a = d["data"]["actions"].as_array().unwrap().clone();
    let done = a.iter().find(|x| x["name"] == "arbitre.item.done").unwrap();
    assert_eq!(done["pilot_only"], true);
    assert_eq!(done["mutating"], true);
    let list = a.iter().find(|x| x["name"] == "arbitre.item.list").unwrap();
    assert_eq!(
        (&list["pilot_only"], &list["mutating"]),
        (&json!(false), &json!(false))
    );
}

#[test]
fn the_action_list_names_the_inputs_of_each_action() {
    // ST-101: a surface greys a control whose input the server lacks
    let e = env("serve-inputs");
    cli(&e, &["module", "enable", "--module", "plan"]);
    let s = Server::start(&e, &[]);
    let d = page(s.port, "GET", "/api/actions", "").json();
    let a = d["data"]["actions"].as_array().unwrap().clone();
    let input = |name: &str| -> Vec<String> {
        let x = a.iter().find(|x| x["name"] == name).unwrap();
        let names = x["inputs"].as_array().unwrap();
        names
            .iter()
            .map(|n| n.as_str().unwrap().to_string())
            .collect()
    };
    assert!(input("plan.add").contains(&"project".to_string()));
    assert_eq!(input("plan.list"), ["status", "scores", "order"]);
    assert_eq!(input("arbitre.item.project"), Vec::<String>::new());
}

#[test]
fn a_deleted_store_is_an_error_document_until_it_is_back() {
    // US-2 row 11, P-12
    let e = env("serve-deleted");
    let s = Server::start(&e, &[]);
    let gone = home(&e).join("gone.db");
    std::fs::rename(&e.store, &gone).unwrap();
    let r = read(s.port, "arbitre.item.list", "{}");
    assert_eq!(
        (r.status, error_id(&r)),
        (200, "storage_unavailable".to_string())
    );
    assert!(
        std::fs::metadata(&e.store).is_err(),
        "serve did not create it"
    );
    std::fs::rename(&gone, &e.store).unwrap();
    assert_eq!(read(s.port, "arbitre.item.list", "{}").json()["ok"], true);
}

// US-3 -------------------------------------------------------------------------------------

#[test]
fn host_rows() {
    let e = env("serve-host");
    let s = Server::start(&e, &[]);
    let p = s.port;
    let get = |host: &str| send(p, "GET", "/api/actions", &[("Host", host)], "").status;
    assert_eq!(get(&format!("LOCALHOST:{p}")), 200);
    assert_eq!(get(&format!("127.0.0.1:{p}")), 200);
    for bad in [
        format!("evil.test:{p}"),
        format!("localhost.evil.test:{p}"),
        "localhost:9999".to_string(),
        format!("[::1]:{p}"),
        format!("0.0.0.0:{p}"),
        format!("localhost.:{p}"),
        "localhost".to_string(),
        String::new(),
    ] {
        assert_eq!(get(&bad), 421, "{bad:?}");
    }
    assert_eq!(raw(p, "GET / HTTP/1.0\r\n\r\n").status, 421);
    let twice = format!(
        "GET / HTTP/1.1\r\nHost: localhost:{p}\r\nHost: localhost:{p}\r\nConnection: close\r\n\r\n"
    );
    assert_eq!(raw(p, &twice).status, 421);
}

#[test]
fn origin_and_fetch_site_rows() {
    // US-3 rows 8 to 11 and the amendments (P-18); a refused write leaves the store unchanged
    let e = env("serve-origin");
    let s = Server::start(&e, &[]);
    let p = s.port;
    let host = format!("localhost:{p}");
    let before = written(&e);
    let post = |origins: &[&str]| {
        let mut h = vec![("Host", host.as_str())];
        h.extend(origins.iter().map(|o| ("Origin", *o)));
        send(p, "POST", "/api/arbitre.test.write", &h, r#"{"key":"k"}"#).status
    };
    assert_eq!(post(&["https://evil.test"]), 403);
    assert_eq!(post(&["null"]), 403);
    assert_eq!(post(&[]), 403);
    assert_eq!(
        post(&["http://localhost:8406", "http://localhost:8406"]),
        403
    );
    assert_eq!(written(&e), before);
    assert_eq!(post(&[&format!("http://127.0.0.1:{p}")]), 200);
    let get = |extra: (&str, &str)| send(p, "GET", "/api/actions", &[("Host", &host), extra], "");
    assert_eq!(get(("Origin", "https://evil.test")).status, 403);
    assert_eq!(get(("Sec-Fetch-Site", "cross-site")).status, 403);
    assert_eq!(get(("Sec-Fetch-Site", "same-site")).status, 403);
    assert_eq!(get(("Sec-Fetch-Site", "same-origin")).status, 200);
    assert_eq!(get(("Sec-Fetch-Site", "none")).status, 200);
}

#[test]
fn every_response_carries_the_security_headers_and_no_cors() {
    // rows 13, 14
    let e = env("serve-headers");
    let s = Server::start(&e, &[]);
    let p = s.port;
    let host = format!("localhost:{p}");
    let all = [
        page(p, "GET", "/", ""),
        page(p, "GET", "/api/actions", ""),
        page(p, "GET", "/api/x.y", ""),
        page(p, "GET", "/nope", ""),
        send(p, "GET", "/", &[("Host", "evil.test")], ""),
        send(
            p,
            "OPTIONS",
            "/api/actions",
            &[("Host", &host), ("Origin", "https://evil.test")],
            "",
        ),
        send(
            p,
            "POST",
            "/api/arbitre.test.write",
            &[("Host", &host)],
            "{}",
        ),
    ];
    for r in &all {
        let csp = r.header("Content-Security-Policy").unwrap_or_default();
        assert!(
            csp.contains("frame-ancestors 'none'"),
            "{}: {r:?}",
            r.status
        );
        assert_eq!(r.header("X-Content-Type-Options"), Some("nosniff"));
        assert!(
            r.headers
                .iter()
                .all(|(k, _)| !k.to_ascii_lowercase().starts_with("access-control-"))
        );
    }
    assert_eq!(all[1].header("Cache-Control"), Some("no-store"));
    assert_eq!(all[5].status, 405);
}

#[test]
fn a_pilot_only_action_is_refused_without_presence() {
    // row 15
    let e = env("serve-pilot");
    let s = Server::start(&e, &[]);
    let before = written(&e);
    let r = write(s.port, "arbitre.item.done", r#"{"id":"x"}"#);
    assert_eq!(r.status, 200);
    assert_eq!(
        failure(&r.json()),
        ("refusal".into(), 1, "presence_required".into())
    );
    assert_eq!(written(&e), before);
}

fn pilot_post(port: u16, action: &str, body: &str) -> Resp {
    let origin = format!("http://localhost:{port}");
    let host = format!("localhost:{port}");
    send(
        port,
        "POST",
        &format!("/api/pilot/{action}"),
        &[
            ("Host", host.as_str()),
            ("Origin", origin.as_str()),
            ("Sec-Fetch-Site", "same-origin"),
        ],
        body,
    )
}

#[test]
fn the_module_switch_needs_the_window_and_enable_has_no_pilot_route() {
    // ST-65 cases 6 and 7
    let e = env("serve-switch");
    let s = Server::start(&e, &[]);
    let before = written(&e);
    let r = pilot_post(
        s.port,
        "arbitre.module.switch",
        r#"{"input":{"module":"fake-b","enabled":true}}"#,
    );
    assert_eq!(
        failure(&r.json()),
        ("refusal".into(), 1, "presence_required".into())
    );
    let r = pilot_post(
        s.port,
        "arbitre.module.enable",
        r#"{"input":{"module":"fake-b"}}"#,
    );
    assert_eq!(error_id(&r), "not_pilot_action");
    assert_eq!(written(&e), before);
}

#[test]
fn oversized_bodies_are_cut() {
    // rows 17, 18
    let e = env("serve-body");
    let s = Server::start(&e, &[]);
    let p = s.port;
    let host = format!("localhost:{p}");
    let origin = format!("http://localhost:{p}");
    let before = written(&e);
    let head = [("Host", host.as_str()), ("Origin", origin.as_str())];
    let mut h = head.to_vec();
    h.push(("Content-Length", "2097152"));
    let r = raw(
        p,
        &format!(
            "POST /api/arbitre.test.write HTTP/1.1\r\nConnection: close\r\n{}\r\n",
            h.iter()
                .map(|(k, v)| format!("{k}: {v}\r\n"))
                .collect::<String>()
        ),
    );
    assert_eq!(r.status, 413);
    let big = "a".repeat((1 << 20) + 1);
    let chunked = format!(
        "POST /api/arbitre.test.write HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{big}\r\n0\r\n\r\n",
        big.len()
    );
    assert_eq!(raw(p, &chunked).status, 413);
    assert_eq!(written(&e), before);
}

#[test]
fn one_refusal_is_one_log_line_and_a_flood_is_capped() {
    // P-20
    let e = env("serve-log");
    let s = Server::start(&e, &[]);
    let r = send(
        s.port,
        "GET",
        "/secret?x=1",
        &[("Host", "evil.test:1")],
        "body ignored",
    );
    assert_eq!(r.status, 421);
    std::thread::sleep(Duration::from_millis(300));
    let log = s.stderr();
    assert_eq!(log.lines().count(), 1, "{log}");
    for want in ["3.1", "GET", "/secret", "evil.test:1"] {
        assert!(log.contains(want), "{want} in {log}");
    }
    assert!(!log.contains("body ignored") && !log.contains("x=1"));
    for _ in 0..200 {
        send(s.port, "GET", "/", &[("Host", "evil.test:1")], "");
    }
    std::thread::sleep(Duration::from_millis(300));
    let n = s.stderr().lines().count();
    assert!((2..=12).contains(&n), "{n} lines");
}

#[test]
fn head_is_get_without_a_body_and_reads_only() {
    let e = env("serve-head");
    let s = Server::start(&e, &[]);
    let get = page(s.port, "GET", "/api/actions", "");
    let head = page(s.port, "HEAD", "/api/actions", "");
    assert_eq!((head.status, head.body.as_str()), (200, ""));
    assert_eq!(head.header("Content-Length"), get.header("Content-Length"));
    let w = page(
        s.port,
        "HEAD",
        "/api/arbitre.test.write?input=%7B%22key%22%3A%22k%22%7D",
        "",
    );
    assert_eq!(w.status, 405);
}

// US-6 -------------------------------------------------------------------------------------

#[test]
fn manifest_and_icons() {
    let e = env("serve-icons");
    let s = Server::start(&e, &[]);
    for p in [
        "/manifest.webmanifest",
        "/favicon.ico",
        "/apple-touch-icon.png",
    ] {
        assert_eq!(page(s.port, "GET", p, "").status, 204, "{p} before install");
    }
    let web = home(&e).join("web");
    std::fs::create_dir_all(&web).unwrap();
    std::fs::write(web.join("manifest.webmanifest"), r#"{"name":"arbitre"}"#).unwrap();
    std::fs::write(web.join("favicon.ico"), [0u8, 0, 1, 0]).unwrap();
    std::fs::write(web.join("apple-touch-icon.png"), [0x89, b'P', b'N', b'G']).unwrap();
    let m = page(s.port, "GET", "/manifest.webmanifest", "");
    assert_eq!(m.header("Content-Type"), Some("application/manifest+json"));
    assert_eq!(m.json()["name"], "arbitre");
    for (p, t) in [
        ("/favicon.ico", "image/x-icon"),
        ("/apple-touch-icon.png", "image/png"),
    ] {
        let r = send(
            s.port,
            "GET",
            p,
            &[("Host", &format!("localhost:{}", s.port))],
            "",
        );
        assert_eq!((r.status, r.header("Content-Type")), (200, Some(t)));
    }
}

// US-2 change signal (T-5) -----------------------------------------------------------------

/// `GET /api/changes?since=n` on its own thread; the answer arrives on the channel.
fn long_poll(port: u16, since: i64) -> std::sync::mpsc::Receiver<Resp> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(page(
            port,
            "GET",
            &format!("/api/changes?since={since}"),
            "",
        ));
    });
    rx
}

fn put(e: &Env, key: &str) {
    cli(e, &["test", "write", "--key", key]);
}

fn generation(r: &Resp) -> i64 {
    r.json()["data"]["generation"].as_i64().expect("generation")
}

#[test]
fn a_cli_write_answers_a_parked_request_within_500_ms() {
    // matrix US-2 row 9, PROP-ST35-3; the second write proves the watch survives `-wal` churn
    let e = env("serve-signal-write");
    let s = Server::start(&e, &[]);
    for (since, key) in (0_i64..).zip(["a", "b"]) {
        let rx = long_poll(s.port, since);
        std::thread::sleep(Duration::from_millis(300));
        put(&e, key);
        let t = Instant::now();
        let r = rx.recv_timeout(Duration::from_millis(500)).expect("signal");
        assert!(t.elapsed() < Duration::from_millis(500));
        assert_eq!(generation(&r), since + 1);
    }
}

#[test]
fn reads_never_signal() {
    // the feedback loop of archi 3.4: serve's own opens must not wake it
    let e = env("serve-nofeedback");
    let s = Server::start(&e, &[]);
    let rx = long_poll(s.port, 0);
    std::thread::sleep(Duration::from_millis(300));
    for _ in 0..20 {
        assert_eq!(read(s.port, "arbitre.item.list", "{}").status, 200);
    }
    assert!(
        rx.recv_timeout(Duration::from_millis(1500)).is_err(),
        "answered by a read"
    );
    put(&e, "a");
    assert_eq!(
        generation(&rx.recv_timeout(Duration::from_secs(2)).unwrap()),
        1
    );
}

#[test]
fn a_change_with_no_page_open_is_seen_by_the_next_call() {
    let e = env("serve-nopage");
    let s = Server::start(&e, &[]);
    put(&e, "a");
    std::thread::sleep(Duration::from_millis(400));
    let r = page(s.port, "GET", "/api/changes?since=0", "");
    assert_eq!(generation(&r), 1);
}

#[test]
fn the_ninth_parked_request_answers_the_oldest_with_204() {
    // matrix US-4 row 8
    let e = env("serve-park");
    let s = Server::start(&e, &[]);
    let first = long_poll(s.port, 0);
    std::thread::sleep(Duration::from_millis(100));
    let rest: Vec<_> = (0..8)
        .map(|_| {
            std::thread::sleep(Duration::from_millis(50));
            long_poll(s.port, 0)
        })
        .collect();
    assert_eq!(
        first.recv_timeout(Duration::from_secs(2)).unwrap().status,
        204
    );
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        rest.iter().all(|r| r.try_recv().is_err()),
        "eight stay parked"
    );
    put(&e, "a");
    for r in &rest {
        assert_eq!(r.recv_timeout(Duration::from_secs(2)).unwrap().status, 200);
    }
}

#[test]
fn memory_after_start_on_a_seeded_store_stays_under_the_bound() {
    // P-19: 1,000 writes read once at start; peak margin of S6 respected (50 MiB)
    use arbitre_core::{Author, Change, LocalChange, RecordId, ready};
    use arbitre_sqlite::{Options, SqliteStore};
    let e = env("serve-rss");
    let s = SqliteStore::open(&e.store, &Options::default()).unwrap();
    let changes: Vec<_> = (0..1000)
        .map(|i| LocalChange {
            record: RecordId {
                module: "seed".into(),
                category: "item".into(),
                id: format!("i{i:04}"),
            },
            change: Change::field("v", b"x"),
            author: Author::System,
        })
        .collect();
    ready(arbitre_core::Store::apply_local(&s, 1_000, &changes)).expect("seed");
    drop(s);
    let srv = Server::start(&e, &[]);
    std::thread::sleep(Duration::from_millis(500));
    let ps = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &srv.child.id().to_string()])
        .output()
        .unwrap();
    let kib: u64 = String::from_utf8_lossy(&ps.stdout).trim().parse().unwrap();
    assert!(kib < 50 * 1024, "{kib} KiB after start");
}

// US-4 (Linux): the documented thread set at rest ------------------------------------------

#[cfg(target_os = "linux")]
#[test]
fn idle_threads() {
    // RG-ST35-4.6: main, accept and 4 to 6 pool threads (unnamed, so `arbitre`), 4 workers,
    // the watcher, the signal thread, the refresh loop (ST-36) and the session loop (ST-38a). The presence thread exists
    // only while a window is open. Nothing else.
    let e = env("serve-threads");
    let s = Server::start(&e, &[]);
    std::thread::sleep(Duration::from_secs(2));
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for t in std::fs::read_dir(format!("/proc/{}/task", s.child.id())).unwrap() {
        let comm = std::fs::read_to_string(t.unwrap().path().join("comm")).unwrap();
        *seen.entry(comm.trim().to_string()).or_default() += 1;
    }
    let get = |k: &str| seen.get(k).copied().unwrap_or(0);
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert_eq!(
        (
            get("worker"),
            get("watch"),
            get("signal"),
            get("refresh"),
            get("session")
        ),
        (4, 1, 1, 1, 1),
        "{seen:?}"
    );
    assert!((6..=8).contains(&get("arbitre")), "{seen:?}");
}

#[test]
fn a_relative_store_path_works() {
    // the watcher watches the store's directory: `--store a.db` has none until made absolute
    let e = env("serve-relative");
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_arbitre"));
    c.current_dir(home(&e))
        .args(["serve", "--port", "0", "--store", "arbitre.db"])
        .env("HOME", home(&e))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    let mut line = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(child.stdout.take().unwrap()),
        &mut line,
    )
    .unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    // watching: the change request stays parked (no watch: 503 at once)
    let rx = long_poll(port, 0);
    let parked = rx.recv_timeout(Duration::from_millis(500)).is_err();
    let _ = child.kill();
    let _ = child.wait();
    assert!(parked, "the watch is not running");
}

#[test]
fn http_fills_omitted_list() {
    // ST-107 CASE-107-5: `arbitre.test.echo` declares required `flag` (boolean) and `tag` (list);
    // HTTP fills them as MCP does, and answers the same data.
    use support::surfaces::Surface;
    use support::surfaces::mcp::Mcp;
    let e = env("serve-fill");
    let s = Server::start(&e, &[]);
    let r = read(s.port, "arbitre.test.echo", r#"{"text":"a"}"#);
    let want = json!({"text": "a", "flag": false, "tag": [], "remark": "echoed"});
    assert_eq!((r.status, r.json()["data"].clone()), (200, want.clone()));
    let m = Mcp.call(&e, "arbitre.test.echo", &json!({"text": "a"}));
    assert_eq!(m.doc["data"], want);
}
