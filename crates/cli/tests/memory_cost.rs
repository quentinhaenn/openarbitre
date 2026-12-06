use std::time::Instant;

use arbitre_core::*;
use arbitre_memory::ops::{self, AssertReq, Ctx, Search};
use arbitre_memory::record::{Attest, Out, Scope, Trace};
use arbitre_plan::Plan;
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
/// a search, a reading and one more assertion. Numbers go to `docs/decisions/ST-41-memory.md`.
#[test]
#[ignore = "ST-41 T-7: local measurement, prints the times; run by hand"]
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
    let ctx = Ctx {
        clock: &clock,
        author: Author::CliUser,
        seed: "cost",
    };
    let t = Instant::now();
    ready(ops::assert(&store, &ctx, &project, &req)).unwrap();
    println!("one more assertion: {:?}", t.elapsed());
    std::fs::remove_dir_all(dir).ok();
}
