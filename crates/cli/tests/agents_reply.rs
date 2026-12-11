//! ST-44 T-3 to T-5: what a session reads and closes, the redeposit, and the pilot actions
//! refused on the CLI, through the real binary on a real git repository (matrix US-1 row 23,
//! US-2, US-3; PROP-ST44-1, 3, 4).
mod support;

use arbitre_core::{
    Actor, Author, Change, ItemOp, LocalChange, RecordId, SimClock, Store, StoredStatus,
    apply_items, ready,
};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::*;

const S1: &[(&str, &str)] = &[("ARBITRE_SESSION", "s1")];

impl Ctx {
    fn deposit_as(&self, title: &str, session: Option<&str>) -> String {
        let flags = ["--title", title, "--command", title, "--object", "other:x"];
        let args = self.deposit_args("authorize", &flags);
        let vars: Vec<(&str, &str)> = session
            .map(|s| ("ARBITRE_SESSION", s))
            .into_iter()
            .collect();
        let (code, d) = self.with(&args, &vars);
        assert_eq!(code, 0, "{d}");
        id_of(&d)
    }

    fn reply(&self, id: &str, vars: &[(&str, &str)]) -> (i32, Json) {
        let copy = self.copy();
        self.with(
            &[
                "agents",
                "reply",
                "--gesture",
                id,
                "--tool",
                "claude",
                "--copy",
                &copy,
            ],
            vars,
        )
    }

    fn state(&self, id: &str) -> Json {
        let (code, d) = self.reply(id, S1);
        assert_eq!(code, 0, "{d}");
        d
    }

    fn store_handle(&self) -> SqliteStore {
        SqliteStore::open(&self.store, &Options::default()).unwrap()
    }

    fn put(&self, id: &str, field: &str, value: &str) {
        let lc = LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "gesture".into(),
                id: id.into(),
            },
            change: Change::field(field, value.as_bytes()),
            author: Author::System,
        };
        self.tick.set(self.tick.get() + 100);
        ready(
            self.store_handle()
                .apply_local(NOW + 50_000 + self.tick.get(), &[lc]),
        )
        .expect("put");
    }

    fn field(&self, id: &str, field: &str) -> String {
        let r = RecordId {
            module: "agents".into(),
            category: "gesture".into(),
            id: id.into(),
        };
        let st = ready(self.store_handle().state(&r)).unwrap().unwrap();
        st.text(field).unwrap_or_default()
    }

    /// An item op by the pilot (what the interface does).
    fn pilot(&self, op: ItemOp) {
        let clock = SimClock::new(NOW + 90_000 + self.tick.get());
        self.tick.set(self.tick.get() + 100);
        let (store, ops) = (self.store_handle(), [op]);
        let r = apply_items(
            &store,
            &clock,
            Author::CliUser,
            Actor::Pilot,
            vec![],
            &ops,
            &[],
        );
        ready(r).expect("pilot op");
    }

    fn authorize_as_pilot(&self, id: &str) {
        let fp = self.field(id, "fingerprint");
        let a = serde_json::json!({"at": 1, "fingerprint": fp}).to_string();
        self.put(id, "authorized", &a);
    }

    fn head(&self) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.copy)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn commit(&self, name: &str) {
        std::fs::write(self.copy.join(name), name).unwrap();
        git(&self.copy, &["add", name]);
        git(&self.copy, &["commit", "-q", "-m", name]);
    }
}

fn unknown_bytes(r: &Run) -> (i32, String, String) {
    (r.code, r.stdout.clone(), r.stderr.clone())
}

#[test]
fn every_state_through_the_reading() {
    let c = ctx("states");
    let id = c.deposit_as("merge one", Some("s1"));
    let d = c.state(&id);
    assert_eq!(
        (
            d["state"].as_str(),
            d["blocked"].as_str(),
            d["to"].as_str(),
            d["depositor"].as_str()
        ),
        (
            Some("waiting"),
            Some("no"),
            Some("pilot"),
            Some("unverified")
        )
    );
    assert_eq!(
        d["next"],
        "the pilot has not answered; continue other work or end your turn"
    );
    // authorized, then the session commits: stale with the sentence for that reason
    c.authorize_as_pilot(&id);
    let d = c.state(&id);
    assert_eq!(
        (d["state"].as_str(), d["authorization"]["at"].as_i64()),
        (Some("authorized"), Some(1))
    );
    c.commit("b.txt");
    let d = c.state(&id);
    assert_eq!(
        (d["state"].as_str(), d["stale"]["reason"].as_str()),
        (Some("stale"), Some("head_moved"))
    );
    assert_eq!(d["stale"]["seen_head"], c.head());
    assert!(
        d["next"]
            .as_str()
            .unwrap()
            .starts_with("deposit it again from your current head")
    );
    // tracked file modified
    git(&c.copy, &["reset", "-q", "--hard", "HEAD~1"]);
    std::fs::write(c.copy.join("a.txt"), "dirty").unwrap();
    let d = c.state(&id);
    assert_eq!(d["stale"]["reason"], "tracked_modified");
    assert!(d["next"].as_str().unwrap().starts_with("commit or revert"));
    git(&c.copy, &["checkout", "-q", "a.txt"]);
    // git unreachable: the stored state with a warning, never a silent authorized
    let empty = tmp("states-nopath");
    let copy = c.copy();
    let args = [
        "agents",
        "reply",
        "--gesture",
        &id,
        "--tool",
        "claude",
        "--copy",
        &copy,
    ];
    let (code, d) = c.with(
        &args,
        &[("ARBITRE_SESSION", "s1"), ("PATH", empty.to_str().unwrap())],
    );
    assert_eq!((code, d["state"].as_str()), (0, Some("authorized")));
    assert!(
        d["warnings"][0]
            .as_str()
            .unwrap()
            .starts_with("copy not checked")
    );
    // outcome contract of ST-37
    c.put(
        &id,
        "last_outcome",
        r#"{"at":3,"copy_changed":true,"result":"failure"}"#,
    );
    let d = c.state(&id);
    assert_eq!(
        (
            d["outcome"]["result"].as_str(),
            d["outcome"]["copy_changed"].as_bool()
        ),
        (Some("failure"), Some(true))
    );
    c.put(&id, "last_outcome", "garbage");
    let d = c.state(&id);
    assert_eq!(
        (d.get("outcome"), d["warnings"][0].as_str()),
        (None, Some("last_outcome unreadable"))
    );
    c.put(&id, "last_outcome", "");
    // stale marker, executing, sent back, done
    c.put(
        &id,
        "stale",
        r#"{"at":1,"reason":"copy_missing","seen_head":""}"#,
    );
    assert!(
        c.state(&id)["next"]
            .as_str()
            .unwrap()
            .starts_with("the working copy is missing")
    );
    c.put(&id, "stale", "");
    c.put(&id, "executing", r#"{"started":7}"#);
    let d = c.state(&id);
    assert_eq!(
        (d["state"].as_str(), d["started_at"].as_i64()),
        (Some("executing"), Some(7))
    );
    c.put(&id, "executing", "");
    c.put(&id, "sent_back", r#"{"at":1,"note":"fix the test first"}"#);
    c.pilot(ItemOp::SetRecipient {
        id: id.clone(),
        to: arbitre_core::Recipient::Agent,
    });
    let d = c.state(&id);
    assert_eq!(
        (d["state"].as_str(), d["sent_back"]["note"].as_str()),
        (Some("sent_back"), Some("fix the test first"))
    );
    c.close(&id);
    assert_eq!(c.state(&id)["state"], "done");
    c.pilot(ItemOp::SetStatus {
        id: id.clone(),
        to: StoredStatus::Deleted,
    });
    assert_eq!(c.state(&id)["state"], "withdrawn");
}

#[test]
fn a_decision_reads_answered_with_its_label() {
    let c = ctx("answered");
    let args = c.deposit_args(
        "decide",
        &[
            "--title",
            "Pick the target",
            "--question",
            "Which target?",
            "--option",
            "a=staging",
            "--option",
            "b=production",
        ],
    );
    let (code, d) = c.with(&args, S1);
    assert_eq!(code, 0, "{d}");
    let id = id_of(&d);
    c.pilot(ItemOp::Choose {
        id: id.clone(),
        option: "b".into(),
    });
    let d = c.state(&id);
    assert_eq!(
        (
            d["state"].as_str(),
            d["answer"]["option"].as_str(),
            d["answer"]["label"].as_str(),
            d["next"].as_str()
        ),
        (
            Some("answered"),
            Some("b"),
            Some("production"),
            Some("continue with option b")
        )
    );
}

#[test]
fn three_sessions_read_only_their_own_and_a_stranger_looks_like_an_unknown_id() {
    let c = ctx("sessions");
    let (a, b, n) = (
        c.deposit_as("one", Some("s1")),
        c.deposit_as("two", Some("s2")),
        c.deposit_as("three", None),
    );
    let listed = |vars: &[(&str, &str)]| {
        let copy = c.copy();
        let (code, d) = c.with(
            &["agents", "reply", "--tool", "claude", "--copy", &copy],
            vars,
        );
        assert_eq!(code, 0, "{d}");
        d["gestures"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["id"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(S1), [a.as_str()]);
    assert_eq!(listed(&[("ARBITRE_SESSION", "s2")]), [b.as_str()]);
    assert_eq!(listed(&[]), [n.as_str()]);
    let copy = c.copy();
    let ask = |id: &str, vars: &[(&str, &str)], tool: &str, copy: &str| {
        let args = [
            "agents",
            "reply",
            "--gesture",
            id,
            "--tool",
            tool,
            "--copy",
            copy,
            "--json",
        ];
        let mut cmd = on(&c.store, &[], &args);
        cmd.env_remove("ARBITRE_SESSION").envs(vars.iter().copied());
        run(&mut cmd)
    };
    let nope = ask("g-0000000000000000", S1, "claude", &copy);
    assert_eq!(nope.code, 1);
    assert_eq!(failure(&doc(&nope)).2, "gesture_unknown");
    for (id, vars) in [(&b, S1), (&n, S1), (&a, &[][..])] {
        assert_eq!(
            unknown_bytes(&ask(id, vars, "claude", &copy)),
            unknown_bytes(&nope),
            "{id}"
        );
    }
    // same tool, another copy; and no session id at deposit with a reader that declares none
    assert_eq!(ask(&a, S1, "claude", "/elsewhere").code, 1);
    assert_eq!(ask(&n, &[], "claude", &copy).code, 0);
    // a missing identity is a usage error
    let r = run(&mut on(
        &c.store,
        &[],
        &["agents", "reply", "--tool", "claude", "--json"],
    ));
    assert_eq!(r.code, 2);
}

#[test]
fn reading_writes_nothing_and_lists_nothing_for_a_stranger() {
    let c = ctx("readonly");
    let id = c.deposit_as("merge one", Some("s1"));
    c.authorize_as_pilot(&id);
    let before = c.writes();
    for _ in 0..50 {
        c.state(&id);
    }
    assert_eq!(c.writes(), before);
    let copy = c.copy();
    let (code, d) = c.with(
        &["agents", "reply", "--tool", "claude", "--copy", &copy],
        &[("ARBITRE_SESSION", "s9")],
    );
    assert_eq!(
        (
            code,
            d["gestures"].as_array().map(Vec::len),
            d["message"].as_str()
        ),
        (0, Some(0), Some("no gesture for this identity"))
    );
    // text and json carry the same state word
    let args = [
        "agents",
        "reply",
        "--gesture",
        &id,
        "--tool",
        "claude",
        "--copy",
        &copy,
    ];
    let mut text = on(&c.store, &[], &args);
    text.env("ARBITRE_SESSION", "s1");
    let r = run(&mut text);
    assert!(r.stdout.contains("state: authorized\n"), "{}", r.stdout);
    assert!(
        r.stdout
            .contains("next: go given; run it with agents gesture run --gesture <id>\n")
    );
}

#[test]
fn list_rows_gain_only_two_yes_no_columns() {
    let c = ctx("columns");
    let id = c.deposit_as("merge one", Some("s1"));
    let row = || c.gestures()[0].clone();
    assert_eq!(
        (row()["authorization"].as_str(), row()["stale"].as_str()),
        (Some("no"), Some("no"))
    );
    c.authorize_as_pilot(&id);
    c.put(
        &id,
        "stale",
        r#"{"at":1,"reason":"head_moved","seen_head":"x"}"#,
    );
    let r = row();
    assert_eq!(
        (r["authorization"].as_str(), r["stale"].as_str()),
        (Some("yes"), Some("yes"))
    );
    assert!(r.get("reason").is_none() && r.get("note").is_none());
}

#[test]
fn a_session_resolves_or_withdraws_through_the_binary() {
    let c = ctx("resolve");
    let id = c.deposit_as("merge one", Some("s1"));
    let copy = c.copy();
    let resolve = |vars: &[(&str, &str)], extra: &[&str]| {
        let mut args = vec![
            "agents",
            "gesture",
            "resolve",
            "--gesture",
            &id,
            "--tool",
            "claude",
            "--copy",
            &copy,
        ];
        args.extend(extra);
        c.with(&args, vars)
    };
    let (code, d) = resolve(S1, &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_not_sent_back"));
    c.pilot(ItemOp::SetRecipient {
        id: id.clone(),
        to: arbitre_core::Recipient::Agent,
    });
    let (code, d) = resolve(&[("ARBITRE_SESSION", "s2")], &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_unknown"));
    let (code, d) = resolve(S1, &[]);
    assert_eq!((code, d["result"].as_str()), (0, Some("resolved")));
    assert_eq!(c.state(&id)["state"], "done");
    assert_eq!(resolve(S1, &[]).1["result"], "already");
    let w = c.deposit_as("merge two", Some("s1"));
    let args = [
        "agents",
        "gesture",
        "resolve",
        "--gesture",
        &w,
        "--tool",
        "claude",
        "--copy",
        &copy,
        "--as",
        "withdrawn",
    ];
    let (code, d) = c.with(&args, S1);
    assert_eq!((code, d["result"].as_str()), (0, Some("withdrawn")));
    assert_eq!(c.state(&w)["state"], "withdrawn");
}

#[test]
fn the_pilot_actions_are_hidden_and_refused_on_the_command_line() {
    let c = ctx("pilot-only");
    let id = c.deposit_as("merge one", Some("s1"));
    let before = c.writes();
    let calls: [&[&str]; 5] = [
        &[
            "agents",
            "gesture",
            "grant",
            "--id",
            &id,
            "--fingerprint",
            "x",
        ],
        &["agents", "gesture", "revoke", "--id", &id],
        &["agents", "gesture", "send-back", "--id", &id],
        &["agents", "gesture", "done", "--id", &id],
        &["agents", "settings", "set", "--critical-targets", "prod"],
    ];
    for args in calls {
        let (code, d) = c.go(args);
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "pilot_only"),
            "{args:?}"
        );
    }
    assert_eq!(c.writes(), before);
    for level in [
        &["agents", "--help"][..],
        &["agents", "gesture", "--help"][..],
    ] {
        let r = run(&mut on(&c.store, &[], level));
        for word in ["grant", "revoke", "send-back", "done", "settings"] {
            assert!(
                !r.stdout.contains(word),
                "{level:?} shows {word}: {}",
                r.stdout
            );
        }
        assert!(
            r.stdout.contains("resolve") || level.len() == 2,
            "{}",
            r.stdout
        );
    }
}

#[test]
fn a_deposit_from_a_new_head_refreezes_the_gesture_and_drops_the_go() {
    let c = ctx("redeposit");
    let flags = [
        "--title",
        "Merge PR 33",
        "--command",
        "gh pr merge 33",
        "--object",
        "other:x",
    ];
    let args = c.deposit_args("authorize", &flags);
    let dep = || {
        let (code, d) = c.with(&args, S1);
        assert_eq!(code, 0, "{d}");
        d
    };
    let id = id_of(&dep());
    let fp = c.field(&id, "fingerprint");
    c.authorize_as_pilot(&id);
    // same head: nothing rewritten
    let before = c.writes();
    assert_eq!(dep()["result"], "already deposited");
    assert_eq!(c.writes(), before);
    // dirty copy at a new head: refused, extension unchanged
    c.commit("b.txt");
    std::fs::write(c.copy.join("a.txt"), "dirty").unwrap();
    assert_eq!(c.refused(&args), "gesture_copy_invalid");
    assert_eq!(c.field(&id, "fingerprint"), fp);
    git(&c.copy, &["checkout", "-q", "a.txt"]);
    // executing: refused
    c.put(&id, "executing", r#"{"started":1}"#);
    assert_eq!(c.refused(&args), "gesture_executing");
    c.put(&id, "executing", "");
    assert_eq!(c.state(&id)["state"], "stale");
    let d = dep();
    assert_eq!(
        (d["result"].as_str(), id_of(&d)),
        (Some("redeposited"), id.clone())
    );
    assert_eq!(c.field(&id, "revision"), c.head());
    assert_ne!(c.field(&id, "fingerprint"), fp);
    assert_eq!(c.field(&id, "authorized"), "");
    assert_eq!(c.state(&id)["state"], "waiting");
    assert_eq!(c.rows("arbitre", "item"), 1);
    // a go on the new fingerprint is accepted by the reading
    c.authorize_as_pilot(&id);
    assert_eq!(c.state(&id)["state"], "authorized");
}

#[test]
fn show_says_critical_when_the_critical_targets_are_unreadable() {
    let c = ctx("showbad");
    let id = c.deposit_as("merge one", Some("s1"));
    c.settings("not json");
    let d = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(d["critical"], true);
}

#[test]
fn show_names_the_repository_the_depositor_declared() {
    // ST-148: the gate derives the environment of a go's re-read from it.
    let c = ctx("show-repo");
    let id = c.deposit_as("merge one", Some("s1"));
    let d = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(d["repo"], "app");
}

#[test]
fn show_returns_the_card_of_one_gesture_and_writes_nothing() {
    let c = ctx("show");
    let id = c.deposit_as("merge one", Some("s1"));
    let before = snapshot(&c.store);
    let d = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(snapshot(&c.store), before);
    assert_eq!(d["id"], id.as_str());
    assert_eq!(d["form"], "authorize");
    assert_eq!(d["title"], "merge one");
    assert_eq!(d["command"], "merge one");
    assert_eq!(d["recipient"], "pilot");
    assert_eq!(d["status"], "active");
    assert_eq!(d["state"], "waiting");
    assert_eq!(d["playable"], true);
    assert_eq!(d["blockers"], serde_json::json!([]));
    assert_eq!(d["verified"], false);
    assert_eq!(d["critical"], false);
    assert_eq!(d["session"], "s1");
    assert_eq!(d["copy"], c.copy().as_str());
    assert_eq!(d["directory"], ".");
    assert_eq!(
        d["objects"],
        serde_json::json!([{"kind": "other", "locator": "x"}])
    );
    assert_eq!(d["revision"], c.head().as_str());
    assert_eq!(d["fingerprint"], c.field(&id, "fingerprint").as_str());
    let first_modified = d["modified_at"].as_i64().unwrap();
    assert!(first_modified > 0);
    assert_eq!(
        (d["authorization"].as_str(), d["stale"].as_str()),
        (Some("no"), Some("no"))
    );

    // Grant and stale do not move modified_at.
    c.authorize_as_pilot(&id);
    c.put(
        &id,
        "stale",
        r#"{"at":1,"reason":"head_moved","seen_head":"x"}"#,
    );
    let d = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(
        (d["authorization"].as_str(), d["stale"].as_str()),
        (Some("yes"), Some("yes"))
    );
    assert_eq!(d["state"], "stale");
    assert_eq!(d["authorized_at"], 1);
    assert_eq!(d["stale_reason"], "head_moved");
    assert!(
        d["stale_instruction"]
            .as_str()
            .unwrap()
            .contains("deposit it again")
    );
    assert_eq!(d["modified_at"], first_modified);

    // Redeposit with a new commit moves modified_at.
    c.commit("next.txt");
    let flags = [
        "--title",
        "merge one",
        "--command",
        "merge one",
        "--object",
        "other:x",
    ];
    let args = c.deposit_args("authorize", &flags);
    let (code, r) = c.with(&args, S1);
    assert_eq!(code, 0, "{r}");
    assert_eq!(r["result"], "redeposited");
    let d2 = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert!(d2["modified_at"].as_i64().unwrap() > first_modified);
    assert_eq!(d2["state"], "waiting");

    // Critical target + object version + blocker.
    c.settings(r#"["prod-eu"]"#);
    let b_args = c.deposit_args(
        "authorize",
        &[
            "--title",
            "deploy prod",
            "--command",
            "deploy.sh",
            "--target",
            "prod-eu",
            "--object",
            "code_review:acme/app#7@42",
            "--unblocks",
            &id,
        ],
    );
    let (code, bd) = c.with(&b_args, S1);
    assert_eq!(code, 0, "{bd}");
    let bid = id_of(&bd);
    let b_show = c.ok(&["agents", "gesture", "show", "--id", &bid]);
    assert_eq!(b_show["critical"], true);
    assert_eq!(
        b_show["objects"],
        serde_json::json!([{"kind": "code_review", "locator": "acme/app#7", "seen_version": "42"}])
    );
    let blocked_show = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(blocked_show["playable"], false);
    assert_eq!(blocked_show["blockers"], serde_json::json!([bid.as_str()]));

    // By-hand and decision gestures.
    let (code, bh) = c.deposit(
        "by-hand",
        &[
            "--title",
            "rotate token",
            "--category",
            "secret",
            "--address",
            "https://example.com/tokens",
            "--step",
            "open settings",
            "--step",
            "click rotate",
        ],
    );
    assert_eq!(code, 0, "{bh}");
    let bh_show = c.ok(&["agents", "gesture", "show", "--id", &id_of(&bh)]);
    assert_eq!(bh_show["form"], "by_hand");
    assert_eq!(bh_show["address"], "https://example.com/tokens");
    assert_eq!(
        bh_show["steps"],
        serde_json::json!(["open settings", "click rotate"])
    );

    let (code, dec) = c.deposit(
        "decide",
        &[
            "--title",
            "pick region",
            "--question",
            "Which region?",
            "--option",
            "a=EU",
            "--option",
            "b=US",
        ],
    );
    assert_eq!(code, 0, "{dec}");
    let dec_id = id_of(&dec);
    let dec_show = c.ok(&["agents", "gesture", "show", "--id", &dec_id]);
    assert_eq!(dec_show["form"], "decision");
    assert_eq!(dec_show["question"], "Which region?");
    assert_eq!(
        dec_show["options"],
        serde_json::json!([{"key": "a", "label": "EU"}, {"key": "b", "label": "US"}])
    );
    c.pilot(ItemOp::Choose {
        id: dec_id.clone(),
        option: "a".into(),
    });
    let answered = c.ok(&["agents", "gesture", "show", "--id", &dec_id]);
    assert_eq!(answered["state"], "answered");
    assert_eq!(
        answered["answer"],
        serde_json::json!({"option": "a", "label": "EU"})
    );

    assert_eq!(
        c.refused(&["agents", "gesture", "show", "--id", "g-nope"]),
        "gesture_unknown"
    );
}
