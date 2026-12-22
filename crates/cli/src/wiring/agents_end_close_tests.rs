//! ST-197 T-15, RG-197-13: closing a work item when its pull request merges. `close_merged` on a
//! real store and `with_close`, the hook `call::execute` runs after `prs.merge`.

use anvil_agents::chantier::End;
use anvil_core::{Author, Value};

use super::super::chantier::tests::{Fx, fx};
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
        self.merged_as_validated(c);
    }

    /// A session record `id` of `c` whose branch is `an/<c>/<id>`.
    fn branch_of(&self, id: &str, c: &str) {
        self.session(id, c, "codeur");
        self.put_field("session", id, "branch", &format!("an/{c}/{id}"));
    }

    fn close(&self, head_ref: &str) -> Closed {
        let ctx = self.ctx(None);
        block_on(close_merged(
            &ctx,
            &self.dir,
            head_ref,
            "acme/app#7",
            &self.reader(),
        ))
        .expect("ready")
    }

    fn end_of(&self, c: &str) -> End {
        self.stored(c).rec.end
    }
}

fn merged(head_ref: &str) -> Value {
    object([
        ("environment", Value::Str("employer".into())),
        ("merge_sha", Value::Str("m1".into())),
        ("head_ref", Value::Str(head_ref.into())),
    ])
}

fn hook(f: &Fx, name: &str, r: Result<Value, ActionError>) -> Result<Value, ActionError> {
    let ctx = f.ctx(None);
    {
        let forge = f.reader();
        let merged = (name == "prs.merge").then_some("acme/app#7");
        with_close(
            merged,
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
