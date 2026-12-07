//! ST-A1 T-8, T-9: pilot-only actions are hidden from the CLI and refused on an explicit call
//! (specs RG-STA1-9.2 to 9.4; matrix US-9 rows 2, 3, 3b).
mod support;

use std::path::PathBuf;

use support::*;

/// Command words of every pilot-only action of the build.
const PILOT_CALLS: [&[&str]; 6] = [
    &["fake-a", "approve"],
    &["item", "done", "--id", "x"],
    &["item", "reopen", "--id", "x"],
    &["item", "choose", "--id", "x", "--option", "a"],
    &["item", "answer", "--id", "x", "--option", "plan:2099-01-01"],
    &["settings", "set", "--key", "arbitre.x", "--value", "1"],
];

fn store(tag: &str) -> PathBuf {
    let s = tmp(tag).join("arbitre.db");
    let on = |args: &[&str]| run(&mut on(&s, &[], args));
    for m in ["fake-a", "fake-b"] {
        assert_eq!(on(&["module", "enable", "--module", m]).code, 0);
    }
    s
}

fn call(s: &std::path::Path, args: &[&str]) -> Run {
    run(&mut on(s, &[], &[args, &["--json"]].concat()))
}

fn help(s: &std::path::Path, path: &[&str]) -> String {
    let r = run(&mut on(s, &[], &[path, &["--help"]].concat()));
    assert_eq!(r.code, 0, "{path:?}: {}", r.stderr);
    r.stdout
}

#[test]
fn pilot_only_actions_are_absent_from_help_at_every_level() {
    // Matrix US-9 row 2.
    let s = store("pilot-help");
    let root = help(&s, &[]);
    assert!(!root.contains("settings"), "{root}");
    for (path, word) in [
        (&["fake-a"][..], "approve"),
        (&["item"], "done"),
        (&["item"], "reopen"),
        (&["item"], "choose"),
        (&["item"], "answer"),
    ] {
        let text = help(&s, path);
        assert!(!text.contains(word), "{path:?} shows {word}: {text}");
    }
    assert!(
        help(&s, &["fake-a"]).contains("put"),
        "ordinary actions stay"
    );
}

#[test]
fn module_list_hides_pilot_only_actions() {
    let s = store("pilot-list");
    let r = call(&s, &["module", "list"]);
    let d = success(&doc(&r));
    let names: Vec<&str> = d["modules"]
        .as_array()
        .expect("modules")
        .iter()
        .flat_map(|m| m["actions"].as_array().expect("actions"))
        .map(|a| a["name"].as_str().expect("name"))
        .collect();
    assert!(names.contains(&"fake-a.put"));
    assert!(!names.contains(&"fake-a.approve"), "{names:?}");
}

#[test]
fn an_explicit_call_is_refused_before_parsing_and_writes_nothing() {
    // Matrix US-9 row 3: exit 1, `pilot_only`, even with missing options or help.
    let s = store("pilot-refuse");
    let before = snapshot(&s);
    for args in PILOT_CALLS {
        let r = call(&s, args);
        assert_eq!(r.code, 1, "{args:?}: {}", r.stdout);
        assert_eq!(failure(&doc(&r)).2, "pilot_only", "{args:?}");
        let bare = [&args[..2], &["--json"]].concat();
        let r = run(&mut on(&s, &[], &bare));
        assert_eq!((r.code, failure(&doc(&r)).2.as_str()), (1, "pilot_only"));
        let h = call(&s, &[args[0], args[1], "--help"]);
        assert_eq!((h.code, failure(&doc(&h)).2.as_str()), (1, "pilot_only"));
    }
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_disabled_module_gives_not_enabled_first() {
    // Matrix US-9 row 3b (DA F-6).
    let s = store("pilot-disabled");
    assert_eq!(
        call(&s, &["module", "disable", "--module", "fake-a"]).code,
        0
    );
    let r = call(&s, &["fake-a", "approve"]);
    assert_eq!(r.code, 4);
    assert_eq!(failure(&doc(&r)).2, "module_not_enabled");
}

#[test]
fn the_test_action_lists_the_pilot_only_names_of_the_catalogue() {
    // P-5: what conformance reads.
    let s = store("pilot-names");
    let d = success(&doc(&call(&s, &["test", "pilot-actions"])));
    let got: Vec<&str> = d["names"]
        .as_array()
        .expect("names")
        .iter()
        .map(|n| n.as_str().expect("name"))
        .collect();
    let want = [
        "agents.chantier.abandon",
        "agents.chantier.amend",
        "agents.chantier.cycle-set",
        "agents.chantier.decide",
        "agents.chantier.reopen",
        "agents.chantier.settle",
        "agents.epic.drop",
        "agents.gesture.defer",
        "agents.gesture.done",
        "agents.gesture.grant",
        "agents.gesture.interrupt",
        "agents.gesture.revoke",
        "agents.gesture.send-back",
        "agents.gesture.sub-add",
        "agents.gesture.tick",
        "agents.orchestrator.pass",
        "agents.orchestrator.retire",
        "agents.orchestrator.start",
        "agents.role.set",
        "agents.session.attach",
        "agents.session.send",
        "agents.settings.exec-limit",
        "agents.settings.get",
        "agents.settings.session-limit",
        "agents.settings.set",
        "agents.story.draft",
        "arbitre.calendar.connect",
        "arbitre.calendar.connection",
        "arbitre.calendar.disconnect",
        "arbitre.dirs.list",
        "arbitre.environment.calendars.set",
        "arbitre.item.answer",
        "arbitre.item.choose",
        "arbitre.item.done",
        "arbitre.item.reopen",
        "arbitre.memory.answer",
        "arbitre.memory.project.set",
        "arbitre.memory.question.list",
        "arbitre.memory.question.show",
        "arbitre.memory.seen",
        "arbitre.memory.vocabulary.remove",
        "arbitre.memory.vocabulary.set",
        "arbitre.module.switch",
        "arbitre.settings.set",
        "arbitre.source.answer",
        "arbitre.source.suspect",
        "fake-a.approve",
        "fake-b.approve",
        "prs.account.connect",
        "prs.account.connection",
        "prs.account.set",
        "prs.merge",
    ];
    assert_eq!(got, want);
}
