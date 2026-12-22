//! The `project` input of `agents.reconcile` (docs/contract/ST-216.md): one name held by two
//! projects, only the given one is acted on.

use super::*;

const N: &str = "st-5";

/// `st-5` in `p` (`/r`) and in `q` (`/q`), both owing the launch of attempt 1; `c` stays in `p`.
fn two_projects(tag: &str) -> Fx {
    let (mut f, _) = world(tag, &[]);
    super::super::accept_cards(&f.store, &["q"]);
    let project = |n: &str, r: &str| anvil_core::ProjectRef {
        name: n.into(),
        repos: vec![r.into()],
    };
    f.agents.repo.add("/q", "main", "h0");
    f.projects = vec![project("p", "/r"), project("q", "/q")];
    put_both(&f, &f.get(C));
    f
}

/// Writes `st-5` of both projects from `rec`.
fn put_both(f: &Fx, rec: &Chantier) {
    for (p, repo) in [("p", "/r"), ("q", "/q")] {
        let w = writes(
            &anvil_agents::key::scoped(p, N),
            rec,
            vec![("project", p.into()), ("repo", repo.into())],
        );
        let ctx = f.ctx(None);
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }
}

/// A reservation of the old shape on `st-5`: its launcher is gone, a run marks it lost.
fn dead(f: &Fx, id: &str, repo: &str) {
    plant(f, id, 1, &[("chantier", N), ("repo", repo)]);
}

fn run(f: &Fx, input: &[(&str, &str)]) -> Value {
    f.clock.set(f.clock.now() + 1);
    let ctx = f.ctx(None);
    block_on(f.agents.execute(NAME, val(input, &[]), &ctx))
        .expect("ready")
        .expect("a report")
}

/// `(repo, work item)` of every session record.
fn sessions(f: &Fx) -> Vec<(String, String)> {
    let of = |id: String| (field(f, &id, "repo"), field(f, &id, "chantier"));
    ids(f).into_iter().map(of).collect()
}

#[test]
fn the_given_project_alone_gets_its_owed_launch() {
    for (project, repo) in [("p", "/r"), ("q", "/q")] {
        let f = two_projects(&format!("rp-launch-{project}"));
        let out = run(&f, &[("chantier", N), ("project", project)]);
        assert_eq!(refused_rows(&out), vec![], "in {project}");
        assert_eq!(launched(&out), vec![pair(N, "1")]);
        assert_eq!(sessions(&f), vec![pair(repo, N)]);
        let again = run(&f, &[("chantier", N), ("project", project)]);
        assert_eq!(launched(&again), vec![], "nothing left to do in {project}");
        assert_eq!(sessions(&f), vec![pair(repo, N)]);
    }
}

#[test]
fn the_sessions_of_the_other_project_are_left_alone() {
    let f = two_projects("rp-lost");
    dead(&f, "s-p", "/r");
    dead(&f, "s-q", "/q");
    let out = run(&f, &[("chantier", N), ("project", "q")]);
    assert_eq!(names(&out, "lost"), s(&["s-q"]));
    assert_eq!(lifecycle(&f, "s-p"), Lifecycle::Reserved);
    let out = run(&f, &[("chantier", N), ("project", "p")]);
    assert_eq!(names(&out, "lost"), s(&["s-p"]));
}

#[test]
fn a_project_without_a_name_covers_all_its_items_and_no_other() {
    let f = two_projects("rp-all");
    dead(&f, "s-c", "/r");
    f.put_field("session", "s-c", "chantier", C);
    dead(&f, "s-p", "/r");
    dead(&f, "s-q", "/q");
    dead(&f, "s-z", "/z"); // no project owns its repository
    let out = run(&f, &[("project", "p")]);
    assert_eq!(names(&out, "lost"), s(&["s-c", "s-p"]));
    assert_eq!(lifecycle(&f, "s-q"), Lifecycle::Reserved);
    assert_eq!(lifecycle(&f, "s-z"), Lifecycle::Reserved);
}

#[test]
fn an_unknown_project_changes_nothing() {
    let f = two_projects("rp-unknown");
    dead(&f, "s-p", "/r");
    let before = snapshot(&f);
    let out = run(&f, &[("chantier", N), ("project", "z")]);
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    assert_eq!(launched(&out), vec![]);
    assert_eq!(snapshot(&f), before);
}

#[test]
fn without_a_project_a_shared_name_still_covers_both() {
    let f = two_projects("rp-both");
    dead(&f, "s-p", "/r");
    dead(&f, "s-q", "/q");
    let out = run(&f, &[("chantier", N)]);
    assert_eq!(names(&out, "lost"), s(&["s-p", "s-q"]));
}

#[test]
fn an_unscoped_item_answers_to_the_only_project_and_to_none_of_two() {
    let bare = |tag: &str, both: bool| {
        let mut f = two_projects(tag);
        let w = writes("old", &f.get(C), vec![("repo", "/r".into())]);
        block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap();
        f.projects.truncate(if both { 2 } else { 1 });
        f
    };
    let one = bare("rp-old-one", false);
    let out = run(&one, &[("chantier", "old"), ("project", "p")]);
    assert_eq!(launched(&out), vec![pair("old", "1")]);
    let two = bare("rp-old-two", true);
    let out = run(&two, &[("chantier", "old"), ("project", "p")]);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(refused_rows(&out), vec![], "not even tried");
}

#[test]
fn a_fenced_idle_session_is_stopped_in_the_given_project_only() {
    let f = two_projects("rp-fenced");
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    put_both(&f, &rec); // attempt 2: attempt 1 is fenced
    for (old, holder, repo) in [("s-p", "s-p2", "/r"), ("s-q", "s-q2", "/q")] {
        let on = [("chantier", N), ("repo", repo)];
        let tool_ref = tool_knows(&f, old);
        f.sim.script(&format!("an-{old}"), 0, "idle", "done", "");
        let live = [("tool_ref", tool_ref.as_str()), ("state", "active")];
        plant(&f, old, 1, &[on, live].concat());
        plant(
            &f,
            holder,
            2,
            &[on.as_slice(), &[("adopted", "1")]].concat(),
        );
    }
    f.sim.set_now(40_000);
    f.clock.set(40_000);
    f.run("agents.session.refresh", &[], &[]).expect("a poll");
    let out = run(&f, &[("chantier", N), ("project", "q")]);
    assert_eq!(names(&out, "stopped"), s(&["s-q"]));
    assert_eq!(f.sim.stopped(), vec![field(&f, "s-q", "tool_ref")]);
    assert_eq!(lifecycle(&f, "s-p"), Lifecycle::Running);
}

#[test]
fn an_item_whose_repository_moved_to_another_project_launches_nothing_there() {
    let mut f = two_projects("rp-moved");
    f.projects[0].repos = vec!["/x".into()];
    f.projects[1].repos = vec!["/r".into(), "/q".into()];
    let before = snapshot(&f);
    let out = run(&f, &[("chantier", N), ("project", "p")]);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(refused_rows(&out), vec![]);
    assert_eq!(snapshot(&f), before);
}
