use std::time::Instant;

use arbitre_core::*;
use arbitre_memory::answer;
use arbitre_memory::fresh::Freshness;
use arbitre_memory::ops::{self, AssertReq, Ctx, Search, Summary};
use arbitre_memory::record::{Attest, Out, Scope, Trace};
use arbitre_plan::Plan;
use arbitre_sources::git::Git;
use arbitre_sqlite::{Options, SqliteStore};

fn attest() -> Attest {
    Attest {
        author: "bulk".into(),
        verified: false,
        tool: None,
        revision: Some("abc".into()),
        fingerprints: None,
    }
}

fn gesture(i: usize) -> ItemOp {
    ItemOp::Create {
        id: None,
        kind: ItemType::Gesture,
        title: format!("gesture {i}"),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    }
}

/// 1,000 pieces of knowledge (a third withdrawn, two edges each) and 3 gestures; times the stack,
/// a search, a reading and one more assertion; then (ST-42) a search page with freshness, real git
/// fingerprints of 20 files, and a write adding a single-valued constraint over the data. Numbers
/// go to `docs/decisions/ST-41-memory.md` and `ST-42-memory-vocabulary.md`.
#[test]
#[ignore = "ST-41 T-7, ST-42 T-9: local measurement, prints the times; run by hand"]
fn display_times_on_1000_pieces_of_knowledge() {
    let dir = std::env::temp_dir().join(format!("arbitre-memory-cost-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let scope = Scope {
        project: "p".into(),
        environment: "employer".into(),
    };
    let by_agents = ModuleStore::new(&store, "agents", Author::Assistant, &clock);
    ready(by_agents.apply_items(&[], &(0..3).map(gesture).collect::<Vec<_>>())).unwrap();

    let mut out = Out::new(Author::System);
    let mut creates = Vec::new();
    for i in 0..1000 {
        let id = format!("kb{i:04}");
        creates.push(ItemOp::Create {
            id: Some(id.clone()),
            kind: ItemType::Knowledge,
            title: format!("common statement number {i} about caching and sessions"),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![],
        });
        out.knowledge(&id, &scope, &["finding".into()], None);
        out.attestation(&format!("at{i:04}"), &id, &attest(), 1);
        out.attestation(&format!("bt{i:04}"), &id, &attest(), 2);
        out.edge(&format!("e{i:04}"), "concerns", &id, "file", "x");
        out.edge(&format!("f{i:04}"), "kind_of", &id, "trap", "x");
        if i % 3 == 0 {
            out.trace(
                &id,
                &Trace {
                    withdrawn: true,
                    by: "s".into(),
                    at: 2,
                },
            );
        }
    }
    let t = Instant::now();
    ready(apply_items(
        &store,
        &clock,
        Author::System,
        Actor::Foundation,
        out.changes,
        &creates,
        &[],
    ))
    .expect("1,000 pieces");
    println!("write of 1,000 pieces in one batch: {:?}", t.elapsed());

    let ctx = Context {
        author: Author::CliUser,
        clock: &clock,
        store: ModuleStore::new(&store, "plan", Author::CliUser, &clock),
        ai: None,
        caller: None,
    };
    for name in ["plan.list", "plan.list", "plan.now", "plan.now"] {
        let t = Instant::now();
        let input = Value::Object(Default::default());
        ready(Module::<SqliteStore>::execute(&Plan, name, input, &ctx)).expect(name);
        println!("{name}: {:?}", t.elapsed());
    }
    let q = Search {
        words: "caching".into(),
        ..Search::default()
    };
    for _ in 0..3 {
        let t = Instant::now();
        let found = ready(ops::search(&store, &scope, &q)).unwrap();
        println!(
            "search, first page of {}: {:?}",
            found.results.len(),
            t.elapsed()
        );
    }
    let t = Instant::now();
    ready(ops::read(&store, &scope, "kb0001")).unwrap();
    println!("read of one piece: {:?}", t.elapsed());
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec!["r1".into()],
    };
    let req = AssertReq {
        kinds: vec!["finding".into()],
        statement: "one more claim about caching".into(),
        concerns: vec![],
        links: vec![],
        attest: attest(),
    };
    let ctx = Ctx::new(&clock, Author::CliUser, "cost");
    let t = Instant::now();
    ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    println!("one more assertion (reconcile included): {:?}", t.elapsed());

    let stamp = |b: &[&Summary]| b.iter().map(|_| Freshness::UpToDate).collect::<Vec<_>>();
    let t = Instant::now();
    let found = ready(ops::search_with(&store, &scope, &q, &stamp)).unwrap();
    println!(
        "search page of {} with freshness stamped: {:?}",
        found.results.len(),
        t.elapsed()
    );

    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()
            .unwrap();
        assert!(ok.success(), "{args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.name", "t"]);
    git(&["config", "user.email", "t@example.com"]);
    let paths: Vec<String> = (0..20).map(|i| format!("f{i}.txt")).collect();
    for p in &paths {
        std::fs::write(repo.join(p), "content").unwrap();
    }
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "files"]);
    let root = repo.display().to_string();
    for (label, place) in [
        ("default branch", Place::Default),
        ("copy", Place::Copy(root.clone())),
    ] {
        let t = Instant::now();
        ready(Git.fingerprints(&root, &place, &paths)).unwrap();
        println!("fingerprints of 20 files, {label}: {:?}", t.elapsed());
    }

    let mut more = Out::new(Author::System);
    for i in 0..1000 {
        let (from, to) = (format!("kb{i:04}"), format!("kb{:04}", (i + 1) % 1000));
        more.edge(
            &format!("d{i:04}"),
            "depends_on",
            &from,
            &to,
            &format!("at{i:04}"),
        );
    }
    for i in 0..10 {
        // active pieces only: a third are withdrawn (every id divisible by 3)
        let (from, to) = (
            format!("kb{:04}", 3 * i + 1),
            format!("kb{:04}", 500 + 3 * i),
        );
        more.edge(
            &format!("g{i:04}"),
            "depends_on",
            &from,
            &to,
            &format!("at{i:04}"),
        );
    }
    ready(apply_items(
        &store,
        &clock,
        Author::System,
        Actor::Foundation,
        more.changes,
        &[],
        &[],
    ))
    .unwrap();
    let ctx = Ctx::new(&clock, Author::UiUser, "constraint");
    let t = Instant::now();
    let entry = arbitre_memory::tbox::Entry::relation("depends_on", &[], &[], true);
    ready(answer::set_entry(&store, &ctx, entry)).unwrap();
    println!(
        "a single-valued constraint over 1,000 edges, {} questions raised: {:?}",
        ready(answer::questions(&store)).unwrap().len(),
        t.elapsed()
    );
    std::fs::remove_dir_all(dir).ok();
}
