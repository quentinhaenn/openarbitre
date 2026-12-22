//! ST-134 red tests: project scope of the four categories (RG-134-1 to 4, INV-134-1).
//! Seam tests use a fake registry; action tests run the real actions with `Fx.projects` set.

use anvil_agents::chantier::Chantier;
use anvil_agents::key::scoped;
use anvil_core::{
    ActionError, Author, ModuleStore, ProjectRef, Repo as _, Status, StoredStatus, Value,
};

use super::super::chantier::tests::{Fx, fx, legacy_specs, refused, txt, val};
use super::super::{chantier, dates, end, epic, phase_docs, record, session};
use super::*;
use crate::store::block_on;

const CATS: [(&str, &str); 4] = [
    ("chantier", "st-1"),
    ("epic", "v1"),
    ("milestone", "M1 / beta"),
    ("phase_verdict", "st-1.specs"),
];
const WAITING: &str =
    r#"{"phases":{"1_story":{"status":"validated"},"2_specs":{"status":"to_validate"}}}"#;

/// `(project, repo)` pairs.
struct Fake(Vec<(&'static str, &'static str)>);

impl ProjectOf for Fake {
    fn of_repo(&self, repo: &str) -> Option<String> {
        let mut hits = self.0.iter().filter(|(_, r)| *r == repo);
        let first = hits.next()?.0.to_string();
        hits.next().is_none().then_some(first)
    }
    fn count(&self) -> usize {
        self.names().len()
    }
    fn names(&self) -> Vec<String> {
        let mut n: Vec<String> = self.0.iter().map(|(p, _)| p.to_string()).collect();
        n.sort();
        n.dedup();
        n
    }
}

fn run<T>(fut: impl std::future::Future<Output = T>) -> T {
    block_on(fut).expect("ready")
}

fn view(f: &Fx) -> ModuleStore<'_, anvil_sqlite::SqliteStore> {
    ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock)
}

/// A record planted under `key` with its `project` field.
fn plant(f: &Fx, cat: &str, key: &str, project: &str) {
    f.put_field(cat, key, "project", project);
    f.put_field(cat, key, "x", "1");
}

fn exists(f: &Fx, cat: &str, key: &str) -> bool {
    let st = run(view(f).state(cat, key)).unwrap();
    st.is_some_and(|s| s.status == Status::Present)
}

fn items(v: &Value, k: &str) -> Vec<Value> {
    let Value::Object(o) = v else { panic!() };
    match o.get(k) {
        Some(Value::List(l)) => l.clone(),
        _ => panic!("no list {k}"),
    }
}

fn pairs(v: &Value, k: &str, a: &str, b: &str) -> Vec<(String, String)> {
    items(v, k).iter().map(|r| (txt(r, a), txt(r, b))).collect()
}

/// Projects `a` and `b`, each owning one repository directory of the fixture.
fn two(f: &mut Fx) -> (String, String) {
    let dirs = ["ra", "rb"].map(|s| {
        let p = f.dir.join(s);
        std::fs::create_dir_all(p.join(".ctdd/stories/ST-1")).unwrap();
        std::fs::write(p.join(".ctdd/stories/ST-1/state.json"), WAITING).unwrap();
        p.to_str().unwrap().to_string()
    });
    let [ra, rb] = dirs;
    f.projects = vec![
        ProjectRef {
            name: "a".into(),
            repos: vec![ra.clone()],
        },
        ProjectRef {
            name: "b".into(),
            repos: vec![rb.clone()],
        },
    ];
    (ra, rb)
}

/// The first launch of `c` for the project that owns `repo`.
fn open_in(f: &Fx, c: &str, repo: &str) {
    let ctx = f.ctx(None);
    let w = run(f.agents.launch_gate(&ctx, c, repo, "story-writer", None))
        .unwrap()
        .writes;
    run(ctx.store.apply(&w)).unwrap();
}

fn open_epic(f: &Fx, name: &str, milestone: &str, repo: &str) -> Result<Value, ActionError> {
    f.clock.advance(1);
    let kv = [
        ("name", name),
        ("title", name),
        ("milestone", milestone),
        ("repo", repo),
    ];
    f.run(epic::OPEN, &kv, &[("story", &["ST-1=One"])])
}

// ---- T-1: find, rows, project of a repo ----

#[test]
fn find_returns_the_one_project_that_holds_the_name() {
    let f = fx("sc-one");
    plant(&f, "chantier", &scoped("acme", "st-1"), "acme");
    let reg = Fake(vec![("acme", "/a"), ("other", "/o")]);
    let got = run(find(
        &view(&f),
        &reg,
        Scope::Pilot,
        "chantier",
        "st-1",
        None,
    ))
    .unwrap();
    let Found::One { key, legacy, .. } = got else {
        panic!("{got:?}")
    };
    assert_eq!(key, "p-0724d383f4f6de0f/st-1");
    assert!(!legacy);
}

#[test]
fn find_with_two_holders_and_no_project_is_ambiguous() {
    let f = fx("sc-amb");
    plant(&f, "chantier", &scoped("acme", "st-1"), "acme");
    plant(&f, "chantier", &scoped("other", "st-1"), "other");
    let reg = Fake(vec![("acme", "/a"), ("other", "/o")]);
    let got = run(find(
        &view(&f),
        &reg,
        Scope::Pilot,
        "chantier",
        "st-1",
        None,
    ))
    .unwrap();
    assert_eq!(got, Found::Ambiguous(vec!["acme".into(), "other".into()]));
}

#[test]
fn find_with_a_project_returns_that_projects_record() {
    let f = fx("sc-pick");
    plant(&f, "epic", &scoped("acme", "v1"), "acme");
    plant(&f, "epic", &scoped("other", "v1"), "other");
    let reg = Fake(vec![("acme", "/a"), ("other", "/o")]);
    let pilot = Scope::Pilot;
    let got = run(find(&view(&f), &reg, pilot, "epic", "v1", Some("other"))).unwrap();
    let Found::One { key, .. } = got else {
        panic!("{got:?}")
    };
    assert_eq!(key, scoped("other", "v1"));
    // a project that does not hold the name, and a name nobody holds
    let none = run(find(&view(&f), &reg, pilot, "epic", "v1", Some("third"))).unwrap();
    assert_eq!(none, Found::None);
    let none = run(find(&view(&f), &reg, pilot, "epic", "v2", None)).unwrap();
    assert_eq!(none, Found::None);
}

#[test]
fn find_returns_a_legacy_key_flagged() {
    let f = fx("sc-legacy");
    plant(&f, "milestone", "M1 / beta", "");
    let reg = Fake(vec![("acme", "/a")]);
    let got = run(find(
        &view(&f),
        &reg,
        Scope::Pilot,
        "milestone",
        "M1 / beta",
        None,
    ))
    .unwrap();
    let Found::One { key, legacy, .. } = got else {
        panic!("{got:?}")
    };
    assert_eq!(key, "M1 / beta");
    assert!(legacy);
}

#[test]
fn a_repo_with_no_owner_or_two_owners_is_refused_project_required() {
    let none = Fake(vec![("a", "/ra")]);
    assert_eq!(
        refused(project_of_repo(&none, "/nowhere")),
        "project_required"
    );
    let two = Fake(vec![("a", "/shared"), ("b", "/shared")]);
    assert_eq!(
        refused(project_of_repo(&two, "/shared")),
        "project_required"
    );
    assert_eq!(project_of_repo(&none, "/ra").unwrap(), "a");
}

#[test]
fn a_launch_for_a_repo_with_no_project_is_refused_project_required() {
    let mut f = fx("sc-req");
    two(&mut f);
    let ctx = f.ctx(None);
    let r = run(f
        .agents
        .launch_gate(&ctx, "st-1", "/elsewhere", "story-writer", None));
    assert_eq!(r.err().unwrap().id(), "project_required");
}

// ---- INV-134-1: no cross-read across the four categories ----

#[test]
fn a_session_of_a_never_reads_a_record_of_b_in_any_of_the_four_categories() {
    let f = fx("sc-inv");
    let reg = Fake(vec![("a", "/ra"), ("b", "/rb")]);
    for (cat, name) in CATS {
        plant(&f, cat, &scoped("b", name), "b");
    }
    for (cat, name) in CATS {
        let mine = Scope::Session("a");
        let rows_a = run(rows(&view(&f), &reg, mine, cat)).unwrap();
        assert!(rows_a.is_empty(), "{cat}: {rows_a:?}");
        for project in [None, Some("b")] {
            let got = run(find(&view(&f), &reg, mine, cat, name, project)).unwrap();
            assert_eq!(got, Found::None, "{cat} {project:?}");
        }
        let all = run(rows(&view(&f), &reg, Scope::Pilot, cat)).unwrap();
        let seen: Vec<_> = all.iter().map(|r| (&r.project[..], &r.name[..])).collect();
        assert_eq!(seen, [("b", name)], "{cat}");
        let b = run(rows(&view(&f), &reg, Scope::Session("b"), cat)).unwrap();
        assert_eq!(b.len(), 1, "{cat}");
    }
}

// ---- T-2: chantier and the readers of its name ----

#[test]
fn two_projects_hold_a_chantier_named_st_1() {
    let mut f = fx("sc-two");
    let (ra, rb) = two(&mut f);
    open_in(&f, "st-1", &ra);
    open_in(&f, "st-1", &rb);
    assert_eq!(f.field("chantier", &scoped("a", "st-1"), "repo"), ra);
    assert_eq!(f.field("chantier", &scoped("b", "st-1"), "repo"), rb);
    let phases: &[&str] = &["code=codeur", "review=reviewer"];
    let amend = [("chantier", "st-1"), ("project", "b")];
    f.run(chantier::AMEND, &amend, &[("phase", phases)])
        .unwrap();
    let show = |p: &str| {
        let out = f.run(chantier::SHOW, &[("chantier", "st-1"), ("project", p)], &[]);
        items(&out.unwrap(), "phases").len()
    };
    assert_eq!((show("a"), show("b")), (legacy_specs().len(), 2));
}

#[test]
fn a_bare_name_held_by_two_projects_is_ambiguous() {
    let mut f = fx("sc-bare");
    let (ra, rb) = two(&mut f);
    open_in(&f, "st-1", &ra);
    open_in(&f, "st-1", &rb);
    let err = f
        .run(chantier::SHOW, &[("chantier", "st-1")], &[])
        .unwrap_err();
    assert_eq!(err.id(), "name_ambiguous");
    assert!(err.message().contains("a, b"), "{}", err.message());
}

#[test]
fn the_pilot_lists_every_project_and_a_session_its_own() {
    let mut f = fx("sc-list");
    let (ra, rb) = two(&mut f);
    open_in(&f, "st-1", &ra);
    open_in(&f, "st-2", &rb);
    let out = f.run(chantier::LIST, &[], &[]).unwrap();
    let want = [("st-1", "a"), ("st-2", "b")].map(|(n, p)| (n.to_string(), p.to_string()));
    assert_eq!(pairs(&out, "chantiers", "chantier", "project"), want);
    let reg = Registry(&f.projects);
    let mine = run(rows(&view(&f), &reg, Scope::Session("a"), "chantier")).unwrap();
    let names: Vec<_> = mine.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["st-1"]);
}

#[test]
fn sibling_sessions_of_another_project_are_not_resumed() {
    let f = fx("sc-sib");
    let reg = Fake(vec![("a", "/ra"), ("b", "/rb")]);
    let plant_session = |id: &str, repo: &str| {
        let fields = vec![
            ("chantier", "st-1".to_string()),
            ("role", "codeur".to_string()),
            ("state", "active".to_string()),
            ("repo", repo.to_string()),
        ];
        run(view(&f).apply(&record("session", id, fields))).unwrap();
    };
    plant_session("s-1", "/ra");
    plant_session("s-2", "/rb");
    let all = run(session::recs(&view(&f))).unwrap();
    let first = all.iter().find(|r| r.id == "s-1").unwrap();
    assert!(super::super::wake::siblings(&all, first, &reg).is_empty());
    plant_session("s-3", "/ra");
    let all = run(session::recs(&view(&f))).unwrap();
    let first = all.iter().find(|r| r.id == "s-1").unwrap();
    let ids: Vec<_> = super::super::wake::siblings(&all, first, &reg)
        .iter()
        .map(|r| r.id.clone())
        .collect();
    assert_eq!(ids, ["s-3"]);
}

/// `st-1` of project `p` on `repo`: its copy, a stopped session and a compose project of that
/// name, then abandoned, which asks what to do with the copy. Returns the copy.
fn abandoned(f: &Fx, p: &str, repo: &str, id: &str) -> String {
    let data = f.dir.to_string_lossy();
    let copy = anvil_agents::session::scoped_copy_path(&data, p, "st-1", id);
    f.agents.repo.add(&copy, "main", "h1");
    run(f.agents.repo.worktree_add(repo, &copy, "x")).unwrap();
    for (k, v) in [
        ("chantier", "st-1"),
        ("repo", repo),
        ("role", "coder"),
        ("copy", &copy),
        ("state", "stopped"),
        ("tool_ref", "fk"),
    ] {
        f.put_field("session", id, k, v);
    }
    let kv = [("chantier", "st-1"), ("project", p)];
    let out = f.run(end::ABANDON, &kv, &[]).unwrap();
    assert_ne!(txt(&out, "question"), "", "{p}: the copy is asked about");
    f.docker.add_project(id);
    copy
}

fn settle_args(extra: &[(&str, &str)]) -> Value {
    let mut kv = vec![("chantier", "st-1"), ("answer", "release")];
    kv.extend_from_slice(extra);
    val(&kv, &[])
}

#[test]
fn settling_the_end_of_b_never_touches_the_same_name_in_a() {
    let mut f = fx("sc-settle");
    let (ra, rb) = two(&mut f);
    for repo in [&ra, &rb] {
        open_in(&f, "st-1", repo);
        f.agents.repo.add(repo, "main", "h0");
    }
    let kept = abandoned(&f, "a", &ra, "s-1");
    abandoned(&f, "b", &rb, "s-2");
    let asked = |p: &str| f.field("chantier", &scoped(p, "st-1"), "question");
    let open = asked("a");
    let settle = end::descriptors()
        .into_iter()
        .find(|d| d.name == end::SETTLE)
        .unwrap();
    // the schema first: the dispatcher refuses a key it does not declare
    let named = settle_args(&[("project", "b")]);
    assert_eq!(anvil_core::conforms(&settle.input, &named), Ok(()));
    let bare = f.run_as(None, end::SETTLE, settle_args(&[]));
    assert_eq!(refused(bare), "name_ambiguous");
    let ghost = f.run_as(None, end::SETTLE, settle_args(&[("project", "ghost")]));
    assert_eq!(refused(ghost), "chantier_unknown");
    f.run_as(None, end::SETTLE, named).unwrap();
    let left = |repo: &str| run(f.agents.repo.worktree_list(repo)).unwrap();
    assert_eq!(left(&rb), Vec::<String>::new());
    assert_eq!(left(&ra), [kept]);
    assert_eq!(f.docker.downs(), ["s-2"]);
    assert_eq!((asked("a"), asked("b")), (open.clone(), String::new()));
    let stays = |i: &anvil_core::Item| i.id == open && i.stored == StoredStatus::Active;
    assert!(f.items().iter().any(stays), "the question of a stays open");
}

#[test]
fn a_repository_that_changed_project_keeps_its_sessions_from_the_new_owner() {
    let mut f = fx("sc-moved");
    let (ra, rb) = two(&mut f);
    for repo in [&ra, &rb] {
        open_in(&f, "st-1", repo);
        f.agents.repo.add(repo, "main", "h0");
    }
    // the session of a has not been returned yet: a is not ended
    let copy =
        anvil_agents::session::scoped_copy_path(&f.dir.to_string_lossy(), "a", "st-1", "s-1");
    for (k, v) in [
        ("chantier", "st-1"),
        ("repo", &ra),
        ("role", "coder"),
        ("copy", &copy),
        ("state", "stopped"),
        ("tool_ref", "fk"),
    ] {
        f.put_field("session", "s-1", k, v);
    }
    f.docker.add_project("s-1");
    f.projects = vec![
        ProjectRef {
            name: "b".into(),
            repos: vec![ra.clone(), rb.clone()],
        },
        ProjectRef {
            name: "a".into(),
            repos: vec![],
        },
    ];
    abandoned(&f, "b", &rb, "s-2");
    f.run_as(None, end::SETTLE, settle_args(&[("project", "b")]))
        .unwrap();
    assert_eq!(f.docker.downs(), ["s-2"]);
    assert_eq!(f.field("session", "s-1", "released"), "");
    assert_eq!(f.field("session", "s-2", "released"), "1");
}

// ---- T-3: epic, milestone, verdict ----

#[test]
fn two_projects_can_each_have_an_epic_named_v1() {
    let mut f = fx("sc-epic");
    let (ra, rb) = two(&mut f);
    assert!(open_epic(&f, "v1", "M1", &ra).is_ok());
    assert!(open_epic(&f, "v1", "M1", &rb).is_ok());
    assert_eq!(f.field("epic", &scoped("a", "v1"), "repo"), ra);
    assert_eq!(f.field("epic", &scoped("b", "v1"), "repo"), rb);
    let listed = f.run(epic::LIST, &[], &[]).unwrap();
    let want = [("v1", "a"), ("v1", "b")].map(|(n, p)| (n.to_string(), p.to_string()));
    assert_eq!(pairs(&listed, "epics", "name", "project"), want);
    let bare = f.run(epic::DROP, &[("epic", "v1")], &[]);
    assert_eq!(refused(bare), "name_ambiguous");
    f.run(epic::DROP, &[("epic", "v1"), ("project", "a")], &[])
        .unwrap();
    let left = f.run(epic::LIST, &[], &[]).unwrap();
    let want = [("v1".to_string(), "b".to_string())];
    assert_eq!(pairs(&left, "epics", "name", "project"), want);
}

#[test]
fn a_40_character_epic_name_round_trips_through_open_list_and_drop() {
    let mut f = fx("sc-long");
    let (ra, _) = two(&mut f);
    let name = "e".repeat(40);
    open_epic(&f, &name, "M1 / beta", &ra).unwrap();
    assert_eq!(
        f.field("epic", &scoped("a", &name), "milestone"),
        "M1 / beta"
    );
    let listed = f.run(epic::LIST, &[], &[]).unwrap();
    assert_eq!(
        pairs(&listed, "epics", "name", "project"),
        [(name.clone(), "a".into())]
    );
    f.run(epic::DROP, &[("epic", name.as_str())], &[]).unwrap();
    let left = f.run(epic::LIST, &[], &[]).unwrap();
    assert!(items(&left, "epics").is_empty());
}

#[test]
fn a_milestone_text_is_per_project() {
    let mut f = fx("sc-ms");
    let (ra, rb) = two(&mut f);
    open_epic(&f, "e-a", "M1 / beta", &ra).unwrap();
    open_epic(&f, "e-b", "M1 / beta", &rb).unwrap();
    let key = "M1 / beta";
    let set = |extra: &[(&str, &str)]| {
        let mut kv = vec![("milestone", key), ("target", "2026-12-31")];
        kv.extend_from_slice(extra);
        f.run(dates::SET, &kv, &[])
    };
    assert_eq!(refused(set(&[])), "name_ambiguous");
    set(&[("project", "a")]).unwrap();
    assert_eq!(
        f.field("milestone", &scoped("a", key), "target"),
        "2026-12-31"
    );
    assert_eq!(f.field("milestone", &scoped("b", key), "target"), "");
    assert!(!exists(&f, "milestone", key));
}

#[test]
fn the_epic_end_date_of_a_does_not_move_b() {
    let mut f = fx("sc-end");
    let (ra, rb) = two(&mut f);
    open_epic(&f, "v1", "M1", &ra).unwrap();
    open_epic(&f, "v1", "M1", &rb).unwrap();
    let kv = [("epic", "v1"), ("end", "2026-12-31")];
    assert_eq!(refused(f.run(dates::SET, &kv, &[])), "name_ambiguous");
    let with = [("epic", "v1"), ("end", "2026-12-31"), ("project", "a")];
    f.run(dates::SET, &with, &[]).unwrap();
    assert_eq!(f.field("epic", &scoped("a", "v1"), "end"), "2026-12-31");
    assert_eq!(f.field("epic", &scoped("b", "v1"), "end"), "");
}

#[test]
fn a_verdict_of_project_a_is_not_visible_to_project_b() {
    let mut f = fx("sc-verdict");
    let (ra, rb) = two(&mut f);
    open_in(&f, "st-1", &ra);
    let repos: &[&str] = &[&ra, &rb];
    let docs = f
        .run(
            phase_docs::DOCUMENTS,
            &[("story", "ST-1")],
            &[("repo", repos)],
        )
        .unwrap();
    let kv = [
        ("story", "ST-1"),
        ("phase", "specs"),
        ("verdict", "approve"),
        ("note", ""),
        ("digest", &txt(&docs, "digest")),
        ("source", &txt(&docs, "source")),
    ];
    f.run(phase_docs::VERDICT, &kv, &[("repo", repos)]).unwrap();
    assert_eq!(
        f.field("phase_verdict", &scoped("a", "st-1.specs"), "verdict"),
        "approve"
    );
    let out = f
        .run(phase_docs::VERDICTS, &[], &[("repo", repos)])
        .unwrap();
    let want = [("specs".to_string(), "a".to_string())];
    assert_eq!(pairs(&out, "verdicts", "phase", "project"), want);
    let reg = Registry(&f.projects);
    let cat = "phase_verdict";
    assert!(
        run(rows(&view(&f), &reg, Scope::Session("b"), cat))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        run(rows(&view(&f), &reg, Scope::Session("a"), cat))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn the_epic_cap_counts_per_project() {
    let mut f = fx("sc-cap");
    let (ra, rb) = two(&mut f);
    for i in 0..50 {
        open_epic(&f, &format!("e-{i}"), "M1", &ra).unwrap();
    }
    assert_eq!(refused(open_epic(&f, "e-50", "M1", &ra)), "epic_invalid");
    assert!(open_epic(&f, "e-50", "M1", &rb).is_ok());
}

// ---- T-4: legacy adoption ----

/// Legacy records of the four categories under bare keys, all belonging to repo `repo`.
fn legacy(f: &Fx, repo: &str) {
    f.put("st-1", &Chantier::create(&legacy_specs(), "system", 1));
    f.put_field("chantier", "st-1", "repo", repo);
    let stories = ["ST-1=One".to_string()];
    let e = epic::Epic::declare("v1", "M1 / beta", repo, &stories, 1).unwrap();
    for (k, v) in e.fields() {
        f.put_field("epic", "v1", k, &v);
    }
    f.put_field("epic", "v1", "end", "");
    f.put_field("milestone", "M1 / beta", "target", "2026-12-20");
    for (k, v) in [("verdict", "approve"), ("digest", "d"), ("source", "s")] {
        f.put_field("phase_verdict", "st-1.specs", k, v);
    }
}

fn bare(f: &Fx) -> Vec<bool> {
    CATS.iter().map(|(c, n)| exists(f, c, n)).collect()
}

#[test]
fn a_single_project_adopts_its_legacy_records_on_the_first_write() {
    let mut f = fx("sc-adopt");
    let (ra, _) = two(&mut f);
    f.projects.truncate(1);
    legacy(&f, &ra);
    let kv = [("epic", "v1"), ("end", "2026-12-31")];
    f.run(dates::SET, &kv, &[]).unwrap();
    for (cat, name) in CATS {
        assert!(exists(&f, cat, &scoped("a", name)), "{cat} scoped");
        assert!(!exists(&f, cat, name), "{cat} old key");
        assert_eq!(f.field(cat, &scoped("a", name), "project"), "a", "{cat}");
    }
    assert_eq!(f.field("epic", &scoped("a", "v1"), "end"), "2026-12-31");
    assert_eq!(
        f.field("milestone", &scoped("a", "M1 / beta"), "target"),
        "2026-12-20"
    );
    assert_eq!(
        f.field("phase_verdict", &scoped("a", "st-1.specs"), "verdict"),
        "approve"
    );
}

#[test]
fn a_read_never_adopts() {
    let mut f = fx("sc-read");
    let (ra, _) = two(&mut f);
    f.projects.truncate(1);
    legacy(&f, &ra);
    f.run(epic::LIST, &[], &[]).unwrap();
    f.run(chantier::LIST, &[], &[]).unwrap();
    f.run(chantier::SHOW, &[("chantier", "st-1")], &[]).unwrap();
    let repos: &[&str] = &[&ra];
    f.run(phase_docs::VERDICTS, &[], &[("repo", repos)])
        .unwrap();
    assert_eq!(bare(&f), [true; 4]);
    for (cat, name) in CATS {
        assert!(!exists(&f, cat, &scoped("a", name)), "{cat}");
    }
}

#[test]
fn with_two_projects_legacy_stays_and_a_write_is_refused() {
    let mut f = fx("sc-two-legacy");
    let (ra, _) = two(&mut f);
    legacy(&f, &ra);
    let listed = f.run(epic::LIST, &[], &[]).unwrap();
    assert_eq!(
        pairs(&listed, "epics", "name", "project"),
        [("v1".into(), "".into())]
    );
    let out = f.run(chantier::LIST, &[], &[]).unwrap();
    let want = [("st-1".to_string(), String::new())];
    assert_eq!(pairs(&out, "chantiers", "chantier", "project"), want);
    let kv = [("epic", "v1"), ("end", "2026-12-31")];
    assert_eq!(refused(f.run(dates::SET, &kv, &[])), "legacy_unscoped");
    assert_eq!(bare(&f), [true; 4]);
    for (cat, name) in CATS {
        assert!(!exists(&f, cat, &scoped("a", name)), "{cat}");
    }
    assert_eq!(f.field("epic", "v1", "end"), "");
}

#[test]
fn adoption_is_idempotent() {
    let mut f = fx("sc-idem");
    let (ra, _) = two(&mut f);
    f.projects.truncate(1);
    legacy(&f, &ra);
    let end = |d: &str| {
        f.run(dates::SET, &[("epic", "v1"), ("end", d)], &[])
            .unwrap()
    };
    end("2026-12-30");
    let key = scoped("a", "st-1");
    let before = f.field("chantier", &key, "history");
    end("2026-12-31");
    assert_eq!(f.field("chantier", &key, "history"), before);
    assert_eq!(f.field("chantier", &key, "project"), "a");
    assert_eq!(f.field("epic", &scoped("a", "v1"), "end"), "2026-12-31");
    assert_eq!(bare(&f), [false; 4]);
}

#[test]
fn a_session_sees_legacy_only_with_one_project() {
    let f = fx("sc-sess-legacy");
    plant(&f, "chantier", "st-1", "");
    let one = Fake(vec![("a", "/ra")]);
    let two = Fake(vec![("a", "/ra"), ("b", "/rb")]);
    let mine = Scope::Session("a");
    let seen = run(rows(&view(&f), &one, mine, "chantier")).unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].project, "");
    assert!(
        run(rows(&view(&f), &two, mine, "chantier"))
            .unwrap()
            .is_empty()
    );
    let found = run(find(&view(&f), &one, mine, "chantier", "st-1", None)).unwrap();
    assert!(matches!(found, Found::One { legacy: true, .. }));
    let found = run(find(&view(&f), &two, mine, "chantier", "st-1", None)).unwrap();
    assert_eq!(found, Found::None);
}

#[test]
fn adopt_returns_the_moves_and_nothing_with_two_projects() {
    let f = fx("sc-adopt-fn");
    plant(&f, "epic", "v1", "");
    let one = Fake(vec![("a", "/ra")]);
    let w = run(adopt(&view(&f), &one)).unwrap();
    assert!(
        w.iter()
            .any(|(c, k, _)| c == "epic" && *k == scoped("a", "v1"))
    );
    assert!(
        w.iter()
            .any(|(c, k, ch)| c == "epic" && k == "v1" && *ch == Change::Delete)
    );
    let two = Fake(vec![("a", "/ra"), ("b", "/rb")]);
    assert!(run(adopt(&view(&f), &two)).unwrap().is_empty());
    let _ = val(&[], &[]);
}

// CTDD: RG-192-10
#[test]
fn a_launch_for_a_repo_in_two_projects_is_refused_project_ambiguous_and_leaves_nothing() {
    let mut f = fx("sc-ambiguous");
    let (ra, _) = two(&mut f);
    f.projects[1].repos.push(ra.clone());
    let before = f.session_ids();
    let kv = [
        ("chantier", "st-1"),
        ("repo", ra.as_str()),
        ("role", "story-writer"),
    ];
    let e = f.run("agents.session.launch", &kv, &[]).unwrap_err();
    assert_eq!(e.id(), "project_ambiguous");
    assert!(e.message().contains(&ra), "{}", e.message());
    assert_eq!(f.session_ids(), before);
    assert!(f.sim.launched().is_empty());
}

// ---- a name alone never ties a session to an item ----

#[test]
fn a_session_is_of_an_item_by_project_or_by_the_items_repository() {
    // a session whose copy names no project
    let f = fx("sc-works-for");
    f.put_field("session", "s-1", "chantier", "x");
    let reg = Fake(vec![
        ("a", "/ra"),
        ("a", "/ra2"),
        ("b", "/rb"),
        ("c", "/two"),
        ("d", "/two"),
    ]);
    // (item project, item repo, session repo)
    for (project, item, session, want) in [
        ("a", "/ra", "/ra2", true),
        ("a", "/ra", "/rb", false),
        ("a", "/ra", "/none", false),
        ("", "/ra", "/ra2", true),
        ("", "/ra", "/rb", false),
        ("", "/ra", "/none", false),
        ("", "/none", "/none", true),
        ("", "/none", "/other", false),
        ("", "/none", "/rb", false),
        ("", "/two", "/none", false),
        ("", "", "/rb", false),
    ] {
        f.put_field("session", "s-1", "repo", session);
        let key = match project {
            "" => "x".to_string(),
            p => scoped(p, "x"),
        };
        let got = works_for(&reg, &rec_of(&f, "s-1"), &key, item);
        assert_eq!(got, want, "{project:?} {item} {session}");
    }
}

#[test]
fn two_repositories_no_project_owns_share_a_scope_only_when_they_are_one() {
    let reg = Fake(vec![("a", "/ra"), ("a", "/ra2")]);
    assert!(same_scope(&reg, "/ra", "/ra2"));
    assert!(same_scope(&reg, "/none", "/none"));
    assert!(!same_scope(&reg, "/none", "/other"));
    assert!(!same_scope(&reg, "/ra", "/none"));
}

/// Projects `a` and `b` each hold `x`, with one session each (`s-a`, `s-b`) on a copy of its own.
fn twin_sessions(f: &mut Fx) -> [String; 2] {
    let (ra, rb) = two(f);
    let data = f.dir.to_string_lossy().into_owned();
    for (p, repo) in [("a", &ra), ("b", &rb)] {
        open_in(f, "x", repo);
        let id = format!("s-{p}");
        let copy = anvil_agents::session::scoped_copy_path(&data, p, "x", &id);
        for (k, v) in [("chantier", "x"), ("repo", repo), ("copy", &copy)] {
            f.put_field("session", &id, k, v);
        }
    }
    [ra, rb]
}

/// An authorized merge gesture of session `by`, which names no chantier when `named` is false.
fn gesture_of(f: &Fx, by: &str, named: bool) -> anvil_agents::pilot::Extension {
    let args = [
        ("title", "Ship"),
        ("tool", "t"),
        ("repo", "r"),
        ("copy", "/w"),
        ("command", "true"),
        ("scope", "draft"),
        ("target", ""),
        ("chantier", if named { "x" } else { "" }),
    ];
    let args = args.into_iter().filter(|(_, v)| !v.is_empty());
    let args = args.collect::<Vec<_>>();
    let lists: [(&str, &[&str]); 2] = [("unblocks", &[]), ("object", &["other:x"])];
    f.agents.repo.add("/w", "main", "h1");
    let out = f.run("agents.gesture.authorize", &args, &lists).unwrap();
    let id = txt(&out, "id");
    f.put_field("gesture", &id, "session", by);
    f.put_field("gesture", &id, "verified", "1");
    let ctx = f.ctx(None);
    let mut ext = run(super::super::pilot::pilot_load(&ctx.store, &id))
        .unwrap()
        .ext;
    ext.scope = "merge".into();
    ext
}

fn rec_of(f: &Fx, id: &str) -> session::Rec {
    let all = run(session::recs(&view(f))).unwrap();
    all.into_iter().find(|r| r.id == id).expect("a session")
}

/// Whether the started session `who` may run the gesture `g`, naming `x`.
fn runs(f: &Fx, who: &str, g: &anvil_agents::pilot::Extension) -> bool {
    let id = f.items().last().expect("a gesture").id.clone();
    let ctx = f.ctx(Some(who));
    let by = rec_of(f, who);
    let input = val(&[("gesture", &id), ("chantier", "x")], &[]);
    let t = run(f.agents.ticket(&ctx, &id, Some(&by), &input)).unwrap();
    run(f.agents.may_ask(&ctx, g, &t)).is_ok()
}

#[test]
fn a_proven_session_never_runs_the_gesture_of_the_same_name_in_another_project() {
    for named in [true, false] {
        let mut f = fx(&format!("sc-run-{named}"));
        twin_sessions(&mut f);
        f.put_field("session", "s-b2", "chantier", "x");
        let copy = rec_of(&f, "s-b").copy.replace("s-b", "s-b2");
        f.put_field("session", "s-b2", "copy", &copy);
        let g = gesture_of(&f, "s-b", named);
        assert!(!runs(&f, "s-a", &g), "the other project, named {named}");
        assert!(runs(&f, "s-b2", &g), "the same work item");
        assert!(runs(&f, "s-b", &g), "the depositor");
    }
}

#[test]
fn a_proven_session_that_declares_another_work_item_is_refused() {
    let mut f = fx("sc-contradict");
    twin_sessions(&mut f);
    gesture_of(&f, "s-a", true);
    let id = f.items().last().expect("a gesture").id.clone();
    let ask = |kv: &[(&str, &str)]| {
        let kv = [&[("gesture", id.as_str())][..], kv].concat();
        let ctx = f.ctx(Some("s-a"));
        let by = rec_of(&f, "s-a");
        let t = run(f.agents.ticket(&ctx, &id, Some(&by), &val(&kv, &[])));
        t.map(|t| t.item)
    };
    let own = Ok(scoped("a", "x"));
    assert_eq!(ask(&[]), own);
    assert_eq!(ask(&[("chantier", "x")]), own);
    assert_eq!(ask(&[("chantier", "x"), ("project", "a")]), own);
    let no = "gesture_identity_contradicted";
    assert_eq!(refused(ask(&[("chantier", "y")])), no);
    assert_eq!(refused(ask(&[("project", "b")])), no);
    assert_eq!(refused(ask(&[("chantier", "x"), ("project", "b")])), no);
}

#[test]
fn a_session_keeps_its_work_item_when_its_repository_changes_project() {
    let mut f = fx("sc-key");
    let [ra, rb] = twin_sessions(&mut f);
    let key = |f: &Fx, id: &str| session_item_key(&Registry(&f.projects), &rec_of(f, id));
    f.projects[0].repos.clear();
    f.projects[1].repos = vec![ra, rb];
    assert_eq!(key(&f, "s-a"), scoped("a", "x"));
    assert_eq!(key(&f, "s-b"), scoped("b", "x"));
    // a copy that names no project: the owner of the repository
    f.put_field("session", "s-a", "copy", "/elsewhere");
    assert_eq!(key(&f, "s-a"), scoped("b", "x"));
}

#[test]
fn a_go_does_not_follow_a_repository_to_another_project_even_when_the_copy_names_the_first() {
    let mut f = fx("sc-origin");
    twin_sessions(&mut f);
    f.projects[0].repos.push("/w".into());
    let g = gesture_of(&f, "s-a", true);
    let holds = |f: &Fx| {
        let from = run(f.agents.origin_of(&f.ctx(None), &g)).unwrap();
        (from.item.clone(), from.holds(&g.fingerprint))
    };
    let own = anvil_agents::gesture::WorkItem::Key(scoped("a", "x"));
    assert_eq!(holds(&f), (own.clone(), true));
    // its session keeps the same work item, the go dies: owned by both, by `b` alone, by none
    f.projects[1].repos.push("/w".into());
    assert_eq!(holds(&f), (own.clone(), false), "two owners");
    f.projects[0].repos.pop();
    assert_eq!(
        holds(&f),
        (own.clone(), false),
        "same work item, other project"
    );
    f.projects[1].repos.pop();
    assert_eq!(holds(&f), (own, false), "no owner");
}

#[test]
fn an_origin_that_does_not_read_is_not_another_origin() {
    let mut f = fx("sc-unread");
    twin_sessions(&mut f);
    f.projects[0].repos.push("/w".into());
    let g = gesture_of(&f, "s-a", true);
    let external = anvil_agents::pilot::Extension {
        verified: false,
        session: "ext".into(),
        ..g
    };
    let ctx = f.ctx(None);
    let from = |g: &anvil_agents::pilot::Extension| run(f.agents.origin_of(&ctx, g));
    assert!(from(&external).unwrap().holds(&external.fingerprint));
    // the work item's record
    f.put_field("chantier", &scoped("a", "x"), "phases", "garbage");
    assert!(from(&external).is_err());
    // a directory git does not read
    let copy = f.dir.to_string_lossy().into_owned();
    assert!(from(&anvil_agents::pilot::Extension { copy, ..external }).is_err());
}

#[test]
fn a_session_whose_work_item_has_no_project_is_unresolved_not_a_name() {
    let mut f = fx("sc-bare");
    twin_sessions(&mut f);
    f.put_field("session", "s-a", "copy", "/elsewhere");
    let g = gesture_of(&f, "s-a", true);
    f.projects.iter_mut().for_each(|p| p.repos.clear());
    let ctx = f.ctx(None);
    let item = |g: &anvil_agents::pilot::Extension| run(f.agents.origin_of(&ctx, g)).unwrap().item;
    assert_eq!(item(&g), anvil_agents::gesture::WorkItem::Unresolved);
    // only the authenticated pilot may ask: not a terminal, not even the session that deposited it
    let asks = |principal: anvil_core::Principal| {
        let who = super::super::exec_ticket::for_call(&principal, "g", 1);
        run(f.agents.may_ask(&ctx, &g, &who)).map_err(|r| r.id)
    };
    let depositor = anvil_core::Principal::Agent {
        session: Some("s-a".into()),
    };
    assert_eq!(asks(anvil_core::Principal::Pilot), Ok(()));
    for other in [depositor, anvil_core::Principal::LocalCli] {
        assert_eq!(asks(other), Err("gesture_identity_unresolved"));
    }
    // its session's record is gone
    let gone = anvil_agents::pilot::Extension {
        session: "s-gone".into(),
        chantier: String::new(),
        ..g
    };
    assert_eq!(item(&gone), anvil_agents::gesture::WorkItem::Unresolved);
}

#[test]
fn a_merge_go_waits_for_the_phases_of_its_own_project_after_a_repository_moved() {
    let mut f = fx("sc-gate");
    let [ra, rb] = twin_sessions(&mut f);
    f.projects[0].repos.clear();
    f.projects[1].repos = vec![ra, rb];
    // `a/x` is validated, `b/x` is not
    let ctx = f.ctx(None);
    let st = run(chantier::load(&ctx.store, &scoped("a", "x"))).unwrap();
    let mut rec = st.expect("a record").rec;
    while let Some(i) = rec.current() {
        let role = rec.phases[i].roles[0].clone();
        rec = rec.submit(&role, "s-a", 1).unwrap().next;
        rec = rec.decide("validate", 1).unwrap().next;
    }
    let w = chantier::writes(&scoped("a", "x"), &rec, vec![("project", "a".into())]);
    run(ctx.store.apply(&w)).unwrap();
    let gate = |by: &str| {
        let g = gesture_of(&f, by, false);
        let ctx = f.ctx(None);
        run(f.agents.merge_gate_in(&ctx.store, ctx.projects, &g))
    };
    assert_eq!(gate("s-a"), Ok(()));
    assert_eq!(refused(gate("s-b")), "phase_not_validated");
}

// ---- a repository that moved: its sessions act on the work item they were started for ----

/// `twin_sessions`, both live, after `a` gave its repository to `b`.
fn moved_twins(tag: &str) -> Fx {
    let mut f = fx(tag);
    let [ra, rb] = twin_sessions(&mut f);
    for id in ["s-a", "s-b"] {
        for (k, v) in [("role", "story-writer"), ("state", "active")] {
            f.put_field("session", id, k, v);
        }
        f.put_field("session", id, "tool_ref", &format!("ref-{id}"));
        f.put_field("session", id, "attempt", "1");
    }
    f.projects[0].repos.clear();
    f.projects[1].repos = vec![ra, rb];
    f
}

#[test]
fn a_session_reads_the_project_its_copy_was_cut_for() {
    let mut f = moved_twins("sc-home");
    let of = |f: &Fx, id: &str| session_project(&Registry(&f.projects), &rec_of(f, id));
    assert_eq!(of(&f, "s-a"), Some("a".into()));
    assert_eq!(of(&f, "s-b"), Some("b".into()));
    // `a` is removed: its session has no project, never the new owner's
    f.projects.remove(0);
    assert_eq!(of(&f, "s-a"), None);
    // a copy that names no project: the owner of the repository
    f.put_field("session", "s-a", "copy", "/elsewhere");
    assert_eq!(of(&f, "s-a"), Some("b".into()));
}

#[test]
fn sessions_of_two_projects_on_one_projects_repositories_are_not_siblings() {
    let f = moved_twins("sc-kin");
    let all = run(session::recs(&view(&f))).unwrap();
    let a = rec_of(&f, "s-a");
    let reg = Registry(&f.projects);
    assert!(super::super::wake::siblings(&all, &a, &reg).is_empty());
}

#[test]
fn a_session_does_not_resume_the_namesake_whose_repository_joined_its_project() {
    let f = moved_twins("sc-acts");
    let by = rec_of(&f, "s-b");
    let plan = super::super::wake::Plan::Resume;
    let r = run(f
        .agents
        .reserve_resume(&f.ctx(None), "s-a", Some(&by), plan));
    assert_eq!(r.expect_err("refused").id(), "resume_not_allowed");
}

#[test]
fn a_resume_is_checked_against_the_sessions_own_work_item() {
    let f = moved_twins("sc-wake");
    f.put_field("session", "s-a", "state", "stopped");
    std::fs::create_dir_all(rec_of(&f, "s-a").copy).unwrap();
    f.put_field("chantier", &scoped("a", "x"), "end", "abandoned");
    let r = f.run_as(None, super::super::wake::RESUME, val(&[("id", "s-a")], &[]));
    assert_eq!(refused(r), "chantier_ended");
}

#[test]
fn the_pilots_resume_counts_the_work_items_own_sessions() {
    let resume = |f: &Fx, p: &str| {
        let kv = [("chantier", "x"), ("option", "resume"), ("project", p)];
        f.run("agents.chantier.decide", &kv, &[])
    };
    // the session of `a` is live: its own work item waits for it
    let f = moved_twins("sc-resume-live");
    let e = resume(&f, "a").expect_err("s-a is live");
    assert!(e.message().contains("resume needs every session ended"));
    // it is lost: the work item of `b`, whose session ended, resumes
    f.put_field("session", "s-a", "lost", "1");
    f.put_field("session", "s-b", "state", "stopped");
    assert_eq!(refused(resume(&f, "a")), "session_lost");
    resume(&f, "b").expect("s-a is not of this work item");
}

#[test]
fn a_launch_counts_the_work_items_own_sessions() {
    let f = moved_twins("sc-gate");
    let rb = f.projects[1].repos[1].clone();
    f.put_field("session", "s-b", "chantier", "other");
    let gate = |f: &Fx| {
        run(f
            .agents
            .launch_gate(&f.ctx(None), "x", &rb, "story-writer", None))
        .map(|_| ())
    };
    assert_eq!(gate(&f), Ok(()), "s-a is not of this work item");
    f.put_field("session", "s-b", "chantier", "x");
    assert_eq!(refused(gate(&f)), "launch_exists");
}

#[test]
fn a_failed_launch_forgets_only_a_work_item_none_of_its_sessions_holds() {
    let f = moved_twins("sc-forget");
    f.put_field("session", "s-b", "chantier", "other");
    for p in ["a", "b"] {
        let key = scoped(p, "x");
        run(f.agents.forget_chantier(&f.ctx(None), &key, &f.dir)).unwrap();
    }
    assert!(exists(&f, "chantier", &scoped("a", "x")), "s-a holds it");
    assert!(!exists(&f, "chantier", &scoped("b", "x")));
}

#[test]
fn declaring_a_session_ended_looks_at_its_own_work_item() {
    let f = moved_twins("sc-declare");
    let declare = |f: &Fx| {
        let input = super::super::object([
            ("id", Value::Str("s-a".into())),
            ("confirm", Value::Bool(true)),
        ]);
        let out = f
            .run_as(None, "agents.session.declare-ended", input)
            .unwrap();
        txt(&out, "reconcile")
    };
    // the work item of `b` has no session: a launch is owed there, not for `s-a`
    f.put_field("session", "s-b", "chantier", "other");
    f.put_field("session", "s-a", "lost", "1");
    assert_eq!(declare(&f), "none");
    // `s-a` held an older attempt: its own launch is owed, whatever `s-b` holds
    f.put_field("session", "s-b", "chantier", "x");
    f.put_field("session", "s-a", "attempt", "0");
    f.put_field("session", "s-a", "state", "active");
    f.put_field("session", "s-a", "ended_by_pilot", "");
    f.put_field("session", "s-a", "lost", "1");
    assert_eq!(declare(&f), "due");
}

#[test]
fn a_launch_waits_for_the_epic_of_the_project_it_lands_in_whoever_asks() {
    let f = moved_twins("sc-prereq");
    let [ra, rb] = [0, 1].map(|i| f.projects[1].repos[i].clone());
    for id in ["ST-1", "ST-2"] {
        let d = std::path::Path::new(&rb).join(".ctdd/stories").join(id);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("state.json"), WAITING).unwrap();
    }
    let kv = [
        ("name", "e"),
        ("title", "E"),
        ("milestone", "m"),
        ("repo", &rb),
    ];
    let lists: [(&str, &[&str]); 2] = [("story", &["ST-1=a", "ST-2=b"]), ("after", &["ST-2=ST-1"])];
    f.run(epic::OPEN, &kv, &lists).unwrap();
    // the prerequisites come before the caller's proof, so a named session is enough here
    for by in [None, Some("s-a"), Some("s-b")] {
        let ctx = f.ctx(by);
        let go = f
            .agents
            .launch_machine("st-2", &ra, "story-writer", "", "go", None, &ctx);
        assert_eq!(refused(run(go)), "story_blocked", "{by:?}");
    }
}

#[test]
fn the_same_work_item_holds_both_ways() {
    let mut f = moved_twins("sc-both-ways");
    let same = |f: &Fx| {
        let (a, b) = (rec_of(f, "s-a"), rec_of(f, "s-b"));
        let reg = Registry(&f.projects);
        [same_item(&reg, &a, &b), same_item(&reg, &b, &a)]
    };
    assert_eq!(same(&f), [false, false]);
    // two copies that name no project, on repositories of one project, then of none
    f.put_field("session", "s-a", "copy", "/w/x/s-a");
    f.put_field("session", "s-b", "copy", "/w/x/s-b");
    assert_eq!(same(&f), [true, true]);
    f.projects[1].repos.clear();
    assert_eq!(same(&f), [false, false], "two repositories no project owns");
    let ra = f.field("session", "s-a", "repo");
    f.put_field("session", "s-b", "repo", &ra);
    assert_eq!(same(&f), [true, true], "the same repository");
}

#[test]
fn the_views_of_a_work_item_count_its_own_sessions_after_a_repository_moved() {
    let f = moved_twins("sc-views");
    let holds = |p: &str| {
        let st = run(chantier::load(&view(&f), &scoped(p, "x")))
            .unwrap()
            .unwrap();
        let all = run(session::recs(&view(&f))).unwrap();
        let of = chantier::mine_of(&all, &Registry(&f.projects), &st);
        of.iter().map(|r| r.id.clone()).collect::<Vec<_>>()
    };
    assert_eq!(
        (holds("a"), holds("b")),
        (vec!["s-a".into()], vec!["s-b".into()])
    );
}

#[test]
fn the_session_list_offers_what_its_own_work_item_allows_after_a_repository_moved() {
    let f = moved_twins("sc-list");
    // the item of `a` is ended, `s-a` stopped: no resume of `s-a`, whatever the item of `b` says
    f.put_field("chantier", &scoped("a", "x"), "end", "abandoned");
    f.put_field("session", "s-a", "state", "stopped");
    let why = |by: Option<&str>| {
        let out = f.run_as(by, "agents.session.list", val(&[], &[])).unwrap();
        let rows = items(&out, "sessions");
        let row = rows.iter().find(|r| txt(r, "id") == "s-a").expect("a row");
        let acts = items(row, "other_actions");
        let resume = acts.iter().find(|a| txt(a, "action") == "resume");
        txt(resume.expect("resume"), "reason")
    };
    assert_eq!(why(None), "work_item_final");
    // a session of `b` learns nothing of the work item of `a`
    assert_eq!(why(Some("s-b")), "no_work_item");
}

#[test]
fn the_cap_and_a_lost_launch_look_at_the_work_items_own_sessions() {
    let f = moved_twins("sc-cap");
    let rb = f.projects[1].repos[1].clone();
    let all = run(session::recs(&view(&f))).unwrap();
    assert_eq!(
        session::cap_count(&all, &Registry(&f.projects), "x", &rb),
        1
    );
    f.put_field("session", "s-a", "lost", "1");
    let lost = |f: &Fx| run(f.agents.lost_by_launch(&f.ctx(None), "x", &rb, 1)).unwrap();
    assert_eq!(lost(&f), None, "s-a is of the other work item");
    f.put_field("session", "s-b", "lost", "1");
    assert_eq!(lost(&f), Some("s-b".into()));
}

#[test]
fn only_the_authenticated_pilot_gets_a_pilot_ticket() {
    use super::super::exec_ticket::{issue, redeem};
    let mut f = fx("sc-ticket");
    twin_sessions(&mut f);
    gesture_of(&f, "s-a", true);
    let id = f.items().last().expect("a gesture").id.clone();
    let pilot_of = |principal: anvil_core::Principal| {
        let ctx = anvil_core::Context {
            principal,
            ..f.ctx(None)
        };
        let t = run(f.agents.ticket(&ctx, &id, None, &val(&[], &[]))).unwrap();
        // as the envelope reads it back
        let tid = run(issue(&ctx.store, &t)).unwrap();
        let back = run(redeem(&ctx.store, &tid, &id, ctx.clock.now())).unwrap();
        (back.pilot, back.item)
    };
    let nothing = String::new;
    assert_eq!(pilot_of(anvil_core::Principal::Pilot), (true, nothing()));
    assert_eq!(
        pilot_of(anvil_core::Principal::LocalCli),
        (false, nothing())
    );
    let session = Some("s-a".into());
    let agent = anvil_core::Principal::Agent { session };
    assert!(!pilot_of(agent).0);
}

/// An epic of `repo` with `stories`, `after` among their waits.
fn epic_in(f: &Fx, name: &str, repo: &str, stories: &[&str], after: &[&str]) {
    for id in stories.iter().map(|s| s.split('=').next().unwrap()) {
        let d = std::path::Path::new(repo).join(".ctdd/stories").join(id);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("state.json"), WAITING).unwrap();
    }
    let kv = [
        ("name", name),
        ("title", name),
        ("milestone", "m"),
        ("repo", repo),
    ];
    let lists: [(&str, &[&str]); 2] = [("story", stories), ("after", after)];
    f.run(epic::OPEN, &kv, &lists).unwrap();
}

/// The refusal of a launch of `name` on `repo` by the machine, empty when it starts.
fn launch_refusal(f: &Fx, name: &str, repo: &str) -> String {
    let ctx = f.ctx(None);
    let go = f
        .agents
        .launch_machine(name, repo, "story-writer", "", "go", None, &ctx);
    run(go).err().map_or(String::new(), |e| e.id().to_string())
}

#[test]
fn a_story_waits_for_the_story_of_another_project_until_it_ends() {
    let mut f = fx("sc-foreign-dep");
    let (ra, rb) = two(&mut f);
    epic_in(&f, "eb", &rb, &["ST-9=n", "ST-3=t"], &["ST-3=ST-9"]);
    epic_in(&f, "ea", &ra, &["ST-2=b"], &["ST-2=ST-9"]);
    assert_eq!(launch_refusal(&f, "st-2", &ra), "story_blocked");
    open_in(&f, "st-9", &rb);
    assert_eq!(launch_refusal(&f, "st-2", &ra), "story_blocked", "open");
    // the waits of a namesake in the other project's epic are not this story's
    assert_ne!(launch_refusal(&f, "st-3", &ra), "story_blocked");
    assert_eq!(launch_refusal(&f, "st-3", &rb), "story_blocked");
    f.put_field("chantier", &scoped("b", "st-9"), "end", "ended");
    assert_ne!(launch_refusal(&f, "st-2", &ra), "story_blocked", "ended");
}

#[test]
fn a_legacy_epic_still_holds_its_stories_with_two_projects() {
    let mut f = fx("sc-legacy-dep");
    let (ra, rb) = two(&mut f);
    epic_in(&f, "e", &ra, &["ST-1=a", "ST-2=b"], &["ST-2=ST-1"]);
    let key = scoped("a", "e");
    for k in [
        "title",
        "milestone",
        "repo",
        "stories",
        "after",
        "created_at",
        "updated_at",
    ] {
        f.put_field("epic", "e", k, &f.field("epic", &key, k));
    }
    let ctx = f.ctx(None);
    let gone = vec![("epic".to_string(), key.clone(), Change::Delete)];
    run(ctx.store.apply(&gone)).unwrap();
    assert!(!exists(&f, "epic", &key) && exists(&f, "epic", "e"));
    assert_eq!(launch_refusal(&f, "st-2", &ra), "story_blocked");
    assert_ne!(
        launch_refusal(&f, "st-2", &rb),
        "story_blocked",
        "not its epic"
    );
}
