use std::time::Instant;

use arbitre_core::*;
use arbitre_memory::answer;
use arbitre_memory::fresh::Freshness;
use arbitre_memory::ops::{self, AssertReq, Ctx, Search, Summary};
use arbitre_memory::reconcile::Snap;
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
        principal: Principal::LocalCli,
    };
    for name in ["plan.list", "plan.list", "plan.now", "plan.now"] {
        let t = Instant::now();
        let input = Value::Object(Default::default());
        ready(Module::<SqliteStore>::execute(
            &Plan::default(),
            name,
            input,
            &ctx,
        ))
        .expect(name);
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

/// ST-62: the median of `reps` runs of `f`, in microseconds.
fn median_us(reps: usize, mut f: impl FnMut()) -> u128 {
    let mut t: Vec<u128> = (0..reps)
        .map(|_| {
            let s = Instant::now();
            f();
            s.elapsed().as_micros()
        })
        .collect();
    t.sort_unstable();
    t[reps / 2]
}

fn probe(i: usize, category: &str, id: &str, fields: &[&str]) -> Vec<LocalChange> {
    fields
        .iter()
        .map(|f| LocalChange {
            record: RecordId {
                module: "arbitre".into(),
                category: category.into(),
                id: format!("{id}{i}"),
            },
            change: Change::field(f, b"\"x\""),
            author: Author::System,
        })
        .collect()
}

/// ST-62: one assertion on 1,000 and 5,000 pieces, and where its time goes. Numbers go to
/// `docs/decisions/ST-42-memory-vocabulary.md`.
#[test]
#[ignore = "ST-62: local measurement, prints the times; run by hand"]
fn assertion_cost_by_size_of_the_store() {
    let scope = Scope {
        project: "p".into(),
        environment: "employer".into(),
    };
    let project = arbitre_memory::record::Project {
        name: "p".into(),
        environment: "employer".into(),
        repos: vec!["r1".into()],
    };
    for n in [1000usize, 5000] {
        let dir =
            std::env::temp_dir().join(format!("arbitre-assert-cost-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
        let clock = SimClock::new(1_800_000_000_000);
        let mut out = Out::new(Author::System);
        let mut creates = Vec::new();
        for i in 0..n {
            let id = format!("kb{i:05}");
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
            out.attestation(&format!("at{i:05}"), &id, &attest(), 1);
            out.attestation(&format!("bt{i:05}"), &id, &attest(), 2);
            out.edge(&format!("e{i:05}"), "concerns", &id, "file", "x");
            out.edge(&format!("f{i:05}"), "kind_of", &id, "trap", "x");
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
        ready(apply_items(
            &store,
            &clock,
            Author::System,
            Actor::Foundation,
            out.changes,
            &creates,
            &[],
        ))
        .unwrap();
        // The vocabulary answers a store like this one reconciles in full once.
        let ctx = Ctx::new(&clock, Author::CliUser, "warm");
        ready(ops::reconcile(&store, &ctx, "user")).unwrap();

        let mut k = 0;
        let mut req = || {
            k += 1;
            AssertReq {
                kinds: vec!["finding".into()],
                statement: format!("one more claim about caching {k}"),
                concerns: vec![],
                links: vec![],
                attest: attest(),
            }
        };
        let mut seq = 0;
        let total = median_us(5, || {
            seq += 1;
            let seed = format!("cost-{n}-{seq}");
            let ctx = Ctx::new(&clock, Author::CliUser, Box::leak(seed.into_boxed_str()));
            clock.advance(1);
            ready(ops::assert(&store, &ctx, &project, &req())).unwrap();
        });
        println!("n={n} one assertion: {total} us");

        // The same events a write raises, to time the reconcile read and compute on their own.
        let mut probe_out = Out::new(Author::CliUser);
        probe_out.knowledge("zz-new", &scope, &["finding".into()], None);
        probe_out.attestation("zz-att", "zz-new", &attest(), 3);
        probe_out.edge("zz-e", "kind_of", "zz-new", "trap", "zz-att");
        let load = median_us(5, || {
            ready(Snap::load_part(&store, &probe_out.events))
                .unwrap()
                .unwrap();
        });
        let (mut snap, part) = ready(Snap::load_part(&store, &probe_out.events))
            .unwrap()
            .unwrap();
        let titles = std::collections::BTreeMap::new();
        let ctx = Ctx::new(&clock, Author::CliUser, "plan");
        snap.apply(&probe_out.events, &titles);
        let compute = median_us(5, || {
            let _ = snap.plan("user", &ctx, &Default::default(), Some(&part));
        });
        println!("n={n} reconcile read (load_part): {load} us, compute (plan): {compute} us");
        let full = median_us(3, || {
            ready(Snap::load(&store)).unwrap();
        });
        println!("n={n} the full pass would read (Snap::load): {full} us");
        let items = median_us(5, || {
            ready(read_items(&store)).unwrap();
        });
        println!("n={n} apply_items scan of the items (read_items): {items} us");

        let mut i = 0;
        let mut write = |category: &str, fields: &[&str]| {
            median_us(7, || {
                i += 1;
                ready(store.apply_local(
                    1_800_000_001_000 + i as u64,
                    &probe(i, category, "p", fields),
                ))
                .unwrap();
            })
        };
        let records = 5 * n;
        let rebuild_facets = median_us(1, || store.rebuild_facets().unwrap());
        let rebuild_text = median_us(1, || store.rebuild_index().unwrap());
        println!(
            "n={n} index upkeep per record, from a rebuild of {records} records: facets {} us, text index {} us (knowledge and item only)",
            rebuild_facets / records as u128,
            rebuild_text / records as u128
        );
        let six = [
            "knowledge_id",
            "author",
            "verified",
            "at",
            "revision",
            "tool",
        ];
        let floor = write("probe", &["a"]);
        let plain = write("probe", &six);
        let facets = write("attestation", &six);
        println!(
            "n={n} commit floor (1 field, fsync): {floor} us; 6 fields, no index: {plain} us; 6 fields of an attestation (facet upkeep): {facets} us"
        );
        let mut j = 0;
        let item = median_us(5, || {
            j += 1;
            let one = ItemOp::Create {
                id: Some(format!("zi{j}")),
                kind: ItemType::Knowledge,
                title: format!("fts probe {j}"),
                recipient: Recipient::Pilot,
                origin_object: None,
                parent: None,
                due: None,
                on_behalf_of_user: false,
                options: vec![],
            };
            clock.advance(1);
            ready(apply_items(
                &store,
                &clock,
                Author::System,
                Actor::Foundation,
                vec![],
                &[one],
                &[],
            ))
            .unwrap();
        });
        println!(
            "n={n} apply_items of one item create (scan, plan, commit, text upkeep): {item} us"
        );
        std::fs::remove_dir_all(dir).ok();
    }
}
