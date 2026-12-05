//! ST-33 T-6: reports and framing batches through the real binary (RG-ST33-2.1 to 2.3;
//! PROP-ST33-4).
mod support;

use std::path::PathBuf;

use serde_json::Value as Json;
use support::*;

struct Ctx {
    store: PathBuf,
}

fn ctx(tag: &str) -> Ctx {
    let c = Ctx {
        store: tmp(tag).join("arbitre.db"),
    };
    assert_eq!(c.go(&["module", "enable", "--module", "agents"], &[]).0, 0);
    c
}

impl Ctx {
    fn go(&self, args: &[&str], vars: &[(&str, &str)]) -> (i32, Json) {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        c.env("ARBITRE_TEST_NOW", "1768485900000");
        c.env_remove("ARBITRE_SESSION");
        c.envs(vars.iter().copied());
        let r = run(&mut c);
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    fn report(&self, flags: &[&str], vars: &[(&str, &str)]) -> (i32, Json) {
        self.go(
            &[&["agents", "report", "--chantier", "c1"][..], flags].concat(),
            vars,
        )
    }

    fn items(&self) -> Vec<Json> {
        let d = self.go(&["item", "list"], &[]).1;
        d["items"].as_array().unwrap().clone()
    }

    fn writes(&self) -> usize {
        snapshot(&self.store).0.len()
    }
}

fn counts(d: &Json) -> (i64, i64) {
    (d["new"].as_i64().unwrap(), d["known"].as_i64().unwrap())
}

#[test]
fn nothing_remaining_adds_nothing() {
    let c = ctx("empty");
    let before = c.writes();
    let (code, d) = c.report(&[], &[]);
    assert_eq!(
        (code, d["reported"].as_str()),
        (0, Some("reported 0 new, 0 already known"))
    );
    let (code, d) = c.report(&["--done", "k1=Fixed", "--done", "Other"], &[]);
    assert_eq!((code, counts(&d)), (0, (0, 0)));
    assert_eq!(c.writes(), before);
}

#[test]
fn remaining_goes_to_agents_blocking_to_the_pilot() {
    let c = ctx("recipients");
    let (_, d) = c.report(
        &[
            "--point",
            "Fix the X",
            "--point",
            "k2=Write Y",
            "--blocking",
            "Need the key",
        ],
        &[],
    );
    assert_eq!(counts(&d), (3, 0));
    let items = c.items();
    let to = |title: &str| items.iter().find(|i| i["title"] == title).unwrap()["recipient"].clone();
    assert_eq!(
        (to("Fix the X"), to("Write Y"), to("Need the key")),
        ("agent".into(), "agent".into(), "pilot".into())
    );
    assert!(
        items
            .iter()
            .all(|i| i["type"] == "gesture" && i["creator"] == "agents")
    );
}

#[test]
fn replay_in_another_session_and_variants_add_nothing() {
    let c = ctx("replay");
    let first = c
        .report(
            &["--point", "Fix  the X", "--point", "k2=Write Y"],
            &[("ARBITRE_SESSION", "s1")],
        )
        .1;
    assert_eq!(counts(&first), (2, 0));
    let before = c.writes();
    let again = c
        .report(
            &["--point", "fix the x", "--point", "k2=Other words"],
            &[("ARBITRE_SESSION", "s2")],
        )
        .1;
    assert_eq!(counts(&again), (0, 2));
    assert_eq!(c.writes(), before);
    assert_eq!(c.items().len(), 2);
}

#[test]
fn same_point_in_two_chantiers_is_two_items_and_a_point_both_ways_goes_to_the_pilot() {
    let c = ctx("scope");
    c.report(&["--point", "Fix the X"], &[]);
    c.go(
        &[
            "agents",
            "report",
            "--chantier",
            "c2",
            "--point",
            "Fix the X",
        ],
        &[],
    );
    assert_eq!(c.items().len(), 2);
    let d = c
        .go(
            &[
                "agents",
                "report",
                "--chantier",
                "c3",
                "--point",
                "Same",
                "--blocking",
                "same",
            ],
            &[],
        )
        .1;
    assert_eq!(counts(&d), (1, 1));
    let items = c.items();
    assert_eq!(
        items.iter().find(|i| i["title"] == "same").unwrap()["recipient"],
        "pilot"
    );
}

#[test]
fn framing_questions_become_one_parent_and_children() {
    let c = ctx("framing");
    let flags = [
        "--phase",
        "end",
        "--framing-question",
        "Q1?|a=x|b=y",
        "--framing-question",
        "Q2?|a=x|b=y",
        "--framing-question",
        "Q3?|a=x|b=y",
        "--framing-question",
        "Q4?|a=x|b=y",
    ];
    let (code, d) = c.report(&flags, &[]);
    assert_eq!((code, counts(&d)), (0, (5, 0)));
    let items = c.items();
    let parent = items
        .iter()
        .find(|i| i["title"] == "Framing questions: c1 end")
        .unwrap();
    assert_eq!(
        (parent["type"].as_str(), parent["recipient"].as_str()),
        (Some("pending_decision"), Some("pilot"))
    );
    let children: Vec<_> = items
        .iter()
        .filter(|i| i["parent"] == parent["id"])
        .collect();
    assert_eq!(children.len(), 4);
    assert!(children.iter().all(|i| i["type"] == "pending_decision"));
    let before = c.writes();
    assert_eq!(counts(&c.report(&flags, &[]).1), (0, 5));
    assert_eq!(c.writes(), before);
}

#[test]
fn one_invalid_question_refuses_the_whole_report() {
    let c = ctx("atomic");
    let before = c.writes();
    let flags = [
        "--point",
        "Fix the X",
        "--phase",
        "end",
        "--framing-question",
        "Q1?|a=x|b=y",
        "--framing-question",
        "Q2?|a=x",
    ];
    let (code, d) = c.report(&flags, &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_form_invalid"));
    assert_eq!(c.writes(), before);
    let (code, d) = c.report(&["--framing-question", "Q1?|a=x|b=y"], &[]);
    assert_eq!(
        (code, failure(&d).2.as_str(), d["data"]["field"].as_str()),
        (1, "gesture_form_invalid", Some("phase"))
    );
    let (code, d) = c.report(&["--point", ""], &[]);
    assert_eq!((code, d["data"]["field"].as_str()), (1, Some("point")));
    assert_eq!(c.writes(), before);
    assert_eq!(c.go(&["agents", "report", "--chantier", ""], &[]).0, 2);
}

#[test]
fn a_point_closed_since_is_not_recreated() {
    let c = ctx("closed");
    c.report(&["--point", "Fix the X"], &[]);
    let id = c.items()[0]["id"].as_str().unwrap().to_string();
    let s =
        arbitre_sqlite::SqliteStore::open(&c.store, &arbitre_sqlite::Options::default()).unwrap();
    let ops = [arbitre_core::ItemOp::SetStatus {
        id,
        to: arbitre_core::StoredStatus::Done,
    }];
    let clock = arbitre_core::SimClock::new(1_768_485_999_000);
    let r = arbitre_core::apply_items(
        &s,
        &clock,
        arbitre_core::Author::CliUser,
        arbitre_core::Actor::Pilot,
        vec![],
        &ops,
        &[],
    );
    arbitre_core::ready(r).unwrap();
    drop(s);
    assert_eq!(counts(&c.report(&["--point", "Fix the X"], &[]).1), (0, 1));
    assert_eq!(c.items().len(), 1);
}

#[test]
fn two_processes_reporting_in_opposite_orders_converge() {
    let c = ctx("race");
    let run = |flags: &[&str]| {
        let args = [
            &["agents", "report", "--chantier", "c1"][..],
            flags,
            &["--json"],
        ]
        .concat();
        on(&c.store, &[], &args)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    };
    let (a, b) = (
        run(&["--point", "one", "--point", "two", "--point", "three"]),
        run(&["--point", "three", "--point", "two", "--point", "one"]),
    );
    for k in [a, b] {
        let out = k.wait_with_output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
    assert_eq!(c.items().len(), 3);
}
