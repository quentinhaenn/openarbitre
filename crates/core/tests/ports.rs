//! ST-A1 T-6: `Repo` and its simulator (specs RG-STA1-11.1; PROP-STA1-4).

use std::collections::BTreeMap;

use anvil_core::*;

fn sim() -> SimRepo {
    let r = SimRepo::default();
    r.add("r", "main", "c3");
    r
}

fn paths(p: &[&str]) -> Vec<String> {
    p.iter().map(|s| s.to_string()).collect()
}

#[test]
fn head_default_branch_and_flags() {
    let r = sim();
    assert_eq!(ready(r.head("r")).unwrap(), "c3");
    assert_eq!(ready(r.default_branch("r")).unwrap(), "main");
    assert!(ready(r.tracked_clean("r")).unwrap());
    assert!(!ready(r.on_protected_branch("r")).unwrap());
    r.set_head("r", "c4");
    r.set_clean("r", false);
    r.set_protected("r", true);
    assert_eq!(ready(r.head("r")).unwrap(), "c4");
    assert!(!ready(r.tracked_clean("r")).unwrap());
    assert!(ready(r.on_protected_branch("r")).unwrap());
}

#[test]
fn ancestry_is_the_declared_pairs_plus_identity() {
    let r = sim();
    r.add_ancestry("r", "c1", "c3");
    assert!(ready(r.is_ancestor("r", "c1", "c3")).unwrap());
    assert!(ready(r.is_ancestor("r", "c3", "c3")).unwrap());
    assert!(!ready(r.is_ancestor("r", "c3", "c1")).unwrap());
    assert!(!ready(r.is_ancestor("r", "c2", "c3")).unwrap());
}

#[test]
fn fingerprints_per_place_and_absent_paths() {
    let r = sim();
    let copy = Place::Copy("/w".into());
    r.set_fingerprint("r", &copy, "a.rs", "h1");
    r.set_fingerprint("r", &Place::Default, "a.rs", "h2");
    let got = ready(r.fingerprints("r", &copy, &paths(&["a.rs", "b.rs"]))).unwrap();
    assert_eq!(
        got,
        BTreeMap::from([("a.rs".into(), Some("h1".into())), ("b.rs".into(), None)])
    );
    let got = ready(r.fingerprints("r", &Place::Default, &paths(&["a.rs"]))).unwrap();
    assert_eq!(got["a.rs"].as_deref(), Some("h2"));
    let other = ready(r.fingerprints("r", &Place::Copy("/x".into()), &paths(&["a.rs"]))).unwrap();
    assert_eq!(other["a.rs"], None);
}

#[test]
fn worktrees_add_list_remove() {
    let r = sim();
    assert_eq!(ready(r.worktree_list("r")).unwrap(), Vec::<String>::new());
    ready(r.worktree_add("r", "/w2", "b")).unwrap();
    ready(r.worktree_add("r", "/w1", "a")).unwrap();
    assert_eq!(ready(r.worktree_list("r")).unwrap(), ["/w1", "/w2"]);
    // a path in use, an unknown path
    assert!(matches!(
        ready(r.worktree_add("r", "/w1", "c")),
        Err(PortError::Failed(_))
    ));
    ready(r.worktree_remove("r", "/w1")).unwrap();
    assert_eq!(ready(r.worktree_list("r")).unwrap(), ["/w2"]);
    assert_eq!(
        ready(r.worktree_remove("r", "/w1")),
        Err(PortError::NotFound)
    );
}

#[test]
fn worktree_add_at_the_sim_records_the_start_and_remove_forgets_it() {
    let r = sim();
    ready(r.worktree_add_at("r", "/w", "b", "c1")).unwrap();
    assert_eq!(r.worktree_start("r", "/w"), Some("c1".to_string()));
    assert_eq!(ready(r.worktree_list("r")).unwrap(), ["/w"]);
    assert!(matches!(
        ready(r.worktree_add_at("r", "/w", "c", "c2")),
        Err(PortError::Failed(_))
    ));
    assert_eq!(r.worktree_start("r", "/w"), Some("c1".to_string()));
    ready(r.worktree_remove("r", "/w")).unwrap();
    assert_eq!(r.worktree_start("r", "/w"), None);
}

/// A port that only has `worktree_add`: the default body of `worktree_add_at` applies.
struct OnlyAdd;

impl Repo for OnlyAdd {
    fn head<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        unreachable!()
    }
    fn tracked_clean<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        unreachable!()
    }
    fn is_ancestor<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        unreachable!()
    }
    fn on_protected_branch<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        unreachable!()
    }
    fn fingerprints<'a>(
        &'a self,
        _: &'a str,
        _: &'a Place,
        _: &'a [String],
    ) -> LocalBoxFuture<'a, Result<BTreeMap<String, Option<String>>, PortError>> {
        unreachable!()
    }
    fn worktree_add<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        Box::pin(std::future::ready(Ok(())))
    }
    fn worktree_remove<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        unreachable!()
    }
    fn worktree_list<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<String>, PortError>> {
        unreachable!()
    }
    fn default_branch<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        unreachable!()
    }
}

#[test]
fn worktree_add_at_default_body_delegates_when_start_is_empty_and_refuses_otherwise() {
    assert_eq!(ready(OnlyAdd.worktree_add_at("r", "/w", "b", "")), Ok(()));
    assert!(matches!(
        ready(OnlyAdd.worktree_add_at("r", "/w", "b", "c1")),
        Err(PortError::Failed(_))
    ));
}

#[test]
fn an_unknown_repository_is_not_found_everywhere() {
    let r = sim();
    assert_eq!(ready(r.head("x")), Err(PortError::NotFound));
    assert_eq!(ready(r.tracked_clean("x")), Err(PortError::NotFound));
    assert_eq!(
        ready(r.is_ancestor("x", "a", "b")),
        Err(PortError::NotFound)
    );
    assert_eq!(ready(r.on_protected_branch("x")), Err(PortError::NotFound));
    assert_eq!(
        ready(r.fingerprints("x", &Place::Default, &[])),
        Err(PortError::NotFound)
    );
    assert_eq!(
        ready(r.worktree_add("x", "/w", "b")),
        Err(PortError::NotFound)
    );
    assert_eq!(
        ready(r.worktree_remove("x", "/w")),
        Err(PortError::NotFound)
    );
    assert_eq!(ready(r.worktree_list("x")), Err(PortError::NotFound));
    assert_eq!(ready(r.default_branch("x")), Err(PortError::NotFound));
}

#[test]
fn an_injected_failure_hits_one_method_once() {
    let r = sim();
    r.fail_next("head", PortError::Unreachable);
    assert_eq!(ready(r.default_branch("r")).unwrap(), "main");
    assert_eq!(ready(r.head("r")), Err(PortError::Unreachable));
    assert_eq!(ready(r.head("r")).unwrap(), "c3");
    for (method, e) in [
        ("tracked_clean", PortError::Failed("boom".into())),
        ("is_ancestor", PortError::Unreachable),
        ("on_protected_branch", PortError::Unreachable),
        ("fingerprints", PortError::Unreachable),
        ("worktree_add", PortError::Unreachable),
        ("worktree_remove", PortError::Unreachable),
        ("worktree_list", PortError::Unreachable),
        ("default_branch", PortError::Unreachable),
    ] {
        r.fail_next(method, e.clone());
        let got = match method {
            "tracked_clean" => ready(r.tracked_clean("r")).map(drop),
            "is_ancestor" => ready(r.is_ancestor("r", "a", "b")).map(drop),
            "on_protected_branch" => ready(r.on_protected_branch("r")).map(drop),
            "fingerprints" => ready(r.fingerprints("r", &Place::Default, &[])).map(drop),
            "worktree_add" => ready(r.worktree_add("r", "/w", "b")),
            "worktree_remove" => ready(r.worktree_remove("r", "/w")),
            "worktree_list" => ready(r.worktree_list("r")).map(drop),
            _ => ready(r.default_branch("r")).map(drop),
        };
        assert_eq!(got, Err(e), "{method}");
    }
}

fn obj(state: ForgeState, version: u64, head: Option<&str>) -> ForgeObject {
    ForgeObject {
        state,
        version,
        head: head.map(Into::into),
        base: None,
        passed: false,
    }
}

#[test]
fn forge_reads_the_object_of_its_kind_and_locator() {
    let f = SimForge::default();
    f.put(
        ForgeKind::Review,
        "o/r#1",
        obj(ForgeState::Open, 3, Some("c9")),
    );
    f.put(ForgeKind::CiRun, "o/r#1", obj(ForgeState::Merged, 1, None));
    let got = ready(f.read(ForgeKind::Review, "o/r#1")).unwrap();
    assert_eq!(got, obj(ForgeState::Open, 3, Some("c9")));
    let got = ready(f.read(ForgeKind::CiRun, "o/r#1")).unwrap();
    assert_eq!(got, obj(ForgeState::Merged, 1, None));
    assert_eq!(
        ready(f.read(ForgeKind::Review, "o/r#2")),
        Err(PortError::NotFound)
    );
}

#[test]
fn forge_state_change_bumps_the_version() {
    let f = SimForge::default();
    f.put(
        ForgeKind::Review,
        "o/r#1",
        obj(ForgeState::Open, 3, Some("c9")),
    );
    f.set_state(ForgeKind::Review, "o/r#1", ForgeState::Merged);
    let got = ready(f.read(ForgeKind::Review, "o/r#1")).unwrap();
    assert_eq!(got, obj(ForgeState::Merged, 4, Some("c9")));
}

#[test]
fn forge_injected_failure_hits_one_read_once() {
    let f = SimForge::default();
    f.put(ForgeKind::Review, "x", obj(ForgeState::Closed, 1, None));
    f.fail_next(PortError::Unreachable);
    assert_eq!(
        ready(f.read(ForgeKind::Review, "x")),
        Err(PortError::Unreachable)
    );
    assert_eq!(ready(f.read(ForgeKind::Review, "x")).unwrap().version, 1);
}
