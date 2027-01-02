//! ST-216 T-10a (RG-216-7 rows 1, 2, 5; 8 steps 1 to 4, 6; 11; 13 reconcile side; 15 by name):
//! `agents.reconcile` marks, undoes, adopts and warns, on the F-STORE launcher and real lease
//! files in a scratch data dir. Seams order the crashes; no thread, no real tool. Red until
//! phase 7. Seam `planned`: after the plan, before the first action.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read, ReadError, Resumed,
    SimLauncher,
};
use anvil_agents::lease;
use anvil_agents::limit::LimitFact;
use anvil_agents::session::Lifecycle;
use anvil_core::{Author, Clock, Module, ModuleStore, SimClock, SimForge, SimRepo};

use super::super::session::recs;
use super::*;
use crate::modules::review_port::StoreReviews;

#[allow(clippy::duplicate_mod)] // the F-STORE helper is also included by the launch tests
#[path = "../../../agents/tests/common/mvp_fault_launcher.rs"]
pub(super) mod faulty;
use faulty::{Calls, Fault, FaultyLauncher, SimCrash};

pub(super) const C: &str = "c";
pub(super) const NAME: &str = "agents.reconcile";

#[derive(Clone, Copy)]
pub(super) enum By {
    Pilot,
    System,
}

// ---- world ----

fn fixture_reviews(store: &anvil_sqlite::SqliteStore) -> Box<StoreReviews> {
    Box::new(StoreReviews::at(store.path().to_path_buf()))
}

/// `fx_builtin` with the repository `/r`, `launcher` in place, and `c` opened (attempt 1, owed).
pub(super) fn world_on(tag: &str, launcher: impl Launcher + 'static) -> Fx {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(launcher)
        .with_reviews(fixture_reviews(&f.store))
        .with_data(f.dir.clone());
    f.open(C, "planner").unwrap();
    f
}

pub(super) fn world(tag: &str, faults: &[Fault]) -> (Fx, FaultyLauncher<SimLauncher>) {
    let sim = SimLauncher::new()
        .without(Capability::UsageReport)
        .without(Capability::FreshReport);
    let mut faulty = FaultyLauncher::new(sim.clone());
    for x in faults {
        faulty = faulty.with(x.clone());
    }
    let mut f = world_on(tag, faulty.clone());
    f.sim = sim;
    (f, faulty)
}

/// The machine's launch of attempt `n` of `c`.
pub(super) fn launch(f: &Fx, n: u32) -> Result<Value, ActionError> {
    let ctx = f.ctx(None);
    let run = f
        .agents
        .launch_machine(C, "/r", "planner", "", "go", Some(n), &ctx, None);
    block_on(run).expect("ready")
}

/// `launch` with the crash caught: `true` when a seam or a fault panicked `SimCrash`.
pub(super) fn crashing_launch(f: &Fx, n: u32) -> bool {
    match catch_unwind(AssertUnwindSafe(|| launch(f, n))) {
        Ok(r) => panic!("expected a crash, got {r:?}"),
        Err(p) => p.downcast_ref::<SimCrash>().is_some(),
    }
}

pub(super) fn crash_at(f: &Fx, label: &'static str) {
    f.agents.set_seam(move |at| {
        if at == label {
            std::panic::panic_any(SimCrash);
        }
    });
}

pub(super) fn no_seam(f: &Fx) {
    f.agents.set_seam(|_| {});
}

// ---- reading the store ----

pub(super) fn ids(f: &Fx) -> Vec<String> {
    let ctx = f.ctx(None);
    let mut out: Vec<String> = block_on(recs(&ctx.store))
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect();
    out.sort();
    out
}

pub(super) fn only(f: &Fx) -> String {
    let all = ids(f);
    assert_eq!(all.len(), 1, "one session record: {all:?}");
    all[0].clone()
}

pub(super) fn lifecycle(f: &Fx, id: &str) -> Lifecycle {
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    all.into_iter()
        .find(|r| r.id == id)
        .expect("a record")
        .lifecycle()
}

pub(super) fn field(f: &Fx, id: &str, k: &str) -> String {
    f.field("session", id, k)
}

pub(super) fn lease_path(f: &Fx, id: &str) -> PathBuf {
    f.dir.join("sessions").join(format!("{id}.lease"))
}

pub(super) fn copies(f: &Fx) -> Vec<String> {
    block_on(anvil_core::Repo::worktree_list(&f.agents.repo, "/r"))
        .unwrap()
        .unwrap()
}

/// A session record of `c` at `attempt` with `fields` on top.
pub(super) fn plant(f: &Fx, id: &str, attempt: u32, fields: &[(&str, &str)]) {
    plant_no_attempt(f, id, fields);
    f.put_field("session", id, "attempt", &attempt.to_string());
}

/// The same with no `attempt` field (a record of the old shape).
pub(super) fn plant_no_attempt(f: &Fx, id: &str, fields: &[(&str, &str)]) {
    for (k, v) in [("chantier", C), ("repo", "/r"), ("role", "planner")] {
        f.put_field("session", id, k, v);
    }
    for (k, v) in fields {
        f.put_field("session", id, k, v);
    }
}

pub(super) const RUNNING: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "active")];
pub(super) const ENDED: &[(&str, &str)] = &[("tool_ref", "t"), ("state", "stopped")];

/// The tool knows a session named `an-<id>` (its reference is returned).
pub(super) fn tool_knows(f: &Fx, id: &str) -> String {
    let spec = LaunchSpec {
        name: format!("an-{id}"),
        copy: "/c".into(),
        ..Default::default()
    };
    f.sim.launch(&spec).unwrap()
}

/// `store` as text: the work items, the sessions and the items.
pub(super) fn snapshot(f: &Fx) -> String {
    let ctx = f.ctx(None);
    let mut out = String::new();
    for cat in ["chantier", "session"] {
        out += &format!("{:?}\n", block_on(ctx.store.records(cat)).unwrap().unwrap());
    }
    out + &format!("{:?}", f.items())
}

// ---- running reconcile and reading its report ----

/// `agents.reconcile` as `by` with the pinned clock at `at` ms.
pub(super) fn reconcile_at(f: &Fx, by: By, at: u64) -> Result<Value, ActionError> {
    f.clock.set(at - 1);
    let mut ctx = f.ctx(None);
    if let By::System = by {
        ctx.author = Author::System;
        ctx.principal = anvil_core::Principal::Agent { session: None };
        ctx.store = ModuleStore::new(&f.store, "agents", Author::System, &f.clock);
    }
    let run = f.agents.execute(NAME, val(&[], &[]), &ctx);
    block_on(run).expect("ready")
}

/// A run one millisecond after the clock.
pub(super) fn reconcile(f: &Fx, by: By) -> Value {
    reconcile_at(f, by, f.clock.now() + 1).expect("a report")
}

pub(super) fn rows(out: &Value, k: &str) -> Vec<Value> {
    match out {
        Value::Object(o) => match o.get(k) {
            Some(Value::List(l)) => l.clone(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

pub(super) fn cell(row: &Value, k: &str) -> String {
    match row {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(s)) => s.clone(),
            Some(Value::Int(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// A list of strings.
pub(super) fn names(out: &Value, k: &str) -> Vec<String> {
    rows(out, k)
        .iter()
        .map(|v| match v {
            Value::Str(s) => s.clone(),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// `(a, b)` of every row of `k`.
pub(super) fn pairs(out: &Value, k: &str, a: &str, b: &str) -> Vec<(String, String)> {
    rows(out, k)
        .iter()
        .map(|r| (cell(r, a), cell(r, b)))
        .collect()
}

pub(super) fn launched(out: &Value) -> Vec<(String, String)> {
    pairs(out, "launched", "chantier", "attempt")
}

/// `(chantier, attempt, id, class)` of every refused row.
pub(super) fn refused_rows(out: &Value) -> Vec<(String, String, String, String)> {
    rows(out, "refused")
        .iter()
        .map(|r| {
            (
                cell(r, "chantier"),
                cell(r, "attempt"),
                cell(r, "id"),
                cell(r, "class"),
            )
        })
        .collect()
}

pub(super) fn skipped(out: &Value) -> Vec<(String, String)> {
    pairs(out, "skipped", "chantier", "why")
}

pub(super) fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

pub(super) fn pair(a: &str, b: &str) -> (String, String) {
    (a.into(), b.into())
}

// ---- interruptions 1 to 4 ----

#[test]
fn reconcile_marks_reserved_with_marker_and_free_lease_lost_launcher_died_without_moving_the_clock()
{
    let (f, faulty) = world("rr-mark", &[Fault::CrashBeforeLaunch]);
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    assert_eq!(lifecycle(&f, &id), Lifecycle::Reserved);
    assert_eq!(field(&f, &id, "launching"), "1");
    // right after the crash: the rule is the lease, not an age
    let at = f.clock.now() + 1;
    let out = reconcile_at(&f, By::System, at).expect("a report");
    assert_eq!(names(&out, "lost"), vec![id.clone()]);
    assert_eq!(field(&f, &id, "lost"), "1");
    assert_eq!(field(&f, &id, "lost_why"), "launcher_died");
    assert_eq!(field(&f, &id, "lost_at"), at.to_string());
    assert_eq!(lifecycle(&f, &id), Lifecycle::Lost);
    assert_eq!(launched(&out), vec![]);
    assert_eq!(refused_rows(&out), vec![]);
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (0, 1));
}

#[test]
fn reconcile_undoes_reserved_without_marker_and_the_owed_launch_runs_once() {
    let (f, faulty) = world("rr-undo", &[]);
    crash_at(&f, "marker");
    assert!(crashing_launch(&f, 1));
    no_seam(&f);
    let id = only(&f);
    let copy = field(&f, &id, "copy");
    assert_eq!(field(&f, &id, "launching"), "0");
    assert!(copies(&f).contains(&copy));
    let first = reconcile(&f, By::System);
    // nothing started: the record, its copy, its files and its lease file are gone
    assert!(!ids(&f).contains(&id), "record undone");
    assert!(!copies(&f).contains(&copy), "copy removed");
    assert!(!f.dir.join("sessions").join(&id).exists(), "files removed");
    assert!(!lease_path(&f, &id).exists(), "lease file removed");
    assert_eq!(names(&first, "lost"), Vec::<String>::new());
    let second = reconcile(&f, By::System);
    let third = reconcile(&f, By::System);
    let started = [&first, &second]
        .iter()
        .flat_map(|o| launched(o))
        .collect::<Vec<_>>();
    assert_eq!(started, vec![pair(C, "1")], "the owed launch ran once");
    assert_eq!(launched(&third), vec![]);
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (1, 1));
    assert_eq!(ids(&f).len(), 1);
}

#[test]
fn reserved_with_marker_never_gets_a_second_automatic_launch() {
    let (f, faulty) = world("rr-never", &[Fault::CrashBeforeLaunch]);
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    let t = f.clock.now() + 1;
    let first = reconcile_at(&f, By::System, t).unwrap();
    assert_eq!(names(&first, "lost"), vec![id.clone()]);
    let month = 30 * 86_400_000;
    let later = reconcile_at(&f, By::System, t + month).unwrap();
    assert_eq!(names(&later, "lost"), Vec::<String>::new(), "already lost");
    for out in [&first, &later] {
        assert_eq!(launched(out), vec![]);
        assert_eq!(refused_rows(out), vec![]);
    }
    assert_eq!(f.sim.launched(), vec![]);
    assert_eq!(faulty.calls().launch, 1, "only the crashed call");
    assert_eq!(lifecycle(&f, &id), Lifecycle::Lost);
    assert_eq!(ids(&f), vec![id]);
}

#[test]
fn old_reserved_record_without_launching_field_is_lost_not_undone() {
    let (f, _) = world("rr-old", &[]);
    plant(&f, "s-7", 1, &[]);
    assert_eq!(field(&f, "s-7", "launching"), "", "the old shape");
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "lost"), s(&["s-7"]));
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
    assert_eq!(ids(&f), s(&["s-7"]));
    assert_eq!(launched(&out), vec![]);
    assert_eq!(f.sim.launched(), vec![]);
}

type OnceHook = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

/// A launcher that runs `hook` once, inside `launch`.
struct Hook {
    inner: SimLauncher,
    hook: OnceHook,
}

impl Launcher for Hook {
    fn capabilities(&self) -> Vec<Capability> {
        self.inner.capabilities()
    }
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        if let Some(h) = self.hook.borrow_mut().take() {
            h();
        }
        self.inner.launch(spec)
    }
    fn read(&self, t: Duration) -> Result<Vec<Observation>, ReadError> {
        self.inner.read(t)
    }
    fn stop(&self, r: &str) -> Result<(), String> {
        self.inner.stop(r)
    }
    fn resume(
        &self,
        r: &str,
        m: Option<&str>,
        limits: anvil_agents::settings::RunLimits,
    ) -> Result<Resumed, LaunchError> {
        self.inner.resume(r, m, limits)
    }
    fn effective_model(&self, t: &str) -> Option<String> {
        self.inner.effective_model(t)
    }
    fn limit_event(&self, t: &str) -> Read<Option<LimitFact>> {
        self.inner.limit_event(t)
    }
}

/// The real Claude adapter over a fake `claude` that starts, then writes more than the output
/// cap; every other call goes to the simulator. Counts the `launch` calls.
struct OverCap {
    inner: SimLauncher,
    real: anvil_agents::adapters::claude_code::ClaudeCode,
    cwd: PathBuf,
    calls: Rc<std::cell::Cell<u32>>,
}

impl Launcher for OverCap {
    fn capabilities(&self) -> Vec<Capability> {
        self.inner.capabilities()
    }
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        self.calls.set(self.calls.get() + 1);
        let spec = LaunchSpec {
            copy: self.cwd.display().to_string(),
            ..spec.clone()
        };
        self.real.launch(&spec)
    }
    fn read(&self, t: Duration) -> Result<Vec<Observation>, ReadError> {
        self.inner.read(t)
    }
    fn stop(&self, r: &str) -> Result<(), String> {
        self.inner.stop(r)
    }
    fn resume(
        &self,
        r: &str,
        m: Option<&str>,
        limits: anvil_agents::settings::RunLimits,
    ) -> Result<Resumed, LaunchError> {
        self.inner.resume(r, m, limits)
    }
    fn effective_model(&self, t: &str) -> Option<String> {
        self.inner.effective_model(t)
    }
    fn limit_event(&self, t: &str) -> Read<Option<LimitFact>> {
        self.inner.limit_event(t)
    }
}

#[test]
fn output_over_the_cap_after_the_process_started_is_lost_kept_and_never_relaunched() {
    use std::os::unix::fs::PermissionsExt;
    let sim = SimLauncher::new()
        .without(Capability::UsageReport)
        .without(Capability::FreshReport);
    let tmp = std::env::temp_dir().join(format!("an-216-overcap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let (exe, started) = (tmp.join("claude"), tmp.join("started"));
    let script = format!(
        "#!/bin/sh\necho 1 > {}\nhead -c 1048577 /dev/zero | tr '\\0' a\n",
        started.display()
    );
    std::fs::write(&exe, script).unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let calls = Rc::new(std::cell::Cell::new(0));
    let mut f = world_on(
        "rr-overcap",
        OverCap {
            inner: sim.clone(),
            real: anvil_agents::adapters::claude_code::ClaudeCode::new(exe.display().to_string()),
            cwd: tmp.clone(),
            calls: calls.clone(),
        },
    );
    f.sim = sim;

    let e = launch(&f, 1).expect_err("the tool answered something unreadable");
    assert!(started.exists(), "the process really started");
    assert_eq!(e.id(), "session_lost");
    let id = only(&f);
    assert_eq!(lifecycle(&f, &id), Lifecycle::Lost);
    assert_eq!(field(&f, &id, "lost"), "1");
    assert_eq!(field(&f, &id, "lost_why"), "no_reference");
    assert!(copies(&f).contains(&field(&f, &id, "copy")), "copy kept");
    assert_eq!(calls.get(), 1);
    for by in [By::System, By::Pilot] {
        let out = reconcile(&f, by);
        assert_eq!(launched(&out), vec![]);
        assert_eq!(calls.get(), 1, "never relaunched");
        assert_eq!(ids(&f), vec![id.clone()]);
        assert_eq!(lifecycle(&f, &id), Lifecycle::Lost);
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A second `Agents` on the data directory of `dir`, as another process: a system reconcile.
/// Returns its report and the number of session records it saw.
fn sibling_run(dir: &Path) -> (Value, usize) {
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    let clock = SimClock::new(5_000_000);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    let agents = Agents::new(repo, SimForge::default())
        .with_docker(SimDocker::default())
        .with_launcher(SimLauncher::new())
        .with_reviews(fixture_reviews(&store))
        .with_data(dir.to_path_buf());
    let ctx = Context {
        projects: one_world(vec!["/r".into()]),
        author: Author::System,
        clock: &clock,
        store: ModuleStore::new(&store, "agents", Author::System, &clock),
        ai: None,
        principal: anvil_core::Principal::Agent { session: None },
    };
    let out = block_on(agents.execute(NAME, val(&[], &[]), &ctx))
        .expect("ready")
        .expect("a report");
    let n = block_on(recs(&ctx.store)).unwrap().unwrap().len();
    (out, n)
}

#[test]
fn slow_live_launch_is_not_marked_lost() {
    let hook: OnceHook = Rc::default();
    let sim = SimLauncher::new()
        .without(Capability::UsageReport)
        .without(Capability::FreshReport);
    let mut f = world_on(
        "rr-slow",
        Hook {
            inner: sim.clone(),
            hook: hook.clone(),
        },
    );
    f.sim = sim;
    f.open("d", "planner").unwrap(); // owed too: the sibling's run launches it
    let seen: Rc<RefCell<Option<(Value, usize)>>> = Rc::default();
    let (slot, dir) = (seen.clone(), f.dir.clone());
    *hook.borrow_mut() = Some(Box::new(move || {
        *slot.borrow_mut() = Some(sibling_run(&dir));
    }));
    launch(&f, 1).expect("started");
    // the sibling reconciled while the launch was in flight: the lease was busy
    let (out, records) = seen.borrow_mut().take().expect("the hook ran");
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    assert_eq!(
        launched(&out),
        vec![pair("d", "1")],
        "it ran, and launched `d`"
    );
    assert_eq!(records, 2, "`c` was not undone");
    assert_eq!(lifecycle(&f, &field_of_c(&f)), Lifecycle::Running);
    assert_eq!(f.sim.launched().len(), 1);
}

/// The id of the session record of `c`.
fn field_of_c(f: &Fx) -> String {
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    let mut mine = all.into_iter().filter(|r| r.chantier == C);
    let r = mine.next().expect("a record of c");
    assert!(mine.next().is_none());
    r.id
}

#[test]
fn record_between_lease_and_reserve_is_invisible() {
    let (f, _) = world("rr-gap", &[]);
    std::fs::create_dir_all(f.dir.join("sessions")).unwrap();
    let path = lease_path(&f, "s-ghost");
    let guard = lease::take(&path).expect("a lease with no record yet");
    let held = reconcile(&f, By::System);
    drop(guard);
    let freed = reconcile(&f, By::System);
    for out in [&held, &freed] {
        assert_eq!(names(out, "lost"), Vec::<String>::new());
        assert_eq!(names(out, "adopted"), Vec::<String>::new());
    }
    assert!(path.exists(), "the file is left");
    assert_eq!(
        launched(&held),
        vec![pair(C, "1")],
        "the item is owed, not the ghost"
    );
    assert_eq!(
        launched(&freed),
        Vec::<(String, String)>::new(),
        "launched once"
    );
    assert_eq!(ids(&f).len(), 1, "no record for the ghost lease");
}

#[test]
fn launcher_writes_tool_ref_between_read_and_take_stays_running() {
    let (f, _) = world("rr-race", &[Fault::CrashBeforeLaunch]);
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    let f = Rc::new(f);
    let g = f.clone();
    let target = id.clone();
    f.agents.set_seam(move |at| {
        if at == "planned" {
            // the launcher finishes after the facts were read
            g.put_field("session", &target, "tool_ref", "sim-1");
            g.put_field("session", &target, "state", "active");
        }
    });
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    assert_eq!(field(&f, &id, "lost"), "");
    assert_eq!(lifecycle(&f, &id), Lifecycle::Running);
}

// ---- adoption by name ----

#[test]
fn reconcile_3_finds_lost_by_name_one_session_only() {
    let fault = Fault::LaunchErrStarted {
        times: 1,
        listed_after_reads: 2,
    };
    let (f, faulty) = world("rr-18", &[fault]);
    assert_eq!(launch(&f, 1).expect_err("unconfirmed").id(), "session_lost");
    let id = only(&f);
    for n in [1, 2] {
        let out = reconcile(&f, By::System);
        assert_eq!(names(&out, "adopted"), Vec::<String>::new(), "read {n}");
        assert_eq!(lifecycle(&f, &id), Lifecycle::Lost, "read {n}");
        assert_eq!(launched(&out), vec![], "read {n}");
    }
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "adopted"), vec![id.clone()]);
    assert_eq!(field(&f, &id, "tool_ref"), "sim-1");
    assert_eq!(lifecycle(&f, &id), Lifecycle::Running);
    assert_eq!(ids(&f), vec![id], "one record throughout");
    assert_eq!(f.sim.launched().len(), 1);
    assert_eq!(faulty.calls().read, 3, "one list read per run");
}

#[test]
fn crash_after_tool_ok_before_reference_is_adopted_by_name_one_session() {
    let (f, faulty) = world("rr-crash-after", &[Fault::CrashAfterLaunch]);
    assert!(crashing_launch(&f, 1));
    let id = only(&f);
    assert_eq!(f.sim.launched().len(), 1, "the tool answered");
    let first = reconcile(&f, By::System);
    assert_eq!(names(&first, "lost"), vec![id.clone()]);
    assert_eq!(field(&f, &id, "lost_why"), "launcher_died");
    assert_eq!(names(&first, "adopted"), Vec::<String>::new());
    let second = reconcile(&f, By::System);
    assert_eq!(names(&second, "adopted"), vec![id.clone()]);
    assert_eq!(field(&f, &id, "tool_ref"), "sim-1");
    assert_eq!(lifecycle(&f, &id), Lifecycle::Running);
    let third = reconcile(&f, By::System);
    for out in [&first, &second, &third] {
        assert_eq!(launched(out), vec![], "nothing driven twice");
    }
    assert_eq!((f.sim.launched().len(), faulty.calls().launch), (1, 1));
    assert_eq!(ids(&f), vec![id]);
}

#[test]
fn unreadable_list_never_adopts_or_changes() {
    let fault = Fault::ReadUnavailable {
        reads: 1,
        kind: faulty::ReadKind::Failed,
    };
    let (f, _) = world("rr-unread", &[fault]);
    plant(&f, "s-7", 1, &[("lost", "1"), ("lost_why", "no_reference")]);
    tool_knows(&f, "s-7");
    let before = snapshot(&f);
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "adopted"), Vec::<String>::new());
    assert_eq!(names(&out, "lost"), Vec::<String>::new());
    assert_eq!(snapshot(&f), before, "an unread list changes nothing");
    // control: once the list is readable, the name is found
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "adopted"), s(&["s-7"]));
    assert_eq!(field(&f, "s-7", "tool_ref"), "sim-1");
}

#[test]
fn lost_found_at_older_attempt_is_adopted_running_and_fenced() {
    let (f, _) = world("rr-pd3", &[]);
    let mut rec = f.get(C);
    rec.history.push(entry("resumed", "sheet", "pilot"));
    f.put(C, &rec);
    assert_eq!(f.get(C).attempt(), 2);
    plant(&f, "s-2", 2, ENDED); // the current attempt is held: nothing is owed
    plant(
        &f,
        "s-7",
        1,
        &[("lost", "1"), ("lost_why", "launcher_died")],
    );
    tool_knows(&f, "s-7");
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "adopted"), s(&["s-7"]));
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Running);
    assert_eq!(field(&f, "s-7", "tool_ref"), "sim-1");
    assert!(anvil_agents::session::session_fenced(
        Some(&f.get(C)),
        Some(1),
        false
    ));
    assert_eq!(launched(&out), vec![]);
}

#[test]
fn declared_lost_is_not_adopted_by_name() {
    let (f, _) = world("rr-declared", &[]);
    plant(&f, "s-7", 1, &[("lost", "1"), ("lost_why", "declared")]);
    tool_knows(&f, "s-7");
    let out = reconcile(&f, By::System);
    assert_eq!(names(&out, "adopted"), Vec::<String>::new());
    assert_eq!(lifecycle(&f, "s-7"), Lifecycle::Lost);
    assert_eq!(field(&f, "s-7", "tool_ref"), "");
}

// ---- callers, no write, report only ----

#[test]
fn session_token_is_not_pilot_action() {
    let (f, faulty) = world("rr-token", &[]);
    let e = f
        .run_as(Some("s-1"), NAME, val(&[], &[]))
        .expect_err("a session is refused");
    assert_eq!(e.id(), "not_pilot_action");
    assert_eq!(faulty.calls(), Calls::default(), "nothing ran");
    assert_eq!(ids(&f), Vec::<String>::new());
}

#[test]
fn history_and_rev_equal_after_marklost_and_adopt() {
    let (f, _) = world("rr-history", &[Fault::CrashAfterLaunch]);
    assert!(crashing_launch(&f, 1));
    let before = f.get(C);
    assert_eq!(before.rev(), 1);
    let id = only(&f);
    assert_eq!(names(&reconcile(&f, By::System), "lost"), vec![id.clone()]);
    assert_eq!(names(&reconcile(&f, By::System), "adopted"), vec![id]);
    assert_eq!(f.get(C), before, "no entry, rev unchanged");
}

#[test]
fn decision_missing_warning_and_store_byte_equal() {
    let (f, _) = world("rr-warn", &[]);
    f.hand_over(C, "planner");
    assert_ne!(f.stored(C).decision, "", "the hand-over opened a decision");
    f.put_field("chantier", C, "decision", "");
    let before = snapshot(&f);
    let out = reconcile(&f, By::System);
    let warnings = rows(&out, "warnings");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(cell(&warnings[0], "chantier"), C);
    assert_eq!(cell(&warnings[0], "id"), "decision_missing");
    assert_ne!(cell(&warnings[0], "message"), "");
    assert_eq!(snapshot(&f), before, "nothing created, closed or rewritten");
    let again = reconcile(&f, By::Pilot);
    assert_eq!(rows(&again, "warnings").len(), 1, "reported every run");
    assert_eq!(snapshot(&f), before);
}

#[path = "agents_recovery_adopt_tests.rs"]
mod adopt;
#[path = "agents_recovery_declare_ended_tests.rs"]
mod declare_ended;
#[path = "agents_recovery_reconcile_launch_tests.rs"]
mod launch;
#[path = "agents_recovery_observe_tests.rs"]
mod observe;
#[path = "agents_recovery_reconcile_project_tests.rs"]
mod project;
#[path = "agents_chantier_view_tests.rs"]
mod view;
#[path = "agents_recovery_views_tests.rs"]
mod views;
