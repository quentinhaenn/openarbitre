//! Rule and action tests of ST-63 PR 1 (cases 1 to 14 of `02_specs.md`; the catalogue surfaces are
//! in `crates/cli/tests/agents_epic.rs`).

use super::chantier::tests::{Fx, fx, refused, txt};
use super::*;

fn lines(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn invalid(r: Result<impl std::fmt::Debug, Invalid>) -> String {
    r.expect_err("a refusal").0.to_string()
}

fn declare(title: &str, milestone: &str, repo: &str, stories: &[&str]) -> Result<Epic, Invalid> {
    Epic::declare(title, milestone, repo, &lines(stories), 7)
}

const OK: &[&str] = &["ST-1=One"];

#[test]
fn name_limits() {
    // case 10
    assert!(valid_name(&"a".repeat(40)).is_ok());
    assert_eq!(invalid(valid_name(&"a".repeat(41))), "name");
    assert_eq!(invalid(valid_name("")), "name");
    assert_eq!(invalid(valid_name("Epic")), "name");
    assert_eq!(invalid(valid_name("a_b")), "name");
}

#[test]
fn title_and_milestone_limits() {
    // cases 6, 7
    assert!(declare(&"t".repeat(120), "m", "/", OK).is_ok());
    assert_eq!(invalid(declare(&"t".repeat(121), "m", "/", OK)), "title");
    assert_eq!(invalid(declare("", "m", "/", OK)), "title");
    assert_eq!(invalid(declare("   ", "m", "/", OK)), "title");
    assert_eq!(invalid(declare("a\tb", "m", "/", OK)), "title");
    assert!(declare("t", &"m".repeat(80), "/", OK).is_ok());
    assert_eq!(invalid(declare("t", &"m".repeat(81), "/", OK)), "milestone");
    assert_eq!(declare("  t  ", "m", "/", OK).unwrap().title, "t");
}

#[test]
fn repo_must_be_absolute_without_parent_components() {
    // case 4, text part
    assert_eq!(invalid(declare("t", "m", "", OK)), "repo");
    assert_eq!(invalid(declare("t", "m", "rel/dir", OK)), "repo");
    assert_eq!(invalid(declare("t", "m", "/a/../b", OK)), "repo");
    assert_eq!(
        invalid(declare("t", "m", &format!("/{}", "a".repeat(300)), OK)),
        "repo"
    );
    assert_eq!(declare("t", "m", "/a/b..c", OK).unwrap().repo, "/a/b..c");
}

#[test]
fn story_lines_and_limits() {
    // cases 5, 8, 9
    let n = |k: usize| (0..k).map(|i| format!("S{i}=T")).collect::<Vec<_>>();
    assert_eq!(parse_stories(&n(30)).unwrap().len(), 30);
    assert_eq!(parse_stories(&n(31)).unwrap_err().0, "story");
    assert_eq!(parse_stories(&[]).unwrap_err().0, "story");
    let one = |l: &str| parse_stories(&lines(&[l]));
    assert_eq!(
        one("ST-1=One").unwrap(),
        vec![Story {
            id: "ST-1".into(),
            title: "One".into()
        }]
    );
    assert_eq!(one(" ST-1 = A=B ").unwrap()[0].title, "A=B");
    for bad in [
        "no equals",
        "=T",
        "S T=T",
        "S/T=T",
        "S1=",
        &format!("{}=T", "a".repeat(17)),
    ] {
        assert_eq!(one(bad).unwrap_err().0, "story", "{bad}");
    }
    assert!(one(&format!("{}=T", "a".repeat(16))).is_ok());
    assert!(one(&format!("S=T{}", "t".repeat(119))).is_ok());
    assert!(one(&format!("S=T{}", "t".repeat(120))).is_err());
    assert!(parse_stories(&lines(&["ST-1=a", "st-1=b"])).is_err());
}

#[test]
fn codec_roundtrip_keeps_order_and_names_a_bad_field() {
    // PROP-ST63-2 at codec level, case 12 at codec level
    let e = declare(
        "Cockpit",
        "M1",
        "/r",
        &["ST-9=Nine", "ST-2=Two", "ST-5=Five"],
    )
    .unwrap();
    let f = e.fields();
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    let back = Epic::decode(get).unwrap();
    assert_eq!(back, e);
    let ids: Vec<_> = back.stories.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["ST-9", "ST-2", "ST-5"]);
    let wrong = |k: &str, v: &str| {
        let v = v.to_string();
        Epic::decode(|n| if n == k { Some(v.clone()) } else { get(n) }).unwrap_err()
    };
    assert_eq!(wrong("stories", "[[1,2]]"), "stories");
    assert_eq!(wrong("stories", "not json"), "stories");
    assert_eq!(wrong("created_at", "x"), "created_at");
    assert_eq!(
        Epic::decode(|n| if n == "title" { None } else { get(n) }).unwrap_err(),
        "title"
    );
}

fn open(f: &Fx, name: &str, repo: &str, stories: &[&str]) -> Result<Value, ActionError> {
    let kv = [
        ("name", name),
        ("title", "Cockpit"),
        ("milestone", "M1"),
        ("repo", repo),
    ];
    f.run(OPEN, &kv, &[("story", stories)])
}

fn names(v: &Value) -> Vec<String> {
    let Value::Object(o) = v else { panic!() };
    let Some(Value::List(l)) = o.get("epics") else {
        panic!()
    };
    l.iter().map(|e| txt(e, "name")).collect()
}

fn repo(f: &Fx, sub: &str) -> String {
    let p = f.dir.join(sub);
    std::fs::create_dir_all(&p).unwrap();
    p.to_str().unwrap().to_string()
}

#[test]
fn open_creates_then_redeclares_keeping_created_at() {
    // cases 1, 2; PROP-ST63-1
    let f = fx("epic-open");
    let r = repo(&f, "r1");
    let a = open(
        &f,
        "epic-2",
        &r,
        &["ST-1=One", "ST-2=Two", "ST-3=Three", "ST-4=Four"],
    )
    .unwrap();
    assert_eq!(txt(&a, "name"), "epic-2");
    let Value::Object(o) = &a else { panic!() };
    assert_eq!(o.get("created"), Some(&Value::Bool(true)));
    assert_eq!(o.get("stories"), Some(&Value::Int(4)));
    assert!(txt(&a, "next").contains(&format!("{r}/.ctdd/stories/<id>/")));
    let first = f.field("epic", "epic-2", "created_at");
    let b = open(&f, "epic-2", &r, &["ST-1=One", "ST-2=Two", "ST-3=Three"]).unwrap();
    let Value::Object(o) = &b else { panic!() };
    assert_eq!(o.get("created"), Some(&Value::Bool(false)));
    assert_eq!(o.get("stories"), Some(&Value::Int(3)));
    assert_eq!(f.field("epic", "epic-2", "created_at"), first);
    assert_ne!(f.field("epic", "epic-2", "updated_at"), first);
    // same arguments again: same record but for updated_at
    let before = f.field("epic", "epic-2", "stories");
    open(&f, "epic-2", &r, &["ST-1=One", "ST-2=Two", "ST-3=Three"]).unwrap();
    assert_eq!(f.field("epic", "epic-2", "stories"), before);
    assert_eq!(f.field("epic", "epic-2", "created_at"), first);
}

#[test]
fn a_story_row_carries_the_size_the_pilot_gave_its_work_item_st86() {
    let f = fx("epic-size");
    let r = repo(&f, "r1");
    open(&f, "e", &r, &["ST-1=One", "ST-2=Two"]).unwrap();
    f.put_field("chantier", "st-1", "size", "S");
    let out = f.run(LIST, &[], &[]).unwrap();
    let Value::Object(o) = &out else { panic!() };
    let Some(Value::List(epics)) = o.get("epics") else {
        panic!()
    };
    let Value::Object(e) = &epics[0] else {
        panic!()
    };
    let Some(Value::List(stories)) = e.get("stories") else {
        panic!()
    };
    assert_eq!(txt(&stories[0], "size"), "S");
    let Value::Object(second) = &stories[1] else {
        panic!()
    };
    assert!(!second.contains_key("size"), "no size given, none shown");
}

#[test]
fn open_refuses_another_repository_and_leaves_the_record() {
    // case 3
    let f = fx("epic-mismatch");
    let (r1, r2) = (repo(&f, "r1"), repo(&f, "r2"));
    open(&f, "e", &r1, OK).unwrap();
    let before = f.field("epic", "e", "updated_at");
    assert_eq!(
        refused(open(&f, "e", &r2, &["ST-9=Nine"])),
        "epic_repo_mismatch"
    );
    assert_eq!(f.field("epic", "e", "repo"), r1);
    assert_eq!(f.field("epic", "e", "stories"), r#"[["ST-1","One"]]"#);
    assert_eq!(f.field("epic", "e", "updated_at"), before);
    // the same directory spelled with a trailing slash is the same repository
    assert!(open(&f, "e", &format!("{r1}/"), OK).is_ok());
}

#[test]
fn open_refuses_a_bad_repo_and_writes_nothing() {
    // case 4
    let f = fx("epic-badrepo");
    let file = f.dir.join("file");
    std::fs::write(&file, "x").unwrap();
    let missing = f.dir.join("nope");
    let dotdot = format!(
        "{}/../{}",
        f.dir.display(),
        f.dir.file_name().unwrap().to_str().unwrap()
    );
    for bad in [
        "rel/path",
        file.to_str().unwrap(),
        missing.to_str().unwrap(),
        dotdot.as_str(),
    ] {
        let e = open(&f, "e", bad, OK).unwrap_err();
        assert_eq!(e.id(), "epic_invalid", "{bad}");
        assert!(e.message().starts_with("repo:"), "{bad}: {}", e.message());
    }
    assert_eq!(f.field("epic", "e", "title"), "");
}

#[test]
fn open_refuses_a_bad_name_or_story_before_writing() {
    // cases 5, 10 at action level
    let f = fx("epic-badinput");
    let r = repo(&f, "r1");
    assert_eq!(refused(open(&f, "Bad", &r, OK)), "epic_invalid");
    assert_eq!(refused(open(&f, "e", &r, &["no equals"])), "epic_invalid");
    assert_eq!(f.field("epic", "e", "title"), "");
}

#[test]
fn list_orders_filters_and_never_writes() {
    // cases 11; PROP-ST63-3
    let f = fx("epic-list");
    let r = repo(&f, "r1");
    open(&f, "zeta", &r, OK).unwrap();
    open(&f, "alpha", &r, OK).unwrap();
    open(&f, "mid", &r, OK).unwrap();
    // equal created_at falls back on the name
    f.put_field(
        "epic",
        "alpha",
        "created_at",
        &f.field("epic", "zeta", "created_at"),
    );
    let all = f.run(LIST, &[], &[]).unwrap();
    assert_eq!(names(&all), ["alpha", "zeta", "mid"]);
    let one = f.run(LIST, &[("epic", "mid")], &[]).unwrap();
    assert_eq!(names(&one), ["mid"]);
    assert_eq!(
        names(&f.run(LIST, &[("epic", "none")], &[]).unwrap()),
        Vec::<String>::new()
    );
    let Value::Object(o) = &all else { panic!() };
    let Some(Value::List(rows)) = o.get("epics") else {
        panic!()
    };
    assert_eq!(txt(&rows[0], "milestone"), "M1");
    assert_eq!(txt(&rows[0], "repo"), r);
    let stamp = || f.field("epic", "mid", "updated_at");
    let (s, items) = (stamp(), f.items().len());
    f.run(LIST, &[], &[]).unwrap();
    assert_eq!((stamp(), f.items().len()), (s, items));
}

#[test]
fn list_reports_an_undecodable_epic_and_returns_the_others() {
    // case 12
    let f = fx("epic-unreadable");
    let r = repo(&f, "r1");
    open(&f, "good", &r, OK).unwrap();
    open(&f, "broken", &r, OK).unwrap();
    f.put_field("epic", "broken", "stories", "[[1,2]]");
    let out = f.run(LIST, &[], &[]).unwrap();
    assert_eq!(names(&out), ["good"]);
    let Value::Object(o) = &out else { panic!() };
    let Some(Value::List(u)) = o.get("unreadable") else {
        panic!()
    };
    assert_eq!(u.len(), 1);
    assert_eq!(txt(&u[0], "record"), "broken");
    assert_eq!(txt(&u[0], "reason"), "stories does not decode");
}

#[test]
fn drop_removes_the_record_only() {
    // case 13
    let f = fx("epic-drop");
    let r = repo(&f, "r1");
    assert_eq!(refused(f.run(DROP, &[("epic", "e")], &[])), "epic_unknown");
    open(&f, "e", &r, OK).unwrap();
    f.open("st-1", "story-writer").unwrap();
    let out = f.run(DROP, &[("epic", "e")], &[]).unwrap();
    let Value::Object(o) = &out else { panic!() };
    assert_eq!(o.get("dropped"), Some(&Value::Bool(true)));
    assert_eq!(names(&f.run(LIST, &[], &[]).unwrap()), Vec::<String>::new());
    assert_eq!(f.field("chantier", "st-1", "repo"), "/r");
    assert_eq!(refused(f.run(DROP, &[("epic", "e")], &[])), "epic_unknown");
    // the name is free again for another repository
    let again = open(&f, "e", &repo(&f, "r2"), OK).unwrap();
    let Value::Object(o) = &again else { panic!() };
    assert_eq!(o.get("created"), Some(&Value::Bool(true)));
}

#[test]
fn open_caps_the_number_of_epics_but_not_a_redeclaration() {
    let f = fx("epic-cap");
    let r = repo(&f, "r1");
    for i in 0..50 {
        open(&f, &format!("e{i}"), &r, OK).unwrap();
    }
    let e = open(&f, "e50", &r, OK).unwrap_err();
    assert_eq!(e.id(), "epic_invalid");
    assert!(e.message().starts_with("name:"), "{}", e.message());
    assert_eq!(f.field("epic", "e50", "title"), "");
    assert!(open(&f, "e0", &r, &["ST-2=Two"]).is_ok());
    f.run(DROP, &[("epic", "e1")], &[]).unwrap();
    assert!(open(&f, "e50", &r, OK).is_ok());
}

fn plant(root: &str, dir: &str, text: &str) {
    let d = std::path::Path::new(root).join(".ctdd/stories").join(dir);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("state.json"), text).unwrap();
}

fn listed(f: &Fx) -> Value {
    f.run(LIST, &[], &[]).unwrap()
}

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    let Value::Object(o) = v else { panic!() };
    o.get(k)
}

fn epics_of(out: &Value) -> Vec<Value> {
    let Some(Value::List(l)) = get(out, "epics") else {
        panic!()
    };
    l.clone()
}

fn story(e: &Value, i: usize) -> &Value {
    let Some(Value::List(l)) = get(e, "stories") else {
        panic!()
    };
    &l[i]
}

fn done_of(e: &Value, i: usize) -> bool {
    get(story(e, i), "finished") == Some(&Value::Bool(true))
}

const ALL: &str =
    r#"{"phases":{"1_story":{"status":"done"},"2_specs":{"status":"skipped (small)"}}}"#;
const SOME: &str = r#"{"current_phase":"2_specs","phases":{"1_story":{"status":"done"},"2_specs":{"status":"pending"}}}"#;
const SKIP_ONLY: &str = r#"{"phases":{"1_story":{"status":"skipped"}}}"#;

#[test]
fn a_story_is_finished_when_it_has_steps_all_validated_or_skipped() {
    let f = fx("epic-finished");
    let r = repo(&f, "r1");
    plant(&r, "ST-1", ALL);
    plant(&r, "ST-2", SOME);
    plant(&r, "ST-3", r#"{"phases":{}}"#);
    plant(&r, "ST-4", "not json");
    plant(&r, "ST-5", SKIP_ONLY);
    let ids = ["ST-1=A", "ST-2=B", "ST-3=C", "ST-4=D", "ST-5=E", "ST-6=F"];
    open(&f, "e", &r, &ids).unwrap();
    let e = &epics_of(&listed(&f))[0];
    let got: Vec<bool> = (0..6).map(|i| done_of(e, i)).collect();
    assert_eq!(got, [true, false, false, false, true, false]);
    assert_eq!(get(e, "stories_finished"), Some(&Value::Int(2)));
    assert_eq!(get(e, "stories_total"), Some(&Value::Int(6)));
    assert_eq!(get(e, "finished"), Some(&Value::Bool(false)));
    let p = get(story(e, 3), "progress").unwrap();
    assert_eq!(get(p, "unreadable"), Some(&Value::Bool(true)));
}

#[test]
fn a_deferred_or_unknown_step_keeps_a_story_open_a_closed_one_does_not_st233() {
    let f = fx("epic-ends");
    let r = repo(&f, "r1");
    let ends = ["admin_closed", "abandoned", "deferred", "parked"];
    let ids: Vec<String> = (1..5).map(|i| format!("ST-{i}=S")).collect();
    for (i, end) in ends.iter().enumerate() {
        let st =
            format!(r#"{{"phases":{{"1_a":{{"status":"done"}},"2_b":{{"status":"{end}"}}}}}}"#);
        plant(&r, &format!("ST-{}", i + 1), &st);
    }
    open(
        &f,
        "e",
        &r,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .unwrap();
    let e = &epics_of(&listed(&f))[0];
    let got: Vec<bool> = (0..4).map(|i| done_of(e, i)).collect();
    assert_eq!(got, [true, true, false, false]);
}

#[test]
fn the_epic_is_finished_for_all_stories_not_for_some_or_none() {
    let f = fx("epic-epic-finished");
    let r = repo(&f, "r1");
    plant(&r, "ST-1", ALL);
    plant(&r, "ST-2", ALL);
    plant(&r, "ST-3", SOME);
    open(&f, "all", &r, &["ST-1=A", "ST-2=B"]).unwrap();
    open(&f, "some", &r, &["ST-1=A", "ST-3=C"]).unwrap();
    open(&f, "none", &r, &["ST-9=Z"]).unwrap();
    let by: Vec<(String, Value, Value)> = epics_of(&listed(&f))
        .iter()
        .map(|e| {
            let (a, b) = (get(e, "finished"), get(e, "stories_finished"));
            (txt(e, "name"), a.unwrap().clone(), b.unwrap().clone())
        })
        .collect();
    let want = |n: &str, fin: bool, k: i64| (n.to_string(), Value::Bool(fin), Value::Int(k));
    assert!(by.contains(&want("all", true, 2)), "{by:?}");
    assert!(by.contains(&want("some", false, 1)), "{by:?}");
    assert!(by.contains(&want("none", false, 0)), "{by:?}");
}

#[test]
fn progress_matches_the_story_id_case_insensitively_and_embeds_the_row_verbatim() {
    let f = fx("epic-case");
    let r = repo(&f, "r1");
    plant(&r, "ST-7", ALL);
    open(&f, "e", &r, &["st-7=Lower", "ST-8=Absent"]).unwrap();
    let e = &epics_of(&listed(&f))[0];
    let p = get(story(e, 0), "progress").expect("matched");
    assert_eq!(txt(p, "story"), "ST-7");
    assert_eq!(txt(p, "source"), "repo");
    assert_eq!(txt(story(e, 0), "id"), "st-7");
    assert_eq!(txt(story(e, 1), "id"), "ST-8");
    assert_eq!(get(story(e, 1), "progress"), None);
    assert_eq!(get(story(e, 1), "finished"), Some(&Value::Bool(false)));
}

#[test]
fn a_store_row_wins_over_a_repo_row() {
    let f = fx("epic-store");
    let r = repo(&f, "r1");
    plant(&r, "st-2", ALL);
    f.open("st-2", "story-writer").unwrap();
    open(&f, "e", &r, &["ST-2=B"]).unwrap();
    let e = &epics_of(&listed(&f))[0];
    let p = get(story(e, 0), "progress").unwrap();
    assert_eq!(txt(p, "source"), "store");
    assert!(!done_of(e, 0));
}

#[test]
fn at_most_20_distinct_repos_are_read_and_the_rest_is_said() {
    let f = fx("epic-read-cap");
    for i in 0..21 {
        let r = repo(&f, &format!("r{i}"));
        plant(&r, &format!("ST-{i}"), ALL);
        open(&f, &format!("e{i:02}"), &r, &[&format!("ST-{i}=S")]).unwrap();
        f.clock.advance(1);
    }
    let out = listed(&f);
    let es = epics_of(&out);
    assert_eq!(es.len(), 21);
    assert!(done_of(&es[19], 0) && done_of(&es[0], 0));
    assert!(!done_of(&es[20], 0), "the 21st repository is not read");
    assert_eq!(get(story(&es[20], 0), "progress"), None);
    assert_eq!(
        txt(&out, "reason"),
        "progress not read for 1 repositories beyond the first 20"
    );
}

#[test]
fn epics_sharing_a_repo_count_once_toward_the_cap() {
    let f = fx("epic-dedup");
    let r = repo(&f, "r1");
    plant(&r, "ST-1", ALL);
    for i in 0..25 {
        open(&f, &format!("e{i:02}"), &r, &["ST-1=A"]).unwrap();
    }
    let out = listed(&f);
    assert_eq!(get(&out, "reason"), None);
    assert!(epics_of(&out).iter().all(|e| done_of(e, 0)));
}

fn open_after(
    f: &Fx,
    name: &str,
    repo: &str,
    stories: &[&str],
    after: &[&str],
) -> Result<Value, ActionError> {
    let kv = [
        ("name", name),
        ("title", "T"),
        ("milestone", "M1"),
        ("repo", repo),
    ];
    f.run(OPEN, &kv, &[("story", stories), ("after", after)])
}

fn after_of(v: &Value, story: &str) -> Vec<String> {
    let Value::Object(o) = v else { panic!() };
    let Some(Value::List(epics)) = o.get("epics") else {
        panic!()
    };
    for e in epics {
        let Value::Object(e) = e else { continue };
        let Some(Value::List(st)) = e.get("stories") else {
            continue;
        };
        for s in st {
            let Value::Object(s) = s else { continue };
            if s.get("id") == Some(&Value::Str(story.into())) {
                return match s.get("after") {
                    Some(Value::List(l)) => l.iter().map(|x| format!("{x:?}")).collect(),
                    _ => vec![],
                };
            }
        }
    }
    panic!("no story {story}")
}

#[test]
fn after_is_stored_listed_kept_and_cleared() {
    let f = fx("epic-after");
    let r = repo(&f, "r1");
    open_after(&f, "e1", &r, &["A=a", "B=b"], &["B=A"]).unwrap();
    let list = f.run(LIST, &[], &[]).unwrap();
    assert_eq!(after_of(&list, "B"), vec![r#"Str("A")"#]);
    assert!(after_of(&list, "A").is_empty());
    // absent on a re-declaration keeps the stored value
    open_after(&f, "e1", &r, &["A=a", "B=b"], &[]).unwrap();
    assert_eq!(
        after_of(&f.run(LIST, &[], &[]).unwrap(), "B"),
        vec![r#"Str("A")"#]
    );
    // `B=` clears it
    open_after(&f, "e1", &r, &["A=a", "B=b"], &["B="]).unwrap();
    assert!(after_of(&f.run(LIST, &[], &[]).unwrap(), "B").is_empty());
}

#[test]
fn after_across_epics_and_refusals() {
    let f = fx("epic-after-refuse");
    let r = repo(&f, "r1");
    open_after(&f, "e1", &r, &["A=a"], &[]).unwrap();
    // a story of another epic is a valid target
    open_after(&f, "e2", &r, &["B=b"], &["B=A"]).unwrap();
    // A after B closes the cycle through the stored epic
    let e = open_after(&f, "e1", &r, &["A=a"], &["A=B"]).unwrap_err();
    assert_eq!(e.id(), "deps_cycle");
    assert!(e.message().contains("a -> b") || e.message().contains("b -> a"));
    // a self dependency is a cycle
    assert_eq!(
        open_after(&f, "e3", &r, &["C=c"], &["C=C"])
            .unwrap_err()
            .id(),
        "deps_cycle"
    );
    // unknown target, unknown owner
    assert_eq!(
        open_after(&f, "e3", &r, &["C=c"], &["C=Z"])
            .unwrap_err()
            .id(),
        "deps_unknown"
    );
    assert_eq!(
        open_after(&f, "e3", &r, &["C=c"], &["Z=C"])
            .unwrap_err()
            .id(),
        "deps_unknown"
    );
    // an id declared in two epics is ambiguous
    open_after(&f, "e4", &r, &["A=again"], &[]).unwrap();
    assert_eq!(
        open_after(&f, "e5", &r, &["D=d"], &["D=A"])
            .unwrap_err()
            .id(),
        "deps_unknown"
    );
}
