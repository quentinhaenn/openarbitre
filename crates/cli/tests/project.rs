//! ST-49 T-4: `anvil project list` through the real binary (matrix rows 1 to 5, 7, 10, 12 to 14,
//! 16, 18 to 22, 25; row 27 is unit-tested, no surface deposits an unverified request that names a session; INV-ST49-2 to 5, PROP-ST49-1, 2).
mod support;

use std::time::Instant;

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::memory::*;
use support::*;

type Vars = Vec<(String, String)>;

fn proven(id: &str, token: &str) -> Vars {
    vec![
        ("ANVIL_SESSION".into(), id.into()),
        ("ANVIL_SESSION_TOKEN".into(), token.into()),
    ]
}

fn pairs(v: &[(String, String)]) -> Vec<(&str, &str)> {
    v.iter().map(|(k, x)| (k.as_str(), x.as_str())).collect()
}

/// An `authorize` request on `repo`, deposited as `who`; its id.
fn deposit(f: &Fx, who: &[(String, String)], repo: &str, title: &str, extra: &[&str]) -> String {
    let copy = f.c.copy();
    let mut a = vec!["agents", "gesture", "authorize", "--tool", "claude"];
    a.extend(["--repo", repo, "--copy", &copy, "--title", title]);
    a.extend(["--command", "gh pr merge 36"]);
    a.extend(["--object", "code_review:acme/app#36"]);
    a.extend(extra);
    f.ok(&pairs(who), &f.elsewhere, &a)["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn list(f: &Fx, who: &[(String, String)]) -> Json {
    f.ok(&pairs(who), &f.elsewhere, &["project", "list"])
}

fn row<'a>(d: &'a Json, name: &str) -> &'a Json {
    d["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("no project {name}: {d}"))
}

fn ids(row: &Json, key: &str) -> Vec<String> {
    row[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

fn basis(row: &Json, id: &str) -> String {
    let r = row["requests"].as_array().unwrap();
    let r = r.iter().find(|r| r["id"] == id).unwrap();
    r["basis"].as_str().unwrap().to_string()
}

#[test]
fn requests_and_sessions_are_grouped_under_their_project() {
    // rows 1 to 3, 5, 25 and the partition (row 11)
    let f = fx("group");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let (s1, t1) = f.launch("c1");
    let (_, s2, t2) = f.launch_on("c2", &other, &[]);
    let (s1v, s2v) = (proven(&s1, &t1), proven(&s2, &t2));

    let proven_p = deposit(&f, &s1v, "app", "Merge one", &[]);
    let declared_q = deposit(&f, &[], &other, "Merge two", &[]);
    let nowhere = deposit(&f, &[], "app", "Merge three", &[]);
    let report = f.ok(
        &pairs(&s2v),
        &f.elsewhere,
        &[
            "agents",
            "report",
            "--chantier",
            "c2",
            "--blocking",
            "Need the key",
        ],
    );
    assert_eq!(report["new"], 1);
    let point = f.ok(&[], &f.elsewhere, &["agents", "gesture", "list"])["gestures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["id"].as_str().unwrap().to_string())
        .find(|i| ![&proven_p, &declared_q, &nowhere].contains(&i))
        .unwrap();

    let writes = snapshot(&f.c.store).0.len();
    let d = list(&f, &[]);
    assert_eq!(snapshot(&f.c.store).0.len(), writes, "row 22: reads only");

    let p = row(&d, "p");
    assert_eq!(ids(p, "requests"), [proven_p.as_str()]);
    assert_eq!(basis(p, &proven_p), "proven");
    assert_eq!(ids(p, "sessions"), [s1.as_str()]);
    assert_eq!(
        (p["waiting"].as_i64(), p["sessions_live"].as_i64()),
        (Some(1), Some(1))
    );

    let q = row(&d, "q");
    let mut want = vec![declared_q.clone(), point.clone()];
    want.sort();
    assert_eq!(
        ids(q, "requests"),
        want,
        "row 25: the report point follows its session"
    );
    assert_eq!(basis(q, &point), "declared");
    assert_eq!(ids(q, "sessions"), [s2.as_str()]);
    assert_eq!(ids(&d["unassigned"], "requests"), [nowhere.as_str()]);
    assert_eq!(d["unassigned"]["sessions"], serde_json::json!([]));
    assert!(d.get("reason").is_none());

    // counts equal the open requests of `gesture list` (RG-ST49-2.2, plan T-2 guard)
    let waiting = f.ok(&[], &f.elsewhere, &["agents", "gesture", "list"])["gestures"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["status"] == "active" && g["recipient"] == "pilot")
        .count();
    assert_eq!(waiting, 4);
    let total: i64 = ["p", "q"]
        .iter()
        .map(|n| row(&d, n)["waiting"].as_i64().unwrap())
        .sum();
    assert_eq!(total + d["unassigned"]["waiting"].as_i64().unwrap(), 4);
}

#[test]
fn critical_and_closed_requests_are_counted_as_the_pilot_sees_them() {
    // rows 12, 13
    let f = fx("critical");
    f.c.settings(r#"["prod"]"#);
    let calm = deposit(&f, &[], &f.c.copy(), "Merge calm", &[]);
    let hot = deposit(&f, &[], &f.c.copy(), "Deploy hot", &["--target", "prod"]);
    let done = deposit(&f, &[], &f.c.copy(), "Merge done", &[]);
    f.c.close(&done);
    let by_agent = [
        "agents",
        "report",
        "--chantier",
        "c1",
        "--point",
        "Fix the thing",
    ];
    assert_eq!(f.ok(&[], &f.elsewhere, &by_agent)["new"], 1);
    let d = list(&f, &[]);
    assert!(
        d.get("unassigned").is_none(),
        "the agent's point is not waiting for the pilot: {d}"
    );
    let p = d["projects"][0].clone();
    let mut want = vec![calm, hot.clone()];
    want.sort();
    assert_eq!(ids(&p, "requests"), want);
    assert_eq!(
        (p["waiting"].as_i64(), p["critical"].as_i64()),
        (Some(2), Some(1))
    );
    let hot_row = p["requests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == hot);
    assert_eq!(hot_row.unwrap()["critical"], true);
}

#[test]
fn two_spellings_one_project_and_a_move_follows_at_the_next_reading() {
    // rows 7, 10 (PROP-ST49-1): no record is rewritten
    let f = fx("move");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let link = f.dir.join("link");
    std::os::unix::fs::symlink(f.c.copy(), &link).unwrap();
    let slashed = format!("{}/", f.c.copy());
    let a = deposit(&f, &[], link.to_str().unwrap(), "Merge link", &[]);
    let b = deposit(&f, &[], &slashed, "Merge slash", &[]);
    let d = list(&f, &[]);
    let mut want = vec![a, b];
    want.sort();
    assert_eq!(ids(row(&d, "p"), "requests"), want);

    let writes = snapshot(&f.c.store).0.len();
    f.declare("p", &[&other.replace("other", "gone")]);
    f.declare("q", &[&other, &f.c.copy()]);
    let moved = snapshot(&f.c.store).0.len() - writes;
    let d = list(&f, &[]);
    assert_eq!(ids(row(&d, "q"), "requests"), want, "listed under q now");
    assert!(ids(row(&d, "p"), "requests").is_empty());
    assert_eq!(
        snapshot(&f.c.store).0.len() - writes,
        moved,
        "only the two project writes"
    );
}

#[test]
fn a_bound_session_reads_its_own_project_only() {
    // rows 18, 19, 20; INV-ST49-5
    let f = fx("bound");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let stray = f.repo("stray");
    f.declare("tmp", &[&stray]);
    let (s1, t1) = f.launch("c1");
    let (_, s3, t3) = f.launch_on("c3", &stray, &[]);
    // only the setup card lists `anvil.project.list` (ST-192): the bound sessions hold it here
    f.set_role(&s1, "setup");
    f.set_role(&s3, "setup");
    f.undeclare("tmp");
    let mine = deposit(&f, &[], &f.c.copy(), "Merge mine", &[]);
    let theirs = deposit(&f, &[], &other, "Merge theirs", &[]);

    let d = list(&f, &proven(&s1, &t1));
    assert_eq!(d["projects"].as_array().unwrap().len(), 1);
    assert_eq!(ids(row(&d, "p"), "requests"), [mine.as_str()]);
    assert!(d.get("unassigned").is_none());
    let text = d.to_string();
    assert!(
        !text.contains(&theirs) && !text.contains("\"q\"") && !text.contains(&other),
        "{text}"
    );

    let d = list(&f, &proven(&s3, &t3));
    assert_eq!(d["projects"], serde_json::json!([]), "row 19");
    assert_eq!(d["reason"], "no_project_for_this_repository");
    assert!(d.get("unassigned").is_none());

    let unlaunched = vec![("ANVIL_SESSION".to_string(), "nobody".to_string())];
    let d = list(&f, &unlaunched);
    assert_eq!(d["projects"].as_array().unwrap().len(), 2, "row 20");
}

#[test]
fn the_project_never_changes_what_a_request_does() {
    // INV-ST49-4: same deposit, one naming q's repo, one an unknown one: same reading
    let f = fx("display");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let a = deposit(&f, &[], &other, "Merge same", &[]);
    let b = deposit(&f, &[], "app", "Merge same too", &[]);
    let show = |id: &str| {
        let d = f.ok(
            &[],
            &f.elsewhere,
            &["agents", "gesture", "show", "--id", id],
        );
        let keys = [
            "state",
            "playable",
            "verified",
            "authorization",
            "stale",
            "critical",
        ];
        keys.map(|k| d[k].clone())
    };
    assert_eq!(show(&a), show(&b));
    let d = list(&f, &[]);
    assert_eq!(ids(row(&d, "q"), "requests"), [a]);
    assert_eq!(ids(&d["unassigned"], "requests"), [b]);
}

#[test]
fn with_nothing_declared_everything_is_unassigned_and_a_disabled_module_empties_the_lists() {
    // rows 14, 16
    let c = support::agents::ctx("none");
    c.authorize("Merge bare", &[]);
    let d = c.ok(&["project", "list"]);
    assert_eq!(d["projects"], serde_json::json!([]));
    assert_eq!(d["reason"], "no_project_declared");
    assert_eq!(d["unassigned"]["waiting"], 1);

    let f = fx("off");
    deposit(&f, &[], &f.c.copy(), "Merge off", &[]);
    f.launch("c1");
    assert_eq!(f.c.go(&["module", "disable", "--module", "agents"]).0, 0);
    let d = list(&f, &[]);
    let p = row(&d, "p");
    assert_eq!(
        (
            p["waiting"].as_i64(),
            p["sessions"].as_array().map(Vec::len)
        ),
        (Some(0), Some(0))
    );
    assert!(d.get("unassigned").is_none());
}

#[test]
fn a_stopped_session_is_listed_but_not_live() {
    let f = fx("live");
    let (s1, _) = f.launch("c1");
    let (s2, _) = f.launch("c2");
    let st = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
    let lc = LocalChange {
        record: RecordId {
            module: "agents".into(),
            category: "session".into(),
            id: s2.clone(),
        },
        change: Change::field("state", b"stopped"),
        author: Author::System,
    };
    ready(st.apply_local(1_768_485_900_000, &[lc])).unwrap();
    drop(st);
    let p = list(&f, &[])["projects"][0].clone();
    let mut want = vec![s1, s2];
    want.sort();
    assert_eq!(ids(&p, "sessions"), want);
    assert_eq!(p["sessions_live"], 1);
}

#[test]
fn a_gesture_record_without_its_item_is_skipped() {
    // row 17: never fatal, the other rows stay
    let f = fx("ghost");
    let id = deposit(&f, &[], &f.c.copy(), "Merge real", &[]);
    let st = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
    let lc = LocalChange {
        record: RecordId {
            module: "agents".into(),
            category: "gesture".into(),
            id: "g-ghost".into(),
        },
        change: Change::field("repo", f.c.copy().as_bytes()),
        author: Author::System,
    };
    ready(st.apply_local(1_768_485_900_000, &[lc])).unwrap();
    drop(st);
    let p = list(&f, &[])["projects"][0].clone();
    assert_eq!(ids(&p, "requests"), [id.as_str()]);
}

#[test]
#[ignore = "ST-49 T-4: local measurement, prints the time; run by hand"]
fn project_list_on_300_requests_and_50_sessions() {
    let f = fx("cost");
    let s = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
    let field = |cat: &str, id: &str, k: &str, v: &str| LocalChange {
        record: RecordId {
            module: "agents".into(),
            category: cat.into(),
            id: id.into(),
        },
        change: Change::field(k, v.as_bytes()),
        author: Author::System,
    };
    let mut writes = Vec::new();
    for i in 0..50 {
        let id = format!("s{i:03}");
        writes.push(field("session", &id, "repo", &f.c.copy()));
        writes.push(field("session", &id, "state", "active"));
    }
    ready(s.apply_local(1_768_485_900_000, &writes)).unwrap();
    drop(s);
    for i in 0..300 {
        let repo = if i % 2 == 0 { f.c.copy() } else { "app".into() };
        deposit(
            &f,
            &[],
            &repo,
            &format!("Merge {i}"),
            &["--session", "x"][..0],
        );
    }
    let t = Instant::now();
    let d = list(&f, &[]);
    println!("project list, 300 requests, 50 sessions: {:?}", t.elapsed());
    assert_eq!(d["projects"][0]["waiting"], 150);
}

/// `(refusal id, message)` of a refused launch.
fn refusal(r: (i32, Json)) -> (String, String) {
    assert_eq!(r.0, 1, "{}", r.1);
    let e = &r.1["error"];
    (
        e["id"].as_str().unwrap().into(),
        e["message"].as_str().unwrap().into(),
    )
}

// CTDD: RG-192-10
#[test]
fn a_launch_needs_the_acceptance_of_the_project_its_repository_belongs_to() {
    let f = fx("card-project");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    let stale = |project: &str| {
        support::agents::plant_card(&f.c.store, project, "story-writer", "0000000000000000")
    };
    // p accepted, q accepted: both launch, each on its own repository
    f.launch_on("c1", &other, &[]);
    f.launch_on("c2", &f.c.copy(), &[]);
    // q's acceptance goes stale: only q's repository is refused, and the message names q
    stale("q");
    let (id, message) = refusal(f.launch_raw("c3", &other));
    assert_eq!(id, "permissions_not_accepted");
    assert_eq!(
        message,
        "the story-writer permissions are not accepted for project q: accept them in Settings > Agents"
    );
    f.launch_on("c4", &f.c.copy(), &[]);
}

// CTDD: RG-192-10
#[test]
fn a_repository_in_no_project_is_read_under_unassigned_before_the_existing_gate() {
    let f = fx("card-unassigned");
    let stray = f.repo("stray");
    // unassigned accepted: the card gate passes, the existing project gate then refuses the repository
    let (id, _) = refusal(f.launch_raw("c1", &stray));
    assert_eq!(id, "project_required");
    support::agents::plant_card(&f.c.store, "unassigned", "story-writer", "0000000000000000");
    let (id, message) = refusal(f.launch_raw("c2", &stray));
    assert_eq!(id, "permissions_not_accepted");
    assert!(message.contains("for project unassigned:"), "{message}");
    // a repository of a project is untouched by the pseudo-project
    f.launch_on("c3", &f.c.copy(), &[]);
}
