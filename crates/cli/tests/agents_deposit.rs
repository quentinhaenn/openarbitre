//! ST-33 T-5: gesture deposit through the real binary on a real temporary git repository
//! (specs RG-ST33-1.x, 3.x, 4.x, 5.x, 6.x; PROP-ST33-1 to 3).
mod support;

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use support::agents::*;
use support::*;

#[test]
fn nominal_authorize_is_listed_unverified() {
    let c = ctx_bare("nominal");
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
    let c = ctx_bare("refusal");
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
                || m == "anvil" && cat == "module-state"),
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
    assert_eq!(c.rows("anvil", "item"), 1);
}

#[test]
fn repeated_refusal_refreshes_one_record() {
    let c = ctx_bare("refresh");
    c.authorize("PR #33", &[]);
    c.authorize("PR #33", &[]);
    assert_eq!(c.rows("agents", "refusal"), 1);
}

#[test]
fn same_deposit_twice_writes_nothing() {
    let c = ctx_bare("twice");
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
        &[("ANVIL_SESSION", "resumed-session")],
    );
    assert_eq!(resumed.1["result"], "already deposited");
    assert_eq!(c.writes(), before);
}

#[test]
fn two_simultaneous_identical_deposits_leave_one_item() {
    let c = ctx_bare("race");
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
    assert_eq!(c.rows("anvil", "item"), 1);
    assert_eq!(c.rows("agents", "gesture"), 1);
}

#[test]
fn redeposit_after_close_makes_generations() {
    let c = ctx_bare("generations");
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
    assert_eq!(c.rows("anvil", "item"), 3);
}

#[test]
fn unblocks_creates_edges_and_replay_adds_missing_ones() {
    let c = ctx_bare("unblocks");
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
    assert_eq!(c.rows("anvil", "item"), 3);
}

#[test]
fn unknown_unblocks_target_and_loops_refuse_and_write_no_item() {
    let c = ctx_bare("edges");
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
    assert_eq!(c.rows("anvil", "item"), 0);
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
    assert_eq!(c.rows("anvil", "item"), 2);
}

#[test]
fn copy_checks() {
    let c = ctx_bare("copy");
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
    let c = ctx_bare("relative");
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
    let c = ctx_bare("nogit");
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
    let c = ctx_bare("usage");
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
    let c = ctx_bare("address");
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
    let c = ctx_bare("agent");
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
    let c = ctx_bare("decide");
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
    let c = ctx_bare("scope");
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
fn unreadable_critical_targets_make_every_deposit_critical() {
    let c = ctx_bare("badtargets");
    c.settings("not json");
    let flags = [
        "--title",
        "Merge PR #36 of app",
        "--command",
        "gh x",
        "--scope",
        "preprod",
    ];
    assert_eq!(
        c.refused(&c.deposit_args("authorize", &flags)),
        "gesture_scope_invalid"
    );
    let (code, _) = c.authorize("Merge PR #36 of app", &[]);
    assert_eq!(code, 0, "production scope is still accepted");
}

#[test]
fn revalidate_reports_a_corrupted_extension_and_settings_never_fatal() {
    let c = ctx_bare("revalidate");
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
    let c = ctx_bare("session");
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
        &[("ANVIL_SESSION", "s1")],
    );
    assert_eq!(code, 0);
    let g = &c.gestures()[0];
    assert_eq!(
        (g["waiting"].as_str(), g["depositor"].as_str()),
        (Some("s1"), Some("unverified depositor"))
    );
}
