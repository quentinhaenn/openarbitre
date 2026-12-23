//! ST-225: reports being computed leave the HTTP workers free. Git is held by a shim, so the reports last as
//! long as the test wants.
#![cfg(unix)]
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use support::surfaces::Env;
use support::surfaces::gui::{Resp, Server, page, send};
use support::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().into()
}

/// Every git of the server waits while `hold` exists, and adds its pid to `calls` when it starts.
struct Held {
    env: Env,
    head: String,
    home: std::path::PathBuf,
}

impl Held {
    fn new(tag: &str) -> Held {
        let home = tmp(tag).canonicalize().unwrap();
        let clone = home.join("clone");
        std::fs::create_dir_all(&clone).unwrap();
        git(&clone, &["init", "-q", "-b", "main"]);
        git(
            &clone,
            &["remote", "add", "origin", "https://github.com/o/r.git"],
        );
        std::fs::write(clone.join("a.txt"), "one\n").unwrap();
        git(&clone, &["add", "."]);
        git(&clone, &["commit", "-qm", "a"]);
        git(&clone, &["checkout", "-qb", "feat"]);
        std::fs::write(clone.join("a.txt"), "two\n").unwrap();
        git(&clone, &["commit", "-qam", "b"]);
        let head = git(&clone, &["rev-parse", "HEAD"]);

        let store = home.join("anvil.db");
        let enable = run(&mut on(
            &store,
            &[],
            &["module", "enable", "--module", "diff"],
        ));
        assert_eq!(enable.code, 0, "{}", enable.stderr);
        let sum = run(on(&store, &[], &["diff", "summarize"]).current_dir(&clone));
        assert_eq!(sum.code, 0, "{}", sum.stderr);

        let real = run(Command::new("sh").args(["-c", "command -v git"])).stdout;
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let shim = bin.join("git");
        // gives up after 30 s so a failed test leaves no process behind
        let script = format!(
            "#!/bin/sh\necho $$ >> '{0}/calls'\nn=0\nwhile [ -e '{0}/hold' ] && [ $n -lt 600 ]; do sleep 0.05; n=$((n+1)); done\nexec '{1}' \"$@\"\n",
            home.display(),
            real.trim()
        );
        std::fs::write(&shim, script).unwrap();
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(home.join("hold"), "").unwrap();
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        Held {
            env: Env {
                store,
                vars: vec![("PATH".into(), path.into())],
            },
            head,
            home,
        }
    }

    fn calls(&self) -> usize {
        std::fs::read_to_string(self.home.join("calls")).map_or(0, |t| t.lines().count())
    }

    fn pids(&self) -> Vec<String> {
        let calls = std::fs::read_to_string(self.home.join("calls")).unwrap_or_default();
        calls.lines().map(String::from).collect()
    }

    fn release(&self) {
        std::fs::remove_file(self.home.join("hold")).unwrap();
    }

    /// `POST /api/diff.report` for pull request `n` on its own thread.
    fn report(&self, port: u16, n: usize) -> Receiver<Resp> {
        let body = format!(r#"{{"pr":"o/r#{n}","head":"{}"}}"#, self.head);
        let (tx, rx) = channel();
        std::thread::spawn(move || tx.send(page(port, "POST", "/api/diff.report", &body)));
        rx
    }
}

fn until(what: &str, f: impl Fn() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(8), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn six_pending_reports_leave_the_server_answering_and_two_run_at_a_time() {
    let h = Held::new("serve-compute");
    let s = Server::start(&h.env, &[]);
    let reports: Vec<_> = (1..=6).map(|n| h.report(s.port, n)).collect();
    until("two reports started", || h.calls() >= 2);
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(h.calls(), 2, "one held git per running report");

    let t = Instant::now();
    assert_eq!(page(s.port, "GET", "/api/actions", "").status, 200);
    assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
    assert!(
        reports.iter().all(|r| r.try_recv().is_err()),
        "still computing"
    );

    h.release();
    for (n, r) in (1..).zip(&reports) {
        let r = r.recv_timeout(Duration::from_secs(9)).expect("an answer");
        assert_eq!(r.status, 200);
        assert_eq!(r.json()["data"]["report"]["pr"], n, "its own answer");
    }
}

#[test]
fn reports_a_page_abandoned_before_they_started_are_never_computed() {
    let h = Held::new("serve-compute-page");
    let s = Server::start(&h.env, &[]);
    let host = format!("localhost:{}", s.port);
    let origin = format!("http://{host}");
    let ask = |n: usize| {
        let (port, host, origin) = (s.port, host.clone(), origin.clone());
        let body = format!(r#"{{"pr":"o/r#{n}","head":"{}"}}"#, h.head);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let headers = [
                ("Host", host.as_str()),
                ("Origin", origin.as_str()),
                ("Sec-Fetch-Site", "same-origin"),
                ("X-Anvil-Page", "page-1"),
            ];
            tx.send(send(port, "POST", "/api/diff.report", &headers, &body))
        });
        rx
    };
    let mut all = vec![];
    for n in 1..=2 {
        all.push(ask(n));
        until("a report started", || h.calls() >= n);
    }
    all.push(ask(3));
    std::thread::sleep(Duration::from_millis(400));
    for n in 4..=12 {
        all.push(ask(n));
        let r = all[n - 2].recv_timeout(Duration::from_secs(8));
        let r = r.expect("the one before is dropped");
        assert_eq!(r.status, 503);
        assert_eq!(r.json()["error"]["id"], "superseded", "{}", r.body);
    }
    assert_eq!(h.calls(), 2, "none of the dropped ones started");
    h.release();
    let r = all[11]
        .recv_timeout(Duration::from_secs(9))
        .expect("answer");
    assert_eq!(r.json()["data"]["report"]["pr"], 12);
}

/// What must never run is answered without waiting for a computation, and takes nobody's place.
#[test]
fn a_refused_request_never_enters_the_queue() {
    let h = Held::new("serve-compute-origin");
    let s = Server::start(&h.env, &[]);
    let two: Vec<_> = (1..=2).map(|n| h.report(s.port, n)).collect();
    until("two reports started", || h.calls() >= 2);
    let waiting = h.report(s.port, 3);
    std::thread::sleep(Duration::from_millis(400));

    let host = format!("localhost:{}", s.port);
    let origin = format!("http://{host}");
    let (own, foreign) = (("Origin", origin.as_str()), "https://evil.example");
    let at_once = |method: &str, path: &str, headers: &[(&str, &str)], want: u16| {
        let t = Instant::now();
        let r = send(s.port, method, path, headers, "");
        assert_eq!(r.status, want, "{method} {path} {headers:?}");
        assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
    };
    let host = ("Host", host.as_str());
    for n in 1..=9 {
        let path = format!("/api/diff.report?n={n}");
        at_once("POST", &path, &[host, ("Origin", foreign)], 403);
    }
    let cross = ("Sec-Fetch-Site", "cross-site");
    at_once("GET", "/api/diff.summary", &[host, cross], 403);
    let evil = ("Host", "evil.example");
    at_once("POST", "/api/diff.report", &[evil, own], 421);
    at_once("DELETE", "/api/diff.report", &[host, own], 405);
    // declared, never sent
    let huge = ("Content-Length", "1048577");
    at_once("POST", "/api/diff.report", &[host, own, huge], 413);

    assert!(waiting.try_recv().is_err(), "still waiting");
    h.release();
    for r in two.iter().chain([&waiting]) {
        let r = r.recv_timeout(Duration::from_secs(9)).expect("an answer");
        assert_eq!(r.status, 200);
    }
}

#[test]
fn a_stored_summary_answers_while_git_is_stalled_for_good() {
    let h = Held::new("serve-compute-summary");
    let s = Server::start(&h.env, &[]);
    let two: Vec<_> = (1..=2).map(|n| h.report(s.port, n)).collect();
    until("two reports started", || h.calls() >= 2);
    let _third = h.report(s.port, 3);
    std::thread::sleep(Duration::from_millis(400));
    // no git answers from here on: the summary cannot tell its age, and says so (ST-225)
    let input = format!(
        "%7B%22pr%22%3A%22o%2Fr%231%22%2C%22head%22%3A%22{}%22%7D",
        h.head
    );
    let before = h.pids().len();
    let t = Instant::now();
    let r = page(
        s.port,
        "GET",
        &format!("/api/diff.summary?input={input}"),
        "",
    );
    assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
    assert_eq!(r.json()["data"]["freshness"], "unknown", "{}", r.body);
    assert!(two.iter().all(|r| r.try_recv().is_err()), "still computing");
    // `hold` is still there: a git of the summary can only be gone because it was killed
    assert!(h.pids().len() > before, "the summary ran no git");
    until("a git of the summary is left behind", || {
        h.pids()[before..].iter().all(|p| {
            let alive = Command::new("kill").args(["-0", p]).output().unwrap();
            !alive.status.success()
        })
    });
    h.release();
}
