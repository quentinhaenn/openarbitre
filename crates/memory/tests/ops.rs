//! Store operations of the memory against the simulated store (ST-41 T-4; matrix rows 1 to 11c,
//! 21, 23 to 25, 27 to 30). Search needs a text index: it is tested with SQLite in `arbitre`.

use arbitre_core::{Author, DeviceId, Position, SimClock, SimStore, Store, ready};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx, Failure};
use arbitre_memory::record::{Attest, Project, Scope};

struct Fx {
    store: SimStore,
    clock: SimClock,
}

fn fx() -> Fx {
    Fx {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(1_000),
    }
}

fn project(name: &str, env: &str, repos: &[&str]) -> Project {
    Project {
        name: name.into(),
        environment: env.into(),
        repos: repos.iter().map(|r| (*r).into()).collect(),
    }
}

fn session(author: &str) -> Attest {
    Attest {
        author: author.into(),
        verified: false,
        tool: None,
        revision: Some("abc123".into()),
        fingerprints: Some([("r1:src/a.rs".to_string(), Some("f1".to_string()))].into()),
    }
}

fn req(statement: &str, concerns: &[&str], attest: Attest) -> AssertReq {
    AssertReq {
        kinds: vec!["finding".into()],
        statement: statement.into(),
        concerns: concerns
            .iter()
            .map(|c| Locator::parse(c, &["r1".to_string()]).unwrap())
            .collect(),
        links: vec![],
        attest,
    }
}

impl Fx {
    fn ctx<'a>(&'a self, seed: &'a str, author: Author) -> Ctx<'a> {
        self.clock.advance(1);
        Ctx::new(&self.clock, author, seed)
    }

    fn assert(&self, seed: &str, p: &Project, r: &AssertReq) -> Result<String, Failure> {
        ready(ops::assert(
            &self.store,
            &self.ctx(seed, Author::CliUser),
            p,
            r,
        ))
    }

    fn writes(&self) -> usize {
        ready(self.store.writes_since(Position::START))
            .unwrap()
            .len()
    }
}

fn refused(e: Failure) -> String {
    match e {
        Failure::Refused(e) => e.id().to_string(),
        Failure::Apply(a) => panic!("{a:?}"),
    }
}

#[test]
fn a_finding_on_a_file_is_readable_with_its_attestation_and_edge() {
    // rows 1, 7
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let id = f
        .assert(
            "s1",
            &p,
            &req("auth is flaky", &["r1:src/a.rs"], session("s-1")),
        )
        .unwrap();
    let v = ready(ops::read(&f.store, &p.scope(), &id)).unwrap();
    assert_eq!(v.summary.statement, "auth is flaky");
    assert_eq!(v.summary.kinds, ["finding"]);
    assert_eq!(v.attestations.len(), 1);
    let a = &v.attestations[0].attest;
    assert_eq!((a.author.as_str(), a.verified), ("s-1", false));
    assert_eq!(
        a.fingerprints.as_ref().unwrap()["r1:src/a.rs"].as_deref(),
        Some("f1")
    );
    assert_eq!(v.edges.len(), 1);
    assert_eq!(
        (v.edges[0].edge.name.as_str(), v.edges[0].edge.retired),
        ("concerns", false)
    );
    assert!(!v.summary.untyped && v.summary.alert.is_none());
}

#[test]
fn a_writer_outside_any_copy_leaves_revision_and_fingerprints_absent() {
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let bare = Attest {
        revision: None,
        fingerprints: None,
        ..session("s-1")
    };
    let id = f.assert("s1", &p, &req("x fact", &[], bare)).unwrap();
    let a = ready(ops::read(&f.store, &p.scope(), &id))
        .unwrap()
        .attestations
        .remove(0)
        .attest;
    assert_eq!((a.revision, a.fingerprints), (None, None));
}

#[test]
fn naming_a_file_twice_gives_one_individual_and_two_edges() {
    // row 8
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let a = f
        .assert("s1", &p, &req("first", &["r1:src/a.rs"], session("s-1")))
        .unwrap();
    let b = f
        .assert("s2", &p, &req("second", &["r1:src/a.rs"], session("s-2")))
        .unwrap();
    let (va, vb) = (
        ready(ops::read(&f.store, &p.scope(), &a)).unwrap(),
        ready(ops::read(&f.store, &p.scope(), &b)).unwrap(),
    );
    assert_eq!(va.edges[0].edge.to, vb.edges[0].edge.to, "one individual");
    assert_ne!(va.edges[0].edge.id, vb.edges[0].edge.id);
    let individual = ready(ops::read(&f.store, &p.scope(), &va.edges[0].edge.to)).unwrap();
    assert_eq!(individual.summary.statement, "r1:src/a.rs");
    assert_eq!(individual.summary.kinds, ["file/component"]);
    assert_eq!(
        individual.edges.len(),
        2,
        "both edges arrive at the individual"
    );
}

#[test]
fn a_kind_outside_the_vocabulary_is_accepted_and_untyped() {
    // row 3
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let mut r = req("debt here", &[], session("s-1"));
    r.kinds = vec!["debt".into()];
    let id = f.assert("s1", &p, &r).unwrap();
    assert!(
        ready(ops::read(&f.store, &p.scope(), &id))
            .unwrap()
            .summary
            .untyped
    );
}

#[test]
fn a_link_to_another_project_or_nowhere_is_refused_and_nothing_is_written() {
    // rows 4, 5, 6
    let f = fx();
    let (p, q) = (
        project("p", "employer", &["r1"]),
        project("q", "personal", &["r2"]),
    );
    let other = f
        .assert("s1", &q, &req("in q", &[], session("s-1")))
        .unwrap();
    let before = f.writes();
    let link = |name: &str, to: &str| {
        let mut r = req("in p", &[], session("s-1"));
        r.links = vec![(name.into(), to.into())];
        f.assert("s2", &p, &r).map_err(refused)
    };
    assert_eq!(
        link("confirms", &other),
        Err("memory_scope_mismatch".to_string())
    );
    assert_eq!(
        link("confirms", "nope"),
        Err("memory_target_unknown".to_string())
    );
    assert_eq!(
        link("blocks", &other),
        Err("memory_edge_forbidden".to_string())
    );
    assert_eq!(f.writes(), before);
}

#[test]
fn a_typed_link_within_the_scope_is_kept() {
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let a = f
        .assert("s1", &p, &req("old claim", &[], session("s-1")))
        .unwrap();
    let mut r = req("new claim", &[], session("s-2"));
    r.links = vec![("contradicts".into(), a.clone())];
    let b = f.assert("s2", &p, &r).unwrap();
    let v = ready(ops::read(&f.store, &p.scope(), &b)).unwrap();
    assert_eq!(
        (v.edges[0].edge.name.as_str(), v.edges[0].edge.to.as_str()),
        ("contradicts", a.as_str())
    );
    assert!(!v.summary.untyped);
}

#[test]
fn a_store_failure_mid_write_leaves_nothing_visible() {
    // row 11
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    f.assert("s0", &p, &req("seen", &[], session("s-1")))
        .unwrap();
    let before = f.writes();
    f.store.crash_next_write();
    assert!(
        f.assert("s1", &p, &req("lost", &["r1:x.rs"], session("s-1")))
            .is_err()
    );
    f.store.reopen();
    assert_eq!(f.writes(), before);
    let found = ready(ops::knowledge(&f.store, "lost")).unwrap();
    assert!(found.is_none());
}

#[test]
fn another_scope_cannot_read_by_id() {
    // row 21
    let f = fx();
    let (p, q) = (
        project("p", "employer", &["r1"]),
        project("q", "personal", &["r2"]),
    );
    let id = f
        .assert("s1", &p, &req("secret", &[], session("s-1")))
        .unwrap();
    let e = ready(ops::read(&f.store, &q.scope(), &id)).unwrap_err();
    assert_eq!(refused(e), "memory_not_found");
    let same_name_other_env = Scope {
        project: "p".into(),
        environment: "personal".into(),
    };
    assert!(ready(ops::read(&f.store, &same_name_other_env, &id)).is_err());
}

#[test]
fn classifying_twice_makes_one_individual_with_two_classes() {
    // row 10
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let loc = Locator::parse("r1:src/db", &p.repos).unwrap();
    let c = |class: &str, seed: &str| {
        ready(ops::classify(
            &f.store,
            &f.ctx(seed, Author::CliUser),
            &p,
            &loc,
            class,
            &session("s-1"),
        ))
        .unwrap()
    };
    let (id, changed) = c("trap", "c1");
    assert!(changed);
    let (again, changed) = c("convention", "c2");
    assert_eq!((again.as_str(), changed), (id.as_str(), true));
    assert!(!c("trap", "c3").1, "same class again writes nothing");
    let v = ready(ops::read(&f.store, &p.scope(), &id)).unwrap();
    let mut kinds = v.summary.kinds.clone();
    kinds.sort();
    assert_eq!(kinds, ["convention", "file/component", "trap"]);
    assert_eq!(
        v.edges.iter().filter(|e| e.edge.name == "kind_of").count(),
        2
    );
    assert!(!v.summary.untyped);
}

fn withdraw(f: &Fx, id: &str, by: &str, on: bool) -> Result<(), Failure> {
    ready(ops::withdraw(
        &f.store,
        &f.ctx("w", Author::CliUser),
        id,
        by,
        on,
    ))
}

#[test]
fn withdraw_then_restore_is_traced_and_the_content_stays() {
    // rows 23, 25, 11c
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let id = f
        .assert("s1", &p, &req("keep me", &["r1:a.rs"], session("s-1")))
        .unwrap();
    withdraw(&f, &id, "s-2", true).unwrap();
    let v = ready(ops::read(&f.store, &p.scope(), &id)).unwrap();
    assert!(v.summary.withdrawn);
    assert_eq!(
        (
            v.summary.statement.as_str(),
            v.attestations.len(),
            v.edges.len()
        ),
        ("keep me", 1, 1)
    );
    assert_eq!(
        refused(withdraw(&f, &id, "s-2", true).unwrap_err()),
        "memory_state_unchanged"
    );
    withdraw(&f, &id, "s-3", false).unwrap();
    let v = ready(ops::read(&f.store, &p.scope(), &id)).unwrap();
    assert!(!v.summary.withdrawn);
    let trace: Vec<_> = v
        .trace
        .iter()
        .map(|t| (t.withdrawn, t.by.as_str()))
        .collect();
    assert_eq!(trace, [(true, "s-2"), (false, "s-3")]);
    assert_eq!(
        refused(withdraw(&f, &id, "s-3", false).unwrap_err()),
        "memory_state_unchanged"
    );
    assert_eq!(
        refused(withdraw(&f, "nope", "s", true).unwrap_err()),
        "memory_not_found"
    );
}

#[test]
fn a_session_withdrawing_user_knowledge_raises_the_alert() {
    // row 24
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let user = Attest {
        author: "user".into(),
        verified: true,
        ..session("user")
    };
    let id = f.assert("s1", &p, &req("pilot rule", &[], user)).unwrap();
    let kept = ready(ops::read(&f.store, &p.scope(), &id))
        .unwrap()
        .attestations
        .remove(0)
        .attest;
    assert_eq!((kept.author.as_str(), kept.verified), ("user", true));
    withdraw(&f, &id, "user", true).unwrap();
    assert!(
        ready(ops::read(&f.store, &p.scope(), &id))
            .unwrap()
            .summary
            .alert
            .is_none(),
        "the pilot itself"
    );
    withdraw(&f, &id, "user", false).unwrap();
    withdraw(&f, &id, "s-7", true).unwrap();
    let alert = ready(ops::read(&f.store, &p.scope(), &id))
        .unwrap()
        .summary
        .alert;
    assert_eq!(alert.map(|a| a.as_str()), Some("user_knowledge_withdrawn"));
}

#[test]
fn naming_a_withdrawn_individual_restores_it_and_a_retired_edge_stays_traced() {
    let f = fx();
    let p = project("p", "employer", &["r1"]);
    let a = f
        .assert("s1", &p, &req("one", &["r1:a.rs"], session("s-1")))
        .unwrap();
    let ind = ready(ops::read(&f.store, &p.scope(), &a)).unwrap().edges[0]
        .edge
        .to
        .clone();
    withdraw(&f, &ind, "s-1", true).unwrap();
    assert!(ready(ops::read(&f.store, &p.scope(), &a)).unwrap().edges[0].dangling);
    f.assert("s2", &p, &req("two", &["r1:a.rs"], session("s-2")))
        .unwrap();
    assert!(
        !ready(ops::read(&f.store, &p.scope(), &ind))
            .unwrap()
            .summary
            .withdrawn
    );
    let edge = ready(ops::read(&f.store, &p.scope(), &a)).unwrap().edges[0]
        .edge
        .id
        .clone();
    let ctx = f.ctx("e", Author::CliUser);
    ready(ops::withdraw_edge(&f.store, &ctx, &edge, "s-9")).unwrap();
    let e = ready(ops::read(&f.store, &p.scope(), &a))
        .unwrap()
        .edges
        .remove(0)
        .edge;
    assert_eq!((e.retired, e.retired_by.as_deref()), (true, Some("s-9")));
    let again = ready(ops::withdraw_edge(
        &f.store,
        &f.ctx("e2", Author::CliUser),
        &edge,
        "s-9",
    ));
    assert_eq!(refused(again.unwrap_err()), "memory_state_unchanged");
}

#[test]
fn projects_keep_repositories_disjoint_and_the_old_scope_keeps_its_environment() {
    // rows 27, 28, 30
    let f = fx();
    let set = |n: &str, env: &str, repos: &[&str]| {
        let repos: Vec<String> = repos.iter().map(|r| (*r).to_string()).collect();
        ready(ops::set_project(
            &f.store,
            &f.ctx("p", Author::UiUser),
            n,
            env,
            &repos,
        ))
    };
    set("a", "employer", &["r1"]).unwrap();
    assert_eq!(
        refused(set("b", "personal", &["r1", "r2"]).unwrap_err()),
        "memory_repo_taken"
    );
    assert_eq!(
        refused(set("b", "elsewhere", &["r2"]).unwrap_err()),
        "memory_invalid"
    );
    assert_eq!(
        refused(set("b", "personal", &[]).unwrap_err()),
        "memory_invalid"
    );
    set("b", "personal", &["r2"]).unwrap();
    set("a", "employer", &["r1", "r3"]).unwrap();
    let names: Vec<_> = ready(ops::projects(&f.store))
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(names, ["a", "b"]);
    let p = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    let id = f
        .assert("s1", &p, &req("before", &[], session("s-1")))
        .unwrap();
    set("a", "personal", &["r1", "r3"]).unwrap();
    let moved = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    assert_eq!(moved.environment, "personal");
    let old = ready(ops::knowledge(&f.store, &id)).unwrap().unwrap();
    assert_eq!(old.scope.environment, "employer", "a copy, not a reference");
}
#[test]
fn a_global_note_is_in_no_project_and_in_no_other_environment() {
    let f = fx();
    let g = Project::global("employer", vec!["r1".into()]);
    let p = project("p", "employer", &["r1"]);
    let id = f
        .assert("s1", &g, &req("keep it simple", &[], session("s-1")))
        .unwrap();
    let v = ready(ops::read(&f.store, &g.scope(), &id)).unwrap();
    assert_eq!(
        (v.scope.project.as_str(), v.scope.environment.as_str()),
        ("global", "employer")
    );
    for other in [p.scope(), Scope::global("personal")] {
        let e = ready(ops::read(&f.store, &other, &id)).unwrap_err();
        assert_eq!(refused(e), "memory_not_found");
    }
    let mut link = req("in p", &[], session("s-1"));
    link.links = vec![("confirms".into(), id)];
    assert_eq!(
        f.assert("s2", &p, &link).map_err(refused),
        Err("memory_scope_mismatch".to_string())
    );
}

#[test]
fn removing_a_project_frees_its_repositories_and_keeps_its_notes() {
    // ST-90: only the project record goes.
    let f = fx();
    let ctx = f.ctx("p", Author::UiUser);
    let set = |n: &str, r: &str| {
        ready(ops::set_project(
            &f.store,
            &ctx,
            n,
            "employer",
            &[r.to_string()],
        ))
        .unwrap()
    };
    set("a", "r1");
    let p = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    let id = f
        .assert("s1", &p, &req("kept", &[], session("s-1")))
        .unwrap();
    assert_eq!(
        refused(ready(ops::remove_project(&f.store, &ctx, "nobody")).unwrap_err()),
        "memory_project_unknown"
    );
    ready(ops::remove_project(&f.store, &ctx, "a")).unwrap();
    assert!(ready(ops::projects(&f.store)).unwrap().is_empty());
    assert!(
        ready(ops::knowledge(&f.store, &id)).unwrap().is_some(),
        "the note stays"
    );
    assert_eq!(
        refused(ready(ops::remove_project(&f.store, &ctx, "a")).unwrap_err()),
        "memory_project_unknown"
    );
    set("b", "r1"); // the repository is free again
    set("a", "r2"); // and the name can be declared again
    assert_eq!(ready(ops::projects(&f.store)).unwrap().len(), 2);
}

#[test]
fn a_project_cannot_be_named_global() {
    let f = fx();
    let ctx = f.ctx("", Author::UiUser);
    let e = ready(ops::set_project(
        &f.store,
        &ctx,
        "global",
        "employer",
        &["r9".into()],
    ))
    .unwrap_err();
    assert_eq!(refused(e), "memory_invalid");
    assert!(ready(ops::projects(&f.store)).unwrap().is_empty());
}

#[test]
fn a_note_about_a_gesture_has_a_gesture_individual_and_no_path() {
    let f = fx();
    let g = Project::global("employer", vec!["r1".into()]);
    let mut r = req("decide with care", &["gesture:rq1"], session("s-1"));
    r.attest.fingerprints = None;
    let id = f.assert("s1", &g, &r).unwrap();
    let v = ready(ops::read(&f.store, &g.scope(), &id)).unwrap();
    assert!(v.summary.paths.is_empty());
    let key = arbitre_memory::key::key_id(&g.scope().partition(), &Locator::Gesture("rq1".into()));
    let target = ready(ops::read(&f.store, &g.scope(), &key)).unwrap();
    assert_eq!(
        (target.summary.statement.as_str(), target.summary.kinds),
        ("gesture:rq1", vec!["gesture".to_string()])
    );
}
