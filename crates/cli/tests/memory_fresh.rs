//! ST-42 T-5: verified identity and freshness through the real binary, real git, launched
//! sessions from a fake `claude` (matrix rows 29 to 31, 34, 35, 38, 39, 41, 43; ST-41 rows 2, 9).
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::{Author, SimClock, ready};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::Attest;
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
case "$1" in
  --bg)
    echo "$ARBITRE_SESSION $ARBITRE_SESSION_TOKEN" >> "$F/env.log"
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
esac
"#;

struct Fx {
    c: support::agents::Ctx,
    dir: PathBuf,
    bin: String,
    /// The directory of the clone, never a repository.
    elsewhere: PathBuf,
}

fn fx(tag: &str) -> Fx {
    let c = ctx(tag);
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    std::fs::write(&bin, FAKE).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let f = Fx {
        bin: bin.display().to_string(),
        c,
        dir,
        elsewhere,
    };
    f.declare("p", &[&f.c.copy()]);
    f
}

fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

impl Fx {
    fn store(&self) -> SqliteStore {
        SqliteStore::open(&self.c.store, &Options::default()).unwrap()
    }

    /// The pilot declares a project from the interface, in process.
    fn declare(&self, name: &str, repos: &[&str]) {
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = Ctx::new(&clock, Author::UiUser, "declare");
        let repos: Vec<String> = repos.iter().map(|r| r.to_string()).collect();
        ready(ops::set_project(
            &self.store(),
            &ctx,
            name,
            "employer",
            &repos,
        ))
        .unwrap();
    }

    /// Starts a session and returns `(id, token)`.
    fn launch(&self, chantier: &str) -> (String, String) {
        let copy = self.c.copy();
        let args = [
            "agents",
            "session",
            "launch",
            "--chantier",
            chantier,
            "--repo",
            copy.as_str(),
            "--role",
            "dev",
        ];
        let vars = [
            ("ARBITRE_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", self.dir.to_str().unwrap()),
        ];
        let (code, d) = self.c.with(&args, &vars);
        assert_eq!(code, 0, "{d}");
        let id = d["session"].as_str().unwrap().to_string();
        let log = std::fs::read_to_string(self.dir.join("env.log")).unwrap();
        let line = log
            .lines()
            .find(|l| l.starts_with(&format!("{id} ")))
            .unwrap();
        (id, line.split(' ').nth(1).unwrap().to_string())
    }

    /// `(exit code, data or error)` of `args` run from `cwd` as the given session variables.
    fn mem(&self, who: &[(&str, &str)], cwd: &Path, args: &[&str]) -> (i32, Json) {
        let mut c = self.c.cmd(args, who);
        c.current_dir(cwd);
        let r = run(&mut c);
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    fn ok(&self, who: &[(&str, &str)], cwd: &Path, args: &[&str]) -> Json {
        let (code, d) = self.mem(who, cwd, args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn assert_on(
        &self,
        who: &[(&str, &str)],
        cwd: &Path,
        statement: &str,
        concerns: &[String],
    ) -> String {
        let mut a = vec!["memory", "assert", "--project", "p", "--kinds", "finding"];
        a.extend(["--statement", statement]);
        for c in concerns {
            a.extend(["--concerns", c]);
        }
        self.ok(who, cwd, &a)["id"].as_str().unwrap().to_string()
    }

    fn file(&self) -> String {
        format!("{}:a.txt", self.c.copy())
    }

    /// Freshness of `id` as a sibling reads it, from outside any repository.
    fn fresh(&self, id: &str) -> (String, Option<String>) {
        let d = self.ok(
            &[],
            &self.elsewhere,
            &["memory", "read", "--project", "p", "--id", id],
        );
        let reason = d["freshness_reason"].as_str().map(String::from);
        (d["freshness"].as_str().unwrap().to_string(), reason)
    }

    fn commit(&self, content: &str) {
        std::fs::write(self.c.copy.join("a.txt"), content).unwrap();
        sh(&self.c.copy, &["commit", "-q", "-am", content]);
    }
}

#[test]
fn a_launched_session_is_verified_an_unlaunched_one_is_not_and_a_wrong_token_is_refused() {
    // ST-41 rows 2, 9; ST-42 rows 43, 50
    let f = fx("identity");
    let (id, token) = f.launch("alpha");
    let proven = [
        ("ARBITRE_SESSION", id.as_str()),
        ("ARBITRE_SESSION_TOKEN", token.as_str()),
    ];
    let verified = |who: &[(&str, &str)]| {
        let k = f.assert_on(who, &f.elsewhere, "x", &[]);
        let d = f.ok(
            &[],
            &f.elsewhere,
            &["memory", "read", "--project", "p", "--id", &k],
        );
        let a = d["attestations"][0].clone();
        (
            a["author"].as_str().unwrap().to_string(),
            a["verified"].as_bool().unwrap(),
        )
    };
    assert_eq!(verified(&proven), (id.clone(), true));
    assert_eq!(
        verified(&[("ARBITRE_SESSION", "anon")]),
        ("anon".to_string(), false)
    );
    let wrong = [
        ("ARBITRE_SESSION", id.as_str()),
        ("ARBITRE_SESSION_TOKEN", "not-the-token"),
    ];
    let (code, d) = f.mem(
        &wrong,
        &f.elsewhere,
        &[
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "y",
        ],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "identity_mismatch"));
    let none = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "search", "--project", "p", "--words", "y"],
    );
    assert!(
        none["results"].as_array().unwrap().is_empty(),
        "nothing written"
    );
}

#[test]
fn freshness_follows_the_content_not_the_commit() {
    // rows 29, 30, 31 (sibling side), 34
    let f = fx("fresh");
    let me: &[(&str, &str)] = &[("ARBITRE_SESSION", "s-a")];
    let k = f.assert_on(me, &f.c.copy, "login is slow", &[f.file()]);
    assert_eq!(
        f.fresh(&k).0,
        "up_to_date",
        "committed content, as attested"
    );

    // row 31: attested on an uncommitted change, a sibling reading the default branch differs
    std::fs::write(f.c.copy.join("a.txt"), "two").unwrap();
    let wip = f.assert_on(me, &f.c.copy, "wip finding", &[f.file()]);
    assert_eq!(
        f.fresh(&wip),
        ("to_recheck".to_string(), Some("different".to_string()))
    );
    f.commit("two");
    assert_eq!(
        f.fresh(&wip).0,
        "up_to_date",
        "the content reached the default branch"
    );
    assert_eq!(
        f.fresh(&k),
        ("to_recheck".to_string(), Some("different".to_string())),
        "row 29: the file changed after the first attestation"
    );

    // row 30: the revision is gone (squash, branch deleted), the content is not
    sh(&f.c.copy, &["checkout", "-q", "-b", "feat"]);
    f.commit("four");
    let on_branch = f.assert_on(me, &f.c.copy, "branch finding", &[f.file()]);
    sh(&f.c.copy, &["checkout", "-q", "main"]);
    sh(&f.c.copy, &["merge", "--squash", "feat"]);
    sh(&f.c.copy, &["commit", "-q", "-m", "squashed"]);
    sh(&f.c.copy, &["branch", "-D", "feat"]);
    assert_eq!(f.fresh(&on_branch).0, "up_to_date");

    // row 34: no path
    let plain = f.assert_on(me, &f.elsewhere, "whole repo convention", &[]);
    assert_eq!(f.fresh(&plain), ("no_path".to_string(), None));
}

#[test]
fn an_unreadable_repository_is_to_recheck_with_its_reason() {
    // row 35
    let f = fx("unreadable");
    let gone = f.elsewhere.join("not-a-clone").display().to_string();
    f.declare("q", &[&gone]);
    let a = [
        "memory",
        "assert",
        "--project",
        "q",
        "--kinds",
        "finding",
        "--statement",
        "lost",
    ];
    let mut args = a.to_vec();
    let concern = format!("{gone}:src/x.rs");
    args.extend(["--concerns", &concern]);
    let id = f.ok(&[], &f.elsewhere, &args)["id"]
        .as_str()
        .unwrap()
        .to_string();
    let d = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "q", "--id", &id],
    );
    assert_eq!(
        (d["freshness"].as_str(), d["freshness_reason"].as_str()),
        (Some("to_recheck"), Some("repo_unreadable"))
    );
    let list = f.ok(&[], &f.elsewhere, &["memory", "project", "list"]);
    let readable: Vec<(&str, bool)> = list["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["readable"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(readable, [("p", true), ("q", false)]);
}

#[test]
fn the_states_filter_gives_pages_of_twenty_and_ten_over_forty_five_with_thirty_stale() {
    // row 41
    let f = fx("pages");
    let blob = sh(&f.c.copy, &["rev-parse", "HEAD:a.txt"]);
    let store = f.store();
    let clock = SimClock::new(1_800_000_000_000);
    let repos = vec![f.c.copy()];
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: repos.clone(),
    };
    for i in 0..45 {
        let print = if i < 30 {
            "0123456789".to_string()
        } else {
            blob.clone()
        };
        let loc = Locator::parse(&f.file(), &repos).unwrap();
        let attest = Attest {
            author: "s-bulk".into(),
            verified: false,
            tool: None,
            revision: None,
            fingerprints: Some([(loc.text(), Some(print))].into()),
        };
        let req = AssertReq {
            kinds: vec!["finding".into()],
            statement: format!("needle number {i}"),
            concerns: vec![loc],
            links: vec![],
            attest,
        };
        let seed = format!("bulk-{i}");
        let ctx = Ctx::new(&clock, Author::CliUser, &seed);
        ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    }
    let page = |token: Option<&str>| {
        let mut a = vec![
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "needle",
            "--states",
            "to_recheck",
        ];
        a.extend(token.into_iter().flat_map(|t| ["--page", t]));
        f.ok(&[], &f.elsewhere, &a)
    };
    let first = page(None);
    assert_eq!(first["results"].as_array().unwrap().len(), 20);
    let next = first["next"].as_str().expect("a next page").to_string();
    let second = page(Some(&next));
    assert_eq!(second["results"].as_array().unwrap().len(), 10);
    assert!(second.get("next").is_none());
    for r in first["results"]
        .as_array()
        .unwrap()
        .iter()
        .chain(second["results"].as_array().unwrap())
    {
        assert_eq!(r["freshness"], "to_recheck");
    }
}

#[test]
fn a_session_withdrawing_the_pilots_knowledge_shows_the_alert_and_the_pilots_own_act_does_not() {
    // rows 38 (reading side), 39
    let f = fx("alert");
    let clock = SimClock::new(1_800_000_000_000);
    let store = f.store();
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec![f.c.copy()],
    };
    let pilot = Attest {
        author: "user".into(),
        verified: true,
        tool: None,
        revision: None,
        fingerprints: None,
    };
    let req = AssertReq {
        kinds: vec!["convention".into()],
        statement: "pilot rule".into(),
        concerns: vec![],
        links: vec![],
        attest: pilot,
    };
    let ctx = Ctx::new(&clock, Author::UiUser, "pilot-rule");
    let id = ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    let read = |f: &Fx| {
        f.ok(
            &[],
            &f.elsewhere,
            &["memory", "read", "--project", "p", "--id", &id],
        )
    };
    assert!(read(&f).get("alert").is_none());
    ready(ops::withdraw(
        &store,
        &Ctx::new(&clock, Author::UiUser, ""),
        &id,
        "user",
        true,
    ))
    .unwrap();
    assert!(read(&f).get("alert").is_none(), "the pilot's own act");
    ready(ops::withdraw(
        &store,
        &Ctx::new(&clock, Author::UiUser, ""),
        &id,
        "user",
        false,
    ))
    .unwrap();
    f.ok(
        &[("ARBITRE_SESSION", "s-7")],
        &f.elsewhere,
        &["memory", "withdraw", "--id", &id],
    );
    assert_eq!(read(&f)["alert"], "user_knowledge_withdrawn");
    let found = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "pilot",
            "--include-withdrawn",
            "--states",
            "alerted",
        ],
    );
    assert_eq!(found["results"].as_array().unwrap().len(), 1);
    let none = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "pilot",
            "--include-withdrawn",
            "--states",
            "contradicted",
        ],
    );
    assert!(none["results"].as_array().unwrap().is_empty());
}
