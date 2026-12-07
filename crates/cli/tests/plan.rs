//! ST-05 acceptance: `arbitre plan` through the binary (UX-1 to UX-7; specs RG-ST05-G.1).
mod support;

use std::path::PathBuf;

use serde_json::Value as Json;
use support::*;

/// 2026-01-15 23:30 UTC: already the 16th in Tokyo.
const NOW: u64 = 1_768_519_800_000;

struct Ctx {
    store: PathBuf,
    tick: std::cell::Cell<u64>,
    tz: &'static str,
}

fn ctx(tag: &str, tz: &'static str) -> Ctx {
    let c = Ctx {
        store: tmp(tag).join("arbitre.db"),
        tick: 0.into(),
        tz,
    };
    assert_eq!(
        c.run(&["module", "enable", "--module", "plan"], true).code,
        0
    );
    c
}

impl Ctx {
    fn run(&self, args: &[&str], json: bool) -> Run {
        let args = if json {
            [args, &["--json"]].concat()
        } else {
            args.to_vec()
        };
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string())
            .env("TZ", self.tz);
        run(&mut c)
    }

    fn ok(&self, args: &[&str]) -> Json {
        let r = self.run(args, true);
        assert_eq!(r.code, 0, "{args:?}: {}", r.stdout);
        success(&doc(&r))
    }

    /// `(exit code, error id)` of a failing call.
    fn fails(&self, args: &[&str]) -> (i32, String) {
        let r = self.run(args, true);
        (r.code, failure(&doc(&r)).2)
    }

    fn add(&self, extra: &[&str]) -> Json {
        self.ok(&[&["plan", "add", "--title", "send the quote"], extra].concat())
    }
}

#[test]
fn add_gesture_shows_proposed_duration_and_normal_priority() {
    // UX-1
    let c = ctx("plan-add", "UTC");
    let v = c.add(&["--type", "gesture"]);
    assert_eq!(v["creator"], "plan");
    assert_eq!(v["duration"], 30);
    assert_eq!(v["duration_origin"], "proposed");
    assert_eq!(v["priority"], "normal");
    assert!(v.get("urgent").is_none() && v.get("due").is_none() && v.get("overdue").is_none());
}

#[test]
fn human_list_prints_creator_first_and_leaves_empty_keys_out() {
    // UX-3, UX-4
    let c = ctx("plan-human", "UTC");
    c.add(&[
        "--type",
        "commitment",
        "--due",
        "2026-01-10",
        "--urgent",
        "yes",
    ]);
    c.add(&["--type", "gesture", "--minutes", "90", "--priority", "high"]);
    let r = c.run(&["plan", "list"], false);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let lines: Vec<&str> = r.stdout.lines().collect();
    let firsts: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("items.creator"))
        .collect();
    assert_eq!(firsts, ["items.creator: plan", "items.creator: plan"]);
    assert_eq!(lines[0], "items.creator: plan");
    assert!(lines.contains(&"items.overdue: true"));
    assert!(lines.contains(&"items.urgent: true"));
    assert!(lines.contains(&"items.duration_origin: you"));
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("items.due:")).count(),
        1
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with("items.overdue"))
            .count(),
        1
    );
}

#[test]
fn empty_lists_say_what_to_do_next() {
    // UX-5
    let c = ctx("plan-empty", "UTC");
    let v = c.ok(&["plan", "list"]);
    assert_eq!(v["items"], serde_json::json!([]));
    assert_eq!(v["note"], "no active items; add one with arbitre plan add");
    let r = c.run(&["plan", "list", "--status", "done"], false);
    assert_eq!(r.stdout.trim(), "note: nothing done yet");
}

#[test]
fn refusals_name_the_fix_and_usage_errors_exit_2() {
    // UX-2, UX-6; matrices US-1 rows 3-5, US-2 rows 5-6, 8, US-4 row 10, US-7 row 9
    let c = ctx("plan-errors", "UTC");
    let r = c.run(
        &["plan", "add", "--title", "t", "--type", "commitment"],
        false,
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("add --due YYYY-MM-DD"), "{}", r.stderr);
    assert_eq!(
        c.fails(&["plan", "add", "--title", " ", "--type", "gesture"]),
        (1, "empty_title".into())
    );
    for m in ["0", "-30", "2401"] {
        let r = c.run(
            &[
                "plan",
                "add",
                "--title",
                "t",
                "--type",
                "gesture",
                "--minutes",
                m,
            ],
            true,
        );
        assert_eq!(r.code, 2, "{m}");
    }
    c.ok(&[
        "plan",
        "add",
        "--title",
        "t",
        "--type",
        "gesture",
        "--minutes",
        "2400",
    ]);
    assert_eq!(c.run(&["plan", "show", "--id", "abc"], true).code, 2);
    let id = c.add(&["--type", "gesture"])["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        c.fails(&["plan", "edit", "--id", &id]),
        (1, "nothing_to_change".into())
    );
    assert_eq!(
        c.fails(&["plan", "show", "--id", "zzzz"]),
        (1, "not_found".into())
    );
}

#[test]
fn done_reopen_delete_by_unique_prefix() {
    // US-5, US-6, UX-2
    let c = ctx("plan-flow", "UTC");
    let id = c.add(&["--type", "gesture"])["id"]
        .as_str()
        .unwrap()
        .to_string();
    let p = &id[..4];
    assert_eq!(c.ok(&["plan", "done", "--id", p])["status"], "done");
    assert_eq!(c.ok(&["plan", "list"])["items"], serde_json::json!([]));
    assert_eq!(
        c.ok(&["plan", "list", "--status", "done"])["items"][0]["id"],
        id.as_str()
    );
    assert_eq!(c.ok(&["plan", "reopen", "--id", p])["status"], "active");
    c.ok(&["plan", "delete", "--id", p]);
    assert_eq!(
        c.fails(&["plan", "show", "--id", p]),
        (1, "not_found".into())
    );
    assert_eq!(
        c.fails(&["plan", "reopen", "--id", p]),
        (1, "not_found".into())
    );
}

#[test]
fn overdue_follows_the_time_zone() {
    // INV-ST05-9: 2026-01-15 23:30 UTC is the 16th in Tokyo.
    for (tz, overdue) in [("UTC", false), ("Asia/Tokyo", true)] {
        let c = ctx("plan-tz", tz);
        let v = c.add(&["--type", "commitment", "--due", "2026-01-15"]);
        assert_eq!(v.get("overdue").is_some(), overdue, "{tz}");
    }
}

#[test]
fn plan_off_exits_4_and_writes_nothing() {
    let c = ctx("plan-off", "UTC");
    c.ok(&["module", "disable", "--module", "plan"]);
    let before = snapshot(&c.store);
    assert_eq!(c.run(&["plan", "list"], true).code, 4);
    assert_eq!(snapshot(&c.store), before);
}

// ST-06: the stack, the score, the weights.

fn titled(c: &Ctx, title: &str, extra: &[&str]) -> String {
    let v = c.ok(&[
        &["plan", "add", "--type", "gesture", "--title", title],
        extra,
    ]
    .concat());
    v["id"].as_str().unwrap().to_string()
}

#[test]
fn list_move_and_refusals_through_the_binary() {
    // UX-4, UX-7, J4, J7
    let c = ctx("plan-stack", "UTC");
    let ids: Vec<String> = ["a", "b", "c"].iter().map(|t| titled(&c, t, &[])).collect();
    let l = c.ok(&["plan", "list"]);
    let seen: Vec<(&str, i64, &str)> = l["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["title"].as_str().unwrap(),
                i["position"].as_i64().unwrap(),
                i["planned"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("a", 1, "not planned"),
            ("b", 2, "not planned"),
            ("c", 3, "not planned")
        ]
    );
    let m = c.ok(&["plan", "move", "--id", &ids[2][..4], "--to", "1"]);
    assert_eq!(
        (m["title"].as_str(), m["position"].as_i64()),
        (Some("c"), Some(1))
    );
    for to in ["0", "4"] {
        let r = c.run(&["plan", "move", "--id", &ids[0], "--to", to], false);
        assert_eq!(r.code, 1, "{to}");
        assert!(r.stderr.contains("(1 to 3)"), "{}", r.stderr);
    }
    let human = c.run(&["plan", "list"], false).stdout;
    assert!(human.lines().any(|l| l == "items.position: 1"), "{human}");
}

#[test]
fn breakdown_is_the_same_in_human_and_json_and_weights_are_validated() {
    // INV-ST06-6, UX-5, UX-11, matrix US-2 rows 8, 9, 16
    let c = ctx("plan-score", "UTC");
    let id = titled(&c, "a", &[]);
    let j = c.ok(&["plan", "show", "--id", &id]);
    assert_eq!(j["score"], 24);
    assert_eq!(j["breakdown"]["fits"]["value"], "capacity unknown");
    let h = c.run(&["plan", "show", "--id", &id], false).stdout;
    for line in [
        "breakdown.fits.value: capacity unknown",
        "breakdown.priority.contribution: 15",
        "breakdown.priority.value: 0.5",
        "breakdown.short.contribution: 9",
        "score: 24",
        "score_max: 100",
    ] {
        assert!(h.lines().any(|l| l == line), "{line}\n{h}");
    }
    let w = c.ok(&["plan", "weights", "set", "--urgency", "50"]);
    assert_eq!(
        (w["urgency"].as_i64(), w["priority"].as_i64()),
        (Some(50), Some(30))
    );
    for bad in ["101", "-1", "3.5"] {
        let r = c.run(&["plan", "weights", "set", "--urgency", bad], true);
        assert_eq!(r.code, 2, "{bad}");
    }
    assert_eq!(c.ok(&["plan", "weights", "show"])["urgency"], 50);
    assert_eq!(
        c.fails(&["plan", "weights", "set"]),
        (1, "nothing_to_change".into())
    );
}

impl Ctx {
    /// A call carrying a session identity (an assistant), JSON mode.
    fn as_session(&self, args: &[&str]) -> Json {
        let args = [args, &["--json"]].concat();
        let mut c = on(
            &self.store,
            &[("ARBITRE_SESSION".into(), "s1".into())],
            &args,
        );
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string())
            .env("TZ", self.tz);
        let r = run(&mut c);
        assert_eq!(r.code, 0, "{}", r.stdout);
        success(&doc(&r))
    }
}

#[test]
fn now_announces_once_across_invocations_and_not_to_a_session() {
    // UX-1 to UX-3, UX-10, matrix US-5 rows 2, 10, 15
    let c = ctx("plan-now", "UTC");
    let a = titled(&c, "review the contract", &[]);
    titled(&c, "other", &[]);
    let first = c.ok(&["plan", "now"]);
    assert_eq!(first["current"]["id"], a.as_str());
    assert!(first.get("announcement").is_none());
    assert_eq!(
        first["hint"],
        format!(
            "when done: arbitre plan done --id {}; whole stack: arbitre plan list --scores yes",
            &a[..4]
        )
    );
    titled(&c, "fix the build", &["--urgent", "yes"]);
    let seen = c.as_session(&["plan", "now"]);
    assert!(
        seen["announcement"]
            .as_str()
            .unwrap()
            .contains("\"fix the build\" is now first")
    );
    let pilot = c.ok(&["plan", "now"]);
    assert_eq!(
        pilot["announcement"], seen["announcement"],
        "the session did not consume it"
    );
    assert!(
        c.ok(&["plan", "now"]).get("announcement").is_none(),
        "second call is silent"
    );
    let human = c.run(&["plan", "now"], false).stdout;
    assert!(
        human.lines().any(|l| l == "current.title: fix the build"),
        "{human}"
    );
    assert_eq!(
        human
            .lines()
            .filter(|l| l.starts_with("current.id"))
            .count(),
        1
    );
}

/// First-use comfort: `plan` is on in a fresh store, `add` takes a positional title and
/// defaults the type; an explicit disable sticks.
#[test]
fn first_use_needs_no_setup() {
    let store = tmp("plan-first").join("arbitre.db");
    let call = |args: &[&str]| run(&mut on(&store, &[], &[args, &["--json"]].concat()));
    let r = call(&["plan", "add", "Relire la PR"]);
    assert_eq!(r.code, 0, "{}", r.stdout);
    let r = call(&["plan", "list"]);
    let out = success(&doc(&r)).to_string();
    assert!(
        out.contains("Relire la PR") && out.contains("gesture"),
        "{out}"
    );
    assert_eq!(call(&["plan", "add", "--title", "two"]).code, 0);
    assert_eq!(call(&["module", "disable", "--module", "plan"]).code, 0);
    let r = call(&["plan", "add", "x"]);
    assert_eq!(r.code, 4, "{}", r.stdout);
}

/// ST-59: slipped, capacity, proposal and push through the binary; "today" is the 16th in Tokyo.
#[test]
fn slipped_capacity_overflow_and_push_through_the_binary() {
    let c = ctx("plan-day", "Asia/Tokyo");
    let add = |t: &str, m: &str| {
        c.ok(&["plan", "add", "--title", t, "--minutes", m])["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(c.ok(&["plan", "capacity", "show"])["minutes"], 360);
    assert_eq!(
        c.ok(&["plan", "capacity", "set", "--minutes", "60"])["minutes"],
        60
    );
    assert_eq!(
        c.fails(&["plan", "capacity", "set", "--minutes", "0"]).1,
        "capacity_out_of_range",
        "a default of 0 is refused"
    );
    let sat = ["plan", "capacity", "set", "--weekday", "sat", "--minutes"];
    assert_eq!(c.ok(&[&sat[..], &["90"]].concat())["minutes"], 90);
    let shown = c.ok(&["plan", "capacity", "show"]);
    assert_eq!(
        (&shown["sat"], &shown["sun"], &shown["mon"]),
        (&90.into(), &0.into(), &60.into())
    );
    assert_eq!(
        c.fails(&[&sat[..], &["1441"]].concat()).0,
        2,
        "the schema refuses it"
    );
    assert_eq!(
        c.fails(&[
            "plan",
            "capacity",
            "set",
            "--weekday",
            "funday",
            "--minutes",
            "5"
        ])
        .0,
        2,
        "the schema refuses an unknown weekday"
    );
    let (a, b, last) = (add("a", "30"), add("b", "30"), add("c", "20"));
    // planned the 15th = yesterday in Tokyo, though still the 15th in UTC
    let v = c.ok(&["plan", "edit", "--id", &a, "--planned", "2026-01-15"]);
    assert_eq!(
        (&v["planned"], &v["slipped"]),
        (&"2026-01-15".into(), &true.into())
    );
    let d = c.ok(&["plan", "day"]);
    assert_eq!(
        (
            &d["date"],
            &d["load"],
            &d["over"],
            &d["fits"],
            &d["slipped"]
        ),
        (
            &"2026-01-16".into(),
            &80.into(),
            &20.into(),
            &2.into(),
            &1.into()
        )
    );
    let o = c.ok(&["plan", "overflow"]);
    assert_eq!(o["to"], "2026-01-17");
    assert_eq!(o["moves"][0]["id"], last.as_str());
    assert_eq!(
        c.fails(&["plan", "push", "--ids", &b]).1,
        "proposal_changed"
    );
    let p = c.ok(&["plan", "push", "--ids", &last]);
    assert_eq!((&p["moved"], &p["to"]), (&1.into(), &"2026-01-17".into()));
    let l = c.ok(&["plan", "list"]);
    let flags: Vec<_> = l["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["title"].as_str().unwrap(), i.get("later").is_some()))
        .collect();
    assert_eq!(flags, [("a", false), ("b", false), ("c", true)]);
    assert_eq!(c.ok(&["plan", "day"])["over"], 0);
    let r = c.run(&["plan", "overflow"], false);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("note: the day fits"), "{}", r.stdout);
}
