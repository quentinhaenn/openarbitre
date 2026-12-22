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

#[test]
fn a_session_whose_repository_moved_answers_to_the_project_it_was_started_for() {
    let mut f = two_projects("rp-moved-session");
    dead(&f, "s-p", "/r");
    let copy = anvil_agents::session::scoped_copy_path("/d", "p", N, "s-p");
    f.put_field("session", "s-p", "copy", &copy);
    f.projects[0].repos = vec!["/x".into()];
    f.projects[1].repos = vec!["/r".into(), "/q".into()];
    let out = run(&f, &[("chantier", N), ("project", "q")]);
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    let out = run(&f, &[("chantier", N), ("project", "p")]);
    assert_eq!(names(&out, "lost"), s(&["s-p"]));
}

// ---- no project given (the serve loop): a name alone never ties a session to an item ----

/// `st-5` as an unscoped record on `repo` at attempt 2: it fences a session of attempt 1.
fn unscoped_at_2(f: &Fx, repo: &str) {
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    let w = writes(N, &rec, vec![("repo", repo.into())]);
    block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap();
}

/// A live idle session of attempt 1 of `st-5`, as the tool lists it.
fn idle(f: &Fx, id: &str, repo: &str) {
    let tool_ref = tool_knows(f, id);
    f.sim.script(&format!("an-{id}"), 0, "idle", "done", "");
    let on = [("chantier", N), ("repo", repo), ("state", "active")];
    plant(
        f,
        id,
        1,
        &[on.as_slice(), &[("tool_ref", tool_ref.as_str())]].concat(),
    );
}

/// A poll, then one run of the serve loop.
fn tick(f: &Fx) -> Value {
    f.sim.set_now(40_000);
    f.clock.set(40_000);
    f.run("agents.session.refresh", &[], &[]).expect("a poll");
    reconcile(f, By::System)
}

#[test]
fn an_unscoped_item_never_stops_the_session_of_another_projects_item() {
    let f = two_projects("xp-own-item");
    unscoped_at_2(&f, "/r");
    idle(&f, "s-q", "/q"); // current in its own item `st-5` of `q`
    let out = tick(&f);
    assert_eq!(names(&out, "stopped"), Vec::<String>::new());
    assert_eq!(f.sim.stopped(), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-q"), Lifecycle::Running);
}

#[test]
fn an_unscoped_item_never_stops_a_session_that_has_no_item() {
    for repo in ["/q", "/z"] {
        let (mut f, _) = world(&format!("xp-none-{}", &repo[1..]), &[]);
        let project = |n: &str, r: &str| anvil_core::ProjectRef {
            name: n.into(),
            repos: vec![r.into()],
        };
        f.projects = vec![project("p", "/r"), project("q", "/q")];
        unscoped_at_2(&f, "/r");
        idle(&f, "s-x", repo);
        let out = tick(&f);
        assert_eq!(names(&out, "stopped"), Vec::<String>::new(), "{repo}");
        assert_eq!(lifecycle(&f, "s-x"), Lifecycle::Running, "{repo}");
    }
}

#[test]
fn the_scoped_item_decides_over_an_unscoped_one_of_its_own_project() {
    let f = two_projects("xp-same");
    unscoped_at_2(&f, "/r");
    idle(&f, "s-p", "/r"); // attempt 1 is current in `st-5` of `p`
    assert_eq!(names(&tick(&f), "stopped"), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-p"), Lifecycle::Running);
}

/// Control: the unscoped item still fences the old session of its own project.
#[test]
fn an_unscoped_item_still_stops_the_fenced_session_of_its_own_project() {
    let (mut f, _) = world("xp-control", &[]);
    f.projects.push(anvil_core::ProjectRef {
        name: "q".into(),
        repos: vec!["/q".into()],
    });
    unscoped_at_2(&f, "/r");
    idle(&f, "s-p", "/r");
    assert_eq!(names(&tick(&f), "stopped"), s(&["s-p"]));
}

/// Two projects: an unscoped record is read-only, it never launches in the scoped one's place.
#[test]
fn an_unscoped_item_launches_nothing_while_two_projects_exist() {
    let f = two_projects("xp-launch");
    let project = |n: &str| anvil_agents::key::scoped(n, N);
    for p in ["p", "q"] {
        let gone = vec![("chantier".to_string(), project(p), Change::Delete)];
        block_on(f.ctx(None).store.apply(&gone)).unwrap().unwrap();
    }
    unscoped_at_2(&f, "/r");
    plant(&f, "s-c", 1, RUNNING); // `c` owes nothing
    let out = reconcile(&f, By::System);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(refused_rows(&out), vec![]);
    assert_eq!(skipped(&out), vec![pair(N, "legacy_unscoped")]);
}

/// `/r` goes from `p` to `q`; the items of `p` still name it.
fn give_r_to_q(f: &mut Fx) {
    f.projects[0].repos = vec!["/x".into()];
    f.projects[1].repos = vec!["/r".into(), "/q".into()];
}

#[test]
fn the_serve_loop_never_launches_an_item_whose_repository_moved_to_another_project() {
    for q_holds_it in [true, false] {
        let mut f = two_projects(&format!("xp-moved-{q_holds_it}"));
        let of_q = anvil_agents::key::scoped("q", N);
        if !q_holds_it {
            let w = vec![("chantier".to_string(), of_q.clone(), Change::Delete)];
            block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap();
        }
        give_r_to_q(&mut f);
        for _ in 0..3 {
            reconcile(&f, By::System);
        }
        let mine = if q_holds_it {
            vec![pair("/q", N)]
        } else {
            vec![]
        };
        assert_eq!(sessions(&f), mine);
        let ctx = f.ctx(None);
        let kept = block_on(super::super::super::chantier::load(&ctx.store, &of_q))
            .unwrap()
            .unwrap();
        assert_eq!(kept.is_some(), q_holds_it, "no item is created in q");
    }
}

/// The working copy of `id` is one the engine cut for `st-5` of `project`.
fn started_for(f: &Fx, id: &str, project: &str) {
    let of = anvil_agents::key::id("p-", project);
    let copy = f.dir.join("worktrees").join(of).join(N).join(id);
    f.put_field("session", id, "copy", &copy.display().to_string());
}

/// The old record of `p` still names `/r`: it never shields the sessions of its new owner.
#[test]
fn the_new_owner_of_a_repository_still_fences_its_own_sessions() {
    for cut in [true, false] {
        let mut f = two_projects(&format!("xp-new-owner-{cut}"));
        let mut rec = f.get(C);
        rec.history.push(entry("resumed", "sheet", "pilot"));
        let of_q = anvil_agents::key::scoped("q", N);
        let w = writes(
            &of_q,
            &rec,
            vec![("project", "q".into()), ("repo", "/r".into())],
        );
        block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap(); // attempt 2
        give_r_to_q(&mut f);
        idle(&f, "s-q", "/r");
        if cut {
            started_for(&f, "s-q", "q");
        }
        assert_eq!(names(&tick(&f), "stopped"), s(&["s-q"]), "{cut}");
    }
}

#[test]
fn a_session_whose_repository_moved_is_not_fenced_by_the_other_projects_item() {
    let mut f = two_projects("xp-moved-fence");
    idle(&f, "s-p", "/r"); // current in `st-5` of `p`, attempt 1
    started_for(&f, "s-p", "p");
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    let of_q = anvil_agents::key::scoped("q", N);
    let at_q = vec![("project", "q".into()), ("repo", "/q".into())];
    let w = writes(&of_q, &rec, at_q); // attempt 2
    block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap();
    give_r_to_q(&mut f);
    for input in [vec![], vec![("project", "q")]] {
        f.sim.set_now(40_000);
        f.clock.set(40_000);
        f.run("agents.session.refresh", &[], &[]).expect("a poll");
        let out = run(&f, &input);
        assert_eq!(names(&out, "stopped"), Vec::<String>::new(), "{input:?}");
    }
    assert_eq!(lifecycle(&f, "s-p"), Lifecycle::Running);
}

/// Resume, delivery and `after` read the item through `load_of`.
#[test]
fn a_session_reads_an_unscoped_item_of_its_own_project_only() {
    let f = two_projects("xp-load");
    let gone = |p: &str| {
        (
            "chantier".to_string(),
            anvil_agents::key::scoped(p, N),
            Change::Delete,
        )
    };
    block_on(f.ctx(None).store.apply(&[gone("p"), gone("q")]))
        .unwrap()
        .unwrap();
    unscoped_at_2(&f, "/r");
    let ctx = f.ctx(None);
    let reg = super::super::super::scope::Registry(ctx.projects);
    let reads = |repo: &str| {
        let got = super::super::super::chantier::load_of(&ctx.store, &reg, repo, N);
        block_on(got).unwrap().unwrap().is_some()
    };
    assert_eq!(["/r", "/q", "/z"].map(reads), [true, false, false]);
}

/// The list and `declare-ended` read no item for a session whose repository has no project.
#[test]
fn a_session_no_project_owns_reads_no_item_of_the_same_name() {
    let f = two_projects("xp-unowned");
    let gone = anvil_agents::key::scoped("q", N);
    let w = vec![("chantier".to_string(), gone, Change::Delete)];
    block_on(f.ctx(None).store.apply(&w)).unwrap().unwrap(); // `p` alone holds the name, attempt 1
    plant(
        &f,
        "s-z",
        7,
        &[("chantier", N), ("repo", "/z"), ("lost", "1")],
    );
    let listed = f.run("agents.session.list", &[], &[]).unwrap();
    let row = rows(&listed, "sessions").remove(0);
    let Value::Object(o) = &row else { panic!() };
    assert_eq!(o.get("fenced"), Some(&Value::Bool(false)));
    let yes = Value::Bool(true);
    let ctx = f.ctx(None);
    let input = Value::Object(
        [
            ("id".into(), Value::Str("s-z".into())),
            ("confirm".into(), yes),
        ]
        .into(),
    );
    let out = block_on(
        f.agents
            .execute("agents.session.declare-ended", input, &ctx),
    );
    assert_eq!(txt(&out.unwrap().unwrap(), "reconcile"), "none");
}
