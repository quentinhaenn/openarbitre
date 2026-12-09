//! ST-41 T-5, T-6: the memory through the real binary, CLI and MCP
//! (matrix rows 1, 2, 11b, 12, 14, 16, 18, 19, 23, 26, 29).
mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::{
    Actor, Author, Context, ItemOp, ItemType, Module, ModuleStore, Recipient, SimClock, Value,
    apply_items, ready,
};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx, Search};
use arbitre_memory::record::{Attest, Out, Scope};
use arbitre_plan::Plan;
use arbitre_sqlite::{Options, SqliteStore};
use proptest::prelude::*;
use serde_json::{Value as Json, json};
use support::surfaces::mcp::Client;
use support::*;

struct World {
    store: PathBuf,
    /// A working copy named `r1`, the project's repository.
    repo: PathBuf,
    /// A directory that is no repository.
    elsewhere: PathBuf,
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// The pilot declares project `p` (employer, repository `r1`) from the interface: in process.
fn declare(store: &Path, name: &str, env: &str, repos: &[&str]) {
    let s = SqliteStore::open(store, &Options::default()).expect("open");
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = Ctx::new(&clock, Author::UiUser, "declare");
    let repos: Vec<String> = repos.iter().map(|r| r.to_string()).collect();
    ready(ops::set_project(&s, &ctx, name, env, &repos)).expect("declared");
}

fn world(tag: &str) -> World {
    let dir = tmp(tag);
    let repo = dir.join("r1");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&repo, &["config", k, v]);
    }
    std::fs::write(repo.join("src/auth.rs"), "fn login() {}").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let store = dir.join("arbitre.db");
    declare(&store, "p", "employer", &["r1"]);
    World {
        store,
        repo,
        elsewhere,
    }
}

impl World {
    /// `(exit code, data or error document)` of `args --json`, as session `who` from `cwd`.
    fn go(&self, who: &str, cwd: &Path, args: &[&str]) -> (i32, Json) {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        c.current_dir(cwd).env("ARBITRE_SESSION", who);
        let r = run(&mut c);
        let d = doc(&r);
        let body = if r.code == 0 { success(&d) } else { d };
        (r.code, body)
    }

    fn ok(&self, who: &str, cwd: &Path, args: &[&str]) -> Json {
        let (code, d) = self.go(who, cwd, args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn refused(&self, who: &str, cwd: &Path, args: &[&str]) -> String {
        let (code, d) = self.go(who, cwd, args);
        assert_eq!(code, 1, "{args:?}: {d}");
        failure(&d).2
    }

    fn assert(&self, who: &str, cwd: &Path, statement: &str, concerns: &[&str]) -> String {
        let mut a = vec!["memory", "assert", "--project", "p", "--kinds", "finding"];
        a.extend(["--statement", statement]);
        for c in concerns {
            a.extend(["--concerns", c]);
        }
        self.ok(who, cwd, &a)["id"].as_str().unwrap().to_string()
    }
}

fn ids(found: &Json) -> Vec<String> {
    let rows = found["results"].as_array().expect("results");
    rows.iter()
        .map(|r| r["id"].as_str().unwrap().into())
        .collect()
}

#[test]
fn a_finding_goes_from_one_session_to_another_with_its_provenance() {
    // T-6; rows 1, 12, 19, 23
    let w = world("flow");
    let head = git(&w.repo, &["rev-parse", "HEAD"]);
    let blob = git(&w.repo, &["rev-parse", "HEAD:src/auth.rs"]);
    let id = w.assert(
        "sess-a",
        &w.repo,
        "Il faut authentifier chaque appel",
        &["r1:src/auth.rs"],
    );

    let found = w.ok(
        "sess-b",
        &w.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--words",
            "authentification",
        ],
    );
    assert_eq!(ids(&found), std::slice::from_ref(&id));
    let hit = &found["results"][0];
    assert_eq!(
        (hit["author"].as_str(), hit["verified"].clone()),
        (Some("sess-a"), json!(false))
    );
    // the project's entry `r1` is a name, not a directory (A-6): never `up_to_date`
    assert_eq!(hit["freshness"], "to_recheck");
    assert_eq!(hit["freshness_reason"], "repo_unreadable");
    assert_eq!(hit["contradicted"], "no");

    let read = w.ok(
        "sess-b",
        &w.elsewhere,
        &["memory", "read", "--project", "p", "--id", &id],
    );
    let a = &read["attestations"][0];
    assert_eq!(
        (a["author"].as_str(), a["revision"].as_str()),
        (Some("sess-a"), Some(head.as_str()))
    );
    assert_eq!(
        a["fingerprints"],
        json!([{"path": "r1:src/auth.rs", "fingerprint": blob}])
    );

    w.ok("sess-b", &w.elsewhere, &["memory", "withdraw", "--id", &id]);
    let args = [
        "memory",
        "search",
        "--project",
        "p",
        "--words",
        "authentifier",
    ];
    assert!(ids(&w.ok("sess-b", &w.elsewhere, &args)).is_empty());
    let all = [
        "memory",
        "search",
        "--project",
        "p",
        "--words",
        "authentifier",
        "--include-withdrawn",
    ];
    assert_eq!(
        ids(&w.ok("sess-b", &w.elsewhere, &all)),
        std::slice::from_ref(&id),
        "row 26: export keeps it"
    );
    w.ok("sess-b", &w.elsewhere, &["memory", "restore", "--id", &id]);
    assert_eq!(
        ids(&w.ok("sess-b", &w.elsewhere, &args)),
        std::slice::from_ref(&id)
    );
    let read = w.ok(
        "sess-b",
        &w.elsewhere,
        &["memory", "read", "--project", "p", "--id", &id],
    );
    let trace: Vec<_> = read["trace"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["action"].as_str().unwrap(), t["by"].as_str().unwrap()))
        .collect();
    assert_eq!(trace, [("withdrawn", "sess-b"), ("restored", "sess-b")]);
}

#[test]
fn a_writer_outside_the_repository_leaves_revision_and_fingerprints_absent() {
    // row 7
    let w = world("outside");
    let id = w.assert(
        "sess-a",
        &w.elsewhere,
        "Seen from nowhere",
        &["r1:src/auth.rs"],
    );
    let read = w.ok(
        "sess-a",
        &w.elsewhere,
        &["memory", "read", "--project", "p", "--id", &id],
    );
    let a = read["attestations"][0].as_object().unwrap();
    assert!(
        !a.contains_key("revision") && !a.contains_key("fingerprints"),
        "{a:?}"
    );
}

#[test]
fn the_scope_is_required_and_the_projects_are_listed() {
    // rows 14, 18
    let w = world("scope");
    declare(&w.store, "q", "personal", &["r9"]);
    let (code, d) = w.go("s", &w.elsewhere, &["memory", "search", "--words", "x"]);
    assert_eq!(code, 1);
    let (_, _, id) = failure(&d);
    assert_eq!(id, "memory_scope_required");
    assert!(
        d["error"]["message"].as_str().unwrap().contains("p, q"),
        "{d}"
    );
    let e = w.refused(
        "s",
        &w.elsewhere,
        &["memory", "search", "--project", "zz", "--words", "x"],
    );
    assert_eq!(e, "memory_project_unknown");
    let e = w.refused(
        "s",
        &w.elsewhere,
        &["memory", "search", "--project", "p", "--states", "stale"],
    );
    assert_eq!(e, "memory_state_unavailable");
}

#[test]
fn another_project_never_shows_this_ones_knowledge() {
    // row 15
    let w = world("other");
    declare(&w.store, "q", "personal", &["r9"]);
    let id = w.assert("s", &w.elsewhere, "private to p", &[]);
    let args = ["memory", "search", "--project", "q", "--words", "private"];
    assert!(ids(&w.ok("s", &w.elsewhere, &args)).is_empty());
    let e = w.refused(
        "s",
        &w.elsewhere,
        &["memory", "read", "--project", "q", "--id", &id],
    );
    assert_eq!(e, "memory_not_found");
}

#[test]
fn hostile_locators_are_refused_and_nothing_is_written() {
    // row 11b
    let w = world("hostile");
    let before = snapshot(&w.store);
    for bad in [
        "r1:../x", "r1:-rf", "r1:a/./b", "r1:/etc", "nope", "other:a",
    ] {
        let a = [
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "s",
            "--concerns",
            bad,
        ];
        let e = w.refused("s", &w.repo, &a);
        assert!(
            e == "memory_locator_invalid" || e == "memory_repo_outside_project",
            "{bad}: {e}"
        );
    }
    assert_eq!(snapshot(&w.store), before);
}

#[test]
fn forty_five_matches_come_in_pages_of_twenty_twenty_five() {
    // row 16, through the real binary
    let w = world("pages");
    {
        let s = SqliteStore::open(&w.store, &Options::default()).unwrap();
        let p = ready(ops::project(&s, "p")).unwrap().unwrap();
        let clock = SimClock::new(1_800_000_000_000);
        for i in 0..45 {
            let seed = format!("seed{i}");
            let ctx = Ctx::new(&clock, Author::CliUser, &seed);
            let req = AssertReq {
                kinds: vec!["finding".into()],
                statement: format!("common word number {i}"),
                concerns: vec![Locator::parse("r1:src/a.rs", &p.repos).unwrap()],
                links: vec![],
                attest: Attest {
                    author: "bulk".into(),
                    verified: false,
                    tool: None,
                    revision: None,
                    fingerprints: None,
                },
            };
            ready(ops::assert(&s, &ctx, &p, &req)).unwrap();
        }
    }
    let mut seen = Vec::new();
    let mut sizes = Vec::new();
    let mut page: Option<String> = None;
    loop {
        let mut a = vec!["memory", "search", "--project", "p", "--words", "common"];
        if let Some(p) = &page {
            a.extend(["--page", p]);
        }
        let found = w.ok("s", &w.elsewhere, &a);
        let got = ids(&found);
        sizes.push(got.len());
        seen.extend(got);
        match found["next"].as_str() {
            Some(n) => page = Some(n.to_string()),
            None => break,
        }
    }
    assert_eq!(sizes, [20, 20, 5]);
    let mut unique = seen.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 45, "no duplicate, no gap");
    let bad = w.refused(
        "s",
        &w.elsewhere,
        &["memory", "search", "--project", "p", "--page", "garbage"],
    );
    assert_eq!(bad, "memory_page_invalid");
}

#[test]
fn a_folder_prefix_matches_by_component() {
    // row 17
    let w = world("prefix");
    let a = w.assert("s", &w.elsewhere, "jwt note", &["r1:src/auth/jwt.rs"]);
    w.assert("s", &w.elsewhere, "authz note", &["r1:src/authz.rs"]);
    let got = w.ok(
        "s",
        &w.elsewhere,
        &[
            "memory",
            "search",
            "--project",
            "p",
            "--concerns",
            "r1:src/auth",
        ],
    );
    assert_eq!(ids(&got), [a]);
    let all = w.ok(
        "s",
        &w.elsewhere,
        &["memory", "search", "--project", "p", "--concerns", "r1:"],
    );
    assert_eq!(ids(&all).len(), 2);
}

#[test]
fn classify_gives_an_individual_two_classes_and_vocabulary_is_frozen() {
    // rows 10, 22
    let w = world("classify");
    let c = |class: &str| {
        w.ok(
            "s",
            &w.elsewhere,
            &[
                "memory",
                "classify",
                "--project",
                "p",
                "--locator",
                "r1:src/db",
                "--class",
                class,
            ],
        )
    };
    let first = c("trap");
    assert_eq!(first["changed"], true);
    assert_eq!(c("convention")["id"], first["id"]);
    assert_eq!(c("trap")["changed"], false);
    let v = w.ok("s", &w.elsewhere, &["memory", "vocabulary"]);
    assert_eq!(
        (
            v["vocabulary_version"].clone(),
            v["frozen"].clone(),
            v["refused"].clone()
        ),
        (json!(1), json!(true), json!([]))
    );
    assert_eq!(v["kinds"].as_array().unwrap().len(), 7);
}

#[test]
fn a_linked_assertion_to_nowhere_is_refused_and_a_work_edge_name_too() {
    // rows 5, 6
    let w = world("links");
    let a = |link: &str| {
        [
            "memory",
            "assert",
            "--project",
            "p",
            "--kinds",
            "finding",
            "--statement",
            "s",
            "--links",
            link,
        ]
        .map(String::from)
    };
    for (link, want) in [
        ("confirms:nope", "memory_target_unknown"),
        ("blocks:nope", "memory_edge_forbidden"),
    ] {
        let args = a(link);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        assert_eq!(w.refused("s", &w.elsewhere, &refs), want);
    }
    let empty = [
        "memory",
        "assert",
        "--project",
        "p",
        "--kinds",
        "finding",
        "--statement",
        "  ",
    ];
    assert_eq!(w.refused("s", &w.elsewhere, &empty), "memory_invalid");
}

#[test]
fn project_set_is_pilot_only_and_the_other_actions_are_on_both_surfaces() {
    // rows 29; INV-ST41-7
    let w = world("pilot");
    let help = run(&mut on(&w.store, &[], &["memory", "--help"]));
    assert!(
        help.stdout.contains("assert") && !help.stdout.contains("project set"),
        "{}",
        help.stdout
    );
    let sub = run(&mut on(&w.store, &[], &["memory", "project", "--help"]));
    assert!(
        sub.stdout.contains("list") && !sub.stdout.contains("set"),
        "{}",
        sub.stdout
    );
    let e = w.refused(
        "s",
        &w.elsewhere,
        &[
            "memory",
            "project",
            "set",
            "--name",
            "z",
            "--environment",
            "personal",
            "--repos",
            "r5",
        ],
    );
    assert_eq!(e, "pilot_only");

    let mut c = Client::spawn(&mut on(&w.store, &[], &["mcp"]));
    c.handshake();
    let tools = c.tools();
    for t in [
        "assert",
        "classify",
        "search",
        "read",
        "vocabulary",
        "withdraw",
        "restore",
        "withdraw-edge",
        "project_list",
    ] {
        assert!(
            tools.contains(&format!("arbitre_memory_{t}")),
            "{t} in {tools:?}"
        );
    }
    assert!(
        !tools.iter().any(|t| t.contains("project_set")),
        "{tools:?}"
    );
    let r = c.call(
        "arbitre_memory_project_set",
        json!({"name": "z", "environment": "personal", "repos": ["r5"]}),
    );
    assert_eq!(r["structuredContent"]["error"]["id"], "pilot_only");
    let r = c.call("arbitre_memory_vocabulary", json!({}));
    assert_eq!(r["structuredContent"]["data"]["vocabulary_version"], 1);
    let r = c.call("arbitre_memory_search", json!({}));
    assert_eq!(
        r["structuredContent"]["error"]["id"],
        "memory_scope_required"
    );
}

fn bulk_attest() -> Attest {
    Attest {
        author: "bulk".into(),
        verified: false,
        tool: None,
        revision: None,
        fingerprints: None,
    }
}

/// `n` pieces of knowledge in one write, ids `kb0000...`.
fn bulk(store: &SqliteStore, clock: &SimClock, scope: &Scope, n: usize) {
    let mut out = Out::new(Author::System);
    let mut creates = Vec::new();
    for i in 0..n {
        let id = format!("kb{i:04}");
        creates.push(ItemOp::Create {
            id: Some(id.clone()),
            kind: ItemType::Knowledge,
            title: format!("bulk statement number {i}"),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![],
        });
        out.knowledge(&id, scope, &["finding".into()], None);
        out.attestation(&format!("at{i:04}"), &id, &bulk_attest(), 1);
        if i % 3 == 0 {
            out.trace(
                &id,
                &arbitre_memory::record::Trace {
                    withdrawn: true,
                    by: "s".into(),
                    at: 2,
                },
            );
        }
    }
    let run = apply_items(
        store,
        clock,
        Author::System,
        Actor::Foundation,
        out.changes,
        &creates,
        &[],
    );
    ready(run).expect("bulk");
}

#[test]
fn the_stack_the_count_and_the_next_gesture_ignore_a_thousand_pieces_of_knowledge() {
    // rows 31, 32; INV-ST41-5
    let dir = tmp("stack");
    let store = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let by_agents = ModuleStore::new(&store, "agents", Author::Assistant, &clock);
    let gesture = |t: &str| ItemOp::Create {
        id: None,
        kind: ItemType::Gesture,
        title: t.into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    ready(by_agents.apply_items(&[], &[gesture("one"), gesture("two"), gesture("three")])).unwrap();
    let ctx = Context {
        author: Author::CliUser,
        clock: &clock,
        store: ModuleStore::new(&store, "plan", Author::CliUser, &clock),
        ai: None,
        caller: None,
        principal: arbitre_core::Principal::LocalCli,
    };
    let ask = |name: &str| {
        let input = Value::Object(Default::default());
        ready(Module::<SqliteStore>::execute(
            &Plan::default(),
            name,
            input,
            &ctx,
        ))
        .expect(name)
    };
    let before = (ask("plan.list"), ask("plan.now"));
    bulk(
        &store,
        &clock,
        &Scope {
            project: "p".into(),
            environment: "employer".into(),
        },
        1_000,
    );
    assert_eq!((ask("plan.list"), ask("plan.now")), before);
    let Value::Object(listed) = &before.0 else {
        panic!("{:?}", before.0)
    };
    assert!(
        format!("{listed:?}").contains("three"),
        "the three gestures are what is listed"
    );
}

#[test]
fn a_blocking_edge_toward_knowledge_is_refused() {
    // row 32
    let dir = tmp("blocks");
    let store = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let scope = Scope {
        project: "p".into(),
        environment: "employer".into(),
    };
    bulk(&store, &clock, &scope, 1);
    let by_agents = ModuleStore::new(&store, "agents", Author::Assistant, &clock);
    let g = ItemOp::Create {
        id: Some("g1".into()),
        kind: ItemType::Gesture,
        title: "a gesture".into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    ready(by_agents.apply_items(&[], &[g])).unwrap();
    let edge = ItemOp::AddEdge {
        name: "blocks".into(),
        from: "g1".into(),
        to: "kb0000".into(),
    };
    let e = ready(by_agents.apply_items(&[], &[edge])).unwrap_err();
    assert!(format!("{e:?}").contains("edge_invalid"), "{e:?}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, failure_persistence: None, ..ProptestConfig::default() })]

    /// PROP-ST41-1: two sessions asserting in any interleaving; every acknowledged piece is found
    /// by a search of its project, and nothing of the other project shows.
    #[test]
    fn interleaved_sessions_find_everything_they_acknowledged(
        plan in prop::collection::vec((0usize..2, 0usize..2), 1..14)
    ) {
        let dir = tmp("interleave");
        let path = dir.join("arbitre.db");
        let sessions = [
            SqliteStore::open(&path, &Options::default()).unwrap(),
            SqliteStore::open(&path, &Options::default()).unwrap(),
        ];
        let clock = SimClock::new(1_800_000_000_000);
        let projects = [
            arbitre_memory::record::Project { name: "p".into(), environment: "employer".into(), repos: vec!["r1".into()] },
            arbitre_memory::record::Project { name: "q".into(), environment: "personal".into(), repos: vec!["r2".into()] },
        ];
        let mut acknowledged: Vec<(usize, String, String)> = Vec::new();
        for (n, (who, proj)) in plan.iter().enumerate() {
            let seed = format!("seed{n}");
            let ctx = Ctx::new(&clock, Author::CliUser, &seed);
            let token = format!("{n:06}tok");
            let req = AssertReq {
                kinds: vec!["finding".into()],
                statement: format!("claim {token} from session {who}"),
                concerns: vec![],
                links: vec![],
                attest: bulk_attest(),
            };
            let id = ready(ops::assert(&sessions[*who], &ctx, &projects[*proj], &req)).unwrap();
            acknowledged.push((*proj, token, id));
        }
        for (proj, token, id) in &acknowledged {
            for s in &sessions {
                let q = Search { words: token.clone(), ..Search::default() };
                let found = ready(ops::search(s, &projects[*proj].scope(), &q)).unwrap();
                prop_assert_eq!(found.results.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), vec![id.as_str()]);
                let other = ready(ops::search(s, &projects[1 - *proj].scope(), &q)).unwrap();
                prop_assert!(other.results.is_empty());
            }
        }
    }
}

#[test]
fn exactly_one_page_has_no_next_token_and_one_more_has() {
    // row 16 boundary
    let dir = tmp("boundary");
    let s = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let p = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec!["r1".into()],
    };
    let add = |i: usize| {
        let seed = format!("b{i}");
        let ctx = Ctx::new(&clock, Author::CliUser, &seed);
        let req = AssertReq {
            kinds: vec!["finding".into()],
            statement: format!("boundary claim {i}"),
            concerns: vec![],
            links: vec![],
            attest: bulk_attest(),
        };
        ready(ops::assert(&s, &ctx, &p, &req)).unwrap();
    };
    let q = Search {
        words: "boundary".into(),
        ..Search::default()
    };
    (0..20).for_each(add);
    let found = ready(ops::search(&s, &p.scope(), &q)).unwrap();
    assert_eq!((found.results.len(), found.next), (20, None));
    add(20);
    let found = ready(ops::search(&s, &p.scope(), &q)).unwrap();
    assert_eq!(found.results.len(), 20);
    assert!(found.next.is_some());
}
#[test]
fn local_cli_is_unbounded_in_memory() {
    let w = world("local-cli");
    declare(&w.store, "other", "personal", &["r9"]);
    let args = [
        "memory",
        "assert",
        "--project",
        "other",
        "--kinds",
        "finding",
        "--statement",
        "written without a session",
        "--json",
    ];
    let mut c = on(&w.store, &[], &args);
    c.current_dir(&w.elsewhere).env_remove("ARBITRE_SESSION");
    let r = run(&mut c);
    assert_eq!(r.code, 0, "{}", r.stdout);
    assert!(success(&doc(&r))["id"].as_str().is_some());
}
