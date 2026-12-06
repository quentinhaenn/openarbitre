//! ST-42 T-8: the memory from end to end through the real binary, a real repository, launched
//! sessions from a fake `claude`, the pilot in process as the interface (rows 1, 4, 17, 20, 24, 29,
//! 32, 38, 44, 62).
mod support;

use std::process::Stdio;

use arbitre_core::{Author, SimClock, read_items, ready};
use arbitre_memory::answer::{self, Adjust};
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::{Attest, Project, QKind, Question};
use arbitre_memory::tbox::Entry;
use support::memory::*;
use support::*;

type Who = Vec<(String, String)>;

fn launched(f: &Fx, n: usize) -> Vec<Who> {
    (0..n)
        .map(|i| {
            let (id, token) = f.launch(&format!("c{i}"));
            vec![
                ("ARBITRE_SESSION".to_string(), id),
                ("ARBITRE_SESSION_TOKEN".to_string(), token),
            ]
        })
        .collect()
}

fn vars(who: &Who) -> Vec<(&str, &str)> {
    who.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn say(f: &Fx, who: &Who, kind: &str, statement: &str, extra: &[&str]) -> String {
    let mut a = vec![
        "memory",
        "assert",
        "--project",
        "p",
        "--kinds",
        kind,
        "--statement",
        statement,
    ];
    a.extend(extra);
    let id = f.ok(&vars(who), &f.elsewhere, &a)["id"].clone();
    id.as_str().unwrap().to_string()
}

fn pilot(clock: &SimClock) -> Ctx<'_> {
    Ctx::new(clock, Author::UiUser, "pilot")
}

fn open(f: &Fx, kind: QKind) -> Vec<Question> {
    let all = ready(answer::questions(&f.store())).unwrap();
    all.into_iter()
        .filter(|q| q.kind == kind && q.is_open())
        .collect()
}

/// Title of the active grouped item, if any.
fn group(f: &Fx) -> Option<String> {
    let (items, _) = ready(read_items(&f.store())).unwrap();
    items
        .into_iter()
        .find(|i| i.id.starts_with("mg-") && i.stored == arbitre_core::StoredStatus::Active)
        .map(|i| i.title)
}

fn read(f: &Fx, id: &str) -> serde_json::Value {
    f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "p", "--id", id],
    )
}

#[test]
fn the_whole_memory_flow_from_a_promotion_to_an_alert_marked_seen() {
    let f = fx("e2e");
    let clock = SimClock::new(1_900_000_000_000);
    let store = f.store();
    let s = launched(&f, 3);

    // row 1, 4: three launched sessions use `debt`, the pilot accepts
    for (i, who) in s.iter().enumerate() {
        say(&f, who, "debt", &format!("debt {i}"), &[]);
    }
    let promo = open(&f, QKind::Promotion);
    assert_eq!(promo.len(), 1);
    assert_eq!(group(&f).as_deref(), Some("Knowledge to arbitrate (1)"));
    ready(answer::answer(
        &store,
        &pilot(&clock),
        &promo[0].id,
        "accept",
        &Adjust::default(),
    ))
    .unwrap();
    let v = f.ok(&[], &f.elsewhere, &["memory", "vocabulary"]);
    assert_eq!(v["vocabulary_version"], 2);
    assert_eq!(group(&f), None);

    // rows 17, 24: opposite versions, the pilot keeps one
    let first = say(&f, &s[0], "finding", "the limit is 1.2", &[]);
    let link = format!("contradicts:{first}");
    let second = say(
        &f,
        &s[1],
        "finding",
        "the limit is 1.4",
        &["--links", &link],
    );
    assert_eq!(read(&f, &first)["contradicted"], "yes");
    let q = open(&f, QKind::Contradiction).remove(0);
    let kept = q.pair.clone().unwrap().a;
    ready(answer::answer(
        &store,
        &pilot(&clock),
        &q.id,
        "keep_first",
        &Adjust::default(),
    ))
    .unwrap();
    let gone = [&first, &second]
        .into_iter()
        .filter(|id| read(&f, id)["withdrawn"] == true)
        .count();
    assert_eq!(gone, 1, "the other side is withdrawn");
    assert_eq!(read(&f, &kept)["withdrawn"], false);
    assert_eq!(read(&f, &kept)["contradicted"], "no");
    assert_eq!(group(&f), None);

    // rows 29, 32: a file changes, a sibling reads `to_recheck` and confirms
    let k = say(
        &f,
        &s[0],
        "finding",
        "login is slow",
        &["--concerns", &f.file()],
    );
    assert_eq!(f.fresh(&k).0, "up_to_date");
    f.commit("two");
    assert_eq!(f.fresh(&k).0, "to_recheck");
    f.ok(
        &[],
        &f.c.copy,
        &["memory", "confirm", "--project", "p", "--id", &k],
    );
    assert_eq!(f.fresh(&k).0, "up_to_date");

    // rows 38, 62: a session corrects what the pilot attested; the alert counts, then is seen
    let project = Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec![f.c.copy()],
    };
    let attest = Attest {
        author: "user".into(),
        verified: true,
        tool: None,
        revision: None,
        fingerprints: None,
    };
    let req = AssertReq {
        kinds: vec!["convention".into()],
        statement: "tabs".into(),
        concerns: vec![],
        links: vec![],
        attest,
    };
    let rule = ready(ops::assert(&store, &pilot(&clock), &project, &req)).unwrap();
    assert_eq!(group(&f), None);
    f.ok(
        &vars(&s[1]),
        &f.elsewhere,
        &["memory", "correct", "--id", &rule, "--statement", "spaces"],
    );
    let old = read(&f, &rule);
    assert_eq!(old["alert"], "user_knowledge_corrected");
    assert_eq!(old["alert_seen"], false);
    assert_eq!(group(&f).as_deref(), Some("Knowledge to arbitrate (1)"));
    ready(ops::seen(&store, &pilot(&clock), &rule)).unwrap();
    assert_eq!(group(&f), None);
    assert_eq!(read(&f, &rule)["alert_seen"], true);

    // the open questions are the derived contradictions
    let x = say(&f, &s[0], "finding", "zed holds", &[]);
    let link = format!("contradicts:{x}");
    let y = say(&f, &s[1], "finding", "zed fails", &["--links", &link]);
    let open = open(&f, QKind::Contradiction);
    assert_eq!(open.len(), 1);
    let found = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "zed",
            "--states",
            "contradicted",
        ],
    );
    let mut marked: Vec<(String, String)> = found["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["question"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    marked.sort();
    let mut want = vec![(x, open[0].id.clone()), (y, open[0].id.clone())];
    want.sort();
    assert_eq!(marked, want);
    assert_eq!(group(&f).as_deref(), Some("Knowledge to arbitrate (1)"));
}

#[test]
fn two_real_processes_writing_the_opposite_class_leave_one_question_after_reconcile() {
    // row 20
    let f = fx("race");
    let clock = SimClock::new(1_900_000_000_000);
    let store = f.store();
    ready(answer::set_entry(
        &store,
        &pilot(&clock),
        Entry::class("deprecated"),
    ))
    .unwrap();
    let mut maintained = Entry::class("maintained");
    maintained.disjoint_with = vec!["deprecated".into()];
    ready(answer::set_entry(&store, &pilot(&clock), maintained)).unwrap();
    let s = launched(&f, 2);

    let rounds = 6;
    for round in 0..rounds {
        let locator = format!("{}:src/d{round}", f.c.copy());
        let mut children = Vec::new();
        for (who, class) in s.iter().zip(["deprecated", "maintained"]) {
            let args = [
                "memory",
                "classify",
                "--project",
                "p",
                "--locator",
                &locator,
                "--class",
                class,
            ];
            let mut c = f.c.cmd(&args, &vars(who));
            c.current_dir(&f.elsewhere)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            children.push(c.spawn().unwrap());
        }
        for c in children {
            let out = c.wait_with_output().unwrap();
            assert!(
                out.status.success(),
                "{} {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
    f.ok(
        &[],
        &f.elsewhere,
        &["memory", "reconcile", "--project", "p"],
    );
    let mut pairs: Vec<_> = open(&f, QKind::Contradiction)
        .into_iter()
        .map(|q| q.pair.unwrap())
        .collect();
    assert_eq!(
        pairs.len(),
        rounds,
        "one question per individual, none twice"
    );
    pairs.sort_by(|a, b| (&a.a, &a.b).cmp(&(&b.a, &b.b)));
    pairs.dedup();
    assert_eq!(pairs.len(), rounds);
    f.ok(
        &[],
        &f.elsewhere,
        &["memory", "reconcile", "--project", "p"],
    );
    assert_eq!(
        open(&f, QKind::Contradiction).len(),
        rounds,
        "reconcile is idempotent"
    );
    assert_eq!(
        group(&f),
        Some(format!("Knowledge to arbitrate ({rounds})"))
    );
}
