//! The project registry against the simulated store (`ops::set_project`, `remove_project`,
//! `projects`, `project`). Moved from `ops.rs` (ST-123); the checks that read a v1 note are gone
//! with the notes.

use arbitre_core::{Author, DeviceId, SimClock, SimStore, ready};
use arbitre_memory::ops::{self, Ctx, Failure};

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
