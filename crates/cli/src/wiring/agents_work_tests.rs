//! ST-197 T-2: `plan.set` and `task.set` on the store (RG-197-1, 5, 6, 7, 19, 29). Sessions are
//! planted and proven by their token (one process per test under nextest). Seams, not threads.

use std::rc::Rc;

use anvil_agents::chantier::{Actor, Entry, State as P};
use anvil_agents::key::scoped;
use anvil_agents::work::{TaskStatus, WorkTask};
use anvil_core::{Principal, ProjectRef, RecordState, Status};

use super::super::chantier::tests::{Fx, fx_builtin, refused, val};
use super::*;
use crate::store::block_on;

const ITEM: &str = "st-9";
const TOKEN: &str = "work-token";

// ---- shared helpers (reused by T-3, T-4, T-5) ----

impl Fx {
    /// Plants `story_task` records of `story` in `project`, `order` = the index in `tasks`.
    pub(crate) fn plant_tasks(&self, project: &str, story: &str, tasks: &[WorkTask]) {
        let ctx = self.ctx(None);
        for (i, t) in tasks.iter().enumerate() {
            let fields = vec![
                ("story", story.to_string()),
                ("task", t.id.clone()),
                ("status", t.status.word().to_string()),
                ("note", t.note.clone()),
                ("at", t.at.to_string()),
                ("started", t.started.to_string()),
                ("pr", t.pr.map(|n| n.to_string()).unwrap_or_default()),
                ("order", i.to_string()),
                ("project", project.to_string()),
            ];
            let key = scoped(project, &format!("{story}.{}", t.id));
            block_on(ctx.store.apply(&record("story_task", &key, fields)))
                .unwrap()
                .unwrap();
        }
    }

    /// Plants the `story_plan` record of `story` in `project`: effort, delivery, watch.
    pub(crate) fn plant_plan(&self, project: &str, story: &str, meta: [&str; 3]) {
        let ctx = self.ctx(None);
        let fields = vec![
            ("effort", meta[0].to_string()),
            ("delivery", meta[1].to_string()),
            ("watch", meta[2].to_string()),
            ("project", project.to_string()),
        ];
        let key = scoped(project, story);
        block_on(ctx.store.apply(&record("story_plan", &key, fields)))
            .unwrap()
            .unwrap();
    }

    /// The present records of `category`, by key.
    pub(crate) fn present(&self, category: &str) -> Vec<(String, RecordState)> {
        let ctx = self.ctx(None);
        let mut rows = block_on(ctx.store.records(category)).unwrap().unwrap();
        rows.retain(|(_, st)| st.status == Status::Present);
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    }
}

/// A task written at 7, started at 7 when its status says it started.
pub(crate) fn task(id: &str, status: TaskStatus, note: &str) -> WorkTask {
    let started = match status {
        TaskStatus::InProgress | TaskStatus::Done => 7,
        _ => 0,
    };
    WorkTask {
        id: id.into(),
        status,
        note: note.into(),
        at: 7,
        started,
        pr: None,
    }
}

// ---- local helpers ----

const PHASES: [&str; 5] = ["sheet", "da", "skeleton", "code", "review"];

pub(crate) fn world(tag: &str) -> Fx {
    let f = fx_builtin(&format!("work-{tag}"));
    f.agents.repo.add("/r", "main", "h0");
    f
}

/// Work item `c` of the built-in cycle with `phase` in `state`, the earlier ones validated.
pub(crate) fn at_phase(f: &Fx, c: &str, phase: &str, state: P) {
    if f.present("chantier").is_empty() {
        f.open(c, "planner").unwrap();
    }
    let mut rec = f.get(c);
    let cur = PHASES.iter().position(|p| *p == phase).unwrap();
    for (i, p) in rec.phases.iter_mut().enumerate() {
        p.state = match i.cmp(&cur) {
            std::cmp::Ordering::Less => P::Validated,
            std::cmp::Ordering::Equal => state,
            std::cmp::Ordering::Greater => P::Closed,
        };
    }
    f.put(c, &rec);
}

/// Session `id` proves itself by the process token.
pub(crate) fn prove(f: &Fx, id: &str) {
    f.put_field(
        "session",
        id,
        "digest",
        &super::super::session::token_digest(TOKEN),
    );
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", TOKEN) };
}

/// Proven session `id` of `c` in `role`, at the current attempt.
pub(crate) fn agent(f: &Fx, id: &str, c: &str, role: &str) {
    f.session(id, c, role);
    f.put_field("session", id, "attempt", &f.get(c).attempt().to_string());
    prove(f, id);
}

/// `st-9` at `phase` in progress with session `s-1` in `role`.
fn staged(tag: &str, phase: &str, role: &str) -> Fx {
    let f = world(tag);
    at_phase(&f, ITEM, phase, P::InProgress);
    agent(&f, "s-1", ITEM, role);
    f
}

/// `st-9` in code with `T-1` todo and `s-1` as its coder.
fn coding(tag: &str) -> Fx {
    let f = staged(tag, "code", "codeur");
    f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Todo, "first")]);
    f
}

fn plan_args(tasks: &[&str], kv: &[(&str, &str)]) -> Value {
    val(kv, &[("task", tasks)])
}

fn set_args(task: &str, status: &str) -> Value {
    val(&[("task", task), ("status", status)], &[])
}

fn with(mut args: Value, key: &str, v: Value) -> Value {
    if let Value::Object(o) = &mut args {
        o.insert(key.into(), v);
    }
    args
}

/// The pilot twin's `story` and `rev`.
fn twin(args: Value, story: &str, rev: i64) -> Value {
    let args = with(args, "story", Value::Str(story.into()));
    with(args, "rev", Value::Int(rev))
}

fn plan(f: &Fx, id: &str, tasks: &[&str]) -> Result<Value, ActionError> {
    f.run_as(Some(id), PLAN_SET, plan_args(tasks, &[]))
}

fn set(f: &Fx, id: &str, task: &str, status: &str) -> Result<Value, ActionError> {
    f.run_as(Some(id), TASK_SET, set_args(task, status))
}

fn run_by(f: &Fx, who: Principal, name: &str, args: Value) -> Result<Value, ActionError> {
    let mut ctx = f.ctx(None);
    ctx.principal = who;
    let run: LocalBoxFuture<'_, _> = f.agents.execute(name, args, &ctx);
    block_on(run).expect("ready")
}

/// Everything a refused call must leave as it was.
fn written(f: &Fx) -> String {
    format!(
        "{:?}{:?}{:?}",
        f.present("story_task"),
        f.present("story_plan"),
        f.present("push")
    )
}

fn row(f: &Fx, category: &str, project: &str, id: &str) -> Option<RecordState> {
    let key = scoped(project, id);
    f.present(category)
        .into_iter()
        .find(|(k, _)| *k == key)
        .map(|(_, st)| st)
}

fn field(f: &Fx, id: &str, name: &str) -> String {
    let st = row(f, "story_task", "p", &format!("{ITEM}.{id}"))
        .unwrap_or_else(|| panic!("no task record {id}"));
    st.text(name).unwrap_or_else(|| panic!("no field {name}"))
}

/// `[status, note, at, started, pr, order]` of a task record of `st-9`.
fn record_of(f: &Fx, id: &str) -> [String; 6] {
    ["status", "note", "at", "started", "pr", "order"].map(|k| field(f, id, k))
}

fn meta(f: &Fx) -> [String; 3] {
    let st = row(f, "story_plan", "p", ITEM).expect("a plan record");
    ["effort", "delivery", "watch"].map(|k| st.text(k).unwrap_or_default())
}

fn tasks(f: &Fx, project: &str, story: &str) -> Vec<WorkTask> {
    let ctx = f.ctx(None);
    block_on(tasks_of(&ctx.store, project, story))
        .expect("ready")
        .expect("reads")
}

fn ids(f: &Fx) -> Vec<String> {
    tasks(f, "p", ITEM).into_iter().map(|t| t.id).collect()
}

fn s(v: impl ToString) -> String {
    v.to_string()
}

/// The pinned clock, as the last call read it.
fn now(f: &Fx) -> u64 {
    anvil_core::Clock::now(&f.clock)
}

// ---- the read helper ----

// CTDD: RG-197-1
#[test]
fn tasks_of_reads_one_story_of_one_project_in_plan_order() {
    let f = world("read");
    let ten = WorkTask {
        pr: Some(3),
        ..task("T-10", TaskStatus::Done, "ten")
    };
    let two = task("T-2", TaskStatus::Todo, "two");
    f.plant_tasks("p", ITEM, &[ten.clone(), two.clone()]);
    f.plant_tasks("q", ITEM, &[task("T-7", TaskStatus::Todo, "other project")]);
    f.plant_tasks(
        "p",
        "st-90",
        &[task("T-8", TaskStatus::Todo, "other story")],
    );
    assert_eq!(tasks(&f, "p", ITEM), vec![ten, two]);
    assert_eq!(tasks(&f, "p", "st-8"), vec![]);
}

// ---- plan.set by the planner ----

// CTDD: RG-197-1, RG-197-5
#[test]
fn the_planner_writes_the_tasks_and_the_meta_of_its_work_item() {
    let f = staged("plan", "sheet", "planner");
    let args = plan_args(
        &["T-1=records|pr=1", "T-2=actions", "T-10=cards|pr=2"],
        &[
            ("effort", "1 day"),
            ("delivery", "2 PRs"),
            ("watch", "fence"),
        ],
    );
    let out = f.run_as(Some("s-1"), PLAN_SET, args).expect("accepted");
    let at = s(now(&f));
    let want_out = object([("story", Value::Str(ITEM.into())), ("tasks", Value::Int(3))]);
    assert_eq!(out, want_out);
    let want =
        |note: &str, pr: &str, order: &str| [s("todo"), s(note), at.clone(), s(0), s(pr), s(order)];
    assert_eq!(record_of(&f, "T-1"), want("records", "1", "0"));
    assert_eq!(record_of(&f, "T-2"), want("actions", "", "1"));
    assert_eq!(record_of(&f, "T-10"), want("cards", "2", "2"));
    assert_eq!(
        [field(&f, "T-1", "story"), field(&f, "T-1", "task")],
        [ITEM, "T-1"]
    );
    assert_eq!(field(&f, "T-1", "project"), "p");
    assert_eq!(meta(&f), ["1 day", "2 PRs", "fence"]);
    assert_eq!(f.present("story_task").len(), 3);
    assert_eq!(f.present("story_plan").len(), 1);
}

// CTDD: RG-197-5
#[test]
fn only_a_trailing_pr_suffix_is_the_pr() {
    let f = staged("plan-pr", "sheet", "planner");
    let list = [
        "T-1=a|b|pr=2",
        "T-2=x|pr=abc",
        "T-3=y|pr=1|z",
        "T-4=k=v",
        "T-5=w|pr=",
        "T-6=",
    ];
    plan(&f, "s-1", &list).expect("accepted");
    let got: Vec<(String, Option<u32>)> = tasks(&f, "p", ITEM)
        .into_iter()
        .map(|t| (t.note, t.pr))
        .collect();
    let want = [
        ("a|b", Some(2)),
        ("x|pr=abc", None),
        ("y|pr=1|z", None),
        ("k=v", None),
        ("w|pr=", None),
        ("", None),
    ];
    assert_eq!(got, want.map(|(n, p)| (s(n), p)));
}

// CTDD: RG-197-5
#[test]
fn a_bad_plan_is_refused_and_nothing_is_written() {
    let f = staged("plan-bad", "sheet", "planner");
    plan(&f, "s-1", &["T-1=kept"]).expect("accepted");
    let before = written(&f);
    let long = "n".repeat(201);
    let note = format!("T-2={long}");
    let sixty_one: Vec<String> = (1..=61).map(|i| format!("T-{i}=n")).collect();
    let sixty_one: Vec<&str> = sixty_one.iter().map(String::as_str).collect();
    let bad: [&[&str]; 8] = [
        &[],
        &sixty_one,
        &["T-2"],
        &["X-2=n"],
        &["T-=n"],
        &["T-2=a", "T-2=b"],
        &["T-2=a|pr=4294967296"],
        &["T-3=fine", note.as_str()],
    ];
    for (i, list) in bad.iter().enumerate() {
        let why = plan(&f, "s-1", list).unwrap_err();
        assert_eq!(why.id(), "task_invalid", "{list:?}");
        let field = match i {
            6 => "pr",
            7 => "note",
            _ => "task",
        };
        let want = format!("refused (task_invalid): {field}: ");
        assert!(why.message().starts_with(&want), "{}", why.message());
    }
    for key in ["effort", "delivery", "watch"] {
        let args = plan_args(&["T-2=n"], &[(key, long.as_str())]);
        let r = f.run_as(Some("s-1"), PLAN_SET, args);
        assert_eq!(refused(r), "plan_invalid", "{key}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-5
#[test]
fn the_limits_of_a_plan_are_accepted() {
    let f = staged("plan-max", "sheet", "planner");
    let max = "n".repeat(200);
    let mut list: Vec<String> = vec![format!("T-1={max}|pr=1")];
    list.extend((2..=60).map(|i| format!("T-{i}=n")));
    let list: Vec<&str> = list.iter().map(String::as_str).collect();
    let args = plan_args(&list, &[("effort", max.as_str()), ("watch", max.as_str())]);
    f.run_as(Some("s-1"), PLAN_SET, args).expect("accepted");
    assert_eq!(f.present("story_task").len(), 60);
    let first = (field(&f, "T-1", "note"), field(&f, "T-1", "pr"));
    assert_eq!(first, (max.clone(), s(1)));
    assert_eq!(meta(&f), [max.clone(), s(""), max]);
}

// CTDD: RG-197-5 (replan, DA-7)
#[test]
fn a_replan_keeps_the_state_of_a_kept_id_and_drops_an_absent_one() {
    let f = staged("replan", "sheet", "planner");
    let done = WorkTask {
        at: 50,
        started: 40,
        pr: Some(1),
        ..task("T-1", TaskStatus::Done, "old")
    };
    let gone = task("T-2", TaskStatus::InProgress, "dropped");
    let blocked = task("T-3", TaskStatus::Blocked, "waits");
    f.plant_tasks("p", ITEM, &[done, gone, blocked]);
    f.plant_plan("p", ITEM, ["1 day", "1 PR", "old watch"]);
    let list = ["T-3=waits still", "T-4=new", "T-1=renamed"];
    let args = plan_args(&list, &[("effort", "2 days")]);
    f.run_as(Some("s-1"), PLAN_SET, args).expect("accepted");
    let at = s(now(&f));
    assert_eq!(ids(&f), ["T-3", "T-4", "T-1"]);
    assert_eq!(
        record_of(&f, "T-1"),
        ["done", "renamed", "50", "40", "", "2"].map(s)
    );
    let t3 = ["blocked", "waits still", "7", "0", "", "0"].map(s);
    assert_eq!(record_of(&f, "T-3"), t3);
    assert_eq!(
        record_of(&f, "T-4"),
        [s("todo"), s("new"), at, s(0), s(""), s(1)]
    );
    assert!(
        row(&f, "story_task", "p", "st-9.T-2").is_none(),
        "T-2 removed"
    );
    assert_eq!(
        meta(&f),
        ["2 days", "", ""],
        "the meta is replaced, not merged"
    );
}

// CTDD: RG-197-5 (a sent-back sheet)
#[test]
fn a_sheet_reopened_from_code_lets_the_planner_replan() {
    let f = world("sent-back");
    at_phase(&f, ITEM, "code", P::InProgress);
    f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Done, "kept")]);
    at_phase(&f, ITEM, "sheet", P::InProgress);
    agent(&f, "s-1", ITEM, "planner");
    plan(&f, "s-1", &["T-1=kept", "T-2=fix"]).expect("accepted");
    assert_eq!(ids(&f), ["T-1", "T-2"]);
    assert_eq!(field(&f, "T-1", "status"), "done");
}

// CTDD: RG-197-5, RG-197-19
#[test]
fn plan_set_is_for_the_planner_while_the_sheet_is_in_progress() {
    let cases = [
        ("sheet", P::InProgress, "specificateur"),
        ("sheet", P::InProgress, "story-writer"),
        ("sheet", P::InProgress, "codeur"),
        ("sheet", P::ToValidate, "planner"),
        ("skeleton", P::InProgress, "planner"),
        ("code", P::InProgress, "codeur"),
    ];
    for (i, (phase, state, role)) in cases.into_iter().enumerate() {
        let f = world(&format!("plan-phase-{i}"));
        at_phase(&f, ITEM, phase, state);
        agent(&f, "s-1", ITEM, role);
        let before = written(&f);
        let got = refused(plan(&f, "s-1", &["T-1=a"]));
        assert_eq!(got, "task_phase_refused", "{phase} {role}");
        assert_eq!(written(&f), before, "{phase} {role}");
    }
}

// ---- task.set by a session ----

// CTDD: RG-197-6 (law TR-01, INV-04)
#[test]
fn a_task_walks_the_table_with_the_clock_in_at_and_started() {
    let f = coding("walk");
    let out = set(&f, "s-1", "T-1", "blocked").expect("todo -> blocked");
    let at = s(now(&f));
    let want = [("story", ITEM), ("task", "T-1"), ("status", "blocked")];
    assert_eq!(out, val(&want, &[]));
    let want = [s("blocked"), s("first"), at, s(0), s(""), s(0)];
    assert_eq!(record_of(&f, "T-1"), want);

    set(&f, "s-1", "T-1", "in_progress").expect("blocked -> in_progress");
    let started = s(now(&f));
    assert_eq!(field(&f, "T-1", "started"), started);
    assert_eq!(field(&f, "T-1", "at"), started);

    for status in ["done", "in_progress"] {
        set(&f, "s-1", "T-1", status).expect(status);
        let at = s(now(&f));
        let want = [s(status), s("first"), at, started.clone(), s(""), s(0)];
        assert_eq!(record_of(&f, "T-1"), want);
    }
}

// CTDD: RG-197-6
#[test]
fn an_absent_note_or_pr_keeps_the_stored_one() {
    let f = coding("keep");
    let args = set_args("T-1", "in_progress");
    let args = with(args, "note", Value::Str("started".into()));
    let args = with(args, "pr", Value::Int(4));
    f.run_as(Some("s-1"), TASK_SET, args).expect("accepted");
    let kept = || (field(&f, "T-1", "note"), field(&f, "T-1", "pr"));
    assert_eq!(kept(), (s("started"), s(4)));
    set(&f, "s-1", "T-1", "done").expect("accepted");
    assert_eq!(kept(), (s("started"), s(4)));
    // the same state updates the note (and `at`)
    let max = "n".repeat(200);
    let args = with(set_args("T-1", "done"), "note", Value::Str(max.clone()));
    f.run_as(Some("s-1"), TASK_SET, args).expect("accepted");
    let at = s(now(&f));
    assert_eq!(field(&f, "T-1", "at"), at);
    assert_eq!(field(&f, "T-1", "note"), max);
}

// CTDD: RG-197-6 (law TR-01, REF-04)
#[test]
fn a_bad_task_write_is_refused_and_nothing_is_written() {
    let f = coding("set-bad");
    let before = written(&f);
    let go = || set_args("T-1", "in_progress");
    let cases = [
        (set_args("T-1", "done"), "task_transition_refused"),
        (set_args("T-2", "in_progress"), "task_unknown"),
        (set_args("T-1", "finished"), "task_invalid"),
        (set_args("T-1", "removed"), "task_invalid"),
        (
            with(go(), "note", Value::Str("n".repeat(201))),
            "task_invalid",
        ),
        (with(go(), "pr", Value::Int(-1)), "task_invalid"),
        (with(go(), "pr", Value::Int(4_294_967_296)), "task_invalid"),
    ];
    for (args, want) in cases {
        let r = f.run_as(Some("s-1"), TASK_SET, args.clone());
        assert_eq!(refused(r), want, "{args:?}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-6
#[test]
fn the_skeleton_moves_tasks_in_its_own_phase() {
    let f = staged("skeleton", "skeleton", "skeleton");
    f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Todo, "first")]);
    set(&f, "s-1", "T-1", "in_progress").expect("accepted");
    assert_eq!(field(&f, "T-1", "status"), "in_progress");
}

// CTDD: RG-197-6, RG-197-19
#[test]
fn task_set_is_for_a_role_of_the_skeleton_or_code_phase_in_progress() {
    let cases = [
        ("sheet", P::InProgress, "planner"),
        ("da", P::InProgress, "devil-advocate"),
        ("skeleton", P::InProgress, "codeur"),
        ("code", P::InProgress, "skeleton"),
        ("code", P::ToValidate, "codeur"),
        ("review", P::InProgress, "reviewer"),
    ];
    for (i, (phase, state, role)) in cases.into_iter().enumerate() {
        let f = world(&format!("set-phase-{i}"));
        at_phase(&f, ITEM, phase, state);
        agent(&f, "s-1", ITEM, role);
        f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Todo, "first")]);
        let before = written(&f);
        let got = refused(set(&f, "s-1", "T-1", "in_progress"));
        assert_eq!(got, "task_phase_refused", "{phase} {role}");
        assert_eq!(written(&f), before, "{phase} {role}");
    }
}

// CTDD: RG-197-7 (a session never names a story)
#[test]
fn a_session_writes_its_own_work_item_whatever_story_it_sends() {
    let f = coding("own");
    f.plant_tasks("p", "st-8", &[task("T-1", TaskStatus::Todo, "other")]);
    let other = row(&f, "story_task", "p", "st-8.T-1");
    let args = twin(set_args("T-1", "in_progress"), "st-8", 1);
    f.run_as(Some("s-1"), TASK_SET, args).expect("accepted");
    assert_eq!(field(&f, "T-1", "status"), "in_progress");
    assert_eq!(row(&f, "story_task", "p", "st-8.T-1"), other);
}

// CTDD: RG-197-5, RG-197-6 (only a work item named after a story has tasks)
#[test]
fn a_work_item_not_named_after_a_story_takes_no_task() {
    for (phase, role, name) in [("sheet", "planner", PLAN_SET), ("code", "codeur", TASK_SET)] {
        let f = world(&format!("no-story-{phase}"));
        at_phase(&f, "c", phase, P::InProgress);
        agent(&f, "s-1", "c", role);
        f.plant_tasks("p", "c", &[task("T-1", TaskStatus::Todo, "first")]);
        let before = written(&f);
        let args = if name == PLAN_SET {
            plan_args(&["T-1=a"], &[])
        } else {
            set_args("T-1", "in_progress")
        };
        let r = f.run_as(Some("s-1"), name, args.clone());
        assert_eq!(refused(r), "phase_transition_refused", "session {name}");
        let r = f.run_as(None, name, twin(args, "c", 1));
        assert_eq!(refused(r), "phase_transition_refused", "pilot {name}");
        assert_eq!(written(&f), before, "{name}");
    }
}

// ---- who may call (authorization) ----

// CTDD: RG-197-7, RG-197-19
#[test]
fn without_a_proven_session_only_the_pilot_may_write() {
    let f = coding("caller");
    // a session record no token ever started
    f.session("s-unstarted", ITEM, "codeur");
    let agent_as = |session: Option<&str>| Principal::Agent {
        session: session.map(Into::into),
    };
    let callers = [
        Principal::LocalCli,
        agent_as(None),
        agent_as(Some("s-unstarted")),
        agent_as(Some("nobody")),
        Principal::UntrustedClient,
    ];
    let before = written(&f);
    for who in callers {
        for (name, args) in [
            (TASK_SET, twin(set_args("T-1", "in_progress"), ITEM, 1)),
            (PLAN_SET, twin(plan_args(&["T-9=x"], &[]), ITEM, 1)),
        ] {
            let r = run_by(&f, who.clone(), name, args);
            // a record with no token stored, called with one: a wrong claim
            let unstarted =
                matches!(&who, Principal::Agent { session: Some(x) } if &**x == "s-unstarted");
            let want = if unstarted {
                "identity_mismatch"
            } else {
                "phase_transition_refused"
            };
            assert_eq!(refused(r), want, "{who:?} {name}");
        }
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-19
#[test]
fn a_started_session_with_another_token_writes_nothing() {
    let f = coding("token");
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", "another") };
    let before = written(&f);
    let got = refused(set(&f, "s-1", "T-1", "in_progress"));
    assert_eq!(got, "identity_mismatch");
    assert_eq!(written(&f), before);
}

// ---- fence (scenario 6, task part) ----

// CTDD: RG-197-19
#[test]
fn a_released_session_is_fenced_before_phase_and_input() {
    // wrong phase and wrong input too: the fence answers first
    let f = staged("released", "review", "codeur");
    f.put_field("session", "s-1", "released", "1");
    let before = written(&f);
    let got = refused(set(&f, "s-1", "T-9", "finished"));
    assert_eq!(got, "session_fenced");
    assert_eq!(refused(plan(&f, "s-1", &[])), "session_fenced");
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-19
#[test]
fn the_phase_answers_before_the_input() {
    let f = staged("order", "review", "codeur");
    let got = refused(set(&f, "s-1", "T-9", "finished"));
    assert_eq!(got, "task_phase_refused");
    assert_eq!(refused(plan(&f, "s-1", &[])), "task_phase_refused");
}

// CTDD: RG-197-19
#[test]
fn an_unknown_work_item_answers_first() {
    let f = world("unknown");
    f.session("s-1", "st-404", "codeur");
    f.put_field("session", "s-1", "released", "1");
    prove(&f, "s-1");
    let got = refused(set(&f, "s-1", "T-1", "finished"));
    assert_eq!(got, "chantier_unknown");
    assert_eq!(refused(plan(&f, "s-1", &[])), "chantier_unknown");
    let args = twin(set_args("T-1", "finished"), "st-404", 0);
    assert_eq!(refused(f.run_as(None, TASK_SET, args)), "chantier_unknown");
    assert_eq!(written(&f), "[][][]");
}

/// Releases `s-1` at the seam `called`, between the caller read and the lock.
fn release_at_the_seam(f: &Rc<Fx>) {
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "called" {
            g.put_field("session", "s-1", "released", "1");
        }
    });
}

// CTDD: RG-197-19
#[test]
fn a_release_between_the_call_and_the_lock_fences_task_set() {
    let f = Rc::new(coding("gap-set"));
    let before = written(&f);
    release_at_the_seam(&f);
    let got = refused(set(&f, "s-1", "T-1", "in_progress"));
    assert_eq!(got, "session_fenced");
    assert_eq!(written(&f), before, "no record, no push");
}

// CTDD: RG-197-19
#[test]
fn a_release_between_the_call_and_the_lock_fences_plan_set() {
    let f = Rc::new(staged("gap-plan", "sheet", "planner"));
    let before = written(&f);
    release_at_the_seam(&f);
    assert_eq!(refused(plan(&f, "s-1", &["T-1=a"])), "session_fenced");
    assert_eq!(written(&f), before, "no record, no push");
}

/// The pilot's `resumed` entry on `st-9`: the attempt moves past `s-1`, which stays live.
fn resume(f: &Fx) {
    let mut rec = f.get(ITEM);
    rec.history.push(Entry {
        at: 9,
        kind: "resumed".into(),
        by: "pilot".into(),
        actor: Actor::Pilot,
        ..Entry::default()
    });
    f.put(ITEM, &rec);
}

// CTDD: RG-197-19
#[test]
fn a_resume_between_the_call_and_the_lock_fences_task_set() {
    let f = Rc::new(coding("gap-resume"));
    let before = format!("{:?}", f.present("story_task"));
    let g = f.clone();
    let once = std::cell::Cell::new(false);
    f.agents.set_seam(move |at| {
        if at == "called" && !once.replace(true) {
            resume(&g);
        }
    });
    let got = refused(set(&f, "s-1", "T-1", "in_progress"));
    assert_eq!(got, "session_fenced");
    assert_eq!(format!("{:?}", f.present("story_task")), before);
}

// CTDD: RG-197-19 (scenario 6, task part)
#[test]
fn after_a_resume_only_the_new_session_moves_the_task() {
    let f = coding("resumed-set");
    let old = f.get(ITEM).attempt();
    resume(&f);
    assert!(f.get(ITEM).attempt() > old);
    agent(&f, "s-2", ITEM, "codeur");
    let before = written(&f);
    let got = refused(set(&f, "s-1", "T-1", "in_progress"));
    assert_eq!(got, "session_fenced");
    assert_eq!(written(&f), before);
    set(&f, "s-2", "T-1", "in_progress").expect("the current attempt");
    let at = s(now(&f));
    assert_eq!(field(&f, "T-1", "started"), at);
}

// CTDD: RG-197-19
#[test]
fn after_a_resume_only_the_new_session_replans() {
    let f = staged("resumed-plan", "sheet", "planner");
    resume(&f);
    agent(&f, "s-2", ITEM, "planner");
    let before = written(&f);
    assert_eq!(refused(plan(&f, "s-1", &["T-1=old"])), "session_fenced");
    assert_eq!(written(&f), before);
    plan(&f, "s-2", &["T-1=new"]).expect("the current attempt");
    assert_eq!(field(&f, "T-1", "note"), "new");
}

// CTDD: RG-197-19
#[test]
fn a_session_record_without_attempt_is_fenced() {
    for (phase, role, name) in [("sheet", "planner", PLAN_SET), ("code", "codeur", TASK_SET)] {
        let f = world(&format!("no-attempt-{phase}"));
        at_phase(&f, ITEM, phase, P::InProgress);
        assert!(f.get(ITEM).attempt() > 0);
        f.session("s-1", ITEM, role);
        prove(&f, "s-1");
        f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Todo, "first")]);
        let args = if name == PLAN_SET {
            plan_args(&["T-1=a"], &[])
        } else {
            set_args("T-1", "in_progress")
        };
        let before = written(&f);
        for attempt in [None, Some("")] {
            if let Some(a) = attempt {
                f.put_field("session", "s-1", "attempt", a);
            }
            let r = f.run_as(Some("s-1"), name, args.clone());
            assert_eq!(refused(r), "session_fenced", "{name} {attempt:?}");
        }
        assert_eq!(written(&f), before, "{name}");
    }
}

// ---- declared repositories ----

// CTDD: RG-197-1, RG-197-19
#[test]
fn a_session_whose_repo_has_no_single_project_writes_nothing() {
    // `/elsewhere` is in no project, `/shared` in two: neither reaches the work item of `p`
    type Registry<'a> = &'a [(&'a str, &'a [&'a str])];
    let registries: [(&str, Registry); 2] = [
        ("/elsewhere", &[("p", &["/r"])]),
        ("/shared", &[("p", &["/r", "/shared"]), ("q", &["/shared"])]),
    ];
    let calls = [("sheet", "planner", PLAN_SET), ("code", "codeur", TASK_SET)];
    for (i, (repo, registry)) in registries.into_iter().enumerate() {
        for (phase, role, name) in calls {
            let mut f = world(&format!("repo-{i}-{phase}"));
            f.projects = registry
                .iter()
                .map(|(project, repos)| ProjectRef {
                    name: (*project).into(),
                    repos: repos.iter().map(|r| (*r).into()).collect(),
                })
                .collect();
            at_phase(&f, ITEM, phase, P::InProgress);
            agent(&f, "s-1", ITEM, role);
            f.put_field("session", "s-1", "repo", repo);
            f.plant_tasks("p", ITEM, &[task("T-1", TaskStatus::Todo, "first")]);
            let args = if name == PLAN_SET {
                plan_args(&["T-1=a"], &[])
            } else {
                set_args("T-1", "in_progress")
            };
            let before = written(&f);
            let r = f.run_as(Some("s-1"), name, args);
            assert_eq!(refused(r), "chantier_unknown", "{repo} {name}");
            assert_eq!(written(&f), before, "{repo} {name}");
        }
    }
}

// ---- the pilot twins ----

// CTDD: RG-197-7, RG-197-29
#[test]
fn the_pilot_writes_in_any_phase_and_leaves_the_work_item_as_it_was() {
    let f = world("pilot");
    at_phase(&f, ITEM, "review", P::InProgress);
    let item = f.get(ITEM);
    let rev = item.rev() as i64;
    let args = twin(plan_args(&["T-1=a"], &[("watch", "w")]), ITEM, rev);
    f.run_as(None, PLAN_SET, args).expect("plan");
    assert_eq!(meta(&f), ["", "", "w"]);
    let args = twin(set_args("T-1", "in_progress"), ITEM, rev);
    f.run_as(None, TASK_SET, args).expect("task");
    let at = s(now(&f));
    let want = [s("in_progress"), s("a"), at.clone(), at, s(""), s(0)];
    assert_eq!(record_of(&f, "T-1"), want);
    assert_eq!(f.get(ITEM), item, "no history entry, same rev");
}

// CTDD: RG-197-5 (the pilot follows the table)
#[test]
fn the_pilot_still_follows_the_table_and_the_input_rules() {
    let f = coding("pilot-table");
    let before = written(&f);
    let cases = [
        (TASK_SET, set_args("T-1", "done"), "task_transition_refused"),
        (TASK_SET, set_args("T-2", "done"), "task_unknown"),
        (PLAN_SET, plan_args(&[], &[]), "task_invalid"),
    ];
    for (name, args, want) in cases {
        let r = f.run_as(None, name, twin(args, ITEM, 1));
        assert_eq!(refused(r), want, "{name}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-29
#[test]
fn a_stale_rev_answers_the_current_state_and_writes_nothing() {
    let f = coding("pilot-stale");
    let before = written(&f);
    for stale in [0, 2] {
        for (name, args) in [
            (TASK_SET, set_args("T-1", "in_progress")),
            (PLAN_SET, plan_args(&["T-9=x"], &[])),
        ] {
            let r = f.run_as(None, name, twin(args, ITEM, stale));
            let e = r.expect_err("stale");
            assert_eq!(e.id(), "rev_stale", "{name} {stale}");
            let Some(Value::Object(d)) = e.data() else {
                panic!("data")
            };
            assert_eq!(d.get("rev"), Some(&Value::Int(1)));
            let Some(Value::Object(state)) = d.get("state") else {
                panic!("state")
            };
            assert_eq!(state.get("current"), Some(&Value::Str("code".into())));
        }
    }
    assert_eq!(written(&f), before);
    let args = twin(set_args("T-1", "in_progress"), ITEM, 1);
    f.run_as(None, TASK_SET, args).expect("the current rev");
    assert_eq!(field(&f, "T-1", "status"), "in_progress");
}

// CTDD: RG-197-7, RG-197-29
#[test]
fn the_pilot_twin_requires_story_and_rev() {
    let f = coding("pilot-required");
    let before = written(&f);
    for (name, args) in [
        (TASK_SET, set_args("T-1", "in_progress")),
        (PLAN_SET, plan_args(&["T-9=x"], &[])),
    ] {
        let no_story = with(args.clone(), "rev", Value::Int(1));
        let no_rev = with(args, "story", Value::Str(ITEM.into()));
        for bad in [no_story, no_rev] {
            let r = f.run_as(None, name, bad.clone());
            assert_eq!(refused(r), "input_invalid", "{name} {bad:?}");
        }
    }
    assert_eq!(written(&f), before);
}

// ---- project scoping ----

// CTDD: RG-197-1
#[test]
fn two_projects_with_the_same_story_never_cross() {
    let mut f = world("scope");
    f.projects = [("p", "/r"), ("q", "/q")]
        .map(|(name, repo)| ProjectRef {
            name: name.into(),
            repos: vec![repo.into()],
        })
        .to_vec();
    f.agents.repo.add("/q", "main", "h0");
    for repo in ["/r", "/q"] {
        let ctx = f.ctx(None);
        let gate = block_on(f.agents.launch_gate(&ctx, ITEM, repo, "planner", None));
        let writes = gate.expect("ready").expect("gate").writes;
        block_on(ctx.store.apply(&writes)).unwrap().unwrap();
    }
    agent(&f, "s-p", ITEM, "planner");
    agent(&f, "s-q", ITEM, "planner");
    f.put_field("session", "s-q", "repo", "/q");

    plan(&f, "s-p", &["T-1=of p"]).expect("p");
    plan(&f, "s-q", &["T-1=of q", "T-2=of q"]).expect("q");
    let notes = |project| {
        let all = tasks(&f, project, ITEM);
        all.into_iter().map(|t| t.note).collect::<Vec<_>>()
    };
    assert_eq!(notes("p"), ["of p"]);
    assert_eq!(notes("q"), ["of q", "of q"]);
    let of_q = row(&f, "story_plan", "q", ITEM).and_then(|r| r.text("project"));
    assert_eq!(of_q, Some(s("q")));

    let args = twin(plan_args(&["T-3=pilot"], &[]), ITEM, 1);
    let r = f.run_as(None, PLAN_SET, args.clone());
    assert_eq!(refused(r), "name_ambiguous");
    let args = with(args, "project", Value::Str("q".into()));
    f.run_as(None, PLAN_SET, args).expect("named project");
    assert_eq!(notes("p"), ["of p"]);
    assert_eq!(notes("q"), ["pilot"]);
}

// CTDD: RG-197-7, RG-197-19
#[test]
fn an_ended_work_item_takes_no_write() {
    let f = coding("ended");
    let mut rec = f.get(ITEM);
    rec.end = anvil_agents::chantier::End::Abandoned;
    f.put(ITEM, &rec);
    let rev = rec.rev() as i64;
    let before = written(&f);
    for (name, args) in [
        (TASK_SET, set_args("T-1", "in_progress")),
        (PLAN_SET, plan_args(&["T-9=x"], &[])),
    ] {
        let r = f.run_as(None, name, twin(args.clone(), ITEM, rev));
        assert_eq!(refused(r), "chantier_ended", "pilot {name}");
        let r = f.run_as(Some("s-1"), name, args);
        assert_eq!(refused(r), "session_fenced", "session {name}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-5, RG-197-6
#[test]
fn control_characters_are_removed_from_the_texts() {
    let f = staged("control", "sheet", "planner");
    let args = plan_args(&["T-1=a\u{1b}[31mb\nc"], &[("watch", "w\u{7}x")]);
    f.run_as(Some("s-1"), PLAN_SET, args).expect("accepted");
    assert_eq!(field(&f, "T-1", "note"), "abc");
    assert_eq!(meta(&f)[2], "wx");
    let args = twin(set_args("T-1", "in_progress"), ITEM, 1);
    let args = with(args, "note", Value::Str("d\r\u{0}e".into()));
    f.run_as(None, TASK_SET, args).expect("accepted");
    assert_eq!(field(&f, "T-1", "note"), "de");
}
