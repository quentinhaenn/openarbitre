//! ST-79: the login child against a scripted `gh`; gh's real output shapes were read by running it.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const OLD: &str = r#"{"state":"success","active":true,"host":"github.com","login":"old-one","tokenSource":"keyring","scopes":"repo","gitProtocol":"https"}"#;

const OLD_IDLE: &str =
    r#"{"state":"success","active":false,"host":"github.com","login":"old-one"}"#;

fn dir() -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-connect-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A `gh` that lists `OLD`, and also `new_login` once `auth login` has exited 0.
fn script(login_body: &str, new_login: &str) -> (String, PathBuf) {
    let d = dir();
    let bin = d.join("gh");
    let new =
        format!(r#"{{"state":"success","active":true,"host":"github.com","login":"{new_login}"}}"#);
    let body = format!(
        r#"#!/bin/sh
case "$1 $2" in
"auth status") O='{OLD}'; [ -e "{d}/noactive" ] && O='{OLD_IDLE}'; if [ -e "{d}/signed" ]; then N='{new}'; echo '{{"hosts":{{"github.com":['"$N,$O"']}}}}'; else echo '{{"hosts":{{"github.com":['"$O"']}}}}'; fi ;;
"auth switch") echo "$@" > "{d}/switch" ;;
"auth login") echo "$@" > "{d}/argv"; {login_body}; touch "{d}/signed" ;;
esac
"#,
        d = d.display()
    );
    std::fs::write(&bin, body).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    for _ in 0..100 {
        match Command::new(&bin).arg("probe").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                thread::sleep(Duration::from_millis(10));
            }
            _ => break,
        }
    }
    (bin.to_str().unwrap().into(), d)
}

const PRINTS: &str = r#"echo "! First copy your one-time code: AB12-CD34" >&2; echo "Open this URL to continue in your web browser: https://github.com/login/device" >&2; sleep 0.4"#;

fn until(c: &Connect, f: impl Fn(&Snapshot) -> bool) -> Snapshot {
    for _ in 0..250 {
        let s = c.snapshot();
        if f(&s) {
            return s;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("condition never held");
}

fn finished(c: &Connect) -> Snapshot {
    until(c, |s| s.result.is_some())
}

#[test]
fn gh_lines_give_the_code_and_the_url() {
    assert_eq!(
        parse_line("! First copy your one-time code: 5FD2-566B"),
        (Some("5FD2-566B".into()), None)
    );
    assert_eq!(
        parse_line(
            "Open this URL to continue in your web browser: https://github.com/login/device"
        ),
        (None, Some("https://github.com/login/device".into()))
    );
    assert_eq!(parse_line("Open https://evil.example/x"), (None, None));
    assert_eq!(parse_line("abcd-1234 ABCD_1234 ABCD-12345"), (None, None));
}

#[test]
fn logins_are_read_from_the_hosts_json() {
    let json = r#"{"hosts":{"github.com":[{"state":"success","active":true,"login":"quentinhaenn"},{"state":"error","active":false,"login":"broken"},{"state":"success","active":false,"login":"quentinhaenn-ops"}],"ghe.example":[{"state":"success","active":true,"login":"other"}]}}"#;
    assert_eq!(
        parse_logins(json),
        [
            ("quentinhaenn".into(), true),
            ("quentinhaenn-ops".into(), false)
        ]
    );
    assert!(parse_logins(r#"{"hosts":{}}"#).is_empty());
    assert!(parse_logins("not json").is_empty());
}

#[test]
fn the_new_account_wins_else_the_active_one() {
    let a = |l: &str, on: bool| (l.to_string(), on);
    let before = [a("x", true)];
    assert_eq!(
        pick(&before, &[a("y", true), a("x", false)]).as_deref(),
        Some("y")
    );
    assert_eq!(
        pick(&before, &[a("z", false), a("x", true)]).as_deref(),
        Some("z")
    );
    let known = [a("x", false), a("y", true)];
    assert_eq!(pick(&known, &known).as_deref(), Some("y"));
    assert_eq!(pick(&before, &[]), None);
}

#[test]
fn the_code_shows_while_gh_waits_then_the_new_login_is_returned() {
    let (bin, d) = script(PRINTS, "new-one");
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("personal").unwrap();
    let s = until(&c, |s| s.code.is_some() && s.url.is_some());
    assert!(s.running && s.result.is_none());
    assert_eq!(s.code.as_deref(), Some("AB12-CD34"));
    assert_eq!(s.url.as_deref(), Some("https://github.com/login/device"));
    let s = finished(&c);
    assert_eq!(s.result, Some(Ok("new-one".into())));
    assert_eq!((s.env.as_str(), s.running), ("personal", false));
    let argv = std::fs::read_to_string(d.join("argv")).unwrap();
    assert_eq!(
        argv.trim(),
        "auth login --hostname github.com --web --clipboard=false"
    );
}

#[test]
fn a_second_start_while_one_runs_is_refused() {
    let (bin, _d) = script(PRINTS, "new-one");
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("employer").unwrap();
    assert_eq!(c.start("personal").unwrap_err().0, "login_running");
    assert_eq!(c.snapshot().env, "employer");
    finished(&c);
    c.start("personal").expect("free again once finished");
}

#[test]
fn no_code_line_kills_the_child_and_refuses() {
    let (bin, d) = script("exec sleep 30", "new-one");
    let c = Connect::with_bin(&bin, 5_000, 300);
    c.start("employer").unwrap();
    let s = finished(&c);
    assert_eq!(s.result.unwrap().unwrap_err().0, "login_no_code");
    assert!(!c.snapshot().running);
    assert!(!d.join("signed").exists());
}

#[test]
fn a_login_that_runs_too_long_is_killed() {
    let (bin, _d) = script(&format!("{PRINTS}; exec sleep 30"), "new-one");
    let c = Connect::with_bin(&bin, 600, 300);
    c.start("employer").unwrap();
    let s = finished(&c);
    assert_eq!(s.result.unwrap().unwrap_err().0, "login_timeout");
    assert!(!c.snapshot().running);
}

#[test]
fn a_failing_gh_binds_nothing() {
    let (bin, d) = script("echo 'denied' >&2; exit 1", "new-one");
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("employer").unwrap();
    assert_eq!(finished(&c).result.unwrap().unwrap_err().0, "login_failed");
    assert!(!d.join("signed").exists());
}

#[test]
fn an_invalid_login_from_gh_is_refused() {
    let (bin, _d) = script(PRINTS, "bad-");
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("employer").unwrap();
    assert_eq!(finished(&c).result.unwrap().unwrap_err().0, "login_invalid");
}

#[test]
fn a_missing_gh_is_refused_at_start() {
    let c = Connect::with_bin("/nonexistent/gh", 1_000, 1_000);
    assert_eq!(c.start("employer").unwrap_err().0, "login_gh_missing");
    assert!(!c.snapshot().running);
}

#[test]
fn dropping_the_connect_kills_the_child() {
    let (bin, _d) = script(&format!("echo $$ > {}/pid; exec sleep 30", "$0.d"), "x");
    let pid_file = PathBuf::from(format!("{bin}.d/pid"));
    std::fs::create_dir_all(format!("{bin}.d")).unwrap();
    let c = Connect::with_bin(&bin, 60_000, 60_000);
    c.start("employer").unwrap();
    for _ in 0..250 {
        if std::fs::read_to_string(&pid_file).is_ok_and(|p| p.ends_with('\n')) {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let pid = std::fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .to_string();
    let alive = || {
        Command::new("kill")
            .args(["-0", &pid])
            .status()
            .unwrap()
            .success()
    };
    assert!(alive());
    drop(c);
    assert!(!alive());
}

#[test]
fn the_previously_active_account_is_put_back_after_a_login() {
    let (bin, d) = script(PRINTS, "new-one");
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("personal").unwrap();
    assert_eq!(finished(&c).result, Some(Ok("new-one".into())));
    let switch = std::fs::read_to_string(d.join("switch")).unwrap();
    assert_eq!(
        switch.trim(),
        "auth switch --hostname github.com --user old-one"
    );
}

#[test]
fn nothing_is_switched_when_no_account_was_active() {
    let (bin, d) = script(PRINTS, "new-one");
    std::fs::write(d.join("noactive"), "").unwrap();
    let c = Connect::with_bin(&bin, 5_000, 2_000);
    c.start("personal").unwrap();
    assert_eq!(finished(&c).result, Some(Ok("new-one".into())));
    assert!(!d.join("switch").exists());
}

#[test]
fn every_module_set_sees_the_same_login() {
    let (a, b) = (Connect::new(), Connect::new());
    assert!(Arc::ptr_eq(&a.inner, &b.inner));
    lock(&a.inner).env = "employer".into();
    assert_eq!(b.snapshot().env, "employer");
    lock(&a.inner).env = String::new();
}
