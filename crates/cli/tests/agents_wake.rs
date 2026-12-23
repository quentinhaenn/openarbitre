//! ST-38b T-5, T-6 through the real binary: what an in-process test cannot do, a proven session
//! (its token) and two processes at once (matrix rows 26, 30, 73). A fake `claude` script plays
//! the tool at the process boundary; the other rows are in `agents_wake_tests.rs` (in-process).
mod support;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::surfaces::Env;
use support::surfaces::gui::Server;
use support::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
echo "$@" >> "$F/argv.log"
case "$1" in
  --bg)
    if [ "$2" = "--resume" ]; then
      echo "$3" >> "$F/resume.log"
      [ -f "$F/overcap" ] && { head -c 1048577 /dev/zero | tr '\0' a; exit 0; }
      [ -f "$F/slow" ] && sleep 1
      echo "note: woke session $3 with its saved options"
      echo "backgrounded · $3 · woken"
      exit 0
    fi
    echo "$ANVIL_SESSION $ANVIL_SESSION_TOKEN" >> "$F/env.log"
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
  agents)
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
    let c = ctx(tag);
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
        let mut v = vec![
            ("ANVIL_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", self.dir.to_str().unwrap()),
        ];
        v.extend_from_slice(extra);
        v
    }

    /// A launch is followed by a hand-over of its phase: its key is free again (ST-76 RG-76-6;
    /// these tests count launches, not keys).
    fn run(&self, args: &[&str], extra: &[(&str, &str)]) -> (i32, Json) {
        let (code, d) = self.c.with(args, &self.vars(extra));
        let launch = args.starts_with(&["agents", "session", "launch"]);
        if let (0, true, Some(id)) = (code, launch, d["session"].as_str()) {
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
        (code, d)
    }

    fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.run(args, &[]);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn launch(&self, chantier: &str) -> String {
        let repo = self.c.copy.to_str().unwrap();
        let args = [
            "agents",
            "session",
            "launch",
            "--chantier",
            chantier,
            "--repo",
            repo,
            "--role",
            "story-writer",
        ];
        self.ok(&args)["session"].as_str().unwrap().to_string()
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).unwrap_or_default()
    }

    fn token_of(&self, session: &str) -> String {
        settings_token(&self.log("argv.log"), session)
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
        self.c.tick.set(self.c.tick.get() + 100);
        ready(s.apply_local(NOW + 50_000 + self.c.tick.get(), &lcs)).expect("record");
    }
}

#[test]
fn two_resumes_at_once_with_one_place_left_give_one_winner_row_26() {
    let f = fx("race");
    let ids: Vec<String> = (0..3).map(|_| f.launch("alpha")).collect();
    f.put("settings", "pilot", &[("n_sessions", "2")]);
    // two stopped, one idle: one live of two, one place left
    let stopped = r#","state":"stopped""#;
    let idle = r#","status":"idle","state":"done""#;
    let name = |i: usize| format!("an-{}", ids[i]);
    f.tool_says(&[
        ("fk1", &name(0), stopped),
        ("fk2", &name(1), stopped),
        ("fk3", &name(2), idle),
    ]);
    f.ok(&["agents", "session", "refresh"]);
    std::fs::write(f.dir.join("slow"), "").unwrap();
    let go = |id: &str| {
        let args = ["agents", "session", "resume", "--id", id];
        let mut cmd = f.c.cmd(&args, &f.vars(&[]));
        std::thread::spawn(move || support::run(&mut cmd))
    };
    let (t1, t2) = (go(&ids[0]), go(&ids[1]));
    let (r1, r2) = (t1.join().unwrap(), t2.join().unwrap());
    let mut codes = [r1.code, r2.code];
    codes.sort();
    assert_eq!(codes, [0, 1], "{} {}", r1.stdout, r2.stdout);
    let loser = if r1.code == 1 { &r1 } else { &r2 };
    assert_eq!(failure(&doc(loser)).2, "session_cap_reached");
    assert_eq!(
        f.log("resume.log").lines().count(),
        1,
        "the tool was called once"
    );
}

#[test]
fn a_session_resumes_only_its_own_chantiers_sessions_row_30() {
    let f = fx("not-allowed");
    let (a, b) = (f.launch("alpha"), f.launch("beta"));
    f.tool_says(&[("fk1", &format!("an-{a}"), r#","state":"stopped""#)]);
    f.ok(&["agents", "session", "refresh"]);
    let token = f.token_of(&b);
    let (code, d) = f.run(
        &["agents", "session", "resume", "--id", &a],
        &[("ANVIL_SESSION", &b), ("ANVIL_SESSION_TOKEN", &token)],
    );
    // ST-192: only the orchestrator card lists `agents.session.resume`; a story-writer is refused first (was `resume_not_allowed`)
    assert_eq!((code, failure(&d).2.as_str()), (1, "role_forbidden"));
    assert_eq!(f.log("resume.log"), "");
    // the pilot may
    let d = f.ok(&["agents", "session", "resume", "--id", &a]);
    assert_eq!(d["via"], "same");
    assert_eq!(f.log("resume.log").trim(), "fk1");
}

#[test]
fn a_session_reads_only_its_own_pushes_without_the_text_and_the_pilot_all_of_them_row_73() {
    let f = fx("push-list");
    let (a, b) = (f.launch("alpha"), f.launch("alpha"));
    for (key, session, text) in [
        ("push-a", a.as_str(), "Anvil: for a [push-a]"),
        ("push-b", b.as_str(), "Anvil: for b [push-b]"),
        ("push-p", a.as_str(), "Anvil: pilot says [push-p]"),
    ] {
        f.put(
            "push",
            key,
            &[
                ("session", session),
                ("origin", "pilot"),
                ("kind", "pilot"),
                ("text", text),
                ("state", "pending"),
                ("attempts", "0"),
                ("created_at", "1"),
            ],
        );
    }
    let token = f.token_of(&a);
    let (code, d) = f.run(
        &["agents", "push", "list"],
        &[("ANVIL_SESSION", &a), ("ANVIL_SESSION_TOKEN", &token)],
    );
    assert_eq!(code, 0, "{d}");
    let rows = d["pushes"].as_array().unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["push-a", "push-p"]);
    assert!(rows.iter().all(|r| r.get("text").is_none()), "{rows:?}");
    assert!(!d.to_string().contains("for b"));
    // a wrong token is a mismatch, not a list
    let (code, d) = f.run(
        &["agents", "push", "list"],
        &[("ANVIL_SESSION", &a), ("ANVIL_SESSION_TOKEN", "nope")],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "identity_mismatch"));
    // the pilot sees everything, with the text
    let d = f.ok(&["agents", "push", "list"]);
    let rows = d["pushes"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter()
            .all(|r| r["text"].as_str().unwrap().starts_with("Anvil:"))
    );
}

#[test]
fn the_pilots_actions_are_hidden_and_refused_on_the_command_line_rows_37_53() {
    let f = fx("pilot-only");
    let a = f.launch("alpha");
    for args in [
        vec![
            "agents",
            "session",
            "send",
            "--id",
            a.as_str(),
            "--text",
            "hi",
        ],
        vec![
            "agents",
            "session",
            "attach",
            "--id",
            a.as_str(),
            "--tool-ref",
            "x",
        ],
    ] {
        let (code, d) = f.run(&args, &[]);
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "pilot_only"),
            "{args:?}"
        );
    }
    let help = support::run(&mut f.c.cmd(&["agents", "session", "--help"], &f.vars(&[])));
    for hidden in ["send", "attach"] {
        assert!(
            !help
                .stdout
                .lines()
                .any(|l| l.trim_start().starts_with(hidden)),
            "{hidden} listed: {}",
            help.stdout
        );
    }
    assert!(help.stdout.contains("resume"), "{}", help.stdout);
    assert!(help.stdout.contains("unlinked"), "{}", help.stdout);
}

impl Fx {
    fn gesture_field(&self, id: &str, field: &str) -> String {
        let r = RecordId {
            module: "agents".into(),
            category: "gesture".into(),
            id: id.into(),
        };
        let s = SqliteStore::open(&self.c.store, &Options::default()).unwrap();
        let st = ready(s.state(&r)).unwrap().unwrap();
        st.text(field).unwrap_or_default()
    }

    fn declare(&self) {
        let fields = [("model", "sonnet"), ("effort", "high"), ("set_at", "1")];
        self.put("role", "story-writer", &fields);
    }
}

#[test]
fn a_restart_changes_nothing_and_the_pending_pushes_are_delivered_later_rows_38_62() {
    // every call of the binary is a process dropped and rebuilt on the same store
    let f = fx("restart");
    f.declare();
    let a = f.launch("alpha");
    f.tool_says(&[("fk1", &format!("an-{a}"), r#","state":"stopped""#)]);
    f.ok(&["agents", "session", "refresh"]);
    let link = r#"[{"at":5,"by":"launcher","from":"old","to":"fk1"}]"#;
    f.put("session", &a, &[("links", link)]);
    for (key, created) in [("push-1", "1"), ("push-2", "2")] {
        let text = format!("Anvil: message from the pilot: {key} [{key}]");
        let fields = [
            ("session", a.as_str()),
            ("origin", "pilot"),
            ("kind", "pilot"),
            ("text", text.as_str()),
            ("state", "pending"),
            ("attempts", "0"),
            ("created_at", created),
        ];
        f.put("push", key, &fields);
    }
    let read = || {
        let l = f.ok(&["agents", "session", "list"])["sessions"][0].clone();
        let r = f.ok(&["agents", "role", "list"])["roles"].clone();
        let p = f.ok(&["agents", "push", "list"])["pushes"].clone();
        (l, r, p)
    };
    let (row, roles, pushes) = read();
    assert_eq!(row["state"], "stopped");
    assert_eq!(row["links"][0]["to"], "fk1");
    assert_eq!(
        (
            row["pending_replies"].as_i64(),
            row["model_source"].as_str()
        ),
        (Some(2), Some("role"))
    );
    assert_eq!(
        (roles[0]["model"].as_str(), roles[0]["effort"].as_str()),
        (Some("sonnet"), Some("high"))
    );
    assert_eq!(pushes.as_array().unwrap().len(), 2);
    assert_eq!(
        read(),
        (row, roles, pushes),
        "reading twice changes nothing"
    );
    // delivered later, one per tick, oldest first
    f.ok(&["agents", "session", "refresh"]);
    f.ok(&["agents", "session", "refresh"]);
    let states: Vec<String> = f.ok(&["agents", "push", "list"])["pushes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["state"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(states, ["delivered", "delivered"]);
    let argv = f.log("argv.log");
    let (one, two) = (argv.find("push-1 [push-1]"), argv.find("push-2 [push-2]"));
    assert!(one.is_some() && two.is_some() && one < two, "{argv}");
    assert_eq!(f.log("resume.log").lines().count(), 2);
}

#[test]
fn a_go_given_by_the_pilot_reaches_the_session_that_asked_at_the_next_tick() {
    // the whole chain: a proven session deposits, the pilot's go is written, the tick delivers
    let f = fx("chain");
    f.declare();
    let a = f.launch("alpha");
    f.tool_says(&[(
        "fk1",
        &format!("an-{a}"),
        r#","status":"idle","state":"done""#,
    )]);
    f.ok(&["agents", "session", "refresh"]);
    let token = f.token_of(&a);
    let flags = [
        "--title",
        "Merge PR 36 of app",
        "--command",
        "gh pr merge 36",
        "--object",
        "code_review:acme/app#36",
    ];
    let args = f.c.deposit_args("authorize", &flags);
    let (code, d) = f.run(
        &args,
        &[("ANVIL_SESSION", &a), ("ANVIL_SESSION_TOKEN", &token)],
    );
    assert_eq!(code, 0, "{d}");
    let gid = id_of(&d);
    let fp = f.gesture_field(&gid, "fingerprint");
    let go = serde_json::json!({"at": 7, "fingerprint": fp}).to_string();
    f.put("gesture", &gid, &[("authorized", go.as_str())]);
    f.ok(&["agents", "session", "refresh"]);
    let pushes = f.ok(&["agents", "push", "list"])["pushes"].clone();

    assert_eq!(pushes.as_array().unwrap().len(), 1, "{pushes}");
    assert_eq!(
        (
            pushes[0]["state"].as_str(),
            pushes[0]["via"].as_str(),
            pushes[0]["origin"].as_str()
        ),
        (
            Some("delivered"),
            Some("same"),
            Some(format!("gesture:{gid}").as_str())
        )
    );
    assert_eq!(f.log("stop.log").trim(), "fk1");
    assert_eq!(f.log("resume.log").trim(), "fk1");
    let want = format!(
        "Anvil: the pilot gave the go on gesture {gid}. go given; run it with agents gesture run --gesture <id> ["
    );
    assert!(f.log("argv.log").contains(&want), "{}", f.log("argv.log"));
}

#[test]
fn an_unreadable_resume_answer_is_kept_unconfirmed_and_never_sent_twice_st_221() {
    let f = fx("unconfirmed");
    f.declare();
    let a = f.launch("alpha");
    f.tool_says(&[("fk1", &format!("an-{a}"), r#","state":"stopped""#)]);
    f.ok(&["agents", "session", "refresh"]);
    f.put(
        "push",
        "push-1",
        &[
            ("session", a.as_str()),
            ("origin", "pilot"),
            ("kind", "pilot"),
            ("text", "Anvil: message from the pilot: hi [push-1]"),
            ("state", "pending"),
            ("attempts", "0"),
            ("created_at", "1"),
        ],
    );
    std::fs::write(f.dir.join("overcap"), "").unwrap();
    // every call of the binary is a new process: three ticks, one call of the tool
    for _ in 0..3 {
        f.ok(&["agents", "session", "refresh"]);
    }
    assert_eq!(
        f.log("resume.log").lines().count(),
        1,
        "{}",
        f.log("argv.log")
    );
    let rows = f.ok(&["agents", "push", "list"])["pushes"].clone();
    assert_eq!(rows[0]["state"], "unconfirmed");
    assert!(!rows[0]["unconfirmed_at"].as_str().unwrap().is_empty());
    assert_eq!(
        rows[0]["text"],
        "Anvil: message from the pilot: hi [push-1]"
    );
    let row = f.ok(&["agents", "session", "list"])["sessions"][0].clone();
    assert_eq!(
        (row["state"].as_str(), row["unconfirmed_replies"].as_i64()),
        (Some("stopped"), Some(1))
    );
}

/// ST-243 step 0: a store that is not at its own place only reads.
mod a_copy_of_the_store {
    use super::*;

    /// `alpha` stopped in the original, one message waiting for it; nothing sent yet.
    fn original(tag: &str) -> (Fx, String) {
        let f = fx(tag);
        let a = f.launch("alpha");
        f.tool_says(&[("fk1", &format!("an-{a}"), r#","state":"stopped""#)]);
        f.ok(&["agents", "session", "refresh"]);
        f.put(
            "push",
            "push-1",
            &[
                ("session", a.as_str()),
                ("origin", "pilot"),
                ("kind", "pilot"),
                ("text", "from the original [push-1]"),
                ("state", "pending"),
                ("attempts", "0"),
                ("created_at", "1"),
            ],
        );
        (f, a)
    }

    /// A finished copy of the original at `path`, by SQLite, as the daily backup makes it.
    fn copy_to(f: &Fx, path: PathBuf) -> PathBuf {
        let s = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        s.backup_to(&path).unwrap();
        path
    }

    /// `args` on `store`, with the same fake tool: `(exit code, document)`.
    fn on_store(f: &Fx, store: &std::path::Path, args: &[&str]) -> (i32, Json) {
        let mut c = on(store, &[], &[args, &["--json"]].concat());
        f.c.tick.set(f.c.tick.get() + 1);
        c.env("ANVIL_TEST_NOW", (NOW + f.c.tick.get()).to_string());
        c.env_remove("ANVIL_SESSION");
        c.envs(f.vars(&[]));
        let r = support::run(&mut c);
        (r.code, doc(&r))
    }

    fn branches(f: &Fx) -> String {
        let mut c = std::process::Command::new("git");
        let o = c
            .arg("-C")
            .arg(&f.c.copy)
            .args(["branch", "--list"])
            .output();
        String::from_utf8(o.expect("git").stdout).unwrap()
    }

    /// Every command that acts is refused on `copy`, and nothing real moved.
    fn only_reads(f: &Fx, a: &str, copy: &std::path::Path) {
        let (repo, before) = (f.c.copy.to_str().unwrap(), branches(f));
        let launch = ["agents", "session", "launch", "--chantier", "beta"];
        let launch = [&launch[..], &["--repo", repo, "--role", "story-writer"]].concat();
        for args in [
            &["agents", "session", "refresh"][..],
            &["agents", "session", "stop", "--id", a],
            &["agents", "session", "resume", "--id", a, "--prompt", "hi"],
            &launch,
        ] {
            let (code, d) = on_store(f, copy, args);
            assert_eq!(code, 1, "{copy:?} {args:?}: {d}");
            assert_eq!(d["error"]["id"], "store_is_copy", "{copy:?} {args:?}");
        }
        let (code, d) = on_store(f, copy, &["agents", "push", "list"]);
        assert_eq!(code, 0, "a copy is read: {d}");
        assert_eq!(d["data"]["pushes"][0]["state"], "pending", "{d}");
        assert_eq!(f.log("stop.log"), "", "{copy:?}");
        assert_eq!(f.log("resume.log"), "", "{copy:?}");
        assert_eq!(branches(f), before, "{copy:?}");
    }

    #[test]
    fn only_reads_wherever_it_lies() {
        let (f, a) = original("copy-places");
        let home = f.c.store.parent().unwrap().to_path_buf();
        for place in [
            home.join("elsewhere/anvil.db"),
            home.join("anvil.db.2026-12-13.bak"),
            home.join("renamed.db"),
            home.parent().unwrap().join(format!("up-{a}.db")),
        ] {
            only_reads(&f, &a, &copy_to(&f, place));
        }
        f.ok(&["agents", "session", "refresh"]);
        assert_eq!(f.log("resume.log").trim(), "fk1", "the original still acts");
    }

    #[test]
    fn a_sandbox_made_from_a_store_only_reads() {
        let (f, a) = original("copy-sandbox");
        let home = f.c.store.parent().unwrap();
        let dir = home.join("sb");
        let (to, from) = (dir.display().to_string(), f.c.store.display().to_string());
        let args = ["sandbox", "init", "--store", &to, "--copy-from", &from];
        let r = anvil(home, &args);
        assert_eq!(r.code, 0, "{}", r.stderr);
        only_reads(&f, &a, &dir.join("anvil.db"));
    }

    /// Each part of the place alone: the path, the number of the file on the disk, the store.
    #[test]
    fn one_wrong_part_of_the_place_is_enough_to_only_read() {
        let (f, a) = original("copy-parts");
        let folder = f.c.store.parent().unwrap().to_path_buf();
        let place = folder.join("anvil.db.home");
        assert!(place.exists(), "a new store records its place");

        // the path: the folder is renamed, every file kept; put back, the store acts again
        let moved = folder.with_file_name(format!("moved-{a}"));
        std::fs::rename(&folder, &moved).unwrap();
        let (code, d) = on_store(
            &f,
            &moved.join("anvil.db"),
            &["agents", "session", "refresh"],
        );
        std::fs::rename(&moved, &folder).unwrap();
        assert_eq!(code, 1, "{d}");
        assert_eq!(d["error"]["id"], "store_is_copy", "{d}");
        assert_eq!(f.log("resume.log"), "");

        // the number: the same text at the same path, in another file
        let kept = folder.join("kept");
        std::fs::rename(&place, &kept).unwrap();
        std::fs::copy(&kept, &place).unwrap();
        only_reads(&f, &a, &f.c.store.clone());
        std::fs::rename(&kept, &place).unwrap();

        // the store: a copy put over another store that is at its place
        let other = ctx("copy-over-another");
        let bak = copy_to(&f, folder.join("anvil.db.2026-12-13.bak"));
        for side in ["anvil.db-wal", "anvil.db-shm"] {
            let _ = std::fs::remove_file(other.store.with_file_name(side));
        }
        std::fs::copy(&bak, &other.store).unwrap();
        only_reads(&f, &a, &other.store);

        f.ok(&["agents", "session", "refresh"]);
        assert_eq!(f.log("resume.log").trim(), "fk1", "the original still acts");
    }

    fn backups(dir: &std::path::Path) -> usize {
        let dated = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().ends_with(".bak");
        let entries = std::fs::read_dir(dir).unwrap();
        entries.filter(|e| dated(e.as_ref().unwrap())).count()
    }

    /// `serve` with no request: no background work and no daily backup from a copy.
    #[test]
    fn serving_a_copy_starts_nothing_and_writes_no_backup() {
        let (f, _) = original("copy-served");
        let folder = f.c.store.parent().unwrap().to_path_buf();
        let copy = copy_to(&f, folder.join("served/anvil.db"));
        let serve = |store: &std::path::Path| {
            let mut vars = f.vars(&[]);
            let now = (NOW + f.c.tick.get() + 1).to_string();
            vars.push(("ANVIL_TEST_NOW", now.as_str()));
            let vars = vars.iter().map(|(k, v)| (k.into(), v.into())).collect();
            let env = Env {
                store: store.to_path_buf(),
                vars,
            };
            Server::start(&env, &[])
        };
        let on_copy = serve(&copy);
        // past the first session poll, 10 s after the start (`P_SESSION_SECS`)
        std::thread::sleep(Duration::from_secs(13));
        assert_eq!(f.log("resume.log"), "");
        assert_eq!(f.log("stop.log"), "");
        assert_eq!(backups(copy.parent().unwrap()), 0);
        drop(on_copy);
        // the control: the same store served at its place does both
        let _on_original = serve(&f.c.store);
        let t = Instant::now();
        while f.log("resume.log").is_empty() && t.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(f.log("resume.log").trim(), "fk1");
        assert_eq!(backups(&folder), 1);
    }

    /// The first opening after the update: no place is recorded, and none is taken in silence.
    #[test]
    fn a_store_with_no_recorded_place_only_reads() {
        let (f, a) = original("copy-unplaced");
        // absent until a new store records its place
        let _ = std::fs::remove_file(f.c.store.with_file_name("anvil.db.home"));
        only_reads(&f, &a, &f.c.store.clone());
        assert!(!f.c.store.with_file_name("anvil.db.home").exists());
    }

    #[test]
    fn a_store_reached_through_a_link_still_acts() {
        let (f, _) = original("copy-link");
        let link = tmp("copy-link-to").join("home");
        std::os::unix::fs::symlink(f.c.store.parent().unwrap(), &link).unwrap();
        let store = link.join(f.c.store.file_name().unwrap());
        let (code, d) = on_store(&f, &store, &["agents", "session", "refresh"]);
        assert_eq!(code, 0, "{d}");
        assert_eq!(f.log("resume.log").trim(), "fk1");
    }

    /// The restore runbook (`docs/decisions/ST-197-work-state-in-store.md`): files aside, `.bak` copied.
    #[test]
    fn a_backup_put_back_over_the_store_acts_again() {
        let (f, _) = original("copy-restored");
        let bak = copy_to(&f, f.c.store.with_file_name("anvil.db.2026-12-13.bak"));
        for side in ["anvil.db", "anvil.db-wal", "anvil.db-shm"] {
            let file = f.c.store.with_file_name(side);
            if file.exists() {
                std::fs::rename(&file, file.with_file_name(format!("aside-{side}"))).unwrap();
            }
        }
        std::fs::copy(&bak, &f.c.store).unwrap();
        f.ok(&["agents", "session", "refresh"]);
        assert_eq!(f.log("resume.log").trim(), "fk1");
    }
}
