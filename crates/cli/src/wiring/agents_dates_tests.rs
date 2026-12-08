//! Tests of ST-86 PR 2 (RG-86-5.1, 5.2): literal expected values through the real store.

use super::chantier::tests::{Fx, fx, refused, txt};
use super::epic::{DROP, OPEN};
use super::roadmap::LEFT;
use super::*;

fn repo(f: &Fx, sub: &str) -> String {
    let p = f.dir.join(sub);
    std::fs::create_dir_all(&p).unwrap();
    p.to_str().unwrap().to_string()
}

fn epic(f: &Fx, name: &str, milestone: &str, repo: &str) {
    let kv = [
        ("name", name),
        ("title", name),
        ("milestone", milestone),
        ("repo", repo),
    ];
    f.run(OPEN, &kv, &[("story", &["ST-1=One"])]).unwrap();
    f.clock.advance(1);
}

fn set(f: &Fx, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
    f.run(SET, kv, &[])
}

fn left(f: &Fx) -> Value {
    f.run(LEFT, &[], &[]).unwrap()
}

fn list(v: &Value, k: &str) -> Vec<Value> {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::List(l)) => l.clone(),
            _ => vec![],
        },
        _ => vec![],
    }
}

/// `(milestone, target, after_end)` of block `b`, in the order served.
fn rows(out: &Value, b: usize) -> Vec<(String, String, Option<bool>)> {
    let ms = list(&list(out, "blocks")[b], "milestones");
    ms.iter()
        .map(|m| {
            let Value::Object(o) = m else { panic!() };
            let late = match o.get("after_end") {
                Some(Value::Bool(x)) => Some(*x),
                _ => None,
            };
            (txt(m, "milestone"), txt(m, "target"), late)
        })
        .collect()
}

#[test]
fn only_real_calendar_days_printed_back_identically_parse() {
    for ok in ["2026-12-20", "2028-02-29"] {
        assert_eq!(parse_date(ok).as_deref(), Some(ok));
    }
    for bad in [
        "2026-13-40",
        "2026-02-30",
        "2026-1-5",
        "2026-12-20T10:00",
        "",
        "20261220",
    ] {
        assert_eq!(parse_date(bad), None, "{bad}");
    }
}

#[test]
fn set_twice_then_clear_leaves_no_target_and_clearing_an_absent_one_is_fine() {
    let f = fx("dates-set");
    let r = repo(&f, "r1");
    epic(&f, "e", "Cockpit V1", &r);
    let out = set(&f, &[("milestone", "Cockpit V1"), ("target", "2026-12-20")]).unwrap();
    assert_eq!(txt(&out, "kind"), "milestone");
    assert_eq!(txt(&out, "key"), "Cockpit V1");
    assert_eq!(txt(&out, "date"), "2026-12-20");
    let again = set(&f, &[("milestone", "Cockpit V1"), ("target", "2026-12-20")]).unwrap();
    assert_eq!(again, out);
    assert_eq!(rows(&left(&f), 0)[0].1, "2026-12-20");
    let gone = set(&f, &[("milestone", "Cockpit V1"), ("target", "")]).unwrap();
    assert_eq!(txt(&gone, "date"), "");
    assert_eq!(rows(&left(&f), 0)[0].1, "");
    assert!(set(&f, &[("milestone", "Cockpit V1"), ("target", "")]).is_ok());
}

#[test]
fn a_bad_day_is_refused_and_the_record_is_kept() {
    let f = fx("dates-bad-day");
    epic(&f, "e", "M", &repo(&f, "r1"));
    set(&f, &[("milestone", "M"), ("target", "2026-12-20")]).unwrap();
    for bad in ["2026-13-40", "2026-1-5", "2026-12-20T10:00"] {
        assert_eq!(
            refused(set(&f, &[("milestone", "M"), ("target", bad)])),
            "date_invalid"
        );
    }
    assert_eq!(rows(&left(&f), 0)[0].1, "2026-12-20");
}

#[test]
fn a_key_without_its_date_is_not_a_clear() {
    let f = fx("dates-missing");
    let r = repo(&f, "r1");
    epic(&f, "e", "M", &r);
    set(&f, &[("milestone", "M"), ("target", "2026-12-20")]).unwrap();
    for kv in [
        vec![("milestone", "M")],
        vec![("repo", r.as_str())],
        vec![("target", "2026-12-20")],
        vec![],
        vec![
            ("milestone", "M"),
            ("target", "2026-12-20"),
            ("repo", r.as_str()),
            ("end", "2026-12-21"),
        ],
        vec![("milestone", "M"), ("end", "2026-12-20")],
        vec![("milestone", ""), ("target", "2026-12-20")],
    ] {
        assert_eq!(refused(set(&f, &kv)), "dates_invalid", "{kv:?}");
    }
    assert_eq!(rows(&left(&f), 0)[0].1, "2026-12-20", "record kept");
}

#[test]
fn unknown_keys_are_refused_case_and_trailing_slash_included() {
    let f = fx("dates-unknown");
    let r = repo(&f, "r1");
    epic(&f, "e", "Cockpit", &format!("{r}/"));
    assert_eq!(
        refused(set(&f, &[("milestone", "Nope"), ("target", "2026-12-20")])),
        "milestone_unknown"
    );
    assert_eq!(
        refused(set(
            &f,
            &[("milestone", "cockpit"), ("target", "2026-12-20")]
        )),
        "milestone_unknown"
    );
    assert_eq!(
        refused(set(&f, &[("repo", &r), ("end", "2026-12-31")])),
        "repo_unknown",
        "the stored text has the slash"
    );
    let slashed = format!("{r}/");
    assert!(set(&f, &[("repo", &slashed), ("end", "2026-12-31")]).is_ok());
}

#[test]
fn a_stale_date_can_be_cleared_after_its_epic_is_dropped() {
    let f = fx("dates-stale");
    let r = repo(&f, "r1");
    epic(&f, "e", "Gone", &r);
    set(&f, &[("milestone", "Gone"), ("target", "2026-12-20")]).unwrap();
    set(&f, &[("repo", &r), ("end", "2026-12-31")]).unwrap();
    f.run(DROP, &[("epic", "e")], &[]).unwrap();
    assert_eq!(
        refused(set(&f, &[("milestone", "Gone"), ("target", "2026-12-21")])),
        "milestone_unknown"
    );
    assert!(set(&f, &[("milestone", "Gone"), ("target", "")]).is_ok());
    assert!(set(&f, &[("repo", &r), ("end", "")]).is_ok());
    epic(&f, "e2", "Gone", &r);
    let out = left(&f);
    assert_eq!(rows(&out, 0)[0].1, "");
    assert_eq!(txt(&list(&out, "blocks")[0], "end"), "");
}

#[test]
fn a_milestone_target_is_the_same_in_every_repository() {
    let f = fx("dates-global");
    let (a, b) = (repo(&f, "a"), repo(&f, "b"));
    epic(&f, "ea", "Shared", &a);
    epic(&f, "eb", "Shared", &b);
    set(&f, &[("milestone", "Shared"), ("target", "2026-12-20")]).unwrap();
    let out = left(&f);
    assert_eq!(
        rows(&out, 0),
        [("Shared".into(), "2026-12-20".into(), Some(false))]
    );
    assert_eq!(
        rows(&out, 1),
        [("Shared".into(), "2026-12-20".into(), Some(false))]
    );
}

#[test]
fn milestones_sort_by_target_undated_last_and_after_end_compares_strictly() {
    let f = fx("dates-order");
    let r = repo(&f, "r1");
    for (n, m) in [
        ("a", "Alpha"),
        ("b", "Beta"),
        ("g", "Gamma"),
        ("d", "Delta"),
    ] {
        epic(&f, n, m, &r);
    }
    set(&f, &[("milestone", "Beta"), ("target", "2026-12-20")]).unwrap();
    set(&f, &[("milestone", "Alpha"), ("target", "2026-12-25")]).unwrap();
    set(&f, &[("milestone", "Delta"), ("target", "2026-12-22")]).unwrap();
    set(&f, &[("repo", &r), ("end", "2026-12-22")]).unwrap();
    let out = left(&f);
    assert_eq!(
        rows(&out, 0),
        [
            ("Beta".into(), "2026-12-20".into(), Some(false)),
            ("Delta".into(), "2026-12-22".into(), Some(false)),
            ("Alpha".into(), "2026-12-25".into(), Some(true)),
            ("Gamma".into(), String::new(), None),
        ]
    );
    assert_eq!(txt(&list(&out, "blocks")[0], "end"), "2026-12-22");
    let text = txt(&out, "text");
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("Beta: ") && lines[0].ends_with(" Target 2026-12-20."));
    assert!(lines[2].ends_with(" Target 2026-12-25. After the end date 2026-12-22."));
    assert_eq!(lines[4], format!("{r}: end 2026-12-22."));
}

#[test]
fn a_stored_value_that_does_not_parse_is_dropped_and_named() {
    let f = fx("dates-unread");
    epic(&f, "e", "M", &repo(&f, "r1"));
    f.put_field("milestone", "M", "target", "soon");
    let out = left(&f);
    assert_eq!(rows(&out, 0)[0].1, "");
    assert_eq!(txt(&out, "reason"), "dates not read for 1 records");
}

#[test]
fn the_action_is_pilot_only_and_mutating() {
    let f = fx("dates-pilot");
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == SET).unwrap();
    assert_eq!((a.pilot_only, a.mutating), (true, true));
}
