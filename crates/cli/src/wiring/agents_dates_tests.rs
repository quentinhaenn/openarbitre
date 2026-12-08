//! Tests of ST-86 PR 2 and ST-102 (RG-86-5, RG-102-1, 2, 4): literal expected values through the real store.

use super::chantier::tests::{Fx, fx, refused, txt};
use super::epic::{DROP, LIST, OPEN};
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

/// `(milestone, target)` of block `b`, in the order served; `after_end` is never emitted.
fn rows(out: &Value, b: usize) -> Vec<(String, String)> {
    let ms = list(&list(out, "blocks")[b], "milestones");
    ms.iter()
        .map(|m| {
            let Value::Object(o) = m else { panic!() };
            assert!(!o.contains_key("after_end"), "after_end is removed");
            (txt(m, "milestone"), txt(m, "target"))
        })
        .collect()
}

/// The epic rows of the first milestone of the first block.
fn epic_rows(out: &Value) -> Vec<Value> {
    let ms = list(&list(out, "blocks")[0], "milestones");
    list(&ms[0], "epics")
}

fn flag(row: &Value, k: &str) -> Option<bool> {
    let Value::Object(o) = row else { panic!() };
    match o.get(k) {
        Some(Value::Bool(x)) => Some(*x),
        _ => None,
    }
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
        vec![("epic", "e")],
        vec![("target", "2026-12-20")],
        vec![],
        vec![
            ("milestone", "M"),
            ("target", "2026-12-20"),
            ("epic", "e"),
            ("end", "2026-12-21"),
        ],
        vec![("milestone", "M"), ("end", "2026-12-20")],
        vec![("epic", "e"), ("target", "2026-12-20")],
        vec![("repo", r.as_str()), ("end", "2026-12-20")],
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
        refused(set(&f, &[("epic", "nope"), ("end", "2026-12-31")])),
        "epic_unknown"
    );
}

#[test]
fn a_stale_target_can_be_cleared_after_its_epic_is_dropped() {
    let f = fx("dates-stale");
    epic(&f, "e", "Gone", &repo(&f, "r1"));
    set(&f, &[("milestone", "Gone"), ("target", "2026-12-20")]).unwrap();
    f.run(DROP, &[("epic", "e")], &[]).unwrap();
    assert_eq!(
        refused(set(&f, &[("milestone", "Gone"), ("target", "2026-12-21")])),
        "milestone_unknown"
    );
    assert!(set(&f, &[("milestone", "Gone"), ("target", "")]).is_ok());
}

#[test]
fn a_milestone_target_is_the_same_in_every_repository() {
    let f = fx("dates-global");
    let (a, b) = (repo(&f, "a"), repo(&f, "b"));
    epic(&f, "ea", "Shared", &a);
    epic(&f, "eb", "Shared", &b);
    set(&f, &[("milestone", "Shared"), ("target", "2026-12-20")]).unwrap();
    let out = left(&f);
    assert_eq!(rows(&out, 0), [("Shared".into(), "2026-12-20".into())]);
    assert_eq!(rows(&out, 1), [("Shared".into(), "2026-12-20".into())]);
}

#[test]
fn milestones_sort_by_target_undated_last() {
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
    let out = left(&f);
    assert_eq!(
        rows(&out, 0),
        [
            ("Beta".into(), "2026-12-20".into()),
            ("Delta".into(), "2026-12-22".into()),
            ("Alpha".into(), "2026-12-25".into()),
            ("Gamma".into(), String::new()),
        ]
    );
    let text = txt(&out, "text");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "no repository end line");
    assert!(lines[0].starts_with("Beta: ") && lines[0].ends_with(" Target 2026-12-20."));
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

fn put_end(f: &Fx, name: &str, end: &str) -> Result<Value, ActionError> {
    set(f, &[("epic", name), ("end", end)])
}

#[test]
fn an_epic_end_is_set_read_listed_and_cleared() {
    let f = fx("dates-epic");
    epic(&f, "e", "M", &repo(&f, "r1"));
    let out = put_end(&f, "e", "2026-12-20").unwrap();
    assert_eq!(txt(&out, "kind"), "epic");
    assert_eq!(txt(&out, "key"), "e");
    assert_eq!(txt(&out, "date"), "2026-12-20");
    assert_eq!(put_end(&f, "e", "2026-12-20").unwrap(), out, "idempotent");
    let rows = epic_rows(&left(&f));
    assert_eq!(txt(&rows[0], "end"), "2026-12-20");
    let listed = f.run(LIST, &[], &[]).unwrap();
    assert_eq!(txt(&list(&listed, "epics")[0], "end"), "2026-12-20");
    put_end(&f, "e", "").unwrap();
    let listed = f.run(LIST, &[], &[]).unwrap();
    let Value::Object(row) = &list(&listed, "epics")[0] else {
        panic!()
    };
    assert!(!row.contains_key("end"), "cleared: absent");
    assert!(put_end(&f, "e", "").is_ok(), "clearing twice is fine");
}

#[test]
fn an_epic_end_is_refused_for_an_unknown_or_dropped_epic_and_a_bad_day() {
    let f = fx("dates-epic-bad");
    epic(&f, "e", "M", &repo(&f, "r1"));
    assert_eq!(refused(put_end(&f, "nope", "2026-12-20")), "epic_unknown");
    assert_eq!(refused(put_end(&f, "e", "2026-13-40")), "date_invalid");
    put_end(&f, "e", "2026-12-20").unwrap();
    f.run(DROP, &[("epic", "e")], &[]).unwrap();
    assert_eq!(refused(put_end(&f, "e", "2026-12-21")), "epic_unknown");
    assert!(
        put_end(&f, "e", "").is_ok(),
        "clearing a dropped epic is a no-op"
    );
}

#[test]
fn the_end_lives_on_the_epic_record_reopen_keeps_it_drop_removes_it() {
    let f = fx("dates-epic-life");
    let r = repo(&f, "r1");
    epic(&f, "e", "M", &r);
    put_end(&f, "e", "2026-12-20").unwrap();
    epic(&f, "e", "M", &r);
    assert_eq!(txt(&epic_rows(&left(&f))[0], "end"), "2026-12-20", "kept");
    f.run(DROP, &[("epic", "e")], &[]).unwrap();
    f.clock.advance(5);
    epic(&f, "e", "M", &r);
    let out = left(&f);
    let Value::Object(row) = &epic_rows(&out)[0] else {
        panic!()
    };
    assert!(!row.contains_key("end"), "gone with the epic");
}

#[test]
fn after_target_and_overdue_compare_strictly_and_need_an_end() {
    let f = fx("dates-flags");
    let r = repo(&f, "r1");
    for n in ["a", "b", "c", "d"] {
        epic(&f, n, "M", &r);
    }
    set(&f, &[("milestone", "M"), ("target", "2026-12-15")]).unwrap();
    put_end(&f, "a", "2026-12-20").unwrap();
    put_end(&f, "b", "2026-12-15").unwrap();
    put_end(&f, "c", "2026-12-31").unwrap();
    // 2026-12-20 23:30 UTC is 2026-12-21 in Paris
    f.clock
        .set_timezone(jiff::tz::TimeZone::get("Europe/Paris").unwrap());
    f.clock.set(1_797_809_400_000);
    let out = left(&f);
    let rows = epic_rows(&out);
    let by = |n: &str| rows.iter().find(|r| txt(r, "name") == n).unwrap().clone();
    assert_eq!(flag(&by("a"), "after_target"), Some(true));
    assert_eq!(
        flag(&by("a"), "overdue"),
        Some(true),
        "local day 2026-12-21"
    );
    assert_eq!(
        flag(&by("b"), "after_target"),
        Some(false),
        "equal is not after"
    );
    assert_eq!(flag(&by("c"), "overdue"), Some(false));
    assert_eq!(flag(&by("d"), "after_target"), None, "no end, no flag");
    assert_eq!(flag(&by("d"), "overdue"), None);
    let text = txt(&out, "text");
    assert!(
        text.contains(" Ends 2026-12-20. After the milestone target 2026-12-15. Overdue."),
        "{text}"
    );
}

#[test]
fn an_end_equal_to_the_local_day_is_not_overdue() {
    let f = fx("dates-today");
    epic(&f, "e", "M", &repo(&f, "r1"));
    put_end(&f, "e", "2026-12-20").unwrap();
    f.clock
        .set_timezone(jiff::tz::TimeZone::get("Europe/Paris").unwrap());
    // 2026-12-20 23:30 UTC is already 2026-12-21 in Paris: overdue; 22:30 UTC is 23:30 on the 20th
    f.clock.set(1_797_805_800_000);
    assert_eq!(flag(&epic_rows(&left(&f))[0], "overdue"), Some(false));
    assert_eq!(
        flag(&epic_rows(&left(&f))[0], "after_target"),
        None,
        "no target, no flag"
    );
    f.clock.set(1_797_809_400_000);
    assert_eq!(flag(&epic_rows(&left(&f))[0], "overdue"), Some(true));
}

#[test]
fn a_milestone_with_only_a_target_has_no_after_end_and_a_legacy_repo_end_is_ignored() {
    let f = fx("dates-legacy");
    let r = repo(&f, "r1");
    epic(&f, "e", "M", &r);
    set(&f, &[("milestone", "M"), ("target", "2026-12-20")]).unwrap();
    f.put_field("end", &r, "end", "2026-12-01");
    let out = left(&f);
    assert_eq!(rows(&out, 0), [("M".into(), "2026-12-20".into())]);
    let Value::Object(block) = &list(&out, "blocks")[0] else {
        panic!()
    };
    assert!(!block.contains_key("end"), "repository end is not read");
    assert!(!txt(&out, "text").contains("end"), "{}", txt(&out, "text"));
}

#[test]
fn the_repository_pair_is_refused() {
    let f = fx("dates-repo-pair");
    let r = repo(&f, "r1");
    epic(&f, "e", "M", &r);
    assert_eq!(
        refused(set(&f, &[("repo", &r), ("end", "2026-12-31")])),
        "dates_invalid"
    );
}

#[test]
fn the_action_is_pilot_only_and_mutating() {
    let f = fx("dates-pilot");
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == SET).unwrap();
    assert_eq!((a.pilot_only, a.mutating), (true, true));
}
