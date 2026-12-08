//! ST-54: `arbitre inbox` through the binary: off until enabled, then add, list, triage.
mod support;

use support::*;

#[test]
fn inbox_is_on_by_default_and_off_once_disabled_then_adds_lists_and_triages() {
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

    let t = call(&["inbox", "triage", "--id", &id, "--to", "backlog"]);
    assert_eq!(t.code, 0, "{}", t.stdout);
    assert_eq!(success(&doc(&t))["status"], "backlog");
    assert_eq!(
        success(&doc(&call(&["inbox", "list"])))["frictions"]
            .as_array()
            .expect("list")
            .len(),
        0
    );

    let bogus = call(&["inbox", "triage", "--id", &id, "--to", "bogus"]);
    assert_eq!(bogus.code, 2, "{}", bogus.stderr);

    let again = call(&["inbox", "triage", "--id", &id, "--to", "backlog"]);
    assert_ne!(again.code, 0);
    assert_eq!(failure(&doc(&again)).2, "friction_triaged");
}
