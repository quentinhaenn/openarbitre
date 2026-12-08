//! ST-101: `arbitre.item.project` through the real binary, real directories (so `same_dir` runs).
mod support;

use serde_json::Value as Json;
use support::memory::*;

fn plan_add(f: &Fx, extra: &[&str]) -> String {
    let mut a = vec!["plan", "add", "--title", "t"];
    a.extend(extra);
    f.ok(&[], &f.elsewhere, &a)["id"].as_str().unwrap().into()
}

fn read(f: &Fx, id: &str) -> Json {
    let d = f.ok(&[], &f.elsewhere, &["item", "project"]);
    let rows = d["items"].as_array().unwrap();
    let r = rows.iter().find(|r| r["id"] == id);
    r.unwrap_or_else(|| panic!("no row {id}: {d}")).clone()
}

fn gist(r: &Json) -> (String, String, String, bool) {
    let s = |k: &str| r[k].as_str().unwrap().to_string();
    (
        s("project"),
        s("environment"),
        s("basis"),
        r["project_unknown"] == true,
    )
}

fn deposit(f: &Fx, who: &[(&str, &str)], repo: &str, title: &str) -> String {
    let copy = f.c.copy();
    let mut a = vec!["agents", "gesture", "authorize", "--tool", "claude"];
    a.extend(["--repo", repo, "--copy", &copy, "--title", title]);
    a.extend([
        "--command",
        "gh pr merge 36",
        "--object",
        "code_review:acme/app#36",
    ]);
    f.ok(who, &f.elsewhere, &a)["id"].as_str().unwrap().into()
}

#[test]
fn an_item_knows_its_project_stored_or_derived_from_its_repository() {
    let f = fx("itemproject");
    f.ok(&[], &f.elsewhere, &["module", "enable", "--module", "plan"]);
    let other = f.repo("other");
    f.declare("q", &[&other]);

    // stored: set, and the environment is read from the project
    let stored = plan_add(&f, &["--project", "q"]);
    assert_eq!(
        gist(&read(&f, &stored)),
        ("q".into(), "employer".into(), "set".into(), false)
    );
    let none = plan_add(&f, &[]);
    assert_eq!(
        gist(&read(&f, &none)),
        ("".into(), "".into(), "none".into(), false)
    );
    let ghost = plan_add(&f, &["--project", "ghost"]);
    assert_eq!(
        gist(&read(&f, &ghost)),
        ("ghost".into(), "".into(), "set".into(), true)
    );

    // the pilot changes it; an edit without `project` keeps it
    f.ok(
        &[],
        &f.elsewhere,
        &["plan", "edit", "--id", &none, "--project", "p"],
    );
    assert_eq!(read(&f, &none)["project"], "p");
    f.ok(
        &[],
        &f.elsewhere,
        &["plan", "edit", "--id", &none, "--priority", "high"],
    );
    assert_eq!(read(&f, &none)["project"], "p");
    f.ok(
        &[],
        &f.elsewhere,
        &["plan", "edit", "--id", &none, "--remove-project", "yes"],
    );
    assert_eq!(read(&f, &none)["basis"], "none");

    // derived: a symlink to the project's copy is the same directory
    let link = f.dir.join("link");
    std::os::unix::fs::symlink(f.c.copy(), &link).unwrap();
    let declared = deposit(&f, &[], link.to_str().unwrap(), "Merge link");
    assert_eq!(
        gist(&read(&f, &declared)),
        ("p".into(), "employer".into(), "declared".into(), false)
    );

    // the verified session's repo beats the declared one
    let (s, t) = f.launch("c1");
    let who = [
        ("ARBITRE_SESSION", s.as_str()),
        ("ARBITRE_SESSION_TOKEN", t.as_str()),
    ];
    let proven = deposit(&f, &who, &other, "Merge proven");
    assert_eq!(
        gist(&read(&f, &proven)),
        ("p".into(), "employer".into(), "proven".into(), false)
    );

    // a repository removed from its project gives none
    let moved = f.repo("moved");
    f.declare("p", &[&moved]);
    assert_eq!(read(&f, &declared)["basis"], "none");
}
