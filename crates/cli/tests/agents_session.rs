//! ST-38a T-4, T-5, T-6: sessions through the real binary, real git, and a fake `claude`
//! script that plays the tool at the process boundary (matrix rows of US-1 and US-2;
//! PROP-ST38a-2 to 5). The live tool is the ignored test in `agents_session_live.rs`.
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
echo "$@" >> "$F/argv.log"
case "$1" in
  --bg)
    echo "$ANVIL_SESSION $ANVIL_SESSION_TOKEN" >> "$F/env.log"
    [ -f "$F/slow" ] && sleep 1
    if [ -f "$F/untrusted" ]; then echo 'Error: Workspace not trusted. Run `claude` once.' >&2; exit 1; fi
    if [ -f "$F/refuse" ]; then echo 'Error: nope' >&2; exit 1; fi
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
  agents)
    echo called >> "$F/read.log"
    [ -f "$F/readfail" ] && { echo boom >&2; exit 1; }
    printf '['; paste -sd, "$F/agents.ndjson" 2>/dev/null; printf ']\n'
    ;;
  stop) echo "$2" >> "$F/stop.log"; echo "stopped $2" ;;
esac
"#;

struct Fx {
    c: Ctx,
    dir: PathBuf,
    bin: String,
}

fn fx(tag: &str) -> Fx {
    built(ctx(tag))
}

/// A fixture where no card is accepted yet.
fn fx_bare(tag: &str) -> Fx {
    built(ctx_bare(tag))
}

fn built(c: Ctx) -> Fx {
    c.own_repo();
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    write_exec(&bin, FAKE, &[]);
    Fx {
        bin: bin.display().to_string(),
        c,
        dir,
    }
}

impl Fx {
    fn vars<'a>(&'a self, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let dir = self.dir.to_str().unwrap();
        let mut v = vec![
            ("ANVIL_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", dir),
        ];
        v.extend_from_slice(extra);
        v
    }

    /// A launch is followed by a hand-over of its phase: its attempt is no longer current (ST-208 RG-208-19;
    /// these tests count launches, not keys).
    fn run(&self, args: &[&str], extra: &[(&str, &str)]) -> (i32, Json) {
        let (code, d) = self.c.with(args, &self.vars(extra));
        let launch = args.starts_with(&["agents", "session", "launch"]);
        if let (0, true, Some(id)) = (code, launch, d["session"].as_str()) {
            self.free_key(id);
        }
        (code, d)
    }

    fn free_key(&self, id: &str) {
        let s = SqliteStore::open(&self.c.store, &Options::default()).unwrap();
        let record = RecordId {
            module: "agents".into(),
            category: "session".into(),
            id: id.into(),
        };
        let lc = LocalChange {
            record,
            change: Change::field("attempt", b"1000"),
            author: Author::System,
        };
        self.c.tick.set(self.c.tick.get() + 100);
        ready(s.apply_local(NOW + 50_000 + self.c.tick.get(), &[lc])).expect("plant");
    }

    fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.run(args, &[]);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn refused(&self, args: &[&str], extra: &[(&str, &str)]) -> String {
        let (code, d) = self.run(args, extra);
        assert_eq!(code, 1, "{args:?}: {d}");
        failure(&d).2
    }

    fn launch_args<'a>(&'a self, chantier: &'a str, flags: &[&'a str]) -> Vec<&'a str> {
        let mut a = vec![
            "agents",
            "session",
            "launch",
            "--chantier",
            chantier,
            "--repo",
            self.c.copy.to_str().unwrap(),
            "--role",
            "story-writer",
        ];
        a.extend(flags);
        a
    }

    fn launch(&self, chantier: &str, flags: &[&str]) -> Json {
        self.ok(&self.launch_args(chantier, flags))
    }

    fn list(&self) -> Vec<Json> {
        self.ok(&["agents", "session", "list"])["sessions"]
            .as_array()
            .unwrap()
            .clone()
    }

    fn row(&self, id: &str) -> Json {
        self.list().into_iter().find(|r| r["id"] == id).unwrap()
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).unwrap_or_default()
    }

    /// What the tool lists: `(id, name, extra JSON fields)`.
    fn tool_says(&self, rows: &[(&str, &str, &str)]) {
        let lines: Vec<String> = rows
            .iter()
            .map(|(id, name, rest)| {
                format!(r#"{{"id":"{id}","name":"{name}","kind":"background"{rest}}}"#)
            })
            .collect();
        std::fs::write(self.dir.join("agents.ndjson"), lines.join("\n") + "\n").unwrap();
    }

    fn token_of(&self, session: &str) -> String {
        settings_token(&self.log("argv.log"), session)
    }

    fn worktrees(&self) -> usize {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.c.copy)
            .args(["worktree", "list", "--porcelain"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("worktree "))
            .count()
    }

    fn branches(&self) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.c.copy)
            .args(["branch", "--list", "an/*"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    }

    fn refresh(&self) -> Json {
        self.ok(&["agents", "session", "refresh"])
    }

    fn put_setting(&self, field: &str, value: &str) {
        self.put("settings", "pilot", &[(field, value)]);
    }

    /// Writes record fields straight into the store (the pilot's actions are not on the CLI).
    fn put(&self, category: &str, id: &str, fields: &[(&str, &str)]) {
        let s = SqliteStore::open(&self.c.store, &Options::default()).unwrap();
        let lcs: Vec<LocalChange> = fields
            .iter()
            .map(|(k, v)| LocalChange {
                record: RecordId {
                    module: "agents".into(),
                    category: category.into(),
                    id: id.into(),
                },
                change: Change::field(k, v.as_bytes()),
                author: Author::System,
            })
            .collect();
        ready(s.apply_local(NOW, &lcs)).expect("record");
    }

    fn put_role(&self, role: &str, model: &str, effort: &str) {
        self.put(
            "role",
            role,
            &[("model", model), ("effort", effort), ("set_at", "1")],
        );
    }

    fn claude_home(&self) -> String {
        self.dir.join("claude-home").display().to_string()
    }

    /// The conversation `sid` last ran a turn with `model` (the tool's transcript).
    fn transcript(&self, sid: &str, model: &str) {
        let dir = self.dir.join("claude-home/projects/-x");
        std::fs::create_dir_all(&dir).unwrap();
        let line = format!(r#"{{"type":"assistant","message":{{"model":"{model}"}}}}"#);
        std::fs::write(dir.join(format!("{sid}.jsonl")), line + "\n").unwrap();
    }

    /// One poll with the transcripts readable.
    fn poll(&self) -> Json {
        let home = self.claude_home();
        let (code, d) = self.run(
            &["agents", "session", "refresh"],
            &[("ANVIL_CLAUDE_HOME", home.as_str())],
        );
        assert_eq!(code, 0, "{d}");
        d
    }

    /// The tool lists `tool_ref` of the session `id` idle, with its conversation id.
    fn idle(&self, tool_ref: &str, id: &str, sid: &str) {
        let rest = format!(r#","status":"idle","state":"done","sessionId":"{sid}","cwd":"/x""#);
        self.tool_says(&[(tool_ref, &format!("an-{id}"), rest.as_str())]);
    }

    fn argv_of_launch(&self) -> String {
        let log = self.log("argv.log");
        let last = log.lines().rfind(|l| l.starts_with("--bg"));
        last.unwrap_or_default().to_string()
    }

    /// Nothing left by a refused start: no record, copy, branch or file.
    fn nothing_left(&self) {
        assert_eq!(self.list().len(), 0);
        assert_eq!(self.worktrees(), 1);
        assert_eq!(self.branches(), "");
        let sessions = self.c.store.parent().unwrap().join("sessions");
        let left = std::fs::read_dir(sessions).map_or(0, |d| d.count());
        assert_eq!(left, 0);
    }
}

#[test]
fn a_start_makes_one_copy_one_branch_and_a_session_that_is_unknown_until_polled() {
    // rows US-1 1, 7; INV-ST38a-2; INV-ST38a-6 (the token is in no stored field and no output)
    let f = fx("start");
    f.put_role("story-writer", "haiku", "");
    let a = f.launch("alpha", &["--effort", "low", "--prompt", "do work"]);
    let b = f.launch("alpha", &[]);
    let ia = a["session"].as_str().unwrap();
    assert_ne!(a["session"], b["session"]);
    assert_ne!(a["copy"], b["copy"]);
    assert_ne!(a["branch"], b["branch"]);
    assert_eq!(a["branch"], format!("an/alpha/{ia}"));
    assert!(a["copy"].as_str().unwrap().ends_with(&format!(
        "worktrees/{}/alpha/{ia}",
        anvil_agents::key::id("p-", "p")
    )));
    assert!(
        std::path::Path::new(a["copy"].as_str().unwrap())
            .join("a.txt")
            .is_file()
    );
    assert_eq!(f.worktrees(), 3);
    assert_eq!(a["tool_ref"], "fk1");
    let row = f.row(ia);
    assert_eq!(row["state"], "unknown");
    assert_eq!(row["sandbox"], "no sandbox");
    assert_eq!(
        (
            row["model_assigned"].as_str(),
            row["model_effective"].as_str()
        ),
        (Some("haiku"), Some("unknown"))
    );
    let watched = row["watched"].to_string();
    assert!(
        watched.contains("reply to a busy session") && watched.contains("freshness"),
        "{watched}"
    );
    // the exact argument vector, in the copy; the identity is in the environment only
    let home = f.c.store.parent().unwrap().display().to_string();
    let want = format!(
        "--bg --name an-{ia} --model haiku --effort low --strict-mcp-config --mcp-config {home}/sessions/{ia}/mcp.json --settings {home}/sessions/{ia}/settings.json --setting-sources project --permission-mode auto -- Your output action is mcp__anvil__agents_report. Your question action is mcp__anvil__agents_gesture_decide."
    );
    assert_eq!(
        f.log("argv.log").lines().find(|l| l.starts_with("--bg")),
        Some(want.as_str())
    );
    // the prompt follows the lead after a blank line (RG-192-12)
    assert!(
        f.log("argv.log")
            .contains("agents_gesture_decide.\n\ndo work\n")
    );
    let token = f.token_of(ia);
    assert_eq!(token.len(), 32);
    assert!(!f.log("argv.log").contains(&token));
    // private files outside the copy
    let mcp = std::fs::read_to_string(format!("{home}/sessions/{ia}/mcp.json")).unwrap();
    assert!(mcp.contains(&token) && mcp.contains(ia));
    let mode = std::fs::metadata(format!("{home}/sessions/{ia}/mcp.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    // the token appears in no stored field and no output
    for (_, w) in snapshot(&f.c.store).0 {
        assert!(!format!("{w:?}").contains(&token), "token stored: {w:?}");
    }
    assert!(
        !a.to_string().contains(&token) && !f.list().iter().any(|r| r.to_string().contains(&token))
    );
}

#[test]
fn the_cap_refuses_at_n_and_leaves_nothing_and_two_concurrent_starts_at_n_minus_one_give_one() {
    // rows US-1 2, 3; PROP-ST38a-2
    let f = fx("cap");
    f.put_setting("n_sessions", "3");
    f.launch("alpha", &[]);
    f.launch("beta", &[]);
    f.launch("alpha", &[]);
    f.launch("beta", &[]);
    // the cap is per chantier: alpha has 2 of 3, beta 2 of 3; make the race at 2 of 3
    std::fs::write(f.dir.join("slow"), "").unwrap();
    // same chantier, phase and round = same key: the key is checked before the cap
    let launch = |_: u8| {
        let args = f.launch_args("alpha", &[]);
        let mut cmd = f.c.cmd(&args, &f.vars(&[]));
        std::thread::spawn(move || support::run(&mut cmd))
    };
    let (t1, t2) = (launch(1), launch(2));
    let (r1, r2) = (t1.join().unwrap(), t2.join().unwrap());
    let codes = [r1.code, r2.code];
    assert_eq!(codes.iter().filter(|c| **c == 0).count(), 1, "{codes:?}");
    let loser = if r1.code == 0 { &r2 } else { &r1 };
    let d: Json = serde_json::from_str(loser.stdout.trim()).unwrap();
    assert_eq!(support::failure(&d).2, "launch_exists");
    for r in f.list() {
        f.free_key(r["id"].as_str().unwrap());
    }
    assert_eq!(
        f.list().iter().filter(|r| r["chantier"] == "alpha").count(),
        3
    );
    let before = (f.worktrees(), f.list().len(), f.c.writes());
    assert_eq!(
        f.refused(&f.launch_args("alpha", &[]), &[]),
        "session_cap_reached"
    );
    assert_eq!((f.worktrees(), f.list().len(), f.c.writes()), before);
}

#[test]
fn a_stopped_session_does_not_count_and_the_other_chantiers_are_not_capped() {
    let f = fx("cap-stopped");
    f.put_setting("n_sessions", "1");
    let a = f.launch("alpha", &[]);
    assert_eq!(
        f.refused(&f.launch_args("alpha", &[]), &[]),
        "session_cap_reached"
    );
    f.launch("beta", &[]);
    f.ok(&[
        "agents",
        "session",
        "stop",
        "--id",
        a["session"].as_str().unwrap(),
    ]);
    f.launch("alpha", &[]);
}

#[test]
fn every_refused_start_leaves_nothing_behind() {
    // rows US-1 4, 5, 11; PROP-ST38a-3
    let f = fx("refused");
    std::fs::write(f.dir.join("refuse"), "").unwrap();
    assert_eq!(
        f.refused(&f.launch_args("alpha", &[]), &[]),
        "launch_refused"
    );
    f.nothing_left();
    std::fs::remove_file(f.dir.join("refuse")).unwrap();
    std::fs::write(f.dir.join("untrusted"), "").unwrap();
    let (code, d) = f.run(&f.launch_args("alpha", &[]), &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "repo_not_trusted"));
    assert!(d["error"]["message"].as_str().unwrap().contains("trust"));
    f.nothing_left();
    std::fs::remove_file(f.dir.join("untrusted")).unwrap();
    // the tool cannot even be started
    let (code, d) = f.run(
        &f.launch_args("alpha", &[]),
        &[("ANVIL_CLAUDE", "/nonexistent/claude")],
    );
    assert_eq!((code, failure(&d).2.as_str()), (3, "launch_failed"));
    f.nothing_left();
    // a repository that does not exist, a bad chantier, a base that is not the head
    let mut args = f.launch_args("alpha", &[]);
    args[6] = "/nonexistent/repo";
    assert_eq!(f.refused(&args, &[]), "copy_failed");
    assert_eq!(
        f.refused(&f.launch_args("Alpha", &[]), &[]),
        "chantier_invalid"
    );
    assert_eq!(
        f.refused(&f.launch_args("alpha", &["--base", "deadbeef"]), &[]),
        "base_unsupported"
    );
    f.nothing_left();
    // the head itself is accepted and stored
    let head = String::from_utf8(
        Command::new("git")
            .arg("-C")
            .arg(&f.c.copy)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let s = f.launch("alpha", &["--base", head.trim()]);
    assert_eq!(f.row(s["session"].as_str().unwrap())["base"], head.trim());
}

#[test]
fn a_sandboxed_session_cannot_start_one_without_sandbox() {
    // rows US-1 12; RG-ST38a-1.5
    let f = fx("sandbox");
    let a = f.launch("alpha", &["--sandbox", "yes"]);
    let ia = a["session"].as_str().unwrap();
    assert_eq!(
        f.row(ia)["sandbox"],
        "sandbox on, writes under /tmp stay allowed"
    );
    let home = f.c.store.parent().unwrap().display().to_string();
    let settings = std::fs::read_to_string(format!("{home}/sessions/{ia}/settings.json")).unwrap();
    assert!(
        settings.contains(r#""sandbox":{"enabled":true}"#),
        "{settings}"
    );
    // only an orchestrator launches sessions (ST-192 D-9): the parent holds that card
    f.put(
        "session",
        ia,
        &[
            ("role", "orchestrator"),
            ("card", &stamp_of("orchestrator")),
        ],
    );
    let token = f.token_of(ia);
    let by = [
        ("ANVIL_SESSION", ia),
        ("ANVIL_SESSION_TOKEN", token.as_str()),
    ];
    assert_eq!(
        f.refused(&f.launch_args("alpha", &["--sandbox", "no"]), &by),
        "sandbox_downgrade"
    );
    // omitted: the child inherits the parent's sandbox (ST-38b RG-ST38b-4.1, row 63)
    let (code, d) = f.run(&f.launch_args("alpha", &[]), &by);
    assert_eq!(code, 0, "{d}");
    let child = f.row(d["session"].as_str().unwrap());
    assert_eq!(
        child["sandbox"],
        "sandbox on, writes under /tmp stay allowed"
    );
    assert_eq!(child["parent"], ia);
    assert_eq!(f.row(ia)["parent"], "");
    let (code, d) = f.run(&f.launch_args("alpha", &["--sandbox", "yes"]), &by);
    assert_eq!(code, 0, "{d}");
    // a wrong token is a mismatch, not a downgrade check
    let wrong = [("ANVIL_SESSION", ia), ("ANVIL_SESSION_TOKEN", "nope")];
    assert_eq!(
        f.refused(&f.launch_args("alpha", &[]), &wrong),
        "identity_mismatch"
    );
}

#[test]
fn the_default_sandbox_is_a_setting() {
    let f = fx("sandbox-default");
    f.put_setting("default_sandbox", "1");
    let a = f.launch("alpha", &[]);
    assert_eq!(
        f.row(a["session"].as_str().unwrap())["sandbox"],
        "sandbox on, writes under /tmp stay allowed"
    );
    let b = f.launch("alpha", &["--sandbox", "no"]);
    assert_eq!(
        f.row(b["session"].as_str().unwrap())["sandbox"],
        "no sandbox"
    );
}

#[test]
fn polling_gives_the_real_state_alerts_once_and_ages_to_unknown() {
    // US-2 rows 1, 2, 3, 4, 10, 11, 13; PROP-ST38a-1 through the binary
    let f = fx("poll");
    f.put_role("story-writer", "sonnet", "");
    let a = f.launch("alpha", &[]);
    let (id, name) = (
        a["session"].as_str().unwrap().to_string(),
        format!("an-{}", a["session"].as_str().unwrap()),
    );
    assert_eq!(f.row(&id)["state"], "unknown");
    let r = f.refresh();
    assert_eq!(
        (r["changed"].as_i64(), r["alerts"].as_i64()),
        (Some(1), Some(0))
    );
    assert_eq!(f.row(&id)["state"], "active");
    // nothing changed: no write
    let writes = f.c.writes();
    assert_eq!(f.refresh()["changed"], 0);
    assert_eq!(f.c.writes(), writes);
    // permission wait: one alert over three polls
    let waiting = r#","status":"waiting","waitingFor":"permission prompt","state":"blocked""#;
    f.tool_says(&[("fk1", &name, waiting)]);
    assert_eq!(f.refresh()["alerts"], 1);
    assert_eq!(f.refresh()["alerts"], 0);
    assert_eq!(f.refresh()["alerts"], 0);
    let row = f.row(&id);
    assert_eq!(
        (
            row["state"].as_str(),
            row["alert"].as_str(),
            row["alerts"].as_i64()
        ),
        (
            Some("waiting_permission"),
            Some("waiting for permission"),
            Some(1)
        )
    );
    // wait, active, wait: a second alert
    f.tool_says(&[("fk1", &name, r#","status":"busy","state":"blocked""#)]);
    f.refresh();
    f.tool_says(&[("fk1", &name, waiting)]);
    f.refresh();
    assert_eq!(f.row(&id)["alerts"], 2);
    // not polled for a while: unknown (age 30 s fresh, 31 s not); nothing else changes
    let now = (NOW + 1_000).to_string();
    let at = |ms: u64| -> Json {
        let t = (NOW + ms).to_string();
        let (code, d) = f.c.with(
            &["agents", "session", "list"],
            &f.vars(&[("ANVIL_TEST_NOW", t.as_str())]),
        );
        assert_eq!(code, 0);
        d["sessions"][0].clone()
    };
    let _ = now;
    assert_eq!(at(25_000)["state"], "waiting_permission");
    assert_eq!(at(1_000_000)["state"], "unknown");
    assert_eq!(at(1_000_000)["alerts"], 2);
}

#[test]
fn a_vanished_session_is_not_found_once_a_failed_read_changes_nothing_and_an_unknown_word_is_watched()
 {
    // US-2 rows 7, 8, 9; INV-ST38a-5
    let f = fx("vanish");
    let a = f.launch("alpha", &[]);
    let (id, name) = (
        a["session"].as_str().unwrap().to_string(),
        format!("an-{}", a["session"].as_str().unwrap()),
    );
    f.refresh();
    // a failing tool: the poll fails, nothing is written, the session is not lost
    std::fs::write(f.dir.join("readfail"), "").unwrap();
    let writes = f.c.writes();
    assert_eq!(
        f.refused_or_tool_error(&["agents", "session", "refresh"]),
        "session_read_failed"
    );
    assert_eq!(f.c.writes(), writes);
    assert_eq!(f.row(&id)["state"], "active");
    std::fs::remove_file(f.dir.join("readfail")).unwrap();
    // an unknown value: unknown + the rule "state vocabulary" watched, then cleared
    f.tool_says(&[("fk1", &name, r#","status":"dreaming""#)]);
    f.refresh();
    let row = f.row(&id);
    assert_eq!(row["state"], "unknown");
    assert!(row["watched"].to_string().contains("state vocabulary"));
    f.tool_says(&[("fk1", &name, r#","status":"busy","state":"blocked""#)]);
    f.refresh();
    assert!(
        !f.row(&id)["watched"]
            .to_string()
            .contains("state vocabulary")
    );
    // vanished from a good read: not found, one alert, still listed
    // past the 60 s listing grace (RG-216-30): a session younger than that is not yet not_found
    f.tool_says(&[]);
    let late = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        + 61_000)
        .to_string();
    let refresh_late = || {
        let (code, d) = f.c.with(
            &["agents", "session", "refresh"],
            &f.vars(&[("ANVIL_TEST_NOW", late.as_str())]),
        );
        assert_eq!(code, 0, "{d}");
        d
    };
    assert_eq!(refresh_late()["alerts"], 1);
    assert_eq!(refresh_late()["alerts"], 0);
    let row = f.row(&id);
    assert_eq!(
        (row["state"].as_str(), row["alert"].as_str()),
        (Some("not_found"), Some("session introuvable"))
    );
}

impl Fx {
    fn refused_or_tool_error(&self, args: &[&str]) -> String {
        let (code, d) = self.run(args, &[]);
        assert_eq!(code, 3, "{args:?}: {d}");
        failure(&d).2
    }
}

#[test]
fn stopped_by_the_tool_is_listed_stopped_and_an_idle_poll_does_not_read() {
    let f = fx("stopped");
    let _ = f.c.go(&["module", "enable", "--module", "agents"]);
    // no session started: the tool is never read
    f.refresh();
    assert_eq!(f.log("read.log"), "");
    let a = f.launch("alpha", &[]);
    let name = format!("an-{}", a["session"].as_str().unwrap());
    f.tool_says(&[("fk1", &name, r#","state":"stopped""#)]);
    f.refresh();
    assert_eq!(f.row(a["session"].as_str().unwrap())["state"], "stopped");
    // the tool forgets it: still stopped, no alert
    f.tool_says(&[]);
    assert_eq!(f.refresh()["alerts"], 0);
    assert_eq!(f.row(a["session"].as_str().unwrap())["state"], "stopped");
}

#[test]
fn stop_keeps_the_copy_refuses_the_dead_the_strangers_and_a_copy_in_use() {
    // rows US-1 13, 14; RG-ST38a-1.6
    let f = fx("stop");
    let a = f.launch("alpha", &[]);
    let b = f.launch("beta", &[]);
    let c = f.launch("alpha", &[]);
    let (ia, ib, ic) = (
        a["session"].as_str().unwrap(),
        b["session"].as_str().unwrap(),
        c["session"].as_str().unwrap(),
    );
    // ST-192: only the orchestrator card lists `agents.session.stop`; a story-writer cannot stop one at all, whether
    // of another chantier (was `stop_not_allowed`) or of the same one (was allowed)
    let tb = f.token_of(ib);
    let by_b = [("ANVIL_SESSION", ib), ("ANVIL_SESSION_TOKEN", tb.as_str())];
    assert_eq!(
        f.refused(&["agents", "session", "stop", "--id", ia], &by_b),
        "role_forbidden"
    );
    assert_eq!(f.log("stop.log"), "");
    // a gesture authorized in the copy holds it
    let copy = a["copy"].as_str().unwrap();
    let (code, d) = f.run(
        &[
            "agents",
            "gesture",
            "authorize",
            "--title",
            "Merge PR #36 of app",
            "--tool",
            "claude",
            "--repo",
            "app",
            "--copy",
            copy,
            "--command",
            "gh pr merge 36",
            "--object",
            "code_review:acme/app#36",
        ],
        &[],
    );
    assert_eq!(code, 0, "{d}");
    let gid = id_of(&d);
    let s = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
    let lc = LocalChange {
        record: RecordId {
            module: "agents".into(),
            category: "gesture".into(),
            id: gid.clone(),
        },
        change: Change::field("authorized", br#"{"at":1,"fingerprint":"x"}"#),
        author: Author::System,
    };
    ready(s.apply_local(NOW + 99_000, &[lc])).unwrap();
    assert_eq!(
        f.refused(&["agents", "session", "stop", "--id", ia], &[]),
        "copy_in_use"
    );
    assert_eq!(f.log("stop.log"), "");
    f.c.close(&gid);
    let tc = f.token_of(ic);
    let by_c = [("ANVIL_SESSION", ic), ("ANVIL_SESSION_TOKEN", tc.as_str())];
    assert_eq!(
        f.refused(&["agents", "session", "stop", "--id", ia], &by_c),
        "role_forbidden"
    );
    let d = f.run(&["agents", "session", "stop", "--id", ia], &[]).1;
    assert_eq!(d["state"], "stopped", "{d}");
    assert_eq!(f.log("stop.log").trim(), "fk1");
    assert_eq!(f.row(ia)["state"], "stopped");
    assert!(std::path::Path::new(copy).is_dir(), "the copy stays");
    assert_eq!(
        f.refused(&["agents", "session", "stop", "--id", ia], &[]),
        "session_not_live"
    );
    assert_eq!(
        f.refused(&["agents", "session", "stop", "--id", "s-nope"], &[]),
        "session_not_live"
    );
}

#[test]
fn a_deposit_is_verified_with_the_sessions_own_token_only() {
    // rows US-1 8, 9, 10, 15; PROP-ST38a-5
    let f = fx("deposit");
    let (a, b) = (f.launch("alpha", &[]), f.launch("alpha", &[]));
    let (ia, ib) = (
        a["session"].as_str().unwrap(),
        b["session"].as_str().unwrap(),
    );
    let (ta, tb) = (f.token_of(ia), f.token_of(ib));
    let copy = f.c.copy();
    let dep = |title: &str, vars: &[(&str, &str)]| {
        let args = [
            "agents",
            "gesture",
            "authorize",
            "--title",
            title,
            "--tool",
            "claude",
            "--repo",
            "app",
            "--copy",
            copy.as_str(),
            "--command",
            "gh pr merge 36",
            "--object",
            "code_review:acme/app#36",
        ];
        f.run(&args, vars)
    };
    let (code, d) = dep(
        "Merge PR #36 of app",
        &[("ANVIL_SESSION", ia), ("ANVIL_SESSION_TOKEN", ta.as_str())],
    );
    assert_eq!((code, d["verified"].as_bool()), (0, Some(true)), "{d}");
    let g = f.c.gestures();
    assert_eq!(g[0]["depositor"], "verified depositor");
    assert_eq!(g[0]["waiting"], ia);
    // b presents a's id with its own token: refused, recorded, nothing deposited
    let (code, d) = dep(
        "Merge PR #37 of app",
        &[("ANVIL_SESSION", ia), ("ANVIL_SESSION_TOKEN", tb.as_str())],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "identity_mismatch"));
    let (code, d) = dep("Merge PR #38 of app", &[("ANVIL_SESSION", ib)]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "identity_mismatch"));
    assert_eq!(f.c.gestures().len(), 1);
    assert_eq!(
        f.c.ok(&["agents", "refusal", "list"])["refusals"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // no identity, or an id naming no started session: accepted, unverified
    let (code, d) = dep("Merge PR #39 of app", &[]);
    assert_eq!((code, d["verified"].as_bool()), (0, Some(false)));
    let (code, d) = dep("Merge PR #40 of app", &[("ANVIL_SESSION", "s-unknown")]);
    assert_eq!((code, d["verified"].as_bool()), (0, Some(false)));
    // the previous deposit is unchanged
    let all = f.c.gestures();
    let verified: Vec<_> = all
        .iter()
        .filter(|g| g["depositor"] == "verified depositor")
        .collect();
    assert_eq!(verified.len(), 1);
    assert_eq!(verified[0]["waiting"], ia);
}

fn launch_with(f: &Fx, chantier: &str, role: &str, flags: &[&str]) -> (i32, Json) {
    let mut a = vec!["agents", "session", "launch", "--chantier", chantier];
    a.extend(["--repo", f.c.copy.to_str().unwrap(), "--role", role]);
    a.extend(flags);
    f.run(&a, &[])
}

/// `(effective model, gap, alerts)` of a session row.
fn model_view(row: &Json) -> (Option<&str>, Option<&str>, Option<i64>) {
    (
        row["model_effective"].as_str(),
        row["model_gap"].as_str(),
        row["alerts"].as_i64(),
    )
}

#[test]
fn a_role_gives_the_model_and_the_effort_and_a_launch_never_changes_the_declaration() {
    // rows 6, 8; INV-ST38b-2, 4
    let f = fx("role-launch");
    f.put_role("story-writer", "sonnet", "high");
    let a = f.launch("alpha", &[]);
    assert_eq!(a["model"], "sonnet");
    let ia = a["session"].as_str().unwrap();
    assert!(
        f.argv_of_launch()
            .contains(" --model sonnet --effort high "),
        "{}",
        f.argv_of_launch()
    );
    let row = f.row(ia);
    assert_eq!(
        (row["model_assigned"].as_str(), row["model_source"].as_str()),
        (Some("sonnet"), Some("role"))
    );
    assert_eq!(row["alerts"], 0);
    f.launch("alpha", &["--effort", "max"]);
    assert!(
        f.argv_of_launch().contains(" --model sonnet --effort max "),
        "{}",
        f.argv_of_launch()
    );
    let roles = f.ok(&["agents", "role", "list"]);
    let r = &roles["roles"][0];
    assert_eq!(
        (
            r["role"].as_str(),
            r["model"].as_str(),
            r["effort"].as_str()
        ),
        (Some("story-writer"), Some("sonnet"), Some("high"))
    );
}

#[test]
fn a_launch_takes_a_model_and_refuses_an_invalid_model_role_or_effort() {
    // rows 7, 9, 11; row 7 amended by ST-251 RG-2: the launch takes a model, and one that does
    // not satisfy validate_model is refused before anything starts
    let f = fx("role-refused");
    let (code, d) = launch_with(&f, "alpha", "story-writer", &["--model", "bad model"]);
    assert_eq!(code, 1, "{d}");
    assert_eq!(failure(&d).2.as_str(), "model_invalid");
    f.nothing_left();
    let (code, d) = launch_with(&f, "alpha", "Plan Writer", &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "role_invalid"));
    let (code, d) = launch_with(&f, "alpha", "story-writer", &["--effort", "fast"]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "effort_invalid"));
    f.nothing_left();
    assert_eq!(f.log("argv.log").matches("--bg").count(), 0);
}

#[test]
fn an_undeclared_role_is_routed_shows_it_and_raises_no_alert() {
    // row 10 (ST-138: an undeclared role is routed, no RoleUndeclared alert)
    let f = fx("role-undeclared");
    let a = f.launch("alpha", &[]);
    assert_eq!(a["model"], "sonnet");
    assert!(f.argv_of_launch().contains("--model sonnet"));
    let row = f.row(a["session"].as_str().unwrap());
    assert_eq!(
        (row["model_assigned"].as_str(), row["model_source"].as_str()),
        (Some("sonnet"), Some("router"))
    );
    assert_eq!(row["alerts"], 0);
}

#[test]
fn the_phase_gate_still_comes_first() {
    // row 18
    let f = fx("role-phase");
    f.put_role("codeur", "opus", "");
    f.launch("alpha", &[]);
    let (code, d) = launch_with(&f, "alpha", "codeur", &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "phase_role_refused"));
    assert_eq!(f.list().len(), 1);
}

#[test]
fn a_gap_is_flagged_once_per_entry_unknown_is_never_flagged_and_the_last_value_is_kept() {
    // rows 14, 15, 16
    let f = fx("role-gap");
    f.put_role("story-writer", "sonnet", "");
    let a = f.launch("alpha", &[]);
    let ia = a["session"].as_str().unwrap();
    f.idle("fk1", ia, "sid-1");
    f.poll();
    assert_eq!(
        model_view(&f.row(ia)),
        (Some("unknown"), Some("no"), Some(0))
    );
    f.transcript("sid-1", "claude-opus-5-1");
    f.poll();
    assert_eq!(
        model_view(&f.row(ia)),
        (Some("claude-opus-5-1"), Some("yes"), Some(1))
    );
    f.poll();
    assert_eq!(f.row(ia)["alerts"], 1);
    f.transcript("sid-1", "claude-sonnet-5-5");
    f.poll();
    assert_eq!(
        model_view(&f.row(ia)),
        (Some("claude-sonnet-5-5"), Some("no"), Some(1))
    );
    f.transcript("sid-1", "claude-opus-5-1");
    f.poll();
    assert_eq!(f.row(ia)["alerts"], 2);
    std::fs::remove_dir_all(f.dir.join("claude-home")).unwrap();
    f.poll();
    assert_eq!(
        model_view(&f.row(ia)),
        (Some("claude-opus-5-1"), Some("yes"), Some(2))
    );
}

/// A rejection line at 2099-01-01T00:00:00Z lifting an hour later (structure of a real line).
const REJECTION: &str = r#"{"isSidechain":false,"type":"assistant","timestamp":"2099-01-01T00:00:00Z","quotaLimits":{"status":"rejected","resetsAt":4070912400,"rateLimitType":"five_hour"},"error":"rate_limit","apiErrorStatus":429}"#;

#[test]
fn a_rejection_in_the_transcript_is_an_open_limit_with_one_alert_until_the_session_moves_on() {
    // ST-43 rows 31 to 33, 44 through the real binary and a real transcript file
    let f = fx("limit-hit");
    let a = f.launch("alpha", &[]);
    let id = a["session"].as_str().unwrap();
    f.idle("fk1", id, "sid-1");
    let base = f.row(id)["alerts"].as_i64().unwrap(); // the undeclared role alerts at launch
    let dir = f.dir.join("claude-home/projects/-x");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sid-1.jsonl");
    std::fs::write(&path, format!("{{\"type\":\"user\"}}\n{REJECTION}\n")).unwrap();
    // the first poll learns the conversation id, the scan after it reads the transcript
    assert_eq!(f.poll()["alerts"], 1);
    for _ in 0..2 {
        assert_eq!(f.poll()["alerts"], 0);
    }
    let row = f.row(id);
    assert_eq!(
        row["limit"],
        serde_json::json!({"kind": "five_hour", "resets_at": 4070912400000u64})
    );
    assert_eq!(row["alerts"], base + 1);
    let shown = f.ok(&["agents", "limits", "show"]);
    assert_eq!(shown["blocked"], 1);
    assert_eq!(shown["events"][0]["status"], "open");
    // an unreadable transcript changes nothing; a later line closes the event
    std::fs::remove_file(&path).unwrap();
    f.poll();
    assert_eq!(f.row(id)["limit"]["kind"], "five_hour");
    std::fs::write(&path, format!("{REJECTION}\n{{\"type\":\"user\"}}\n")).unwrap();
    f.poll();
    assert_eq!(f.row(id)["limit"], serde_json::json!({}));
    let shown = f.ok(&["agents", "limits", "show"]);
    assert_eq!(shown["blocked"], 0);
    assert_eq!(shown["events"][0]["status"], "closed");
    assert_eq!(f.row(id)["alerts"], base + 1);
}

#[test]
fn a_session_of_st_38a_without_a_source_is_compared_when_it_stored_a_model() {
    // row 17, and the record read as before
    let f = fx("role-old");
    f.put(
        "session",
        "s-old",
        &[
            ("chantier", "alpha"),
            ("role", "story-writer"),
            ("tool_ref", "oldref"),
            ("state", "inactive"),
            ("model", "haiku"),
            ("tool", "claude"),
        ],
    );
    let before = f.row("s-old");
    assert_eq!(
        (
            before["model_assigned"].as_str(),
            before["model_gap"].as_str(),
            before["model_source"].as_str()
        ),
        (Some("haiku"), Some("no"), Some(""))
    );
    f.idle("oldref", "old", "sid-old");
    f.transcript("sid-old", "claude-sonnet-5-5");
    f.poll();
    assert_eq!(f.row("s-old")["model_gap"], "yes");
}

#[test]
fn the_sandbox_follows_the_parent_over_the_setting_and_the_pilot_gets_the_setting() {
    // rows 64, 65
    let f = fx("sandbox-parent");
    f.put_setting("default_sandbox", "1");
    let pilot = f.launch("alpha", &[]);
    assert_eq!(f.row(pilot["session"].as_str().unwrap())["parent"], "");
    let a = f.launch("alpha", &["--sandbox", "no"]);
    let ia = a["session"].as_str().unwrap();
    assert_eq!(f.row(ia)["sandbox"], "no sandbox");
    // only an orchestrator launches sessions (ST-192 D-9): the parent holds that card
    f.put(
        "session",
        ia,
        &[
            ("role", "orchestrator"),
            ("card", &stamp_of("orchestrator")),
        ],
    );
    let token = f.token_of(ia);
    let by = [
        ("ANVIL_SESSION", ia),
        ("ANVIL_SESSION_TOKEN", token.as_str()),
    ];
    let (code, d) = f.run(&f.launch_args("alpha", &[]), &by);
    assert_eq!(code, 0, "{d}");
    let child = f.row(d["session"].as_str().unwrap());
    assert_eq!(
        (child["sandbox"].as_str(), child["parent"].as_str()),
        (Some("no sandbox"), Some(ia))
    );
}

#[test]
fn the_session_limit_is_the_pilots_alone() {
    // RG-ST38a-1.3, M2: refused by the CLI, absent from its help
    let f = fx("limit");
    let (code, d) = f.run(
        &["agents", "settings", "session-limit", "--n-sessions", "2"],
        &[],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"));
    let help = support::run(&mut f.c.cmd(&["agents", "settings", "--help"], &[]));
    assert!(!help.stdout.contains("session-limit"), "{}", help.stdout);
}

// CTDD: RG-192-19
#[test]
fn a_launch_gives_the_tool_no_identity_in_its_environment_only_in_its_files() {
    let f = fx("no-env");
    let a = f.launch("alpha", &[]);
    let ia = a["session"].as_str().unwrap();
    // a launch by a session runs in a process that holds the parent's identity: still none passed
    f.put(
        "session",
        ia,
        &[
            ("role", "orchestrator"),
            ("card", &stamp_of("orchestrator")),
        ],
    );
    let token = f.token_of(ia);
    let by = [
        ("ANVIL_SESSION", ia),
        ("ANVIL_SESSION_TOKEN", token.as_str()),
    ];
    let (code, d) = f.run(&f.launch_args("beta", &[]), &by);
    assert_eq!(code, 0, "{d}");
    // the fake logs "$ANVIL_SESSION $ANVIL_SESSION_TOKEN" of each launch: both empty
    assert_eq!(f.log("env.log"), " \n \n");
    // the identity is in the settings file and the tool-server config, with the token
    let home = f.c.store.parent().unwrap().display().to_string();
    let settings = std::fs::read_to_string(format!("{home}/sessions/{ia}/settings.json")).unwrap();
    let settings: Json = serde_json::from_str(&settings).unwrap();
    assert_eq!(settings["env"]["ANVIL_SESSION"], ia);
    assert_eq!(settings["env"]["ANVIL_SESSION_TOKEN"], token.as_str());
    let mcp = std::fs::read_to_string(format!("{home}/sessions/{ia}/mcp.json")).unwrap();
    let mcp: Json = serde_json::from_str(&mcp).unwrap();
    assert_eq!(mcp["mcpServers"]["anvil"]["env"]["ANVIL_SESSION"], ia);
}

// CTDD: RG-192-3
#[test]
fn the_settings_file_carries_the_cards_allow_rules_and_its_deny_rules() {
    let f = fx("settings-rules");
    let a = f.launch("alpha", &[]);
    let ia = a["session"].as_str().unwrap();
    let home = f.c.store.parent().unwrap().display().to_string();
    let text = std::fs::read_to_string(format!("{home}/sessions/{ia}/settings.json")).unwrap();
    let s: Json = serde_json::from_str(&text).unwrap();
    let card = anvil_agents::card::card_of("story-writer", "").unwrap();
    assert_eq!(
        s["permissions"]["allow"],
        serde_json::json!(anvil_agents::card::allow_rules(card))
    );
    assert_eq!(
        s["permissions"]["allow"][0],
        "mcp__anvil__agents_chantier_submit"
    );
    assert_eq!(s["permissions"]["allow"][1], "mcp__anvil__agents_report");
    assert_eq!(
        s["permissions"]["deny"],
        serde_json::json!(["Bash(gh:*)", "Bash(anvil:*)"])
    );
}

// CTDD: REF-01, RG-192-5
#[test]
fn a_role_without_a_card_is_refused_before_anything_and_leaves_nothing_behind() {
    let f = fx("no-card");
    let before = f.c.writes();
    for role in ["developer", "coder"] {
        let (code, d) = launch_with(&f, "alpha", role, &[]);
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "role_has_no_card"),
            "{role}"
        );
        assert_eq!(d["error"]["message"], format!("no role card for {role}"));
        f.nothing_left();
        assert_eq!(f.c.writes(), before, "{role}: the store is unchanged");
    }
    assert_eq!(f.log("argv.log").matches("--bg").count(), 0);
    // the phase gate comes after: a card role of another phase is refused by it, not by the card
    f.launch("alpha", &[]);
    let (code, d) = launch_with(&f, "alpha", "codeur", &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "phase_role_refused"));
}

// CTDD: REF-02, RG-192-10
#[test]
fn a_launch_needs_its_card_accepted_for_the_project_of_its_repository() {
    let f = fx_bare("not-accepted");
    let store = &f.c.store;
    let planner = anvil_agents::card::card_of("planner", "").unwrap();
    let launch = || launch_with(&f, "alpha", "story-writer", &[]);
    let refused_now = |what: &str| {
        let before = f.c.writes();
        let (code, d) = launch();
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "permissions_not_accepted"),
            "{what}: {d}"
        );
        assert_eq!(
            d["error"]["message"],
            "the story-writer permissions are not accepted for project p: accept them in Settings > Agents",
            "{what}"
        );
        f.nothing_left();
        assert_eq!(f.c.writes(), before, "{what}: nothing written");
    };
    refused_now("nothing accepted");
    // another project's acceptance, the unassigned one, another role's, a stale digest: no
    accept_cards(store, "other");
    accept_cards(store, "unassigned");
    refused_now("other projects");
    plant_card(store, "p", "planner", &anvil_agents::card::digest(planner));
    refused_now("another role");
    plant_card(store, "p", "story-writer", "0000000000000000");
    refused_now("a stale digest");
    plant_card(
        store,
        "p",
        "story-writer",
        &anvil_agents::card::digest(planner),
    );
    refused_now("another card's digest");
    // the current digest, for that role and that project, opens the launch
    let card = anvil_agents::card::card_of("story-writer", "").unwrap();
    plant_card(
        store,
        "p",
        "story-writer",
        &anvil_agents::card::digest(card),
    );
    let (code, d) = launch();
    assert_eq!(code, 0, "{d}");
}

// CTDD: RG-192-12
#[test]
fn a_launch_message_starts_with_the_lead_then_a_blank_line_then_the_prompt_and_the_memory_line() {
    let f = fx("lead");
    f.launch("alpha", &["--prompt", "do work"]);
    let lead = "Your output action is mcp__anvil__agents_report. Your question action is mcp__anvil__agents_gesture_decide.";
    let log = f.log("argv.log");
    let at = log.find("-- ").expect("the prompt");
    let message = &log[at + 3..];
    let memory = anvil_agents::session::MEMORY_LINE;
    // story-writer lists `anvil.kg.node.add`: the memory line follows
    assert!(
        message.starts_with(&format!("{lead}\n\ndo work\n\n{memory}")),
        "{message}"
    );
    // no prompt: the lead alone (then the memory line), never nothing
    f.launch("beta", &[]);
    let log = f.log("argv.log");
    let last = log.rfind("-- ").expect("a second prompt");
    assert!(
        log[last + 3..].starts_with(&format!("{lead}\n\n{memory}")),
        "{}",
        &log[last..]
    );
}

// CTDD: RG-254-20
#[test]
fn a_test_build_reads_the_real_machine_only_when_asked() {
    let f = fx("machine-facts");
    let facts = |extra: &[(&str, &str)]| {
        let (code, d) = f.run(&["agents", "machine", "show"], extra);
        assert_eq!(code, 0, "{d}");
        d["facts"].clone()
    };
    let keys = [
        "total_memory_gb",
        "disk_free_gb",
        "load_per_core",
        "pressure",
    ];
    // no test depends on the load, the disk or the memory of the machine it runs on
    let hidden = facts(&[]);
    for k in keys {
        assert_eq!(hidden[k], "unknown", "{k}");
    }
    // the real adapter answers every fact (Linux may offer no pressure file)
    let real = facts(&[("ANVIL_TEST_MACHINE", "real")]);
    for k in &keys[..if cfg!(target_os = "macos") { 4 } else { 3 }] {
        assert_ne!(real[*k], "unknown", "{k}");
    }
}
