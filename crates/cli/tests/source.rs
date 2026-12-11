//! ST-34 T-5: reconciliation through the real binary, with a fake `gh` first on `PATH`
//! (RG-ST34-1.1, 1.3, 4.1, 5.2, 5.4; PROP-ST34-1, 4, 5, 7).
mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value as Json;
use support::surfaces::Env;
use support::surfaces::gui::{Server, page};
use support::*;

const NOW: u64 = 1_768_485_900_000;

struct Ctx {
    store: PathBuf,
    copy: PathBuf,
    gh: PathBuf,
    tick: std::cell::Cell<u64>,
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
}

/// A `gh` that answers `api <path>` from `<path with / as _>.json` and logs each call.
/// `gh auth token --user X` prints `tok-X`; each `api` call logs the `GH_TOKEN` it ran with.
const FAKE_GH: &str = r#"#!/bin/sh
if [ "$1" = auth ]; then echo "tok-$4"; exit 0; fi
echo "$*" >> "$FAKE_GH_DIR/calls"
echo "$GH_TOKEN" >> "$FAKE_GH_DIR/tokens"
sleep "${FAKE_GH_SLEEP:-0}"
f="$FAKE_GH_DIR/$(echo "$2" | tr / _).json"
if [ -f "$f" ]; then cat "$f"; else echo "gh: Not Found (HTTP 404)" >&2; exit 1; fi
"#;

fn ctx(tag: &str) -> Ctx {
    ctx_in(tag, &[("employer", "alice")])
}

/// The copy is declared in an employer project; `accounts` are the `(environment, login)` bound.
fn ctx_in(tag: &str, accounts: &[(&str, &str)]) -> Ctx {
    let home = tmp(tag);
    let copy = home.join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    git(&copy, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&copy, &["config", k, v]);
    }
    std::fs::write(copy.join("a.txt"), "one").unwrap();
    git(&copy, &["add", "a.txt"]);
    git(&copy, &["commit", "-q", "-m", "one"]);
    let gh = home.join("bin");
    std::fs::create_dir_all(gh.join("empty")).unwrap();
    let script = gh.join("gh");
    write_exec(&script, FAKE_GH, &[]);
    let c = Ctx {
        store: home.join("arbitre.db"),
        copy,
        gh,
        tick: 0.into(),
    };
    assert_eq!(c.go(&["module", "enable", "--module", "agents"]).0, 0);
    c.declare_employer();
    for (env, login) in accounts {
        c.bind(env, login);
    }
    c
}

impl Ctx {
    fn declare_employer(&self) {
        let clock = arbitre_core::SimClock::new(NOW);
        let mem = arbitre_memory::ops::Ctx::new(&clock, arbitre_core::Author::UiUser, "declare");
        let store = arbitre_sqlite::SqliteStore::open(&self.store, &Default::default()).unwrap();
        let repos = [self.copy.display().to_string()];
        let set = arbitre_memory::ops::set_project(&store, &mem, "p", "employer", &repos);
        arbitre_core::ready(set).unwrap();
    }

    /// Binds `login` to `env` as the pilot's `prs.account.set` does.
    fn bind(&self, env: &str, login: &str) {
        let store = arbitre_sqlite::SqliteStore::open(&self.store, &Default::default()).unwrap();
        let change = arbitre_core::LocalChange {
            record: arbitre_core::RecordId {
                module: "prs".into(),
                category: "account".into(),
                id: env.into(),
            },
            change: arbitre_core::Change::field("login", login.as_bytes()),
            author: arbitre_core::Author::UiUser,
        };
        arbitre_core::ready(arbitre_core::Store::apply_local(&store, NOW, &[change])).unwrap();
    }

    /// The `GH_TOKEN` of each `gh api` call.
    fn tokens(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.gh.join("tokens")).unwrap_or_default();
        log.lines().map(String::from).collect()
    }

    fn run(&self, args: &[&str], with_gh: bool) -> (Run, Json) {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string());
        c.env_remove("ARBITRE_SESSION");
        c.env("FAKE_GH_DIR", &self.gh);
        // The machine's own login: no read may use it.
        c.env("GH_TOKEN", "ambient").env("GITHUB_TOKEN", "ambient");
        let path = std::env::var("PATH").unwrap_or_default();
        // Without `gh`, `PATH` holds one empty directory: the spawn fails.
        let path = if with_gh {
            format!("{}:{path}", self.gh.display())
        } else {
            self.gh.join("empty").display().to_string()
        };
        c.env("PATH", path);
        let r = run(&mut c);
        let d = doc(&r);
        (r, d)
    }

    fn go(&self, args: &[&str]) -> (i32, Json) {
        let (r, d) = self.run(args, true);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.go(args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn authorize(&self, title: &str, objects: &[&str]) -> String {
        let copy = self.copy.display().to_string();
        let mut a = vec![
            "agents",
            "gesture",
            "authorize",
            "--tool",
            "claude",
            "--repo",
            copy.as_str(),
        ];
        a.extend([
            "--copy",
            copy.as_str(),
            "--title",
            title,
            "--command",
            "gh pr merge 36",
        ]);
        for o in objects {
            a.extend(["--object", o]);
        }
        let d = self.ok(&a);
        d["id"].as_str().expect("id").to_string()
    }

    fn put(&self, path: &str, body: &str) {
        let name = format!("{}.json", path.replace('/', "_"));
        std::fs::write(self.gh.join(name), body).unwrap();
    }

    fn calls(&self) -> usize {
        std::fs::read_to_string(self.gh.join("calls")).map_or(0, |s| s.lines().count())
    }

    fn status_of(&self, id: &str) -> String {
        let d = self.ok(&["item", "show", "--id", id]);
        d["stored_status"].as_str().unwrap().to_string()
    }
}

const MERGED: &str =
    r#"{"state":"closed","merged":true,"updated_at":"2026-12-05T10:00:00Z","head":{"sha":"abc"}}"#;
const OPEN: &str =
    r#"{"state":"open","merged":false,"updated_at":"2026-12-05T09:00:00Z","head":{"sha":"abc"}}"#;
const PR: &str = "code_review:acme/app#36";

#[test]
fn a_merged_main_object_closes_the_gesture_once_for_many_citers() {
    // Matrix rows 1, 11; PROP-ST34-1, 5, 7: one call, only `gh`.
    let c = ctx("merged");
    let a = c.authorize("Merge PR 36", &[PR]);
    let b = c.authorize("Merge PR 36 again", &[PR, "code_review:acme/app#40"]);
    c.put("repos/acme/app/pulls/36", MERGED);
    c.put("repos/acme/app/pulls/40", OPEN);
    let d = c.ok(&["source", "refresh"]);
    assert_eq!(
        (d["read"].as_i64(), d["closed"].as_i64()),
        (Some(2), Some(2)),
        "{d}"
    );
    assert_eq!(c.calls(), 2);
    let (r, _) = c.run(&["item", "list"], true);
    assert!(
        r.stderr.contains("done outside the executor"),
        "{}",
        r.stderr
    );
    assert_eq!(
        (c.status_of(&a).as_str(), c.status_of(&b).as_str()),
        ("done", "done")
    );
    let facts = snapshot(&c.store)
        .0
        .iter()
        .filter(|(_, w)| w.record.module == "arbitre" && w.record.category == "source")
        .count();
    assert!(facts > 0);
    // Matrix row 12 flavour: within the max age nothing is read again.
    assert_eq!(c.ok(&["source", "refresh"])["read"].as_i64(), Some(0));
    assert_eq!(c.calls(), 2);
}

#[test]
fn a_refresh_reads_with_the_environment_account_never_the_ambient_login() {
    // ST-148 AC-1, AC-2, INV-148-1.
    let c = ctx("token");
    c.authorize("Merge PR 36", &[PR]);
    c.put("repos/acme/app/pulls/36", OPEN);
    let d = c.ok(&["source", "refresh"]);
    assert_eq!(
        (d["read"].as_i64(), d["unread"].as_i64()),
        (Some(1), Some(0))
    );
    assert_eq!(c.tokens(), ["tok-alice"]);
}

#[test]
fn a_gesture_whose_environment_has_no_account_is_unread_and_gh_is_not_called() {
    let c = ctx_in("no-account", &[]);
    let a = c.authorize("Merge PR 36", &[PR]);
    c.put("repos/acme/app/pulls/36", MERGED);
    let d = c.ok(&["source", "refresh"]);
    assert_eq!(
        (d["read"].as_i64(), d["unread"].as_i64()),
        (Some(0), Some(1))
    );
    assert_eq!((c.calls(), c.tokens()), (0, Vec::<String>::new()));
    assert_eq!(c.status_of(&a), "active");
}

#[test]
fn an_unreachable_forge_leaves_the_gesture_unknown_and_active() {
    // Matrix row 5; PROP-ST34-4. No `gh`: no token for the account, so nothing is read (ST-148).
    let c = ctx("down");
    let a = c.authorize("Merge PR 36", &[PR]);
    let (r, d) = c.run(&["source", "refresh"], false);
    assert_eq!(r.code, 0, "{d}");
    let data = success(&d);
    assert_eq!(
        (
            data["closed"].as_i64(),
            data["failed"].as_i64(),
            data["unread"].as_i64()
        ),
        (Some(0), Some(0), Some(1))
    );
    assert_eq!(c.status_of(&a), "active");
    let (_, s) = c.run(&["source", "status"], false);
    assert_eq!(success(&s)["unknown"].as_i64(), Some(1));
}

#[test]
fn pilot_only_source_actions_are_refused_by_the_cli() {
    // Matrix row 20; F-9.
    let c = ctx("pilot");
    let before = snapshot(&c.store).0.len();
    for args in [
        &["source", "answer", "--option", "none"][..],
        &["source", "suspect", "--id", "x"],
    ] {
        let (code, d) = c.go(args);
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "pilot_only"),
            "{args:?}"
        );
    }
    assert_eq!(snapshot(&c.store).0.len(), before);
}

#[test]
fn a_status_read_calls_nothing_and_writes_nothing() {
    // Matrix row 25; PROP-ST34-6.
    let c = ctx("status");
    c.authorize("Merge PR 36", &[PR]);
    let before = snapshot(&c.store).0.len();
    let d = c.ok(&["source", "status"]);
    assert_eq!(
        (d["due"].as_bool(), d["verifiable"].as_i64()),
        (Some(true), Some(1))
    );
    assert_eq!((snapshot(&c.store).0.len(), c.calls()), (before, 0));
}

#[test]
fn two_refreshes_through_the_server_make_one_set_of_calls() {
    // Matrix row 15; PROP-ST34-6 (RG-ST34-5.3).
    let c = ctx("serve");
    c.authorize("Merge PR 36", &[PR]);
    c.authorize("Merge PR 37", &["code_review:acme/app#37"]);
    c.put("repos/acme/app/pulls/36", OPEN);
    c.put("repos/acme/app/pulls/37", OPEN);
    let path = format!("{}:{}", c.gh.display(), std::env::var("PATH").unwrap());
    let env = Env {
        store: c.store.clone(),
        vars: vec![
            ("PATH".into(), path.into()),
            ("FAKE_GH_DIR".into(), c.gh.clone().into()),
            ("FAKE_GH_SLEEP".into(), "1".into()),
            ("ARBITRE_TEST_NOW".into(), NOW.to_string().into()),
        ],
    };
    let server = Server::start(&env, &[]);
    let port = server.port;
    let ask = || page(port, "POST", "/api/arbitre.source.refresh", "{}");
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(ask);
        std::thread::sleep(std::time::Duration::from_millis(500));
        let b = s.spawn(ask);
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(
        (a.json()["ok"].as_bool(), b.json()["ok"].as_bool()),
        (Some(true), Some(true))
    );
    assert_eq!(a.json()["data"], b.json()["data"]);
    assert_eq!(c.calls(), 2);
}
