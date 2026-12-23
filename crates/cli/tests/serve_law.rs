//! ST-238 P-0: a `law.verify` asked over HTTP while one runs is refused at once. `cargo` is a shim held by the
//! test, so nothing is compiled.
#![cfg(unix)]
mod support;

use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use anvil_core::{Author, SimClock, ready};
use anvil_memory::ops;
use anvil_sqlite::{Options, SqliteStore};
use support::surfaces::Env;
use support::surfaces::gui::{Resp, Server, own, page};
use support::*;

const LAW: &str = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const LIB: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {}\n";
/// Well under the 30 s of the shim and the 10 s the client waits, with room for a loaded machine.
const AT_ONCE: Duration = Duration::from_secs(5);

/// Two declared repositories, and a `cargo` that adds a line to `calls` (not for `--exact`: one per Verify), then waits while `hold` exists.
struct Held {
    env: Env,
    home: PathBuf,
    one: PathBuf,
    two: PathBuf,
}

impl Held {
    fn new(tag: &str) -> Held {
        let home = tmp(tag).canonicalize().unwrap();
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        // gives up after 30 s so a failed test leaves no process behind
        let script = format!(
            "#!/bin/sh\n[ \"$1\" = test ] || exit 0\ncase \"$*\" in *--exact*) exact=1 ;; *) echo x >> '{0}/calls' ;; esac\nn=0\nwhile [ -e '{0}/hold' ] && [ $n -lt 600 ]; do sleep 0.05; n=$((n+1)); done\nif [ -e '{0}/broken' ]; then echo 'error: could not compile'; exit 101; fi\nif [ -n \"$exact\" ] && [ -e '{0}/broken-run' ]; then echo 'error: could not compile'; exit 101; fi\necho '     Running unittests src/lib.rs (target/debug/deps/x)'\ncase \"$*\" in *--list*) echo 'discount_above_half_is_refused: test' ;; *) echo 'test discount_above_half_is_refused ... ok' ;; esac\n",
            home.display()
        );
        write_exec(&bin.join("cargo"), &script, &[]);
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        let env = Env {
            store: home.join("anvil.db"),
            vars: vec![
                ("PATH".into(), path.into()),
                ("CARGO_TARGET_DIR".into(), home.join("target").into()),
            ],
        };
        let enable = run(&mut on(
            &env.store,
            &[],
            &["module", "enable", "--module", "law"],
        ));
        assert_eq!(enable.code, 0, "{}", enable.stderr);
        let [one, two] = ["one", "two"].map(|name| repo(&env, &home.join(name)));
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = ops::Ctx::new(&clock, Author::UiUser, "declare");
        let repos = [&one, &two].map(|r| r.display().to_string());
        let store = SqliteStore::open(&env.store, &Options::default()).unwrap();
        ready(ops::set_project(&store, &ctx, "p", "employer", &repos)).unwrap();
        std::fs::write(home.join("hold"), "").unwrap();
        Held {
            env,
            home,
            one,
            two,
        }
    }

    fn calls(&self) -> usize {
        std::fs::read_to_string(self.home.join("calls")).map_or(0, |t| t.lines().count())
    }

    fn release(&self) {
        std::fs::remove_file(self.home.join("hold")).unwrap();
    }
}

/// A committed repository with one law, its `.spec` and its test.
fn repo(env: &Env, dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("laws")).unwrap();
    let toml = "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\n";
    std::fs::write(dir.join("Cargo.toml"), toml).unwrap();
    std::fs::write(dir.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(dir.join("laws/pricing.law"), LAW).unwrap();
    let git = |args: &[&str]| {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
        let mut cmd = Command::new("git");
        let out = cmd.current_dir(dir).args(id).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    let compiled = run(on(&env.store, &env.vars, &["law", "compile"]).current_dir(dir));
    assert_eq!(compiled.code, 0, "{}", compiled.stderr);
    git(&["add", "."]);
    git(&["commit", "-qm", "a"]);
    dir.to_path_buf()
}

fn body(repo: &Path) -> String {
    serde_json::json!({ "repo": repo }).to_string()
}

/// `POST /api/law.verify` from the page, on its own thread.
fn ask(port: u16, repo: &Path) -> Receiver<Resp> {
    let body = body(repo);
    let (tx, rx) = channel();
    std::thread::spawn(move || tx.send(page(port, "POST", "/api/law.verify", &body)));
    rx
}

/// The refusal of `r`, which must come at once.
fn refused(r: &Receiver<Resp>) -> String {
    let r = r.recv_timeout(AT_ONCE).expect("an answer at once");
    let e = &r.json()["error"];
    assert_eq!(e["id"], "law_verify_running", "{}", r.body);
    assert_eq!(e["category"], "refusal", "{}", r.body);
    e["message"].as_str().unwrap().to_string()
}

fn until(what: &str, f: impl Fn() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(8), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn three_more_verifies_are_refused_at_once_and_run_nothing() {
    let h = Held::new("serve-law");
    let s = Server::start(&h.env, &[]);
    let first = ask(s.port, &h.one);
    until("the first run reached cargo", || h.calls() == 1);

    let more = [(); 3].map(|()| ask(s.port, &h.one));
    for r in &more {
        let said = refused(r);
        assert!(said.contains(&h.one.display().to_string()), "{said}");
        assert!(said.contains(" UTC"), "since when: {said}");
    }
    let t = Instant::now();
    assert_eq!(page(s.port, "GET", "/api/actions", "").status, 200);
    assert!(t.elapsed() < AT_ONCE, "{:?}", t.elapsed());
    assert!(first.try_recv().is_err(), "the first still runs");

    h.release();
    let r = first
        .recv_timeout(Duration::from_secs(9))
        .expect("an answer");
    // no test of the fixture reports a case, so the rule reads VACUOUS: a verdict all the same
    let rule = &r.json()["data"]["rows"][0];
    assert_eq!(
        (&rule["id"], &rule["verdict"]),
        (&"REF-01".into(), &"VACUOUS".into())
    );
    assert_eq!(h.calls(), 1, "nothing else ran");
}

#[test]
fn a_verify_of_another_repository_is_refused_and_names_the_one_that_runs() {
    let h = Held::new("serve-law-two");
    let s = Server::start(&h.env, &[]);
    let _first = ask(s.port, &h.one);
    until("the first run reached cargo", || h.calls() == 1);
    let said = refused(&ask(s.port, &h.two));
    assert!(said.contains(&h.one.display().to_string()), "{said}");
    assert!(!said.contains(&h.two.display().to_string()), "{said}");
    assert_eq!(h.calls(), 1);
    h.release();
}

#[test]
fn a_client_that_left_still_blocks_a_second_run_until_the_first_ends() {
    let h = Held::new("serve-law-left");
    let s = Server::start(&h.env, &[]);
    let mut gone = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    let body = body(&h.one);
    let mut head = "POST /api/law.verify HTTP/1.1\r\n".to_string();
    for (k, v) in own(s.port, true) {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    write!(gone, "{head}Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    until("the first run reached cargo", || h.calls() == 1);
    drop(gone);

    refused(&ask(s.port, &h.one));
    h.release();
    // the end of a run nobody waits for is not announced: ask until one is accepted
    until("a run is accepted again", || {
        let r = page(s.port, "POST", "/api/law.verify", &body).json();
        r["error"]["id"] != "law_verify_running"
    });
    assert_eq!(h.calls(), 2, "the accepted one ran");
}

#[test]
fn a_failed_run_leaves_the_next_one_free() {
    let h = Held::new("serve-law-failed");
    std::fs::write(h.home.join("broken"), "").unwrap();
    h.release();
    let s = Server::start(&h.env, &[]);
    for n in 1..=2 {
        let r = page(s.port, "POST", "/api/law.verify", &body(&h.one));
        assert_eq!(r.json()["error"]["id"], "law_test_run_failed", "{}", r.body);
        assert_eq!(h.calls(), n);
    }
}

#[test]
fn a_run_of_the_named_tests_that_starts_no_program_is_a_failed_run() {
    let h = Held::new("serve-law-broken-run");
    std::fs::write(h.home.join("broken-run"), "").unwrap();
    h.release();
    let s = Server::start(&h.env, &[]);
    let r = page(s.port, "POST", "/api/law.verify", &body(&h.one));
    assert_eq!(r.json()["error"]["id"], "law_test_run_failed", "{}", r.body);
}

#[test]
fn the_command_line_is_not_held_by_a_run_of_the_page() {
    let h = Held::new("serve-law-cli");
    let s = Server::start(&h.env, &[]);
    let first = ask(s.port, &h.one);
    until("the first run reached cargo", || h.calls() == 1);
    let mut cli = on(&h.env.store, &h.env.vars, &["law", "verify"])
        .current_dir(&h.one)
        .spawn()
        .unwrap();
    until("the command line reached cargo too", || h.calls() == 2);
    h.release();
    cli.wait().unwrap();
    let r = first
        .recv_timeout(Duration::from_secs(9))
        .expect("an answer");
    assert_eq!(r.json()["data"]["rows"][0]["id"], "REF-01", "{}", r.body);
}
