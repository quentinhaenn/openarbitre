//! ST-42 T-7: a launched session is bound to the project of its repository, attests from its own
//! copy and is told about the memory (matrix rows 31 and 36 through a session, 44 to 49, 53, 54).
mod support;

use std::path::Path;

use arbitre_agents::session::MEMORY_LINE;
use arbitre_core::{Author, SimClock, ready};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::{Attest, Project};
use serde_json::Value as Json;
use support::memory::*;
use support::*;

fn proven(id: &str, token: &str) -> Vec<(String, String)> {
    vec![
        ("ARBITRE_SESSION".into(), id.into()),
        ("ARBITRE_SESSION_TOKEN".into(), token.into()),
    ]
}

fn vars(who: &[(String, String)]) -> Vec<(&str, &str)> {
    who.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn names(d: &Json) -> Vec<&str> {
    d["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect()
}

fn read(f: &Fx, who: &[(String, String)], id: &str) -> Json {
    f.ok(
        &vars(who),
        &f.elsewhere,
        &["memory", "read", "--project", "p", "--id", id],
    )
}

#[test]
fn a_launched_session_is_bound_to_its_project_and_cannot_reach_another() {
    // rows 44, 45, 49
    let f = fx("bind");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let (id, token) = f.launch("c0");
    let me = proven(&id, &token);
    f.assert_on(&[], &f.elsewhere, "pilot side finding", &[]);

    let found = f.ok(
        &vars(&me),
        &f.elsewhere,
        &["memory", "search", "--words", "pilot"],
    );
    assert_eq!(found["results"].as_array().unwrap().len(), 1, "row 44");
    let written = f.ok(
        &vars(&me),
        &f.elsewhere,
        &[
            "memory",
            "assert",
            "--kinds",
            "finding",
            "--statement",
            "mine",
        ],
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let d = read(&f, &[], &written);
    assert_eq!(
        (
            d["attestations"][0]["author"].as_str(),
            d["attestations"][0]["verified"].as_bool()
        ),
        (Some(id.as_str()), Some(true))
    );

    let (code, d) = f.mem(
        &vars(&me),
        &f.elsewhere,
        &["memory", "search", "--project", "q", "--words", "x"],
    );
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "memory_scope_forbidden")
    );
    let named = ["memory", "search", "--project", "p", "--words", "mine"];
    assert_eq!(
        f.ok(&vars(&me), &f.elsewhere, &named)["results"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let mine = f.ok(&vars(&me), &f.elsewhere, &["memory", "project", "list"]);
    assert_eq!(names(&mine), ["p"], "row 49");
    let all = f.ok(&[], &f.elsewhere, &["memory", "project", "list"]);
    assert_eq!(names(&all), ["p", "q"]);
}

#[test]
fn a_session_attests_from_its_own_copy_and_reads_it_there() {
    // rows 31 (own copy side), 48, 53, 54
    let f = fx("copy");
    let (id, token) = f.launch("c0");
    let me = proven(&id, &token);
    let copy = f.copy_of(&id);
    std::fs::write(copy.join("a.txt"), "session two").unwrap();
    sh(&copy, &["commit", "-q", "-am", "session two"]);

    let k = f.ok(
        &vars(&me),
        &f.elsewhere,
        &[
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "slow",
            "--concerns",
            &f.file(),
        ],
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let a = &read(&f, &[], &k)["attestations"][0];
    assert_eq!(
        a["revision"].as_str(),
        Some(sh(&copy, &["rev-parse", "HEAD"]).as_str()),
        "the copy's head, the tool server runs elsewhere"
    );
    assert_ne!(
        a["revision"].as_str(),
        Some(sh(&f.c.copy, &["rev-parse", "HEAD"]).as_str())
    );
    let blob = sh(&copy, &["rev-parse", "HEAD:a.txt"]);
    assert_eq!(
        a["fingerprints"][0]["fingerprint"].as_str(),
        Some(blob.as_str())
    );

    assert_eq!(
        read(&f, &me, &k)["freshness"],
        "up_to_date",
        "the author reads its copy"
    );
    let sibling = read(&f, &[], &k);
    assert_eq!(
        (
            sibling["freshness"].as_str(),
            sibling["freshness_reason"].as_str()
        ),
        (Some("to_recheck"), Some("different")),
        "a sibling reads the default branch"
    );

    // row 54: the copy is cleaned, the assertion goes through without evidence
    sh(
        &f.c.copy,
        &["worktree", "remove", "--force", &copy.display().to_string()],
    );
    let late = f.assert_on(&vars(&me), &f.elsewhere, "late", &[f.file()]);
    let a = &read(&f, &[], &late)["attestations"][0];
    assert!(
        a.get("revision").is_none() && a.get("fingerprints").is_none(),
        "{a}"
    );

    // row 53: the same repository written another way is the same project
    let dotted = format!(
        "{}/../{}",
        f.c.copy(),
        f.c.copy.file_name().unwrap().to_str().unwrap()
    );
    let (_, id2, token2) = f.launch_on("c1", &dotted, &[]);
    let got = f.ok(
        &vars(&proven(&id2, &token2)),
        &f.elsewhere,
        &["memory", "search", "--words", "slow"],
    );
    assert_eq!(got["results"].as_array().unwrap().len(), 1);
}

#[test]
fn a_session_reads_its_repository_at_its_copy_and_the_others_at_the_default_branch() {
    // row 36
    let f = fx("multi");
    let b = f.repo("repo-b");
    let repos = vec![f.c.copy(), b.clone()];
    f.declare("p", &[&repos[0], &repos[1]]);
    let (id, token) = f.launch("c0");
    let copy = f.copy_of(&id);
    std::fs::write(copy.join("a.txt"), "session two").unwrap();
    sh(&copy, &["commit", "-q", "-am", "session two"]);
    let print_a = sh(&copy, &["rev-parse", "HEAD:a.txt"]);
    let print_b = sh(Path::new(&b), &["rev-parse", "HEAD:b.txt"]);
    std::fs::write(Path::new(&b).join("b.txt"), "b dirty").unwrap();

    let project = Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: repos.clone(),
    };
    let la = Locator::parse(&format!("{}:a.txt", repos[0]), &repos).unwrap();
    let lb = Locator::parse(&format!("{b}:b.txt"), &repos).unwrap();
    let attest = Attest {
        author: "s-x".into(),
        verified: false,
        tool: None,
        revision: None,
        fingerprints: Some([(la.text(), Some(print_a)), (lb.text(), Some(print_b))].into()),
    };
    let req = AssertReq {
        kinds: vec!["finding".into()],
        statement: "spans two repositories".into(),
        concerns: vec![la, lb],
        links: vec![],
        attest,
    };
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = Ctx::new(&clock, Author::CliUser, "two-repos");
    let k = ready(ops::assert(&f.store(), &ctx, &project, &req)).unwrap();

    let me = proven(&id, &token);
    assert_eq!(read(&f, &me, &k)["freshness"], "up_to_date");
    let sibling = read(&f, &[], &k);
    assert_eq!(sibling["freshness"], "to_recheck");
}

#[test]
fn a_session_on_a_repository_of_no_project_launches_with_the_vocabulary_only_and_is_told_once() {
    // rows 46, 47 (line present with the capability), launch result
    let f = fx("noproject");
    let lonely = f.repo("lonely");
    let (d, id, token) = f.launch_on("c1", &lonely, &["--prompt", "do the thing"]);
    assert_eq!(d["memory"], "tools");
    let log = std::fs::read_to_string(f.dir.join("args.log")).unwrap();
    assert!(
        log.contains("do the thing") && log.contains(MEMORY_LINE),
        "{log}"
    );
    f.launch("c0");
    let log = std::fs::read_to_string(f.dir.join("args.log")).unwrap();
    assert_eq!(log.matches(MEMORY_LINE).count(), 1, "no prompt, no line");

    let me = proven(&id, &token);
    let (code, e) = f.mem(
        &vars(&me),
        &f.elsewhere,
        &["memory", "search", "--project", "p", "--words", "x"],
    );
    assert_eq!((code, failure(&e).2.as_str()), (1, "memory_no_project"));
    let (code, e) = f.mem(
        &vars(&me),
        &f.elsewhere,
        &["memory", "search", "--words", "x"],
    );
    assert_eq!((code, failure(&e).2.as_str()), (1, "memory_no_project"));
    let v = f.ok(&vars(&me), &f.elsewhere, &["memory", "vocabulary"]);
    assert_eq!(v["vocabulary_version"], 1);
}

/// Project `q` (own repository) holds a note and an edge; `p` is the session's project.
fn two_projects(tag: &str) -> (Fx, Vec<(String, String)>, String, String, String) {
    let f = fx(tag);
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let (id, token) = f.launch("c0");
    let on_q = |s: &str, extra: &[&str]| {
        let mut a = vec!["memory", "assert", "--project", "q", "--kinds", "finding"];
        a.extend(["--statement", s]);
        a.extend(extra);
        f.ok(&[], &f.elsewhere, &a)["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let note = on_q("note of q", &[]);
    let linked = on_q("linked", &["--links", &format!("depends_on:{note}")]);
    let edge = read_q(&f, &linked)["edges"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    (f, proven(&id, &token), note, linked, edge)
}

fn read_q(f: &Fx, id: &str) -> Json {
    f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "q", "--id", id],
    )
}

fn refused_as_absent(f: &Fx, me: &[(String, String)], verb: &str, id: &str) {
    let (code, d) = f.mem(&vars(me), &f.elsewhere, &["memory", verb, "--id", id]);
    let (_, _, code_id) = failure(&d);
    assert_eq!((code, code_id.as_str()), (1, "memory_not_found"), "{d}");
}

#[test]
fn a_session_cannot_withdraw_a_note_of_another_project() {
    let (f, me, note, ..) = two_projects("w-foreign");
    refused_as_absent(&f, &me, "withdraw", &note);
    assert_eq!(read_q(&f, &note)["withdrawn"], false, "state unchanged");
}

#[test]
fn a_session_cannot_restore_a_note_of_another_project() {
    let (f, me, note, ..) = two_projects("r-foreign");
    f.ok(&[], &f.elsewhere, &["memory", "withdraw", "--id", &note]);
    refused_as_absent(&f, &me, "restore", &note);
    assert_eq!(read_q(&f, &note)["withdrawn"], true, "state unchanged");
}

#[test]
fn a_session_cannot_withdraw_an_edge_of_another_project() {
    let (f, me, _, linked, edge) = two_projects("e-foreign");
    refused_as_absent(&f, &me, "withdraw-edge", &edge);
    assert_eq!(
        read_q(&f, &linked)["edges"][0]["retired"],
        false,
        "state unchanged"
    );
}

#[test]
fn a_session_still_withdraws_restores_and_retires_in_its_own_project() {
    let f = fx("own");
    let (id, token) = f.launch("c0");
    let me = proven(&id, &token);
    let a = f.assert_on(&[], &f.elsewhere, "target", &[]);
    let b = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "src",
            "--links",
            &format!("depends_on:{a}"),
        ],
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let edge = read(&f, &[], &b)["edges"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let run = |verb: &str, id: &str| f.ok(&vars(&me), &f.elsewhere, &["memory", verb, "--id", id]);
    assert_eq!(run("withdraw", &a)["withdrawn"], true);
    assert_eq!(run("restore", &a)["withdrawn"], false);
    assert_eq!(run("withdraw-edge", &edge)["retired"], true);
}
