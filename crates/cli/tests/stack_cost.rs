//! ST-06 T-10: wall time of `plan list` and `plan now` on 1,000 items through the SQLite adapter
//! (RG-ST06-G.2). Run by hand: `cargo test --release -p arbitre --test stack_cost -- --ignored --nocapture`.

use std::time::Instant;

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_sqlite::{Options, SqliteStore};

#[test]
#[ignore = "ST-06 T-10: local measurement, prints the times; run by hand"]
fn list_and_now_on_1000_items() {
    let dir = std::env::temp_dir().join(format!("arbitre-stack-cost-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = SqliteStore::open(&dir.join("arbitre.db"), &Options::default()).unwrap();
    let clock = SimClock::new(1_768_485_900_000);
    let by_agents = ModuleStore::new(&store, "agents", Author::Assistant, &clock);
    let creates: Vec<ItemOp> = (0..1000)
        .map(|i| ItemOp::Create {
            id: None,
            kind: ItemType::Gesture,
            title: format!("item {i}"),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![],
        })
        .collect();
    ready(by_agents.apply_items(&[], &creates)).expect("1,000 items");
    let ctx = Context {
        projects: &[],
        author: Author::CliUser,
        clock: &clock,
        store: ModuleStore::new(&store, "plan", Author::CliUser, &clock),
        ai: None,
        principal: Principal::LocalCli,
    };
    for name in ["plan.list", "plan.list", "plan.now", "plan.now"] {
        let t = Instant::now();
        ready(Module::<SqliteStore>::execute(
            &Plan::default(),
            name,
            Value::Object(Default::default()),
            &ctx,
        ))
        .expect(name);
        println!("{name}: {:?}", t.elapsed());
    }
    std::fs::remove_dir_all(dir).ok();
}
