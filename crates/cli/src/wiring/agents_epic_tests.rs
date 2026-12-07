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
