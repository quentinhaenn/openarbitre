//! ST-54: `arbitre inbox` through the binary: off until enabled, then add, list; triage and edit refused (ST-94).
mod support;

use support::*;

#[test]
fn inbox_is_on_by_default_and_off_once_disabled_then_adds_and_lists() {
    let home = tmp("inbox-flow");
    let call = |args: &[&str]| on_home(&home, args, true);
    assert_eq!(call(&["inbox", "list"]).code, 0, "on by default");
    assert_eq!(call(&["module", "disable", "--module", "inbox"]).code, 0);
    assert_eq!(call(&["inbox", "list"]).code, 4, "off once disabled");
    assert_eq!(call(&["module", "enable", "--module", "inbox"]).code, 0);

    let added = call(&[
        "inbox",
        "add",
        "--text",
        "Today is slow",
        "--screen",
        "today",
        "--project",
        "arbitre",
    ]);
    assert_eq!(added.code, 0, "{}", added.stdout);
    let e = success(&doc(&added));
    assert_eq!(e["status"], "new");
    assert_eq!(e["screen"], "today");
    let id = e["id"].as_str().expect("id").to_string();

    let listed = success(&doc(&call(&["inbox", "list"])));
    assert_eq!(listed["frictions"][0]["id"], id.as_str());
    assert_eq!(listed["frictions"][0]["text"], "Today is slow");

    // ST-94: triage and edit are pilot gestures, refused at the CLI and writing nothing.
    for args in [
        &["inbox", "triage", "--id", &id, "--to", "backlog"][..],
        &["inbox", "edit", "--id", &id, "--text", "x"],
        &["inbox", "accept", "--ids", &id, "--stamps", "1"],
        &["inbox", "dismiss", "--ids", &id],
        &["inbox", "delete", "--ids", &id],
    ] {
        let r = call(args);
        assert_eq!(
            (r.code, failure(&doc(&r)).2.as_str()),
            (1, "pilot_only"),
            "{args:?}"
        );
    }
    let listed = success(&doc(&call(&["inbox", "list"])));
    assert_eq!(listed["frictions"][0]["status"], "new");
    assert_eq!(listed["frictions"][0]["text"], "Today is slow");
}
