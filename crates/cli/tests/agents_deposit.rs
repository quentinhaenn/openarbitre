//! ST-33 T-5: gesture deposit through the real binary on a real temporary git repository
//! (specs RG-ST33-1.x, 3.x, 4.x, 5.x, 6.x; PROP-ST33-1 to 3).
mod support;

use std::path::PathBuf;
use std::process::Command;

use arbitre_core::{
    Actor, Author, Change, ItemOp, LocalChange, RecordId, SimClock, Store, StoredStatus,
    apply_items, ready,
};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::*;

const NOW: u64 = 1_768_485_900_000;

struct Ctx {
    store: PathBuf,
    copy: PathBuf,
    tick: std::cell::Cell<u64>,
}

fn git(dir: &std::path::Path, args: &[&str]) {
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

fn ctx(tag: &str) -> Ctx {
    let home = tmp(tag);
    let copy = home.join("copy dir");
    std::fs::create_dir_all(&copy).unwrap();
    git(&copy, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&copy, &["config", k, v]);
    }
    std::fs::write(copy.join("a.txt"), "one").unwrap();
    git(&copy, &["add", "a.txt"]);
    git(&copy, &["commit", "-q", "-m", "one"]);
    let c = Ctx {
        store: home.join("arbitre.db"),
        copy,
        tick: 0.into(),
    };
    assert_eq!(c.go(&["module", "enable", "--module", "agents"]).0, 0);
    c
}

impl Ctx {
    fn cmd(&self, args: &[&str], vars: &[(&str, &str)]) -> Command {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string());
        c.env_remove("ARBITRE_SESSION");
        c.envs(vars.iter().copied());
        c
    }

    /// `(exit code, data or error document)`.
    fn with(&self, args: &[&str], vars: &[(&str, &str)]) -> (i32, Json) {
        let r = run(&mut self.cmd(args, vars));
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    fn go(&self, args: &[&str]) -> (i32, Json) {
        self.with(args, &[])
    }

    fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.go(args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn refused(&self, args: &[&str]) -> String {
        let (code, d) = self.go(args);
        assert_eq!(code, 1, "{args:?}: {d}");
        failure(&d).2
    }

    fn copy(&self) -> String {
        self.copy.display().to_string()
    }

    /// `agents gesture <form> <flags>` with the common flags.
    fn deposit(&self, form: &str, flags: &[&str]) -> (i32, Json) {
        self.go(&self.deposit_args(form, flags))
    }

    fn deposit_args<'a>(&'a self, form: &'a str, flags: &[&'a str]) -> Vec<&'a str> {
        let mut a = vec![
            "agents", "gesture", form, "--tool", "claude", "--repo", "app",
        ];
        a.extend(["--copy", self.copy.to_str().unwrap()]);
        a.extend(flags);
        a
    }

    fn authorize(&self, title: &str, extra: &[&str]) -> (i32, Json) {
        let base = ["--title", title, "--command", "gh pr merge 36"];
        let object = ["--object", "code_review:acme/app#36"];
        self.deposit("authorize", &[&base[..], &object[..], extra].concat())
    }

    fn rows(&self, module: &str, category: &str) -> usize {
        let mut seen = std::collections::BTreeSet::new();
        for (_, w) in snapshot(&self.store).0 {
            if w.record.module == module && w.record.category == category {
                seen.insert(w.record.id);
            }
        }
        seen.len()
    }

    fn writes(&self) -> usize {
        snapshot(&self.store).0.len()
    }

    fn close(&self, id: &str) {
        let s = SqliteStore::open(&self.store, &Options::default()).unwrap();
        let ops = [ItemOp::SetStatus {
            id: id.into(),
            to: StoredStatus::Done,
        }];
        let clock = SimClock::new(NOW + 10_000 + self.tick.get());
        self.tick.set(self.tick.get() + 100);
        let r = apply_items(&s, &clock, Author::CliUser, Actor::Pilot, vec![], &ops, &[]);
        ready(r).expect("close");
    }

    fn settings(&self, targets: &str) {
        let s = SqliteStore::open(&self.store, &Options::default()).unwrap();
        let lc = LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "settings".into(),
                id: "pilot".into(),
            },
            change: Change::field("critical_targets", targets.as_bytes()),
            author: Author::System,
        };
        ready(s.apply_local(NOW, &[lc])).expect("settings");
    }

    fn gestures(&self) -> Vec<Json> {
        let d = self.ok(&["agents", "gesture", "list"]);
        d["gestures"].as_array().unwrap().clone()
    }
}

fn id_of(d: &Json) -> String {
    d["id"].as_str().expect("id").to_string()
}

#[test]
fn nominal_authorize_is_listed_unverified() {
    let c = ctx("nominal");
    let d = c.ok(&c.deposit_args(
        "authorize",
        &[
            "--title",
            "Merge PR #36 of app",
            "--command",
            "gh pr merge 36",
            "--object",
            "code_review:acme/app#36",
        ],
    ));
    assert_eq!(d["result"], "deposited");
    assert!(id_of(&d).starts_with("g-") && id_of(&d).len() == 18);
    assert_eq!(
        (d["category"].as_str(), d["verified"].as_bool()),
        (Some("approval"), Some(false))
    );
    let g = &c.gestures()[0];
    assert_eq!(g["form"], "authorize");
    assert_eq!(g["depositor"], "unverified depositor");
    assert_eq!(g["waiting"], format!("claude {}", c.copy()));
    assert_eq!(
        (g["status"].as_str(), g["unblocks"].as_i64()),
        (Some("active"), Some(0))
    );
    let items = c.ok(&["item", "list"]);
    assert_eq!(items["items"][0]["type"], "gesture");
    assert_eq!(items["items"][0]["recipient"], "pilot");
}

#[test]
fn refusal_writes_no_item_and_is_listed() {
    let c = ctx("refusal");
    let (code, d) = c.authorize("PR #33", &[]);
    assert_eq!(code, 1);
    assert_eq!(failure(&d).2, "gesture_title_unclear");
    assert!(d["error"]["message"].as_str().unwrap().contains("title:"));
    assert_eq!(d["data"]["field"], "title");
    let written: Vec<_> = snapshot(&c.store)
        .0
        .into_iter()
        .map(|(_, w)| (w.record.module, w.record.category))
        .collect();
    assert!(
        written
            .iter()
            .all(|(m, cat)| m == "agents" && cat == "refusal"
                || m == "arbitre" && cat == "module-state"),
        "{written:?}"
    );
    let list = c.ok(&["agents", "refusal", "list"]);
    let r = &list["refusals"][0];
    assert_eq!(
        (r["title"].as_str(), r["error_id"].as_str()),
        (Some("PR #33"), Some("gesture_title_unclear"))
    );
    assert!(r["reason"].as_str().unwrap().contains("identifier"));
    assert_eq!(r["depositor"], "claude");
    // retry, fixed: the item exists and the refusal stays
    c.ok(&c.deposit_args(
        "authorize",
        &[
            "--title",
            "Merge PR #33 of app",
            "--command",
            "gh x",
            "--object",
            "other:x",
        ],
    ));
    assert_eq!(
        c.ok(&["agents", "refusal", "list"])["refusals"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(c.rows("arbitre", "item"), 1);
}

#[test]
fn repeated_refusal_refreshes_one_record() {
    let c = ctx("refresh");
    c.authorize("PR #33", &[]);
    c.authorize("PR #33", &[]);
    assert_eq!(c.rows("agents", "refusal"), 1);
}

#[test]
fn same_deposit_twice_writes_nothing() {
    let c = ctx("twice");
    let first = c.authorize("Merge PR #36 of app", &[]).1;
    let before = c.writes();
    let (code, again) = c.authorize("Merge PR #36 of app", &[]);
    assert_eq!(code, 0);
    assert_eq!(
        (again["result"].as_str(), id_of(&again)),
        (Some("already deposited"), id_of(&first))
    );
    assert_eq!(c.writes(), before);
    let resumed = c.with(
        &c.deposit_args(
            "authorize",
            &[
                "--title",
                "Merge PR #36 of app",
                "--command",
                "gh pr merge 36",
                "--object",
                "code_review:acme/app#36",
            ],
        ),
        &[("ARBITRE_SESSION", "resumed-session")],
    );
    assert_eq!(resumed.1["result"], "already deposited");
    assert_eq!(c.writes(), before);
}

#[test]
fn two_simultaneous_identical_deposits_leave_one_item() {
    let c = ctx("race");
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        "gh pr merge 36",
        "--object",
        "code_review:acme/app#36",
    ];
    let args = c.deposit_args("authorize", &flags);
    let mut kids: Vec<_> = (0..2)
        .map(|_| {
            let mut cmd = c.cmd(&args, &[]);
            cmd.stdout(std::process::Stdio::piped())
                .spawn()
                .expect("spawn")
        })
        .collect();
    for k in kids.drain(..) {
        let out = k.wait_with_output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
    assert_eq!(c.rows("arbitre", "item"), 1);
    assert_eq!(c.rows("agents", "gesture"), 1);
}

#[test]
fn redeposit_after_close_makes_generations() {
    let c = ctx("generations");
    let mut ids = Vec::new();
    for _ in 0..3 {
        let d = c.authorize("Merge PR #36 of app", &[]).1;
        assert_eq!(d["result"], "deposited");
        ids.push(id_of(&d));
        c.close(ids.last().unwrap());
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3);
    assert_eq!(c.rows("arbitre", "item"), 3);
}

#[test]
fn unblocks_creates_edges_and_replay_adds_missing_ones() {
    let c = ctx("unblocks");
    let a = id_of(
        &c.deposit(
            "decide",
            &[
                "--title",
                "Choose the rollout",
                "--question",
                "Which?",
                "--option",
                "a=x",
                "--option",
                "b=y",
            ],
        )
        .1,
    );
    let b = id_of(
        &c.deposit(
            "decide",
            &[
                "--title",
                "Choose the other rollout",
                "--question",
                "Which?",
                "--option",
                "a=x",
                "--option",
                "b=y",
            ],
        )
        .1,
    );
    let first = c.authorize("Merge PR #36 of app", &["--unblocks", &a]).1;
    assert_eq!(first["edges_added"], 1);
    let g = id_of(&first);
    let again = c
        .authorize("Merge PR #36 of app", &["--unblocks", &a, "--unblocks", &b])
        .1;
    assert_eq!(
        (again["result"].as_str(), again["edges_added"].as_i64()),
        (Some("already deposited"), Some(1))
    );
    let row = c
        .gestures()
        .into_iter()
        .find(|r| r["id"] == g.as_str())
        .unwrap();
    assert_eq!(row["unblocks"], 2);
    assert_eq!(c.rows("arbitre", "item"), 3);
}

#[test]
fn unknown_unblocks_target_and_loops_refuse_and_write_no_item() {
    let c = ctx("edges");
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        "gh x",
        "--object",
        "other:x",
    ];
    let unknown = [&flags[..], &["--unblocks", "nope"]].concat();
    assert_eq!(
        c.refused(&c.deposit_args("authorize", &unknown)),
        "item_not_found"
    );
    assert_eq!(c.rows("arbitre", "item"), 0);
    assert_eq!(c.rows("agents", "gesture"), 0);
    assert_eq!(c.rows("agents", "refusal"), 1);
    let rollout = [
        "--title",
        "Choose the rollout",
        "--question",
        "Which?",
        "--option",
        "a=x",
        "--option",
        "b=y",
    ];
    let a = id_of(&c.deposit("decide", &rollout).1);
    let b = id_of(&c.authorize("Merge PR #36 of app", &["--unblocks", &a]).1);
    // `a` blocking `b`, which already blocks `a`, would close a loop
    let looped = c.deposit_args("decide", &[&rollout[..], &["--unblocks", &b]].concat());
    assert_eq!(c.refused(&looped), "edge_loop");
    assert_eq!(c.rows("agents", "refusal"), 2);
    assert_eq!(c.rows("arbitre", "item"), 2);
}

#[test]
fn copy_checks() {
    let c = ctx("copy");
    let ok = |extra: &[&str]| c.authorize("Merge PR #36 of app", extra);
    std::fs::write(c.copy.join("new.txt"), "x").unwrap();
    assert_eq!(ok(&[]).0, 0, "untracked file ignored");
    std::fs::write(c.copy.join("a.txt"), "changed").unwrap();
    let (code, d) = c.authorize("Merge PR #37 of app", &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_copy_invalid"));
    assert!(
        d["error"]["message"]
            .as_str()
            .unwrap()
            .contains("tracked files modified")
    );
    let hand = |title: &str| {
        c.deposit(
            "by-hand",
            &[
                "--title",
                title,
                "--step",
                "open it",
                "--step",
                "save it",
                "--category",
                "console",
            ],
        )
    };
    assert_eq!(
        hand("Create the secret in the console").0,
        0,
        "dirty copy accepted by hand"
    );
    git(&c.copy, &["checkout", "a.txt"]);
    let (code, d) = c.authorize("Merge PR #38 of app", &["--revision", "deadbeef"]);
    assert_eq!(code, 1);
    let m = d["error"]["message"].as_str().unwrap();
    assert!(
        m.contains("deadbeef is not the head ") && m.contains("revision:"),
        "{m}"
    );
    let gone = c.deposit_args(
        "by-hand",
        &[
            "--title",
            "Create the secret now",
            "--step",
            "a b",
            "--step",
            "c d",
            "--category",
            "console",
        ],
    );
    let mut gone: Vec<&str> = gone;
    let idx = gone
        .iter()
        .position(|a| *a == c.copy.to_str().unwrap())
        .unwrap();
    gone[idx] = "/nonexistent/place";
    let (code, d) = c.go(&gone);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_copy_invalid"));
    assert!(
        d["error"]["message"]
            .as_str()
            .unwrap()
            .contains("copy: absent")
    );
}

#[test]
fn relative_copy_and_dir_are_refused_before_git() {
    let c = ctx("relative");
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        "gh x",
        "--object",
        "other:x",
    ];
    let mut a = vec![
        "agents",
        "gesture",
        "authorize",
        "--tool",
        "t",
        "--repo",
        "r",
        "--copy",
        "../x",
    ];
    a.extend(flags);
    assert_eq!(c.refused(&a), "gesture_copy_invalid");
    assert_eq!(
        c.refused(&c.deposit_args(
            "authorize",
            &[flags.as_slice(), &["--dir", "../x"]].concat()
        )),
        "gesture_copy_invalid"
    );
}

#[test]
fn git_missing_is_a_tool_error_without_refusal_record() {
    let c = ctx("nogit");
    let args = c.deposit_args(
        "authorize",
        &[
            "--title",
            "Merge PR #36 of app",
            "--command",
            "gh x",
            "--object",
            "other:x",
        ],
    );
    let r = run(&mut c.cmd(&args, &[("PATH", "")]));
    let d = doc(&r);
    assert_eq!((r.code, failure(&d).2.as_str()), (3, "copy_unreadable"));
    assert_eq!(c.rows("agents", "refusal"), 0);
}

#[test]
fn flags_of_another_form_are_usage_errors() {
    let c = ctx("usage");
    let (code, d) = c.deposit("by-hand", &["--title", "x", "--command", "gh x"]);
    assert_eq!(code, 2);
    assert!(
        d["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--command")
    );
    let (code, d) = c.go(&[
        "agents",
        "gesture",
        "authorize",
        "--title",
        "x",
        "--command",
        "y",
        "--tool",
        "t",
        "--copy",
        "/x",
    ]);
    assert_eq!(code, 2);
    assert!(d["error"]["message"].as_str().unwrap().contains("--repo"));
}

#[test]
fn by_hand_with_a_bad_address_warns_and_keeps_the_reason() {
    let c = ctx("address");
    let d = c
        .deposit(
            "by-hand",
            &[
                "--title",
                "Create the secret in the console",
                "--step",
                "open it",
                "--step",
                "save it",
                "--category",
                "secret",
                "--address",
                "http://x.io",
            ],
        )
        .1;
    assert_eq!(d["warning"], "address dropped (not https)");
    let g = &c.gestures()[0];
    assert_eq!(
        (
            g["form"].as_str(),
            g["category"].as_str(),
            g["address_dropped"].as_str()
        ),
        (Some("by_hand"), Some("secret"), Some("not https"))
    );
}

#[test]
fn agent_addressed_gesture_has_no_category() {
    let c = ctx("agent");
    let d = c
        .authorize("Merge PR #36 of app", &["--recipient", "agent"])
        .1;
    assert!(d.get("category").is_none());
    let items = c.ok(&["item", "list", "--recipient", "pilot"]);
    assert!(items["items"].as_array().unwrap().is_empty());
    let (code, d) = c.authorize(
        "Merge PR #37 of app",
        &["--recipient", "agent", "--category", "approval"],
    );
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "gesture_category_invalid")
    );
}

#[test]
fn decision_becomes_a_pending_decision_with_options() {
    let c = ctx("decide");
    let d = c
        .deposit(
            "decide",
            &[
                "--title",
                "Choose the rollout",
                "--question",
                "Which?",
                "--option",
                "b=slow",
                "--option",
                "a=fast",
            ],
        )
        .1;
    assert_eq!(d["category"], "decision");
    assert_eq!(
        c.ok(&["item", "list"])["items"][0]["type"],
        "pending_decision"
    );
    assert_eq!(
        c.refused(&c.deposit_args(
            "decide",
            &[
                "--title",
                "Choose the rollout",
                "--question",
                "Which?",
                "--option",
                "a=x"
            ]
        )),
        "gesture_form_invalid"
    );
}

#[test]
fn draft_scope_and_multi_line_command_are_accepted_critical_target_is_not() {
    let c = ctx("scope");
    let (code, _) = c.authorize("Close PR #36 of app", &["--scope", "draft"]);
    assert_eq!(code, 0);
    let cmd = "gh pr merge 36\n  --squash";
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        cmd,
        "--scope",
        "preprod",
    ];
    assert_eq!(c.deposit("authorize", &flags).0, 0);
    c.settings(r#"["prod"]"#);
    let flags = [
        "--title",
        "Deploy the app to prod",
        "--command",
        "deploy",
        "--scope",
        "preprod",
        "--target",
        "prod",
    ];
    assert_eq!(
        c.refused(&c.deposit_args("authorize", &flags)),
        "gesture_scope_invalid"
    );
}

#[test]
fn revalidate_reports_a_corrupted_extension_and_settings_never_fatal() {
    let c = ctx("revalidate");
    let id = id_of(&c.authorize("Merge PR #36 of app", &[]).1);
    let store = SqliteStore::open(&c.store, &Options::default()).unwrap();
    let write = |category: &str, id: &str, field: &str, value: &str| {
        let lc = LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: category.into(),
                id: id.into(),
            },
            change: Change::field(field, value.as_bytes()),
            author: Author::System,
        };
        ready(store.apply_local(NOW + 99_999, &[lc])).expect("write");
    };
    write("gesture", &id, "form", "bogus");
    write("settings", "pilot", "critical_targets", "not json");
    drop(store);
    c.ok(&["module", "disable", "--module", "agents"]);
    let d = c.ok(&["module", "enable", "--module", "agents"]);
    let ids: Vec<_> = d["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["problem"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["gesture_record_invalid", "settings_invalid"]);
}

#[test]
fn the_caller_session_is_stored_and_shown_as_who_waits() {
    let c = ctx("session");
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        "gh x",
        "--object",
        "other:x",
    ];
    let (code, _) = c.with(
        &c.deposit_args("authorize", &flags),
        &[("ARBITRE_SESSION", "s1")],
    );
    assert_eq!(code, 0);
    let g = &c.gestures()[0];
    assert_eq!(
        (g["waiting"].as_str(), g["depositor"].as_str()),
        (Some("s1"), Some("unverified depositor"))
    );
}
