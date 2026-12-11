//! ST-63 T-2: epics through the real binary (cases 1, 11, 14): declared and read by the CLI, `drop`
//! absent from it. The rule and action cases are in `crates/cli/src/wiring/agents_epic_tests.rs`.
mod support;

use support::agents::*;
use support::*;

#[test]
fn epics_are_declared_and_listed_and_drop_is_not_a_cli_command() {
    let f = ctx("epic-cli");
    f.own_repo();
    let repo = f.copy();
    let d = f.ok(&[
        "agents",
        "epic",
        "open",
        "--name",
        "epic-2",
        "--title",
        "Cockpit",
        "--milestone",
        "M1",
        "--repo",
        &repo,
        "--story",
        "ST-1=One",
        "--story",
        "ST-2=Two",
    ]);
    assert_eq!(
        (d["created"].clone(), d["stories"].clone()),
        (true.into(), 2.into())
    );
    let l = f.ok(&["agents", "epic", "list"]);
    let epics = l["epics"].as_array().unwrap();
    assert_eq!(epics.len(), 1);
    assert_eq!(epics[0]["name"], "epic-2");
    assert_eq!(epics[0]["stories"][1]["id"], "ST-2");
    assert_eq!(epics[0]["stories"][1]["title"], "Two");
    assert_eq!(
        f.refused(&["agents", "epic", "drop", "--epic", "epic-2"]),
        "pilot_only"
    );
    let help = run(&mut f.cmd(&["agents", "epic", "--help"], &[]));
    assert!(
        help.stdout.contains("open") && help.stdout.contains("list"),
        "{}",
        help.stdout
    );
    assert!(!help.stdout.contains("drop"), "{}", help.stdout);
    assert_eq!(
        f.ok(&["agents", "epic", "list"])["epics"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
