//! ST-216 T-7 (RG-216-22, F-11): the prerequisites of a launch are the dependency's work item
//! `End`, checked in `launch_of` for every work-item launch. Red until phase 7. Replaces the
//! `open_before` tests of ST-165 (the epic row's `finished` no longer decides).

use anvil_agents::chantier::{Chantier, End, builtin_full};
use anvil_core::SimRepo;

use super::super::chantier::tests::{Fx, fx_builtin, one_named, txt};
use super::*;
use crate::store::block_on;

struct W {
    f: Fx,
    repo: String,
}

/// Epic `e` of `S-1`, `S-2` (after `S-1`) and `S-3` (after `S-1`, `S-2`); `validated` stories have
/// every progress step done (the epic row reads `finished`).
fn world(tag: &str, validated: &[&str]) -> W {
    let mut f = fx_builtin(tag);
    let dir = f.dir.join("repo");
    std::fs::create_dir_all(&dir).unwrap();
    let repo = std::fs::canonicalize(&dir).unwrap().display().to_string();
    f.agents = Agents::new(
        SimRepo::default(),
        super::super::chantier::tests::Shared(f.forge.clone()),
    )
    .with_launcher(f.sim.clone())
    .with_data(f.dir.clone());
    f.agents.repo.add(&repo, "main", "h0");
    f.projects = one_named("p", vec![repo.clone()]).to_vec();
    let lists: [(&str, &[&str]); 2] = [
        ("story", &["S-1=a", "S-2=b", "S-3=c"]),
        ("after", &["S-2=S-1", "S-3=S-1,S-2"]),
    ];
    let kv = [
        ("name", "e"),
        ("title", "E"),
        ("milestone", "m"),
        ("repo", &repo),
    ];
    f.run("agents.epic.open", &kv, &lists).unwrap();
    for id in ["S-1", "S-2", "S-3"] {
        let d = std::path::PathBuf::from(&repo)
            .join(".ctdd/stories")
            .join(id);
        std::fs::create_dir_all(&d).unwrap();
        let state = if validated.contains(&id) {
            r#"{"phases":{"1_code":{"status":"done"}}}"#
        } else {
            r#"{"current_phase":"1_code","phases":{"1_code":{"status":"pending"}}}"#
        };
        std::fs::write(d.join("state.json"), state).unwrap();
        std::fs::write(d.join("zones.toml"), "Std = [\"a\"]\n").unwrap();
    }
    W { f, repo }
}

impl W {
    /// The work item `name` with the given end, on the repository.
    fn item(&self, name: &str, end: End) {
        let mut rec = Chantier::create(&builtin_full(), "system", 1);
        rec.end = end;
        self.f.put(name, &rec);
        self.f.put_field("chantier", name, "repo", &self.repo);
    }

    fn launch(&self, name: &str) -> Result<Value, ActionError> {
        let kv = [
            ("chantier", name),
            ("repo", self.repo.as_str()),
            ("role", "planner"),
        ];
        self.f.run("agents.session.launch", &kv, &[])
    }

    fn drive(&self, name: &str) -> Result<Value, ActionError> {
        let ctx = self.f.ctx(None);
        let run =
            self.f
                .agents
                .launch_machine(name, &self.repo, "planner", "", "go", Some(1), &ctx);
        block_on(run).expect("ready")
    }

    /// The stored session, chantier and epic records, as text.
    fn dump(&self) -> String {
        let ctx = self.f.ctx(None);
        let mut out = String::new();
        for cat in ["session", "chantier", "epic", "gesture", "push"] {
            let rows = block_on(ctx.store.records(cat)).unwrap().unwrap();
            out += &format!("{cat}: {rows:?}\n");
        }
        out
    }
}

fn blocked(e: &ActionError, item: &str, dep: &str, cause: &str) {
    assert_eq!(e.id(), "story_blocked");
    let msg = e.message();
    assert!(msg.contains(&format!("{item} is after {dep}")), "{msg}");
    let Some(Value::Object(data)) = e.data() else {
        panic!("data with the cause: {e:?}")
    };
    assert_eq!(data.get("cause"), Some(&Value::Str(cause.into())), "{e:?}");
    // ST-217 A2: the refusal names the dependency, so a stored copy needs no epic read
    assert_eq!(data.get("after"), Some(&Value::Str(dep.into())), "{e:?}");
}

#[test]
fn dep_ended_and_outside_cycle_accept_launch() {
    for (tag, end) in [("pr-ended", End::Ended), ("pr-outside", End::OutsideCycle)] {
        let w = world(tag, &[]);
        w.item("s-1", end);
        let out = w.launch("s-2").expect("the dependency has ended");
        assert_eq!(txt(&out, "result"), "started", "{end:?}");
    }
}

#[test]
fn dep_abandoned_is_story_blocked_cause_prerequisite_abandoned() {
    let w = world("pr-abandoned", &[]);
    w.item("s-1", End::Abandoned);
    let e = w.launch("s-2").expect_err("abandoned");
    blocked(&e, "s-2", "s-1", "prerequisite_abandoned");
    assert_eq!(w.f.sim.launched().len(), 0);
}

#[test]
fn dep_without_record_is_not_started() {
    let w = world("pr-none", &[]);
    let e = w.launch("s-2").expect_err("no record");
    blocked(&e, "s-2", "s-1", "prerequisite_not_started");
}

#[test]
fn dep_live_is_open_and_blocks_until_it_ends() {
    let w = world("pr-open", &[]);
    w.item("s-1", End::None);
    let e = w.launch("s-2").expect_err("reopened or in progress");
    blocked(&e, "s-2", "s-1", "prerequisite_open");
    w.item("s-1", End::Ended);
    assert_eq!(txt(&w.launch("s-2").expect("ended"), "result"), "started");
}

#[test]
fn two_open_deps_name_the_first_in_epic_order() {
    let w = world("pr-two", &[]);
    w.item("s-2", End::None);
    // s-1 has no record, s-2 is open: the first in epic order is named, with its own cause
    let e = w.launch("s-3").expect_err("two blocked");
    blocked(&e, "s-3", "s-1", "prerequisite_not_started");
    w.item("s-1", End::Ended);
    let e = w.launch("s-3").expect_err("one left");
    blocked(&e, "s-3", "s-2", "prerequisite_open");
}

#[test]
fn fully_validated_dep_with_unmerged_pr_still_blocks() {
    let w = world("pr-unmerged", &["S-1"]);
    w.item("s-1", End::None);
    let e = w.launch("s-2").expect_err("validated, not ended");
    blocked(&e, "s-2", "s-1", "prerequisite_open");
}

#[test]
fn the_post_decision_launch_is_checked_too() {
    let w = world("pr-machine", &[]);
    let e = w.drive("s-2").expect_err("s-1 never started");
    blocked(&e, "s-2", "s-1", "prerequisite_not_started");
    assert_eq!(w.f.sim.launched().len(), 0);
    w.item("s-1", End::Ended);
    assert_eq!(txt(&w.drive("s-2").expect("ended"), "result"), "started");
}

#[test]
fn orchestrator_and_drafts_unaffected() {
    let w = world("pr-exempt", &[]);
    // s-1 is not started: only epic stories are held back
    let kv = [("text", "a friction"), ("repo", w.repo.as_str())];
    w.f.run("agents.story.draft", &kv, &[])
        .expect("a story draft");
    let kv = [("repo", w.repo.as_str())];
    w.f.run("agents.inbox.triage", &kv, &[]).expect("a triage");
    assert_eq!(w.f.sim.launched().len(), 2);
}

#[test]
fn refusal_writes_nothing() {
    let w = world("pr-nothing", &[]);
    w.item("s-1", End::None);
    let before = w.dump();
    let e = w.launch("s-2").expect_err("blocked");
    assert_eq!(e.id(), "story_blocked");
    assert_eq!(w.dump(), before, "the store is unchanged");
    let e = w.drive("s-2").expect_err("blocked");
    assert_eq!(e.id(), "story_blocked");
    assert_eq!(w.dump(), before, "the store is unchanged");
    assert_eq!(w.f.sim.launched().len(), 0);
}
