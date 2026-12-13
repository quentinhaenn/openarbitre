//! The project registry against the simulated store (`ops::set_project`, `remove_project`,
//! `projects`, `project`). Moved from `ops.rs` (ST-123); the checks that read a v1 note are gone
//! with the notes.

use anvil_core::{Author, DeviceId, SimClock, SimStore, ready};
use anvil_memory::ops::{self, Ctx, Failure};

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

impl Fx {
    fn ctx<'a>(&'a self, seed: &'a str, author: Author) -> Ctx<'a> {
        self.clock.advance(1);
        Ctx::new(&self.clock, author, seed)
    }
}

fn refused(e: Failure) -> String {
    match e {
        Failure::Refused(e) => e.id().to_string(),
        Failure::Apply(a) => panic!("{a:?}"),
    }
}

#[test]
fn projects_keep_repositories_disjoint_and_a_project_can_change_environment() {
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
    set("a", "personal", &["r1", "r3"]).unwrap();
    let moved = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    assert_eq!(moved.environment, "personal");
    assert_eq!(moved.repos, ["r1", "r3"]);
}

#[test]
fn removing_a_project_frees_its_repositories() {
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
    assert_eq!(
        refused(ready(ops::remove_project(&f.store, &ctx, "nobody")).unwrap_err()),
        "memory_project_unknown"
    );
    ready(ops::remove_project(&f.store, &ctx, "a")).unwrap();
    assert!(ready(ops::projects(&f.store)).unwrap().is_empty());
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

// CTDD: RG-192-9
#[test]
fn a_project_cannot_be_named_unassigned_the_pseudo_project_of_the_role_cards() {
    let f = fx();
    let ctx = f.ctx("", Author::UiUser);
    let e = ready(ops::set_project(
        &f.store,
        &ctx,
        "unassigned",
        "employer",
        &["r9".into()],
    ))
    .unwrap_err();
    assert_eq!(refused(e), "memory_invalid");
    assert!(ready(ops::projects(&f.store)).unwrap().is_empty());
    // a name that only starts with it is a name
    ready(ops::set_project(
        &f.store,
        &ctx,
        "unassigned-x",
        "employer",
        &["r9".into()],
    ))
    .unwrap();
}

// --- stable repository names (chantier 3 follow-up 1) ---

fn set_named(f: &Fx, project: &str, repos: &[&str], names: &[&str]) -> Result<(), Failure> {
    let strings = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    ready(ops::set_project_named(
        &f.store,
        &f.ctx("n", Author::UiUser),
        project,
        "employer",
        &strings(repos),
        &strings(names),
    ))
}

#[test]
fn a_repository_name_defaults_to_the_folder_and_is_stored() {
    let f = fx();
    set_named(&f, "a", &["/work/core-api", "/work/web/"], &["", "site"]).unwrap();
    let p = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    assert_eq!(p.repos, ["/work/core-api", "/work/web/"]);
    assert_eq!(p.names, ["core-api", "site"]);
    assert_eq!(p.name_of("/work/core-api").as_deref(), Some("core-api"));
    assert_eq!(p.name_of("/work/other"), None);
    assert_eq!(p.path_of("site"), Some("/work/web/"));
    assert_eq!(p.path_of("web"), None);
}

#[test]
fn a_repository_name_survives_a_change_of_its_path() {
    let f = fx();
    set_named(&f, "a", &["/old/place/x"], &["core"]).unwrap();
    set_named(&f, "a", &["/new/place/y"], &["core"]).unwrap();
    let p = ready(ops::project(&f.store, "a")).unwrap().unwrap();
    assert_eq!(p.names, ["core"]);
    assert_eq!(p.path_of("core"), Some("/new/place/y"));
    assert_eq!(p.name_of("/old/place/x"), None);
}

#[test]
fn two_repositories_of_a_project_may_not_share_a_name() {
    let f = fx();
    for (repos, names) in [
        (["/a/x", "/b/x"], ["", ""]),
        (["/a/x", "/b/y"], ["u", "u"]),
        (["/a/x", "/b/y"], ["y", ""]),
    ] {
        let e = set_named(&f, "a", &repos, &names).unwrap_err();
        assert_eq!(refused(e), "memory_repo_name_taken", "{repos:?} {names:?}");
    }
    assert!(ready(ops::projects(&f.store)).unwrap().is_empty());
    // Boundary: the same name in two projects, and a names list of the wrong length.
    set_named(&f, "a", &["/a/x"], &[""]).unwrap();
    set_named(&f, "b", &["/b/x"], &[""]).unwrap();
    let e = set_named(&f, "c", &["/c/x", "/c/y"], &["only-one"]).unwrap_err();
    assert_eq!(refused(e), "memory_invalid");
}
