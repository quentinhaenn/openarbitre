//! ST-197 T-15, RG-197-13: closing a work item when its pull request merges. `close_merged` on a
//! real store and `with_close`, the hook `call::execute` runs after `prs.merge`.

use anvil_agents::chantier::End;
use anvil_agents::key::scoped;
use anvil_core::{Author, Change, ProjectRef, Value};

use super::super::chantier::tests::{Fx, fx};
use super::super::chantier::writes;
use super::*;
use crate::store::block_on;

impl Fx {
    /// `c` with `validated` phases validated; the last submit is by `last_by`. With `waiting`,
    /// that submit is of one more phase, left for the pilot (the gate does not pass).
    fn staged(&self, c: &str, validated: usize, waiting: bool, last_by: &str) {
        self.open(c, "story-writer").unwrap();
        let mut rec = self.get(c);
        let total = validated + usize::from(waiting);
        for i in 0..total {
            let role = rec.phases[rec.current().unwrap()].roles[0].clone();
            let by = if i + 1 == total { last_by } else { "s-0" };
            rec = rec.submit(&role, by, 1).unwrap().next;
            if i < validated {
                rec = rec.decide("validate", 1).unwrap().next;
            }
        }
        self.put(c, &rec);
        self.records_a_change(c);
        let app = self.repo_at("app", "git@github.com:Acme/app.git");
        self.put_field("chantier", c, "repo", &app);
    }

    /// A session record `id` of `c` whose branch is `an/<c>/<id>`.
    fn branch_of(&self, id: &str, c: &str) {
        self.session(id, c, "codeur");
        self.put_field("session", id, "branch", &format!("an/{c}/{id}"));
    }

    fn close(&self, head_ref: &str) -> Closed {
        self.close_in("acme/app#36", head_ref)
    }

    fn close_in(&self, target: &str, head_ref: &str) -> Closed {
        self.close_from(target, head_ref, false)
    }

    fn close_from(&self, target: &str, head_ref: &str, fork: bool) -> Closed {
        let ctx = self.ctx(None);
        self.pull(target, anvil_core::ForgeState::Merged, Some("main"));
        let merged = Merged {
            target,
            head_ref,
            fork,
        };
        block_on(close_merged(&ctx, &self.dir, &merged, &self.reader())).expect("ready")
    }

    /// Projects `a` and `b`, each with a validated work item `c` on its own repository; the last
    /// submitters `s-a` and `s-b` both work on the branch `an/c/s`.
    fn twins(&mut self, origins: [&str; 2]) {
        self.staged("c", 6, false, "s-a");
        let model = self.get("c");
        let ctx = self.ctx(None);
        let drop = vec![(
            "chantier".to_string(),
            self.at("chantier", "c"),
            Change::Delete,
        )];
        block_on(ctx.store.apply(&drop)).unwrap().unwrap();
        let repos = [("ra", origins[0]), ("rb", origins[1])].map(|(n, o)| self.repo_at(n, o));
        self.projects = ["a", "b"]
            .iter()
            .zip(&repos)
            .map(|(name, r)| ProjectRef {
                name: (*name).into(),
                repos: vec![r.clone()],
            })
            .collect();
        for (p, repo) in ["a", "b"].iter().zip(&repos) {
            let mut rec = model.clone();
            for e in rec.history.iter_mut().filter(|e| e.by == "s-a") {
                e.by = format!("s-{p}");
            }
            let extra = vec![("project", (*p).into()), ("repo", repo.clone())];
            let ctx = self.ctx(None);
            let w = writes(&scoped(p, "c"), &rec, extra);
            block_on(ctx.store.apply(&w)).unwrap().unwrap();
            let s = vec![
                ("chantier", "c".into()),
                ("repo", repo.clone()),
                ("branch", "an/c/s".into()),
            ];
            let w = record("session", &format!("s-{p}"), s);
            block_on(ctx.store.apply(&w)).unwrap().unwrap();
        }
    }

    fn twin_ends(&self) -> [End; 2] {
        ["a", "b"].map(|p| {
            let ctx = self.ctx(None);
            let st = block_on(load(&ctx.store, &scoped(p, "c"))).expect("ready");
            st.expect("loads").expect("a record").rec.end
        })
    }

    fn end_of(&self, c: &str) -> End {
        self.stored(c).rec.end
    }
}

fn merged(head_ref: &str) -> Value {
    object([
        ("environment", Value::Str("employer".into())),
        ("locator", Value::Str("acme/app#36".into())),
        ("merge_sha", Value::Str("m1".into())),
        ("head_ref", Value::Str(head_ref.into())),
        ("cross_repo", Value::Bool(false)),
    ])
}

fn hook(f: &Fx, name: &str, r: Result<Value, ActionError>) -> Result<Value, ActionError> {
    let ctx = f.ctx(None);
    {
        let forge = f.reader();
        f.pull("acme/app#36", anvil_core::ForgeState::Merged, Some("main"));
        with_close(
            name,
            r,
            &f.store,
            Author::UiUser,
            &f.clock,
            ctx.projects,
            &forge,
        )
    }
}

fn warnings(v: &Value) -> Option<&Value> {
    match v {
        Value::Object(o) => o.get("warnings"),
        _ => None,
    }
}

#[test]
fn the_branch_of_the_last_submitter_ends_a_validated_work_item() {
    let f = fx("close-ok");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    assert_eq!(f.close("an/c/s-1"), Closed::Ended("c".into()));
    let st = f.stored("c");
    assert_eq!(st.rec.end, End::Ended);
    assert_eq!(
        st.rec.history.last().map(|e| e.kind.as_str()),
        Some("ended")
    );
}

#[test]
fn a_branch_that_is_not_the_last_submitters_closes_nothing() {
    let f = fx("close-other");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-0", "c");
    f.branch_of("s-1", "c");
    assert_eq!(f.close("an/c/s-0"), Closed::Nothing, "an earlier submitter");
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_branch_that_matches_no_session_closes_nothing() {
    let f = fx("close-none");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    for head in ["story/st-197-x", "an/c/s-9", "an/c", ""] {
        assert_eq!(f.close(head), Closed::Nothing, "{head:?}");
    }
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_phase_not_validated_blocks_the_close_and_says_so() {
    let f = fx("close-gate");
    f.staged("c", 5, true, "s-1");
    f.branch_of("s-1", "c");
    let before = f.stored("c").rec.history.len();
    assert_eq!(f.close("an/c/s-1"), Closed::NotReady("c".into()));
    let after = f.stored("c");
    assert_eq!(
        (after.rec.end, after.rec.history.len()),
        (End::None, before)
    );
}

#[test]
fn an_ended_work_item_is_left_as_it_is() {
    let f = fx("close-twice");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    assert_eq!(f.close("an/c/s-1"), Closed::Ended("c".into()));
    let before = f.stored("c").rec.history.len();
    assert_eq!(f.close("an/c/s-1"), Closed::Nothing);
    assert_eq!(f.stored("c").rec.history.len(), before);
}

#[test]
fn only_the_work_item_of_the_branch_is_ended() {
    let f = fx("close-two");
    f.staged("a", 6, false, "s-1");
    f.staged("b", 6, false, "s-2");
    f.branch_of("s-1", "a");
    f.branch_of("s-2", "b");
    assert_eq!(f.close("an/b/s-2"), Closed::Ended("b".into()));
    assert_eq!((f.end_of("a"), f.end_of("b")), (End::None, End::Ended));
}

#[test]
fn the_same_branch_in_two_projects_ends_the_one_of_the_merged_repository() {
    let mut f = fx("close-twins");
    f.twins(["git@github.com:acme/a.git", "https://github.com/acme/b"]);
    assert_eq!(f.close_in("Acme/B#5", "an/c/s"), Closed::Ended("c".into()));
    assert_eq!(f.twin_ends(), [End::None, End::Ended]);
}

#[test]
fn in_a_project_of_two_repositories_the_one_of_the_session_counts() {
    let mut f = fx("close-multi");
    f.twins(["git@github.com:acme/a.git", "https://github.com/acme/b"]);
    // `a` holds both; its work item was created on `ra`, its session works on `rb`
    let rb = f.projects.pop().unwrap().repos.remove(0);
    f.projects[0].repos.push(rb.clone());
    f.put_field("session", "s-a", "repo", &rb);
    let other = f.close_in("acme/a#5", "an/c/s");
    assert_eq!(other, Closed::NotReady("c".into()));
    assert_eq!(f.twin_ends(), [End::None, End::None]);
    assert_eq!(f.close_in("acme/b#5", "an/c/s"), Closed::Ended("c".into()));
    assert_eq!(f.twin_ends(), [End::Ended, End::None]);
}

#[test]
fn two_projects_on_clones_of_the_merged_repository_end_nothing() {
    let mut f = fx("close-clones");
    f.twins(["git@github.com:acme/a.git", "https://github.com/acme/a"]);
    let out = f.close_in("acme/a#5", "an/c/s");
    assert_eq!(out, Closed::NotReady("c".into()));
    assert_eq!(f.twin_ends(), [End::None, End::None]);
}

#[test]
fn a_merge_ends_the_work_item_its_session_was_started_for_after_the_repository_moved() {
    let mut f = fx("close-moved");
    f.twins(["git@github.com:acme/a.git", "https://github.com/acme/b"]);
    let data = f.dir.to_string_lossy().into_owned();
    let copy = anvil_agents::session::scoped_copy_path(&data, "a", "c", "s-a");
    f.put_field("session", "s-a", "copy", &copy);
    let ra = f.projects[0].repos.remove(0);
    f.projects[1].repos.push(ra);
    assert_eq!(f.close_in("acme/a#5", "an/c/s"), Closed::Ended("c".into()));
    assert_eq!(f.twin_ends(), [End::Ended, End::None]);
}

#[test]
fn a_merge_that_closes_a_work_item_releases_none_of_its_resources() {
    let f = fx("close-keeps");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let app = f.field("chantier", "c", "repo");
    let data = f.dir.to_string_lossy().into_owned();
    let copy = &anvil_agents::session::scoped_copy_path(&data, "p", "c", "s-1");
    let files = f.dir.join("sessions/s-1");
    std::fs::create_dir_all(copy).unwrap();
    std::fs::create_dir_all(&files).unwrap();
    for (k, v) in [
        ("copy", copy.as_str()),
        ("state", "stopped"),
        ("tool_ref", "fk"),
    ] {
        f.put_field("session", "s-1", k, v);
    }
    for r in [&app, copy] {
        f.agents.repo.add(r, "main", "h1");
    }
    block_on(f.agents.repo.worktree_add(&app, copy, "b"))
        .unwrap()
        .unwrap();
    f.docker.add_project("s-1");
    // merged at the head of the copy: a release pass would return it
    f.put_field("chantier", "c", "review", "acme/app#36");
    let merged = anvil_core::ForgeObject {
        state: ForgeState::Merged,
        version: 1,
        head: Some("h1".into()),
        base: Some("main".into()),
        passed: false,
    };
    f.forge.put(ForgeKind::Review, "acme/app#36", merged);
    assert_eq!(f.close("an/c/s-1"), Closed::Ended("c".into()));
    // nor does the reconcile that follows
    f.run(super::super::reconcile::RECONCILE, &[], &[]).unwrap();
    let listed = block_on(f.agents.repo.worktree_list(&app));
    assert_eq!(listed.unwrap().unwrap(), std::slice::from_ref(copy));
    assert_eq!(f.docker.downs(), Vec::<String>::new());
    assert_eq!(f.field("session", "s-1", "released"), "");
    assert!(files.exists() && std::path::Path::new(copy).exists());
    // the explicit `end` that follows returns them all
    f.run(END, &[("chantier", "c")], &[]).unwrap();
    let listed = block_on(f.agents.repo.worktree_list(&app));
    assert_eq!(listed.unwrap().unwrap(), Vec::<String>::new());
    assert_eq!(f.docker.downs(), ["s-1"]);
    assert_eq!(f.field("session", "s-1", "released"), "1");
}

#[test]
fn a_clone_whose_origin_does_not_read_may_be_the_merged_one() {
    let mut f = fx("close-alias");
    f.twins(["git@work:acme/b.git", "https://github.com/acme/b"]);
    let out = f.close_in("acme/b#5", "an/c/s");
    assert_eq!(out, Closed::NotReady("c".into()));
    assert_eq!(f.twin_ends(), [End::None, End::None]);
}

#[test]
fn a_merge_in_another_repository_closes_nothing_and_says_so() {
    let f = fx("close-repo");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    for target in ["acme/other#36", "evil/app#36"] {
        let out = f.close_in(target, "an/c/s-1");
        assert_eq!(out, Closed::NotReady("c".into()), "{target}");
    }
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_repository_whose_origin_does_not_read_is_not_proven() {
    let f = fx("close-origin");
    f.staged("c", 6, false, "s-1");
    let bare = f.repo_at("bare", "git@work:acme/app.git");
    f.put_field("chantier", "c", "repo", &bare);
    f.branch_of("s-1", "c");
    assert_eq!(f.close("an/c/s-1"), Closed::NotReady("c".into()));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn the_review_a_work_item_names_is_the_only_one_that_ends_it() {
    let f = fx("close-review");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    f.put_field("chantier", "c", "review", "Acme/App#36");
    let other = f.close_in("acme/app#37", "an/c/s-1");
    assert_eq!(other, Closed::NotReady("c".into()));
    assert_eq!(f.end_of("c"), End::None);
    assert_eq!(f.close("an/c/s-1"), Closed::Ended("c".into()));
}

#[test]
fn a_review_stored_as_its_url_is_the_one_it_points_to() {
    let f = fx("close-url");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let url = "https://github.com/Acme/App/pull/36";
    f.put_field("chantier", "c", "review", url);
    let other = f.close_in("acme/app#37", "an/c/s-1");
    assert_eq!(other, Closed::NotReady("c".into()));
    assert_eq!(f.close("an/c/s-1"), Closed::Ended("c".into()));
}

#[test]
fn a_branch_of_a_fork_ends_nothing_and_says_so() {
    let f = fx("close-fork");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let fork = |target| f.close_from(target, "an/c/s-1", true);
    assert_eq!(fork("acme/app#36"), Closed::NotReady("c".into()));
    f.put_field("chantier", "c", "review", "acme/app#36");
    assert_eq!(fork("acme/app#36"), Closed::NotReady("c".into()));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_merge_that_does_not_say_its_source_ends_nothing() {
    let f = fx("close-source");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let Value::Object(mut out) = merged("an/c/s-1") else {
        unreachable!()
    };
    out.remove("cross_repo");
    let out = hook(&f, "prs.merge", Ok(Value::Object(out))).expect("answer");
    let want = Value::List(vec![Value::Str("close_not_ready".into())]);
    assert_eq!(warnings(&out), Some(&want));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_named_review_in_a_repository_that_is_not_the_sessions_is_said_not_closed() {
    let f = fx("close-renamed");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    f.put_field("chantier", "c", "review", "acme/renamed#36");
    let out = f.close_in("Acme/Renamed#36", "an/c/s-1");
    assert_eq!(out, Closed::NotReady("c".into()));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn a_released_session_ends_nothing() {
    let f = fx("close-released");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    f.put_field("session", "s-1", "released", "1");
    assert_eq!(f.close("an/c/s-1"), Closed::NotReady("c".into()));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn the_warning_is_close_not_ready_or_close_failed_and_nothing_else() {
    assert_eq!(Closed::Nothing.warning(), None);
    assert_eq!(Closed::Ended("c".into()).warning(), None);
    assert_eq!(
        Closed::NotReady("c".into()).warning(),
        Some("close_not_ready")
    );
    assert_eq!(Closed::Failed("c".into()).warning(), Some("close_failed"));
}

#[test]
fn on_merged_closes_only_an_explicitly_recorded_merge() {
    let f = fx("close-recorded");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    f.pull("acme/app#36", anvil_core::ForgeState::Merged, Some("main"));
    for (recorded, expected) in [
        (Some(false), End::None),
        (None, End::None),
        (Some(true), End::Ended),
    ] {
        let Value::Object(mut out) = merged("an/c/s-1") else {
            unreachable!()
        };
        if let Some(flag) = recorded {
            out.insert("recorded".into(), Value::Bool(flag));
        }
        let answer = Value::Object(out);
        let result = on_merged(
            Ok(answer.clone()),
            &f.store,
            Author::UiUser,
            anvil_core::Principal::Pilot,
            &f.clock,
            f.ctx(None).projects,
            &f.reader(),
        );
        assert_eq!(result, Ok(answer));
        assert_eq!(f.end_of("c"), expected, "recorded = {recorded:?}");
    }
}

#[test]
fn the_hook_ends_the_work_item_and_leaves_the_merge_answer_whole() {
    let f = fx("hook-ok");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let out = hook(&f, "prs.merge", Ok(merged("an/c/s-1"))).expect("answer");
    assert_eq!(out, merged("an/c/s-1"), "no warning, no field added");
    assert_eq!(f.end_of("c"), End::Ended);
}

#[test]
fn the_hook_adds_close_not_ready_and_changes_nothing_else() {
    let f = fx("hook-gate");
    f.staged("c", 5, true, "s-1");
    f.branch_of("s-1", "c");
    let out = hook(&f, "prs.merge", Ok(merged("an/c/s-1"))).expect("answer");
    let want = Value::List(vec![Value::Str("close_not_ready".into())]);
    assert_eq!(warnings(&out), Some(&want));
    assert_eq!(f.end_of("c"), End::None);
}

#[test]
fn the_hook_ignores_other_actions_failures_and_an_answer_without_a_branch() {
    let f = fx("hook-skip");
    f.staged("c", 6, false, "s-1");
    f.branch_of("s-1", "c");
    let ok = hook(&f, "prs.list", Ok(merged("an/c/s-1"))).expect("answer");
    assert_eq!(ok, merged("an/c/s-1"));
    let err = ActionError::refusal("pr_not_open", "no");
    let failed = hook(&f, "prs.merge", Err(err.clone()));
    assert_eq!(failed.expect_err("kept").id(), err.id());
    let bare = object([("merge_sha", Value::Str("m1".into()))]);
    assert_eq!(hook(&f, "prs.merge", Ok(bare.clone())), Ok(bare));
    assert_eq!(f.end_of("c"), End::None, "nothing above closed it");
}
