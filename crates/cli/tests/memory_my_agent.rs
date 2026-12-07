//! ST-71 T-2 through the real binary: the read rule of my agent (matrix rows 9 to 21, 62). It reads
//! every scope one at a time, writes none, launches none; every other caller is unchanged.
mod support;

use arbitre_core::{Author, Change, LocalChange, RecordId, SimClock, Store, ready};
use arbitre_memory::ops::{self, Ctx as MemCtx};
use serde_json::Value as Json;
use support::agents::NOW;
use support::memory::*;
use support::*;

type Who = Vec<(String, String)>;

fn proven(id: &str, token: &str) -> Who {
    vec![
        ("ARBITRE_SESSION".into(), id.into()),
        ("ARBITRE_SESSION_TOKEN".into(), token.into()),
    ]
}

fn vars(who: &Who) -> Vec<(&str, &str)> {
    who.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn code(d: &Json) -> String {
    failure(d).2
}

fn put(f: &Fx, id: &str, fields: &[(&str, &str)]) {
    let lcs: Vec<LocalChange> = fields
        .iter()
        .map(|(k, v)| LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "session".into(),
                id: id.into(),
            },
            change: Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    ready(f.store().apply_local(NOW, &lcs)).expect("record");
}

/// A launched session that the store says orchestrates `label`.
fn orchestrator(f: &Fx, chantier: &str, repo: &str, label: &str) -> Who {
    let (_, id, token) = f.launch_on(chantier, repo, &[]);
    put(f, &id, &[("orchestrates", label), ("role", "orchestrator")]);
    proven(&id, &token)
}

fn search(f: &Fx, who: &Who, scope: &str) -> (i32, Json) {
    let a = ["memory", "search", "--project", scope, "--words", "solid"];
    f.mem(&vars(who), &f.elsewhere, &a)
}

fn count(d: &Json) -> usize {
    d["results"].as_array().unwrap().len()
}

fn note(f: &Fx, scope: &str) -> String {
    let a = [
        "memory",
        "assert",
        "--project",
        scope,
        "--kinds",
        "convention",
        "--statement",
        "apply SOLID with restraint",
    ];
    f.ok(&[], &f.elsewhere, &a)["id"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Projects p (employer), q (employer), pp (personal); one note in each scope.
fn world(tag: &str) -> Fx {
    let f = fx(tag);
    f.declare("q", &[&f.repo("other")]);
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
    let repos = vec![f.repo("perso")];
    ready(ops::set_project(&f.store(), &ctx, "pp", "personal", &repos)).unwrap();
    for scope in ["p", "q", "pp", "global:employer", "global:personal"] {
        note(&f, scope);
    }
    f
}

#[test]
fn my_agent_reads_any_one_scope_even_from_a_repository_in_no_project_rows_9_to_17() {
    let f = world("ma-read");
    let me = orchestrator(&f, "my-agent", &f.repo("loose"), "my:agent");
    for scope in ["p", "q", "pp", "global:employer", "global:personal"] {
        let (c, d) = search(&f, &me, scope);
        assert_eq!((c, count(&d)), (0, 1), "{scope}: {d}");
    }
    // one scope per call
    let (c, d) = f.mem(
        &vars(&me),
        &f.elsewhere,
        &["memory", "search", "--words", "x"],
    );
    assert_eq!((c, code(&d).as_str()), (1, "memory_scope_required"));
    let (c, d) = search(&f, &me, "global");
    assert_eq!((c, code(&d).as_str()), (1, "memory_invalid"));
    let (c, d) = search(&f, &me, "nope");
    assert_eq!((c, code(&d).as_str()), (1, "memory_project_unknown"));
    let d = f.ok(&vars(&me), &f.elsewhere, &["memory", "project", "list"]);
    let names: Vec<&str> = d["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["p", "pp", "q"], "{d}");
}

#[test]
fn my_agent_writes_nothing_in_any_scope_rows_12_13() {
    let f = world("ma-write");
    let me = orchestrator(&f, "my-agent", &f.repo("loose"), "my:agent");
    let id = note(&f, "p");
    let before = f.c.writes();
    let mut calls: Vec<Vec<&str>> = Vec::new();
    for scope in ["p", "global:employer", "global:personal"] {
        calls.push(vec![
            "memory",
            "assert",
            "--project",
            scope,
            "--kinds",
            "convention",
            "--statement",
            "x",
        ]);
        calls.push(vec![
            "memory",
            "classify",
            "--project",
            scope,
            "--locator",
            "gesture:rq1",
            "--class",
            "decision",
        ]);
        calls.push(vec!["memory", "confirm", "--project", scope, "--id", &id]);
    }
    for (c, d) in calls.iter().map(|a| f.mem(&vars(&me), &f.elsewhere, a)) {
        assert_eq!((c, code(&d).as_str()), (1, "memory_scope_forbidden"), "{d}");
    }
    // withdraw, restore and withdraw-edge name no scope: refused before any write
    for verb in ["withdraw", "restore", "withdraw-edge"] {
        let a = ["memory", verb, "--id", &id];
        let (c, d) = f.mem(&vars(&me), &f.elsewhere, &a);
        assert_eq!(
            (c, code(&d).as_str()),
            (1, "memory_scope_required"),
            "{verb}"
        );
    }
    assert_eq!(f.c.writes(), before, "the store is unchanged");
    let a = ["memory", "read", "--project", "p", "--id", &id];
    assert_eq!(f.ok(&[], &f.elsewhere, &a)["withdrawn"], false);
}

#[test]
fn every_other_caller_keeps_its_own_reach_rows_18_19_23() {
    let f = world("ma-others");
    let (_, id, token) = f.launch_on("story", &f.c.copy(), &[]);
    let story = proven(&id, &token);
    let acme = orchestrator(&f, "lead-p", &f.c.copy(), "p");
    for who in [&story, &acme] {
        for scope in ["q", "global:personal", "pp"] {
            let (c, d) = search(&f, who, scope);
            assert_eq!(
                (c, code(&d).as_str()),
                (1, "memory_scope_forbidden"),
                "{scope}"
            );
        }
        assert_eq!(search(&f, who, "p").0, 0);
        let d = f.ok(&vars(who), &f.elsewhere, &["memory", "project", "list"]);
        assert_eq!(d["projects"].as_array().unwrap().len(), 1, "{d}");
    }
    // the pilot is unbound
    assert_eq!(count(&search(&f, &vec![], "pp").1), 1);
}

#[test]
fn a_retired_my_agent_is_a_plain_bound_session_row_20() {
    let f = world("ma-released");
    let me = orchestrator(&f, "my-agent", &f.c.copy(), "my:agent");
    assert_eq!(search(&f, &me, "q").0, 0, "reads everywhere while it lives");
    put(&f, &me[0].1, &[("released", "1")]);
    let (c, d) = search(&f, &me, "q");
    assert_eq!((c, code(&d).as_str()), (1, "memory_scope_forbidden"));
    assert_eq!(search(&f, &me, "p").0, 0, "its own project, as any session");
}

#[test]
fn my_agent_launches_no_session_row_62() {
    let f = world("ma-launch");
    let me = orchestrator(&f, "my-agent", &f.repo("loose"), "my:agent");
    let (_, id, token) = f.launch_on("story", &f.c.copy(), &[]);
    let story = proven(&id, &token);
    let launch = |who: &Who, chantier: &str| {
        let repo = f.c.copy();
        let args = [
            "agents",
            "session",
            "launch",
            "--chantier",
            chantier,
            "--repo",
            &repo,
            "--role",
            "story-writer",
        ];
        let mut v = vars(who);
        v.push(("ARBITRE_CLAUDE", f.bin.as_str()));
        v.push(("FAKE_CLAUDE_DIR", f.dir.to_str().unwrap()));
        f.c.with(&args, &v)
    };
    let sessions = f.c.rows("agents", "session");
    let (c, d) = launch(&me, "child");
    assert_eq!((c, code(&d).as_str()), (1, "my_agent_no_launch"), "{d}");
    assert_eq!(f.c.rows("agents", "session"), sessions, "no record");
    let (c, d) = launch(&story, "child");
    assert_eq!(c, 0, "a story session launches as today: {d}");
}
