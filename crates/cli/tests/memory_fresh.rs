//! ST-42 T-5: verified identity and freshness through the real binary, real git, launched
//! sessions from a fake `claude` (matrix rows 29 to 31, 34, 35, 38, 39, 41, 43; ST-41 rows 2, 9).
mod support;

use arbitre_core::{Author, SimClock, ready};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx};
use arbitre_memory::record::Attest;
use support::memory::*;
use support::*;

#[test]
fn a_launched_session_is_verified_an_unlaunched_one_is_not_and_a_wrong_token_is_refused() {
    // ST-41 rows 2, 9; ST-42 rows 43, 50
    let f = fx("identity");
    let (id, token) = f.launch("alpha");
    let proven = [
        ("ARBITRE_SESSION", id.as_str()),
        ("ARBITRE_SESSION_TOKEN", token.as_str()),
    ];
    let verified = |who: &[(&str, &str)]| {
        let k = f.assert_on(who, &f.elsewhere, "x", &[]);
        let d = f.ok(
            &[],
            &f.elsewhere,
            &["memory", "read", "--project", "p", "--id", &k],
        );
        let a = d["attestations"][0].clone();
        (
            a["author"].as_str().unwrap().to_string(),
            a["verified"].as_bool().unwrap(),
        )
    };
    assert_eq!(verified(&proven), (id.clone(), true));
    assert_eq!(
        verified(&[("ARBITRE_SESSION", "anon")]),
        ("anon".to_string(), false)
    );
    let wrong = [
        ("ARBITRE_SESSION", id.as_str()),
        ("ARBITRE_SESSION_TOKEN", "not-the-token"),
    ];
    let (code, d) = f.mem(
        &wrong,
        &f.elsewhere,
        &[
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "y",
        ],
    );
    assert_eq!((code, failure(&d).2.as_str()), (1, "identity_mismatch"));
    let none = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "search", "--project", "p", "--words", "y"],
    );
    assert!(
        none["results"].as_array().unwrap().is_empty(),
        "nothing written"
    );
}

#[test]
fn freshness_follows_the_content_not_the_commit() {
    // rows 29, 30, 31 (sibling side), 34
    let f = fx("fresh");
    let me: &[(&str, &str)] = &[("ARBITRE_SESSION", "s-a")];
    let k = f.assert_on(me, &f.c.copy, "login is slow", &[f.file()]);
    assert_eq!(
        f.fresh(&k).0,
        "up_to_date",
        "committed content, as attested"
    );

    // row 31: attested on an uncommitted change, a sibling reading the default branch differs
    std::fs::write(f.c.copy.join("a.txt"), "two").unwrap();
    let wip = f.assert_on(me, &f.c.copy, "wip finding", &[f.file()]);
    assert_eq!(
        f.fresh(&wip),
        ("to_recheck".to_string(), Some("different".to_string()))
    );
    f.commit("two");
    assert_eq!(
        f.fresh(&wip).0,
        "up_to_date",
        "the content reached the default branch"
    );
    assert_eq!(
        f.fresh(&k),
        ("to_recheck".to_string(), Some("different".to_string())),
        "row 29: the file changed after the first attestation"
    );

    // row 30: the revision is gone (squash, branch deleted), the content is not
    sh(&f.c.copy, &["checkout", "-q", "-b", "feat"]);
    f.commit("four");
    let on_branch = f.assert_on(me, &f.c.copy, "branch finding", &[f.file()]);
    sh(&f.c.copy, &["checkout", "-q", "main"]);
    sh(&f.c.copy, &["merge", "--squash", "feat"]);
    sh(&f.c.copy, &["commit", "-q", "-m", "squashed"]);
    sh(&f.c.copy, &["branch", "-D", "feat"]);
    assert_eq!(f.fresh(&on_branch).0, "up_to_date");

    // row 34: no path
    let plain = f.assert_on(me, &f.elsewhere, "whole repo convention", &[]);
    assert_eq!(f.fresh(&plain), ("no_path".to_string(), None));
}

#[test]
fn an_unreadable_repository_is_to_recheck_with_its_reason() {
    // row 35
    let f = fx("unreadable");
    let gone = f.elsewhere.join("not-a-clone").display().to_string();
    f.declare("q", &[&gone]);
    let a = [
        "memory",
        "assert",
        "--project",
        "q",
        "--kinds",
        "finding",
        "--statement",
        "lost",
    ];
    let mut args = a.to_vec();
    let concern = format!("{gone}:src/x.rs");
    args.extend(["--concerns", &concern]);
    let id = f.ok(&[], &f.elsewhere, &args)["id"]
        .as_str()
        .unwrap()
        .to_string();
    let d = f.ok(
        &[],
        &f.elsewhere,
        &["memory", "read", "--project", "q", "--id", &id],
    );
    assert_eq!(
        (d["freshness"].as_str(), d["freshness_reason"].as_str()),
        (Some("to_recheck"), Some("repo_unreadable"))
    );
    let list = f.ok(&[], &f.elsewhere, &["memory", "project", "list"]);
    let readable: Vec<(&str, bool)> = list["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["readable"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(readable, [("p", true), ("q", false)]);
}

#[test]
fn the_states_filter_gives_pages_of_twenty_and_ten_over_forty_five_with_thirty_stale() {
    // row 41
    let f = fx("pages");
    let blob = sh(&f.c.copy, &["rev-parse", "HEAD:a.txt"]);
    let store = f.store();
    let clock = SimClock::new(1_800_000_000_000);
    let repos = vec![f.c.copy()];
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: repos.clone(),
    };
    for i in 0..45 {
        let print = if i < 30 {
            "0123456789".to_string()
        } else {
            blob.clone()
        };
        let loc = Locator::parse(&f.file(), &repos).unwrap();
        let attest = Attest {
            author: "s-bulk".into(),
            verified: false,
            tool: None,
            revision: None,
            fingerprints: Some([(loc.text(), Some(print))].into()),
        };
        let req = AssertReq {
            kinds: vec!["finding".into()],
            statement: format!("needle number {i}"),
            concerns: vec![loc],
            links: vec![],
            attest,
        };
        let seed = format!("bulk-{i}");
        let ctx = Ctx::new(&clock, Author::CliUser, &seed);
        ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    }
    let page = |token: Option<&str>| {
        let mut a = vec![
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "needle",
            "--states",
            "to_recheck",
        ];
        a.extend(token.into_iter().flat_map(|t| ["--page", t]));
        f.ok(&[], &f.elsewhere, &a)
    };
    let first = page(None);
    assert_eq!(first["results"].as_array().unwrap().len(), 20);
    let next = first["next"].as_str().expect("a next page").to_string();
    let second = page(Some(&next));
    assert_eq!(second["results"].as_array().unwrap().len(), 10);
    assert!(second.get("next").is_none());
    for r in first["results"]
        .as_array()
        .unwrap()
        .iter()
        .chain(second["results"].as_array().unwrap())
    {
        assert_eq!(r["freshness"], "to_recheck");
    }
}

#[test]
fn a_session_withdrawing_the_pilots_knowledge_shows_the_alert_and_the_pilots_own_act_does_not() {
    // rows 38 (reading side), 39
    let f = fx("alert");
    let clock = SimClock::new(1_800_000_000_000);
    let store = f.store();
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec![f.c.copy()],
    };
    let pilot = Attest {
        author: "user".into(),
        verified: true,
        tool: None,
        revision: None,
        fingerprints: None,
    };
    let req = AssertReq {
        kinds: vec!["convention".into()],
        statement: "pilot rule".into(),
        concerns: vec![],
        links: vec![],
        attest: pilot,
    };
    let ctx = Ctx::new(&clock, Author::UiUser, "pilot-rule");
    let id = ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    let read = |f: &Fx| {
        f.ok(
            &[],
            &f.elsewhere,
            &["memory", "read", "--project", "p", "--id", &id],
        )
    };
    assert!(read(&f).get("alert").is_none());
    ready(ops::withdraw(
        &store,
        &Ctx::new(&clock, Author::UiUser, ""),
        &id,
        "user",
        true,
    ))
    .unwrap();
    assert!(read(&f).get("alert").is_none(), "the pilot's own act");
    ready(ops::withdraw(
        &store,
        &Ctx::new(&clock, Author::UiUser, ""),
        &id,
        "user",
        false,
    ))
    .unwrap();
    f.ok(
        &[("ARBITRE_SESSION", "s-7")],
        &f.elsewhere,
        &["memory", "withdraw", "--id", &id],
    );
    assert_eq!(read(&f)["alert"], "user_knowledge_withdrawn");
    let found = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "pilot",
            "--include-withdrawn",
            "--states",
            "alerted",
        ],
    );
    assert_eq!(found["results"].as_array().unwrap().len(), 1);
    let none = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "pilot",
            "--include-withdrawn",
            "--states",
            "contradicted",
        ],
    );
    assert!(none["results"].as_array().unwrap().is_empty());
}
