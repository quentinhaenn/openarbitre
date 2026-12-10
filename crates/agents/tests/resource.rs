//! Markers, verdicts, return planning, the `Kind` port (ST-39 T-2; matrix rows 30, 32, 45 to 49,
//! 51 to 54, 58, 60, 65, 77; PROP-ST39-2, 6, 7).

use std::cell::RefCell;
use std::path::Path;

use arbitre_agents::resource::*;
use arbitre_agents::session::{State, copy_path};
use arbitre_core::LocalBoxFuture;

fn ready<F: std::future::Future>(f: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("not ready"),
    }
}

fn facts() -> CopyFacts {
    CopyFacts {
        clean: Some(true),
        merge: Merge::Merged,
        head: Head::Equal,
        go: Go::None,
        session_live: false,
    }
}

fn kept(r: Reason) -> Verdict {
    Verdict::Kept(r)
}

#[test]
fn copy_truth_table_recoverable_rows_46_47() {
    assert_eq!(copy_verdict(&facts()), Verdict::Recoverable);
    let anc = CopyFacts {
        head: Head::Ancestor,
        ..facts()
    };
    assert_eq!(copy_verdict(&anc), Verdict::Recoverable);
}

#[test]
fn copy_truth_table_kept_rows_48_49_51_to_54_60() {
    let with = |f: CopyFacts| copy_verdict(&f);
    assert_eq!(
        with(CopyFacts {
            head: Head::Other,
            ..facts()
        }),
        kept(Reason::NotProven)
    );
    assert_eq!(
        with(CopyFacts {
            clean: Some(false),
            ..facts()
        }),
        kept(Reason::Changes)
    );
    assert_eq!(
        with(CopyFacts {
            merge: Merge::NotMerged,
            ..facts()
        }),
        kept(Reason::NotProven)
    );
    assert_eq!(
        with(CopyFacts {
            merge: Merge::NoReview,
            ..facts()
        }),
        kept(Reason::NotProven)
    );
    assert_eq!(
        with(CopyFacts {
            go: Go::Authorized,
            ..facts()
        }),
        kept(Reason::GoAuthorized)
    );
    assert_eq!(
        with(CopyFacts {
            go: Go::Executing,
            ..facts()
        }),
        kept(Reason::GoRunning)
    );
    assert_eq!(
        with(CopyFacts {
            session_live: true,
            ..facts()
        }),
        kept(Reason::SessionLive)
    );
    // any read that failed: unreadable, never recoverable
    assert_eq!(
        with(CopyFacts {
            clean: None,
            ..facts()
        }),
        kept(Reason::Unreadable)
    );
    assert_eq!(
        with(CopyFacts {
            merge: Merge::Unreadable,
            ..facts()
        }),
        kept(Reason::Unreadable)
    );
    assert_eq!(
        with(CopyFacts {
            head: Head::Unreadable,
            ..facts()
        }),
        kept(Reason::Unreadable)
    );
}

#[test]
fn a_hard_refusal_is_never_hidden_by_a_covered_reason() {
    // executing beats everything, a live session beats changes and an authorized go
    let all = CopyFacts {
        clean: Some(false),
        merge: Merge::NotMerged,
        head: Head::Other,
        go: Go::Executing,
        session_live: true,
    };
    assert_eq!(copy_verdict(&all), kept(Reason::GoRunning));
    let live = CopyFacts {
        go: Go::Authorized,
        session_live: true,
        ..facts()
    };
    assert_eq!(copy_verdict(&live), kept(Reason::SessionLive));
    // a dirty copy with an authorized go is `changes` (hard), not `go_authorized` (covered)
    let dirty = CopyFacts {
        clean: Some(false),
        go: Go::Authorized,
        ..facts()
    };
    assert_eq!(copy_verdict(&dirty), kept(Reason::Changes));
    // an unreadable forge beats an authorized go
    let blind = CopyFacts {
        merge: Merge::Unreadable,
        go: Go::Authorized,
        ..facts()
    };
    assert_eq!(copy_verdict(&blind), kept(Reason::Unreadable));
}

#[test]
fn only_the_three_covered_reasons_are_covered_by_the_accord() {
    use Reason::*;
    let covered: Vec<&str> = [
        NotProven,
        Unreadable,
        Changes,
        GoAuthorized,
        GoRunning,
        SessionLive,
        Shared,
        NoRule,
    ]
    .into_iter()
    .filter(|r| r.covered())
    .map(Reason::as_str)
    .collect();
    assert_eq!(covered, ["not_proven", "go_authorized", "no_rule"]);
}

#[test]
fn session_verdict_rows_55_56() {
    assert_eq!(
        session_verdict(Some(State::Stopped), true),
        Verdict::Recoverable
    );
    assert_eq!(
        session_verdict(Some(State::NotFound), true),
        Verdict::Recoverable
    );
    // a crashed launch: no tool reference, whatever the state
    assert_eq!(session_verdict(None, false), Verdict::Recoverable);
    assert_eq!(
        session_verdict(Some(State::Active), false),
        Verdict::Recoverable
    );
    for s in [
        State::Active,
        State::WaitingPermission,
        State::Inactive,
        State::Unknown,
    ] {
        assert_eq!(
            session_verdict(Some(s), true),
            kept(Reason::SessionLive),
            "{s:?}"
        );
    }
    assert_eq!(session_verdict(None, true), kept(Reason::SessionLive));
}

#[test]
fn space_sums_known_sizes_only() {
    let r = |id: &str, size| Resource {
        kind: "copy",
        id: id.into(),
        chantiers: vec!["c".into()],
        size,
    };
    assert_eq!(
        space(&[r("a", Some(10)), r("b", None), r("c", Some(5))]),
        15
    );
    assert_eq!(space(&[]), 0);
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("arbitre-res-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("worktrees/abc/s-1")).unwrap();
    std::fs::create_dir_all(d.join("worktrees/ab")).unwrap();
    d
}

#[test]
fn the_marker_is_pinned_to_copy_path() {
    let d = dir("pin");
    let data = d.to_str().unwrap();
    let copy = copy_path(data, "abc", "s-1");
    assert_eq!(chantier_of_path(data, &copy).as_deref(), Some("abc"));
    // a directory inside the copy, and a copy that no longer exists
    assert_eq!(
        chantier_of_path(data, &format!("{copy}/src")).as_deref(),
        Some("abc")
    );
    assert_eq!(
        chantier_of_path(data, &copy_path(data, "abc", "s-gone")).as_deref(),
        Some("abc")
    );
}

#[test]
fn the_marker_rejects_dotdot_siblings_and_foreign_paths_rows_30_32() {
    let d = dir("rej");
    let data = d.to_str().unwrap();
    let w = format!("{data}/worktrees");
    assert_eq!(chantier_of_path(data, &format!("{w}/abc/../ab")), None);
    assert_eq!(
        chantier_of_path(data, &format!("{w}/abc/s-1/../../..")),
        None
    );
    // `ab` is not a prefix match of `abc`
    assert_eq!(
        chantier_of_path(data, &format!("{w}/ab/x")).as_deref(),
        Some("ab")
    );
    assert_eq!(
        chantier_of_path(data, &format!("{w}/abcd/x")).as_deref(),
        Some("abcd")
    );
    assert_eq!(
        chantier_of_path(data, &format!("{data}/worktrees-other/abc/x")),
        None
    );
    assert_eq!(chantier_of_path(data, &w), None);
    assert_eq!(chantier_of_path(data, "/tmp"), None);
    assert_eq!(chantier_of_path(data, data), None);
    assert_eq!(chantier_of_path(data, &format!("{w}/Bad Name/x")), None);
}

#[test]
fn a_canonical_path_equals_its_symlinked_form_row_77() {
    let d = dir("canon");
    let canon = d.canonicalize().unwrap();
    let link = std::env::temp_dir().join(format!("arbitre-res-link-{}", std::process::id()));
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&canon, &link).unwrap();
    let data = link.to_str().unwrap();
    let real = canon.join("worktrees/abc/s-1");
    assert_ne!(Path::new(data), canon.as_path());
    assert_eq!(
        chantier_of_path(data, real.to_str().unwrap()).as_deref(),
        Some("abc")
    );
    assert_eq!(
        chantier_of_path(canon.to_str().unwrap(), &copy_path(data, "abc", "s-1")).as_deref(),
        Some("abc")
    );
}

/// A kind with scripted verdicts and releases; counts what is called.
struct Fake {
    verdicts: Vec<(&'static str, Verdict)>,
    fail_release: Vec<&'static str>,
    log: RefCell<Vec<String>>,
}

impl Fake {
    fn new(verdicts: &[(&'static str, Verdict)]) -> Self {
        Self {
            verdicts: verdicts.to_vec(),
            fail_release: vec![],
            log: RefCell::default(),
        }
    }
}

impl Kind for Fake {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn inventory<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
        Box::pin(async { Ok(vec![]) })
    }
    fn verdict<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
        let v = self
            .verdicts
            .iter()
            .find(|(id, _)| *id == r.id)
            .map(|x| x.1);
        Box::pin(async move { v.unwrap_or(kept(Reason::NoRule)) })
    }
    fn release<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
        self.log.borrow_mut().push(r.id.clone());
        let fail = self.fail_release.contains(&r.id.as_str());
        Box::pin(async move {
            if fail {
                Err(Reason::Unreadable)
            } else {
                Ok(())
            }
        })
    }
}

/// A kind that answers nothing: only the defaults of the port.
struct Silent;

impl Kind for Silent {
    fn name(&self) -> &'static str {
        "silent"
    }
    fn inventory<'a>(
        &'a self,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
        Box::pin(async { Ok(vec![]) })
    }
}

fn res(id: &str, chantiers: &[&str]) -> Resource {
    Resource {
        kind: "fake",
        id: id.into(),
        chantiers: chantiers.iter().map(|c| c.to_string()).collect(),
        size: Some(1),
    }
}

fn all_ended(_: &str) -> bool {
    true
}

#[test]
fn a_kind_with_no_verdict_is_kept_no_rule_and_never_released_row_45_prop_6() {
    let rs = [res("x", &["c"])];
    let p = ready(release_pass(&Silent, &rs, &all_ended, false));
    assert_eq!(
        (p.released.len(), p.kept),
        (0, vec![(rs[0].clone(), Reason::NoRule)])
    );
    // the accord covers `no_rule`, but a kind with no `release` stays kept
    let p = ready(release_pass(&Silent, &rs, &all_ended, true));
    assert_eq!(
        (p.released.len(), p.kept),
        (0, vec![(rs[0].clone(), Reason::NoRule)])
    );
}

#[test]
fn a_fake_kind_with_a_release_is_released_on_the_accord_only_row_75() {
    let k = Fake::new(&[]); // no verdict: no_rule
    let rs = [res("x", &["c"])];
    let p = ready(release_pass(&k, &rs, &all_ended, false));
    assert_eq!((p.released.len(), p.kept.len()), (0, 1));
    assert!(k.log.borrow().is_empty());
    let p = ready(release_pass(&k, &rs, &all_ended, true));
    assert_eq!((p.released.len(), p.kept.len()), (1, 0));
}

#[test]
fn the_accord_never_overrides_a_hard_refusal_rows_53_62_78() {
    use Reason::*;
    let hard = [Changes, GoRunning, Unreadable, SessionLive];
    let ids = ["a", "b", "c", "d"];
    let k = Fake::new(&[
        ("a", kept(hard[0])),
        ("b", kept(hard[1])),
        ("c", kept(hard[2])),
        ("d", kept(hard[3])),
        ("e", kept(NotProven)),
        ("f", kept(GoAuthorized)),
        ("g", Verdict::Recoverable),
    ]);
    let rs: Vec<Resource> = ["a", "b", "c", "d", "e", "f", "g"]
        .iter()
        .map(|i| res(i, &["c"]))
        .collect();
    let p = ready(release_pass(&k, &rs, &all_ended, true));
    let kept_ids: Vec<&str> = p.kept.iter().map(|(r, _)| r.id.as_str()).collect();
    assert_eq!(kept_ids, ids);
    let released: Vec<&str> = p.released.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(released, ["e", "f", "g"]);
    // without the accord only the recoverable one goes
    let k2 = Fake::new(&[("e", kept(NotProven)), ("g", Verdict::Recoverable)]);
    let p = ready(release_pass(&k2, &rs[4..], &all_ended, false));
    assert_eq!(
        p.released.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["g"]
    );
}

#[test]
fn a_failing_release_keeps_that_resource_and_the_loop_goes_on_row_58() {
    let mut k = Fake::new(&[
        ("a", Verdict::Recoverable),
        ("b", Verdict::Recoverable),
        ("c", Verdict::Recoverable),
    ]);
    k.fail_release = vec!["b"];
    let rs: Vec<Resource> = ["a", "b", "c"].iter().map(|i| res(i, &["c"])).collect();
    let p = ready(release_pass(&k, &rs, &all_ended, false));
    assert_eq!(
        p.released.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["a", "c"]
    );
    assert_eq!(p.kept, vec![(rs[1].clone(), Reason::Unreadable)]);
    assert_eq!(*k.log.borrow(), ["a", "b", "c"]);
}

#[test]
fn a_shared_resource_waits_for_every_work_item_row_65() {
    let k = Fake::new(&[("s", Verdict::Recoverable)]);
    let rs = [res("s", &["c1", "c2"])];
    let only_c1 = |c: &str| c == "c1";
    let p = ready(release_pass(&k, &rs, &only_c1, true));
    assert_eq!(p.kept, vec![(rs[0].clone(), Reason::Shared)]);
    assert!(k.log.borrow().is_empty());
    let p = ready(release_pass(&k, &rs, &all_ended, false));
    assert_eq!(p.released.len(), 1);
    assert!(shared(&rs[0], &only_c1));
    assert!(!shared(&rs[0], &all_ended));
    assert!(!shared(&res("n", &[]), &|_| false));
}

#[test]
fn same_path_resolves_links_and_tells_places_apart() {
    let d = dir("same");
    let canon = d.canonicalize().unwrap();
    let link = std::env::temp_dir().join(format!("arbitre-res-link-same-{}", std::process::id()));
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&canon, &link).unwrap();
    let a = link.join("worktrees/abc");
    let b = canon.join("worktrees/abc");
    let other = canon.join("worktrees/ab");
    assert!(same_path(a.to_str().unwrap(), b.to_str().unwrap()));
    assert!(!same_path(a.to_str().unwrap(), other.to_str().unwrap()));
    assert!(!same_path("", b.to_str().unwrap()));
}

#[test]
fn the_verdict_is_read_at_the_return_not_before_prop_2() {
    use std::cell::Cell;
    // a kind whose verdict changes between two passes (pushed between decision and return)
    struct Flip(Cell<u32>);
    impl Kind for Flip {
        fn name(&self) -> &'static str {
            "flip"
        }
        fn inventory<'a>(
            &'a self,
            _: &'a str,
        ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
            Box::pin(async { Ok(vec![]) })
        }
        fn verdict<'a>(&'a self, _: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
            self.0.set(self.0.get() + 1);
            let v = if self.0.get() == 1 {
                kept(Reason::NotProven)
            } else {
                Verdict::Recoverable
            };
            Box::pin(async move { v })
        }
        fn release<'a>(&'a self, _: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
            Box::pin(async { Ok(()) })
        }
    }
    let k = Flip(Cell::new(0));
    let rs = [res("x", &["c"])];
    assert_eq!(
        ready(release_pass(&k, &rs, &all_ended, false))
            .released
            .len(),
        0
    );
    assert_eq!(
        ready(release_pass(&k, &rs, &all_ended, false))
            .released
            .len(),
        1
    );
}

#[test]
fn chantier_of_path_skips_the_project_segment_st134() {
    let d = dir("scoped");
    let data = d.to_str().unwrap();
    let p = "p-0724d383f4f6de0f";
    let some = |c: &str| Some((Some(p.to_string()), c.to_string()));
    assert_eq!(
        scoped_chantier_of_path(data, &format!("{data}/worktrees/{p}/st-1/s-1/x")),
        some("st-1")
    );
    // a legacy path keeps working
    assert_eq!(
        scoped_chantier_of_path(data, &format!("{data}/worktrees/st-1/s-1/x")),
        Some((None, "st-1".to_string()))
    );
    // the segment alone names no work item
    assert_eq!(
        scoped_chantier_of_path(data, &format!("{data}/worktrees/{p}")),
        None
    );
    assert_eq!(
        scoped_chantier_of_path(data, &format!("{data}/worktrees/{p}/Bad Name/x")),
        None
    );
}
