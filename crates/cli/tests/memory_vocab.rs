//! ST-42 T-6: vocabulary edits, questions, answers, confirm, correct, reconcile through the real
//! binary. Sessions run as processes; the pilot's acts run in process as `UiUser`, the way the
//! interface does (matrix rows 1, 4, 7, 12 to 16, 32, 33, 37, 40, 42; A-2).
mod support;

use arbitre_core::{Author, Change, LocalChange, RecordId, SimClock, Store, ready};
use arbitre_memory::answer::{self, Adjust};
use arbitre_memory::ops::Ctx;
use arbitre_memory::record::{QKind, Question};
use arbitre_memory::tbox::Entry;
use serde_json::json;
use support::memory::*;
use support::surfaces::mcp::Client;
use support::*;

type Who = Vec<(&'static str, String)>;

/// Launched sessions, one per chantier.
fn sessions(f: &Fx, n: usize) -> Vec<Who> {
    (0..n)
        .map(|i| {
            let (id, token) = f.launch(&format!("c{i}"));
            vec![("ARBITRE_SESSION", id), ("ARBITRE_SESSION_TOKEN", token)]
        })
        .collect()
}

fn vars(who: &Who) -> Vec<(&str, &str)> {
    who.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

fn say(f: &Fx, who: &Who, kinds: &[&str], statement: &str, extra: &[&str]) -> String {
    let mut a = vec![
        "memory",
        "assert",
        "--project",
        "p",
        "--statement",
        statement,
    ];
    for k in kinds {
        a.extend(["--kinds", k]);
    }
    a.extend(extra);
    f.ok(&vars(who), &f.elsewhere, &a)["id"]
        .as_str()
        .unwrap()
        .into()
}

/// The pilot's context: the interface writes as `UiUser`.
fn pilot(clock: &SimClock) -> Ctx<'_> {
    Ctx::new(clock, Author::UiUser, "pilot")
}

fn open(f: &Fx) -> Vec<Question> {
    let all = ready(answer::questions(&f.store())).unwrap();
    all.into_iter().filter(Question::is_open).collect()
}

#[test]
fn the_pilot_actions_are_absent_from_help_and_tools_and_refused_by_the_cli() {
    // rows 16, INV-ST42-9
    let f = fx("pilot-only");
    let help = |path: &[&str]| {
        let args = [path, &["--help"]].concat();
        run(&mut on(&f.c.store, &[], &args)).stdout
    };
    let commands = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("  "))
            .filter_map(|l| l.split_whitespace().next())
            .map(String::from)
            .collect()
    };
    let memory = commands(&help(&["memory"]));
    for hidden in ["answer", "question", "seen"] {
        assert!(!memory.iter().any(|c| c == hidden), "{memory:?}");
    }
    for shown in ["confirm", "correct", "reconcile", "vocabulary"] {
        assert!(memory.iter().any(|c| c == shown), "{shown} in {memory:?}");
    }
    let (code, d) = f.mem(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "answer",
            "--question",
            "mq-x",
            "--option",
            "accept",
        ],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"));
    let args = ["memory", "vocabulary", "set", "--name", "x"];
    let (code, d) = f.mem(&[], &f.elsewhere, &args);
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"));
    let (code, d) = f.mem(&[], &f.elsewhere, &["memory", "seen", "--id", "k-x"]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"), "row 65");
    let mut c = Client::spawn(&mut on(&f.c.store, &[], &["mcp"]));
    c.handshake();
    let tools = c.tools();
    for t in [
        "answer",
        "question_list",
        "question_show",
        "vocabulary_set",
        "vocabulary_remove",
        "seen",
    ] {
        assert!(
            !tools.contains(&format!("arbitre_memory_{t}")),
            "{t} in {tools:?}"
        );
    }
    for t in ["confirm", "correct", "reconcile", "vocabulary"] {
        assert!(
            tools.contains(&format!("arbitre_memory_{t}")),
            "{t} missing"
        );
    }
    let r = c.call(
        "arbitre_memory_answer",
        json!({"question": "mq-x", "option": "accept"}),
    );
    assert_eq!(r["structuredContent"]["error"]["id"], "pilot_only");
}

#[test]
fn a_promotion_comes_from_three_launched_sessions_and_the_pilots_answer_changes_the_vocabulary() {
    // rows 1, 4, 11, 15; A-3
    let f = fx("promotion");
    let s = sessions(&f, 3);
    for (i, who) in s.iter().enumerate() {
        say(&f, who, &["debt"], &format!("owed {i}"), &[]);
    }
    let q = open(&f);
    assert_eq!(q.len(), 1);
    assert_eq!((q[0].kind, q[0].key.as_str()), (QKind::Promotion, "debt"));
    let g = f.c.ok(&["item", "show", "--id", "mg-1"]);
    assert_eq!(
        (g["title"].as_str(), g["status"].as_str()),
        (Some("Knowledge to arbitrate (1)"), Some("active"))
    );
    let clock = SimClock::new(1_900_000_000_000);
    let store = f.store();
    ready(answer::answer(
        &store,
        &pilot(&clock),
        &q[0].id,
        "accept",
        &Adjust::default(),
    ))
    .unwrap();
    let v = f.ok(&[], &f.elsewhere, &["memory", "vocabulary"]);
    assert_eq!(
        (v["vocabulary_version"].clone(), v["stored"].clone()),
        (json!(2), json!(["debt"]))
    );
    let old = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "vocabulary", "--at-version", "1"],
    );
    assert_eq!(
        (old["vocabulary_version"].clone(), old["stored"].clone()),
        (json!(1), json!([]))
    );
    assert_eq!(f.c.ok(&["item", "show", "--id", "mg-1"])["status"], "done");
}

#[test]
fn question_examples_belong_to_the_asked_environment_only() {
    // row 7
    let f = fx("examples");
    let s = sessions(&f, 3);
    for (i, who) in s.iter().enumerate() {
        say(&f, who, &["debt"], &format!("owed {i}"), &[]);
    }
    let q = open(&f).remove(0);
    let store = f.store();
    let personal = ready(answer::examples(&store, &q, "personal")).unwrap();
    assert!(
        personal.is_empty(),
        "p is an employer project: the definition only"
    );
    let employer = ready(answer::examples(&store, &q, "employer")).unwrap();
    assert_eq!(
        (employer[0].0.project.as_str(), employer[0].1.len()),
        ("p", 3)
    );
}

#[test]
fn removing_an_entry_lifts_its_questions_by_the_pilot_and_refuses_the_name() {
    // rows 12, 13
    let f = fx("remove");
    let s = sessions(&f, 1);
    let (a, b) = (
        say(&f, &s[0], &["finding"], "1.2", &[]),
        say(&f, &s[0], &["finding"], "1.4", &[]),
    );
    let links = [
        "--links",
        &format!("depends_on:{a}"),
        "--links",
        &format!("depends_on:{b}"),
    ];
    say(&f, &s[0], &["decision"], "app", &links);
    let clock = SimClock::new(1_900_000_000_000);
    let store = f.store();
    let rel = Entry::relation("depends_on", &[], &[], true);
    ready(answer::set_entry(&store, &pilot(&clock), rel)).unwrap();
    assert_eq!(open(&f).len(), 1, "the constraint met existing data");
    ready(answer::remove_entry(&store, &pilot(&clock), "depends_on")).unwrap();
    assert!(open(&f).is_empty());
    let all = ready(answer::questions(&store)).unwrap();
    assert_eq!(
        (all[0].state.as_str(), all[0].by.as_str()),
        ("lifted", "user")
    );
    let v = f.ok(&[], &f.elsewhere, &["memory", "vocabulary"]);
    assert_eq!(v["refused"], json!(["depends_on"]));
    let e = ready(answer::remove_entry(&store, &pilot(&clock), "concerns")).unwrap_err();
    assert!(format!("{e:?}").contains("memory_entry_frozen"));
}

#[test]
fn confirm_and_correct_work_from_a_copy_and_refuse_from_nowhere() {
    // rows 32, 33, 37, 40, 42
    let f = fx("confirm");
    let s = sessions(&f, 2);
    let copy = f.c.copy.clone();
    let k = say(
        &f,
        &s[0],
        &["finding"],
        "login is slow",
        &["--concerns", &f.file()],
    );
    // row 40: an unlaunched caller outside any repository is in no copy
    let (code, d) = f.mem(
        &[],
        &f.elsewhere,
        &["memory", "confirm", "--project", "p", "--id", &k],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "memory_no_copy"));
    // the file changes, the sibling confirms what it sees (row 32)
    f.commit("two");
    assert_eq!(f.fresh(&k).0, "to_recheck");
    let own = |who: &Who| f.copy_of(&who[0].1);
    sh(&own(&s[1]), &["merge", "-q", "main"]);
    f.ok(
        &vars(&s[1]),
        &copy,
        &["memory", "confirm", "--project", "p", "--id", &k],
    );
    assert_eq!(f.fresh(&k).0, "up_to_date");
    let read = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "p", "--id", &k],
    );
    assert_eq!(read["confirmed"], true, "two launched authors");
    assert_eq!(read["attestations"].as_array().unwrap().len(), 2);
    // row 37: a correction replaces it in one batch
    let args = [
        "memory",
        "correct",
        "--project",
        "p",
        "--id",
        &k,
        "--statement",
        "login takes 2 s",
    ];
    let c = f.ok(&vars(&s[1]), &copy, &args);
    let new = c["id"].as_str().unwrap().to_string();
    assert_eq!(c["replaces"], k.as_str());
    let old = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "p", "--id", &k],
    );
    assert_eq!(
        old["trace"].as_array().unwrap().last().unwrap()["action"],
        "withdrawn"
    );
    let fresh = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "p", "--id", &new],
    );
    let derived = |e: &serde_json::Value| e["name"] == "derived_from" && e["to"] == k.as_str();
    assert!(fresh["edges"].as_array().unwrap().iter().any(derived));
    assert_eq!(fresh["freshness"], "up_to_date");
    // row 42: confirming a withdrawn knowledge
    let (code, d) = f.mem(
        &vars(&s[1]),
        &copy,
        &["memory", "confirm", "--project", "p", "--id", &k],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "memory_withdrawn"));
    // row 33: the file is gone from the confirmer's copy (a session confirms from its own)
    sh(&copy, &["rm", "-q", "a.txt"]);
    sh(&copy, &["commit", "-q", "-m", "gone"]);
    sh(&own(&s[0]), &["merge", "-q", "main"]);
    let (code, d) = f.mem(
        &vars(&s[0]),
        &copy,
        &["memory", "confirm", "--project", "p", "--id", &new],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "memory_path_absent"));
    assert_eq!(
        f.fresh(&new),
        ("to_recheck".to_string(), Some("gone".to_string()))
    );
}

#[test]
fn the_readers_refuse_on_minimal_input_and_reconcile_is_idempotent() {
    // conformance of the new readers
    let f = fx("minimal");
    for args in [
        vec!["memory", "confirm", "--id", "x"],
        vec!["memory", "correct", "--id", "x", "--statement", "y"],
        vec!["memory", "reconcile"],
    ] {
        let (code, d) = f.mem(&[], &f.elsewhere, &args);
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "memory_scope_required"),
            "{args:?}"
        );
    }
    let before = snapshot(&f.c.store).0.len();
    assert_eq!(
        f.ok(
            &[],
            &f.elsewhere,
            &["memory", "reconcile", "--project", "p"]
        )["reconcile"],
        "done"
    );
    assert_eq!(
        snapshot(&f.c.store).0.len(),
        before,
        "nothing to repair, nothing written"
    );
}

#[test]
fn the_threshold_is_the_setting_memory_n_promo() {
    // A-2: `arbitre.memory-n-promo` (a setting name has no underscore, `is_segment`)
    let f = fx("n-promo");
    let s = sessions(&f, 2);
    for (i, who) in s.iter().enumerate() {
        say(&f, who, &["debt"], &format!("owed {i}"), &[]);
    }
    assert!(open(&f).is_empty(), "two authors, N = 3");
    let setting = LocalChange {
        record: RecordId {
            module: "arbitre".into(),
            category: "settings".into(),
            id: "pilot".into(),
        },
        change: Change::field("arbitre.memory-n-promo", b"2"),
        author: Author::UiUser,
    };
    ready(f.store().apply_local(1_900_000_000_000, &[setting])).unwrap();
    f.ok(
        &[],
        &f.elsewhere,
        &["memory", "reconcile", "--project", "p"],
    );
    assert_eq!(open(&f).len(), 1, "N = 2");
}
#[test]
fn a_contradiction_names_which_statement_keep_first_keeps() {
    let f = fx("sides");
    let s = sessions(&f, 2);
    let one = say(&f, &s[0], &["finding"], "the limit is 1.2", &[]);
    let link = format!("contradicts:{one}");
    let two = say(
        &f,
        &s[1],
        &["finding"],
        "the limit is 1.4",
        &["--links", &link],
    );
    let q = open(&f).remove(0);
    let store = f.store();
    let got = ready(answer::sides(&store, &q, "employer")).unwrap();
    let (a, b) = if one <= two {
        ("the limit is 1.2", "the limit is 1.4")
    } else {
        ("the limit is 1.4", "the limit is 1.2")
    };
    assert_eq!(got.len(), 1);
    assert_eq!(
        (
            got[0].0.project.as_str(),
            got[0].1.clone(),
            got[0].2.clone()
        ),
        ("p", vec![a.to_string()], vec![b.to_string()])
    );
    assert!(
        ready(answer::sides(&store, &q, "personal"))
            .unwrap()
            .is_empty()
    );
}
