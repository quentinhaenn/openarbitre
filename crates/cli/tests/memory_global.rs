//! ST-55: the global scope, the read rule, the gesture link (matrix rows 1 to 4, 8 to 16, 18).
mod support;

use serde_json::Value as Json;
use support::memory::*;
use support::*;

fn proven(id: &str, token: &str) -> Vec<(String, String)> {
    vec![
        ("ARBITRE_SESSION".into(), id.into()),
        ("ARBITRE_SESSION_TOKEN".into(), token.into()),
    ]
}

fn vars(who: &[(String, String)]) -> Vec<(&str, &str)> {
    who.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

fn count(d: &Json) -> usize {
    d["results"].as_array().unwrap().len()
}

fn search(f: &Fx, who: &[(String, String)], scope: &str, extra: &[&str]) -> (i32, Json) {
    let mut a = vec!["memory", "search", "--project", scope, "--words", "solid"];
    a.extend(extra);
    f.mem(&vars(who), &f.elsewhere, &a)
}

fn code(d: &Json) -> String {
    failure(d).2
}

fn assert_in(f: &Fx, who: &[(String, String)], scope: &str, extra: &[&str]) -> (i32, Json) {
    let mut a = vec![
        "memory",
        "assert",
        "--project",
        scope,
        "--kinds",
        "convention",
    ];
    a.extend(["--statement", "apply SOLID with restraint"]);
    a.extend(extra);
    f.mem(&vars(who), &f.elsewhere, &a)
}

#[test]
fn the_pilot_keeps_global_notes_apart_from_projects_and_environments() {
    // rows 1 to 4, 13, 14
    let f = fx("global-pilot");
    let (c, d) = assert_in(&f, &[], "global:employer", &["--concerns", "gesture:rq1"]);
    assert_eq!(c, 0, "{d}");
    assert_eq!(count(&search(&f, &[], "global:employer", &[]).1), 1);
    for other in ["p", "global:personal"] {
        assert_eq!(count(&search(&f, &[], other, &[]).1), 0, "{other}");
    }
    let (c, d) = assert_in(&f, &[], "global", &[]);
    assert_eq!((c, code(&d).as_str()), (1, "memory_invalid"), "row 4");
    let (c, d) = f.mem(&[], &f.elsewhere, &["memory", "search", "--words", "x"]);
    assert_eq!(
        (c, code(&d).as_str()),
        (1, "memory_scope_required"),
        "row 14"
    );
    assert!(
        d["error"]["message"]
            .as_str()
            .unwrap()
            .contains("global:personal"),
        "{d}"
    );
    let (c, d) = search(&f, &[], "p,global:employer", &[]);
    assert_eq!(
        (c, code(&d).as_str()),
        (1, "memory_project_unknown"),
        "row 15"
    );
}

#[test]
fn a_gesture_link_finds_the_note_exactly_and_is_never_stale() {
    // rows 16 to 19
    let f = fx("global-gesture");
    let id = assert_in(&f, &[], "global:employer", &["--concerns", "gesture:rq1"]).1["id"]
        .as_str()
        .unwrap()
        .to_string();
    let hit = |g: &str| search(&f, &[], "global:employer", &["--concerns", g]);
    assert_eq!(count(&hit("gesture:rq1").1), 1);
    assert_eq!(count(&hit("gesture:rq").1), 0, "prefix is not a match");
    let (c, d) = hit("gesture:");
    assert_eq!((c, code(&d).as_str()), (1, "memory_locator_invalid"));
    let r = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "read",
            "--project",
            "global:employer",
            "--id",
            &id,
        ],
    );
    assert_eq!(r["freshness"], "no_path");
    let (c, d) = assert_in(&f, &[], "global:employer", &["--concerns", "gesture: "]);
    assert_eq!(
        (c, code(&d).as_str()),
        (1, "memory_locator_invalid"),
        "row 19"
    );
}

#[test]
fn a_launched_session_reads_global_never_writes_it_nor_reads_another_project() {
    // rows 8 to 11
    let f = fx("global-session");
    let other = f.repo("other");
    f.declare("q", &[&other]);
    assert_eq!(assert_in(&f, &[], "global:employer", &[]).0, 0);
    assert_eq!(assert_in(&f, &[], "q", &[]).0, 0);
    let (id, token) = f.launch("c0");
    let me = proven(&id, &token);

    for scope in ["global", "global:employer"] {
        assert_eq!(count(&search(&f, &me, scope, &[]).1), 1, "{scope}");
    }
    for scope in ["global:personal", "q"] {
        let (c, d) = search(&f, &me, scope, &[]);
        assert_eq!(
            (c, code(&d).as_str()),
            (1, "memory_scope_forbidden"),
            "{scope}"
        );
    }
    let (c, d) = assert_in(&f, &me, "global", &[]);
    assert_eq!((c, code(&d).as_str()), (1, "memory_scope_forbidden"));
    let classify = [
        "memory",
        "classify",
        "--project",
        "global:employer",
        "--locator",
        "gesture:rq1",
        "--class",
        "decision",
    ];
    let (c, d) = f.mem(&vars(&me), &f.elsewhere, &classify);
    assert_eq!((c, code(&d).as_str()), (1, "memory_scope_forbidden"));
    assert_eq!(
        count(&search(&f, &[], "global:employer", &[]).1),
        1,
        "nothing written"
    );
    assert_eq!(
        assert_in(&f, &me, "p", &[]).0,
        0,
        "own project still writable"
    );
}

#[test]
fn a_launched_session_neither_confirms_nor_corrects_nor_reconciles_global() {
    let f = fx("global-session-writes");
    let id = assert_in(&f, &[], "global:employer", &[]).1["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (sid, token) = f.launch("c0");
    let me = proven(&sid, &token);
    for args in [
        vec!["memory", "confirm", "--id", &id],
        vec!["memory", "correct", "--id", &id, "--statement", "x"],
        vec!["memory", "reconcile"],
    ] {
        let mut a = args.clone();
        a.extend(["--project", "global:employer"]);
        let (c, d) = f.mem(&vars(&me), &f.elsewhere, &a);
        assert_eq!(
            (c, code(&d).as_str()),
            (1, "memory_scope_forbidden"),
            "{args:?}"
        );
    }
}

#[test]
fn a_global_note_cites_a_declared_file_but_no_session() {
    // rows 6, 7
    let f = fx("global-cite");
    let file = f.file();
    let (c, d) = assert_in(&f, &[], "global:employer", &["--concerns", &file]);
    assert_eq!(c, 0, "{d}");
    let (c, d) = assert_in(&f, &[], "global:employer", &["--concerns", "session:s1"]);
    assert_eq!(
        (c, code(&d).as_str()),
        (1, "memory_locator_invalid"),
        "row 6"
    );
}

#[test]
fn a_launched_session_cannot_withdraw_a_global_note() {
    // ST-55 with the by-id scope check of #177
    let f = fx("global-withdraw");
    let id = assert_in(&f, &[], "global:employer", &[]).1["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (sid, token) = f.launch("c0");
    let me = proven(&sid, &token);
    for action in ["withdraw", "restore"] {
        let (c, d) = f.mem(&vars(&me), &f.elsewhere, &["memory", action, "--id", &id]);
        assert_eq!((c, code(&d).as_str()), (1, "memory_not_found"), "{action}");
    }
    let r = f.ok(
        &[],
        &f.elsewhere,
        &[
            "memory",
            "read",
            "--project",
            "global:employer",
            "--id",
            &id,
        ],
    );
    assert_eq!(r["withdrawn"], false);
}
