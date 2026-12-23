//! ST-167: sandbox store, simulated presence, write cut, journeys (`.ctdd/stories/ST-167/`).
mod support;

use std::path::{Path, PathBuf};

use serde_json::Value as Json;
use support::network::{Mode, Observer};
use support::surfaces::Env;
use support::surfaces::gui::{Resp, Server, page, send};
use support::*;

const NOW: (&str, &str) = ("ANVIL_TEST_NOW", "1768485900000");

fn vars() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    vec![(NOW.0.into(), NOW.1.into())]
}

fn init(dir: &Path, extra: &[&str]) -> Run {
    let d = dir.display().to_string();
    let mut a = vec!["sandbox", "init", "--store", d.as_str()];
    a.extend(extra);
    anvil(dir.parent().unwrap(), &a)
}

/// A real store (no marker) with the modules the write-cut tests call.
fn real(tag: &str) -> Env {
    let store = tmp(tag).join("anvil.db");
    populate(&store);
    modules_on(Env {
        store,
        vars: vars(),
    })
}

/// A sandbox store made by `sandbox init`.
fn sandbox(tag: &str) -> Env {
    let dir = tmp(tag).join("sb");
    let r = init(&dir, &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    modules_on(Env {
        store: dir.join("anvil.db"),
        vars: vars(),
    })
}

fn modules_on(e: Env) -> Env {
    for m in ["plan", "prs"] {
        let r = run(&mut on(
            &e.store,
            &e.vars,
            &["module", "enable", "--module", m],
        ));
        assert_eq!(r.code, 0, "{m}: {}{}", r.stdout, r.stderr);
    }
    e
}

fn written(e: &Env) -> usize {
    snapshot(&e.store).0.len()
}

fn open_simulated(port: u16) -> Resp {
    page(port, "POST", "/api/presence/open-simulated", "{}")
}

fn secret_of(r: &Resp) -> String {
    let d = r.json();
    assert_eq!(d["ok"], true, "{d}");
    d["data"]["secret"].as_str().expect("secret").to_string()
}

fn pilot(port: u16, secret: &str, action: &str, input: &str) -> Resp {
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
            ("X-Anvil-Presence", secret),
        ],
        &format!(r#"{{"input":{input}}}"#),
    )
}

fn error_id(r: &Resp) -> String {
    failure(&r.json()).2
}

// T-1 ---------------------------------------------------------------------------------------

#[test]
fn init_writes_the_marker() {
    let dir = tmp("sb-init").join("sb");
    let r = init(&dir, &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(dir.join("sandbox")).unwrap().trim(),
        "anvil-sandbox v1"
    );
    let r = anvil(
        &dir,
        &[
            "module",
            "list",
            "--store",
            dir.join("anvil.db").to_str().unwrap(),
        ],
    );
    assert_eq!(r.code, 0, "the store opens: {}", r.stderr);
}

#[test]
fn copy_equals_the_source_and_leaves_it_untouched() {
    let src = tmp("sb-src").join("anvil.db");
    populate(&src);
    let before = std::fs::read(&src).unwrap();
    let dir = tmp("sb-copy").join("sb");
    let r = init(&dir, &["--copy-from", src.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(std::fs::read(&src).unwrap(), before);
    let (copy, _) = snapshot(&dir.join("anvil.db"));
    let (orig, _) = snapshot(&src);
    assert_eq!(copy.len(), 2);
    assert_eq!(copy, orig);
    assert!(dir.join("sandbox").is_file());
}

#[test]
fn existing_non_empty_target_is_refused() {
    let e = real("sb-nonempty");
    let dir: PathBuf = e.store.parent().unwrap().to_path_buf();
    let before = std::fs::read(&e.store).unwrap();
    let r = init(&dir, &[]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("store_not_empty"), "{}", r.stderr);
    assert_eq!(std::fs::read(&e.store).unwrap(), before);
    assert!(!dir.join("sandbox").exists());
}

#[test]
fn no_command_marks_an_existing_store() {
    let e = real("sb-mark");
    let d = e.store.parent().unwrap().display().to_string();
    let r = anvil(
        e.store.parent().unwrap(),
        &["sandbox", "mark", "--store", &d],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(!e.store.parent().unwrap().join("sandbox").exists());
}

// T-2: the presence rule -------------------------------------------------------------------

#[test]
fn simulated_presence_refused_on_a_real_store() {
    let e = real("sb-real-presence");
    let s = Server::start(&e, &[]);
    let before = written(&e);
    let r = open_simulated(s.port);
    assert_eq!(error_id(&r), "sandbox_only");
    assert!(!r.body.contains("secret"), "{}", r.body);
    let state = page(s.port, "GET", "/api/presence", "").json();
    assert_ne!(state["data"]["open"], true, "{state}");
    assert_eq!(written(&e), before);
}

#[test]
fn simulated_presence_opens_on_a_sandbox_store() {
    let e = sandbox("sb-open");
    let s = Server::start(&e, &[]);
    let secret = secret_of(&open_simulated(s.port));
    let r = pilot(
        s.port,
        &secret,
        "anvil.module.switch",
        r#"{"module":"plan","enabled":true}"#,
    );
    assert_eq!(r.json()["ok"], true, "{}", r.body);
}

#[test]
fn a_wrong_secret_is_still_refused() {
    let e = sandbox("sb-wrong");
    let s = Server::start(&e, &[]);
    let _ = secret_of(&open_simulated(s.port));
    let r = pilot(
        s.port,
        "not-the-secret",
        "anvil.module.switch",
        r#"{"module":"plan","enabled":true}"#,
    );
    assert_eq!(error_id(&r), "presence_secret");
}

#[test]
fn the_presence_state_says_whether_the_store_is_a_sandbox() {
    let sb = sandbox("sb-state-flag");
    let s = Server::start(&sb, &[]);
    assert_eq!(
        page(s.port, "GET", "/api/presence", "").json()["data"]["sandbox"],
        true
    );
    let e = real("sb-state-flag-real");
    let s = Server::start(&e, &[]);
    assert_eq!(
        page(s.port, "GET", "/api/presence", "").json()["data"]["sandbox"],
        false
    );
}

#[test]
fn the_real_route_is_unchanged() {
    let e = sandbox("sb-real-route");
    let s = Server::start(&e, &[]);
    let r = page(s.port, "POST", "/api/presence/open", "{}");
    assert_ne!(r.json()["ok"], true, "{}", r.body);
    let state = page(s.port, "GET", "/api/presence", "").json();
    assert_ne!(state["data"]["open"], true, "{state}");
}

#[test]
fn a_marker_without_the_exact_content_is_not_a_sandbox() {
    let e = real("sb-badmarker");
    std::fs::write(e.store.parent().unwrap().join("sandbox"), "hello").unwrap();
    let s = Server::start(&e, &[]);
    assert_eq!(error_id(&open_simulated(s.port)), "sandbox_only");
}

#[test]
fn the_marker_must_sit_next_to_the_served_file() {
    // a sandbox directory does not make its sibling a sandbox
    let sb = sandbox("sb-sibling");
    let other = sb.store.parent().unwrap().parent().unwrap().join("real.db");
    populate(&other);
    let e = Env {
        store: other,
        vars: vars(),
    };
    let s = Server::start(&e, &[]);
    assert_eq!(error_id(&open_simulated(s.port)), "sandbox_only");
}

#[test]
fn a_cross_site_post_cannot_open_simulated_presence() {
    let e = sandbox("sb-csrf");
    let s = Server::start(&e, &[]);
    let host = format!("localhost:{}", s.port);
    let r = send(
        s.port,
        "POST",
        "/api/presence/open-simulated",
        &[
            ("Host", host.as_str()),
            ("Origin", "http://evil.example"),
            ("Sec-Fetch-Site", "cross-site"),
        ],
        "{}",
    );
    assert_ne!(r.status, 200, "{}", r.body);
    assert!(!r.body.contains("secret"));
}

#[test]
fn marker_forged_after_start_is_refused() {
    let e = real("sb-forged");
    let s = Server::start(&e, &[]);
    std::fs::write(
        e.store.parent().unwrap().join("sandbox"),
        "anvil-sandbox v1\n",
    )
    .unwrap();
    assert_eq!(error_id(&open_simulated(s.port)), "sandbox_only");
}

#[cfg(unix)]
#[test]
fn a_symlinked_marker_or_db_is_not_a_sandbox() {
    let real_env = real("sb-link-target");
    let sb = sandbox("sb-link-src");
    let dir = sb.store.parent().unwrap().to_path_buf();
    // marker as a symlink
    let m = dir.join("sandbox");
    let keep = std::fs::read_to_string(&m).unwrap();
    std::fs::remove_file(&m).unwrap();
    let held = dir.join("held");
    std::fs::write(&held, keep).unwrap();
    std::os::unix::fs::symlink(&held, &m).unwrap();
    let s = Server::start(&sb, &[]);
    assert_eq!(error_id(&open_simulated(s.port)), "sandbox_only");
    drop(s);
    // db as a symlink to a real store, marker regular
    std::fs::remove_file(&m).unwrap();
    std::fs::rename(&held, &m).unwrap();
    let link = dir.join("link.db");
    std::os::unix::fs::symlink(&real_env.store, &link).unwrap();
    let e = Env {
        store: link,
        vars: vars(),
    };
    let s = Server::start(&e, &[]);
    assert_eq!(error_id(&open_simulated(s.port)), "sandbox_only");
}

// T-3: write cut ---------------------------------------------------------------------------

const WRITES: [(&str, &str); 5] = [
    ("anvil.calendar.connect", r#"{"environment":"employer"}"#),
    ("anvil.calendar.disconnect", r#"{"environment":"employer"}"#),
    (
        "prs.merge",
        r#"{"environment":"employer","locator":"o/r#1","head":"abc","base":"main","title":"t","message":""}"#,
    ),
    ("plan.blocks.apply", r#"{"span":1}"#),
    ("prs.account.connect", r#"{"environment":"employer"}"#),
];

#[test]
fn writes_are_refused_without_network() {
    let o = Observer::start(Mode::Cut);
    let mut e = sandbox("sb-cut");
    e.vars.extend(o.env());
    let s = Server::start(&e, &[]);
    let secret = secret_of(&open_simulated(s.port));
    for (action, input) in WRITES {
        let r = pilot(s.port, &secret, action, input);
        assert_eq!(error_id(&r), "sandbox_no_write", "{action}: {}", r.body);
    }
    assert_eq!(o.take(), vec![], "no connection attempt");
}

#[test]
fn prs_refresh_is_cut_through_the_real_action() {
    let o = Observer::start(Mode::Cut);
    let mut e = sandbox("sb-refresh");
    e.vars.extend(o.env());
    let s = Server::start(&e, &[]);
    let r = page(
        s.port,
        "POST",
        "/api/prs.refresh",
        r#"{"environment":"employer"}"#,
    );
    assert_eq!(error_id(&r), "sandbox_no_write", "{}", r.body);
    assert_eq!(o.take(), vec![], "no connection attempt");
}

#[test]
fn reads_still_work() {
    let e = sandbox("sb-reads");
    let s = Server::start(&e, &[]);
    let r = page(s.port, "GET", "/api/plan.list?input=%7B%7D", "");
    assert_eq!(r.json()["ok"], true, "{}", r.body);
}

#[test]
fn a_real_store_is_not_affected() {
    let e = real("sb-notcut");
    let s = Server::start(&e, &[]);
    let r = page(s.port, "POST", "/api/presence/open-simulated", "{}");
    assert_eq!(error_id(&r), "sandbox_only");
    // the gate answers presence_required, never sandbox_no_write
    for (action, input) in WRITES {
        let r = pilot(s.port, "x", action, input);
        assert_ne!(error_id(&r), "sandbox_no_write", "{action}");
    }
}

// T-4: journeys ----------------------------------------------------------------------------

/// ST-243 step 0: simulated presence on a copy opens no shell, enrols no key, takes no place.
#[test]
fn a_sandbox_made_from_a_store_cannot_act_with_its_window_open() {
    let src = real("sb-copy-src");
    let dir = tmp("sb-copy-acts").join("sb");
    let r = init(&dir, &["--copy-from", src.store.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let e = Env {
        store: dir.join("anvil.db"),
        vars: vars(),
    };
    let s = Server::start(&e, &[]);
    let secret = secret_of(&open_simulated(s.port));
    let (host, origin) = (
        format!("localhost:{}", s.port),
        format!("http://localhost:{}", s.port),
    );
    let ask = |path: &str, body: &str| {
        let headers = [
            ("Host", host.as_str()),
            ("Origin", origin.as_str()),
            ("Sec-Fetch-Site", "same-origin"),
            ("X-Anvil-Presence", secret.as_str()),
        ];
        send(s.port, "POST", path, &headers, body)
    };
    for (path, body) in [
        ("/api/terminal/open", r#"{"dir":"/","cols":80,"rows":24}"#),
        ("/api/presence/challenge", r#"{"purpose":"enrol"}"#),
        ("/api/presence/enrol", "{}"),
        ("/api/presence/remove", r#"{"id":"x"}"#),
    ] {
        let r = ask(path, body);
        assert_eq!(error_id(&r), "store_is_copy", "{path}: {}", r.body);
    }
    let r = pilot(s.port, &secret, "anvil.store.adopt", "{}");
    assert_eq!(error_id(&r), "sandbox_no_write", "{}", r.body);
    assert!(!dir.join("anvil.db.home").exists());
}

/// ST-243 step 0: a marker beside the platform's default store gives nothing.
#[test]
fn the_default_store_is_never_a_sandbox() {
    let home = tmp("sb-default");
    let data = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        home.join(".local/share")
    };
    let store = data.join("anvil/anvil.db");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    populate(&store);
    std::fs::write(store.with_file_name("sandbox"), "anvil-sandbox v1\n").unwrap();
    let mut vars = vars();
    vars.push(("HOME".into(), home.into()));
    let s = Server::start(&Env { store, vars }, &[]);
    let r = open_simulated(s.port);
    assert_eq!(error_id(&r), "sandbox_only", "{}", r.body);
    assert!(!r.body.contains("secret"));
}

fn journeys() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/journeys");
    let mut v: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|x| x == "toml"))
        .map(|f| {
            let name = f.path().file_stem().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(f.path()).unwrap())
        })
        .collect();
    v.sort();
    v
}

/// The quoted value after `key = "` on one line.
fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let p = format!("{key} = \"");
    let line = text.lines().find_map(|l| l.strip_prefix(p.as_str()))?;
    line.strip_suffix('"')
}

#[test]
fn journeys_parse() {
    let all = journeys();
    assert!(!all.is_empty());
    for (name, t) in &all {
        assert!(
            field(t, "screen").is_some_and(|s| !s.is_empty()),
            "{name}: screen"
        );
        assert!(
            field(t, "expect").is_some_and(|s| !s.is_empty()),
            "{name}: expect"
        );
        let steps = t
            .split("steps = [")
            .nth(1)
            .and_then(|r| r.split(']').next());
        assert!(
            steps.is_some_and(|s| s.matches('"').count() >= 2),
            "{name}: steps"
        );
    }
}

#[test]
fn journey_screens_are_known_views() {
    let route = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/ui/src/route.ts"),
    )
    .unwrap();
    let line = route
        .lines()
        .find(|l| l.starts_with("export const PAGES"))
        .expect("PAGES");
    let pages: Vec<&str> = line.split('\'').skip(1).step_by(2).collect();
    assert!(pages.contains(&"agenda"), "{pages:?}");
    for (name, t) in journeys() {
        let screen = field(&t, "screen").unwrap_or_default();
        assert!(
            pages.contains(&screen),
            "{name}: {screen:?} not in {pages:?}"
        );
    }
}

#[test]
fn journey_names_are_the_six() {
    let names: Vec<String> = journeys().into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        [
            "agenda-override",
            "gantt",
            "laws",
            "review-reject-blocks-merge",
            "setup",
            "triage"
        ]
    );
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/journeys/README.md")
            .is_file()
    );
}

#[allow(dead_code)]
fn _unused(_: Json) {}
