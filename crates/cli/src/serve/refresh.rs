//! Source refresh while `serve` runs (ST-34 RG-ST34-5.3, ST-36 T-6; RG-ST36-1.2).
//! A call made during a run waits for it and returns its result (`joined`); the loop is one thread
//! that wakes every `PACE`, asks `source status` and runs `source refresh` when it says `due`.
//! Why 30 s and where the 10 s bound lives: `docs/decisions/ST-36-presence.md`.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anvil_agents::session::P_SESSION_SECS;
use anvil_core::{Author, Value};
use anvil_sqlite::SqliteStore;

use crate::cli::Outcome;
use crate::modules::{self, Modules, foundation};
use crate::{call, store};

/// Wake-up period of the loop.
pub const PACE: Duration = Duration::from_secs(30);
/// A run lasting this long is logged once, after it ends.
pub const SLOW: Duration = Duration::from_secs(20);

/// A session poll that succeeds but lasts longer than this is logged.
const SLOW_POLL: Duration = Duration::from_secs(4);

/// Calls that arrive while a run is in progress share its result.
pub struct Flight {
    done: AtomicU64,
    last: Mutex<Option<Outcome>>,
}

impl Flight {
    pub const fn new() -> Self {
        Self {
            done: AtomicU64::new(0),
            last: Mutex::new(None),
        }
    }

    /// Runs `run` unless another call finished one while this one waited its turn.
    pub fn joined(&self, run: impl FnOnce() -> Outcome) -> Outcome {
        let arrived = self.done.load(Ordering::SeqCst);
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if self.done.load(Ordering::SeqCst) > arrived
            && let Some(r) = last.as_ref()
        {
            return r.clone();
        }
        let r = run();
        *last = Some(r.clone());
        self.done.fetch_add(1, Ordering::SeqCst);
        r
    }
}

static SOURCE: Flight = Flight::new();

/// One flight per (action, environment): two environments run apart, two calls on one share a run.
pub struct Flights {
    map: Mutex<BTreeMap<(String, String), Arc<Flight>>>,
}

impl Flights {
    pub const fn new() -> Self {
        Self {
            map: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn joined(
        &self,
        action: &str,
        environment: &str,
        run: impl FnOnce() -> Outcome,
    ) -> Outcome {
        let flight = {
            let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
            Arc::clone(
                map.entry((action.into(), environment.into()))
                    .or_insert_with(|| Arc::new(Flight::new())),
            )
        };
        flight.joined(run)
    }
}

/// The flights of the snapshot refreshes.
pub static FLIGHTS: Flights = Flights::new();

/// The flight of the source refresh.
pub fn joined(run: impl FnOnce() -> Outcome) -> Outcome {
    SOURCE.joined(run)
}

/// What one wake-up did.
#[derive(Debug, PartialEq, Eq)]
pub enum Tick {
    /// No source module is enabled.
    NoSource,
    NotDue,
    Ran,
    /// The run failed or panicked; logged, the loop goes on.
    Failed,
}

/// One wake-up: nothing without a source module, nothing when `due` says no; a slow, failed or
/// panicking run is logged and never stops the loop. `now` is a monotonic reading.
pub fn tick(
    sources: bool,
    due: impl FnOnce() -> bool,
    run: impl FnOnce() -> Outcome,
    now: impl Fn() -> Duration,
    log: &mut impl FnMut(&str),
) -> Tick {
    if !sources {
        return Tick::NoSource;
    }
    if !due() {
        return Tick::NotDue;
    }
    let start = now();
    let r = catch_unwind(AssertUnwindSafe(run));
    let took = now().saturating_sub(start);
    if took >= SLOW {
        log(&format!("refresh slow: {} s", took.as_secs()));
    }
    match r {
        Ok(Ok(_)) => Tick::Ran,
        Ok(Err(e)) => {
            log(&format!("refresh failed: {}", e.message()));
            Tick::Failed
        }
        Err(_) => {
            log("refresh panicked");
            Tick::Failed
        }
    }
}

fn due(v: &Outcome) -> bool {
    matches!(v, Ok(Value::Object(o)) if o.get("due") == Some(&Value::Bool(true)))
}

/// The store, only while it is at its own place: a copy has no background work, and a take-over
/// needs no restart (`.ctdd/stories/ST-243/step-0.md` R-2).
fn here(path: &std::path::Path) -> Option<SqliteStore> {
    let st = store::open_existing(path).ok().flatten()?;
    st.at_place().then_some(st)
}

/// The daily backup of one wake-up (RG-246-1..3): the error text to log, `None` otherwise.
fn backup_step(st: &SqliteStore, now: u64, last: &mut Option<String>) -> Option<String> {
    let r = crate::backup::at_start(st, now);
    to_log(last, r.err().map(|e| e.message().to_string()))
}

fn wake(
    path: &std::path::Path,
    modules: &Modules,
    start: Instant,
    last_backup: &mut Option<String>,
) {
    let Some(st) = here(path) else {
        return;
    };
    // before the modules are read: the backup depends on none (RG-246-4)
    let now = anvil_core::Clock::now(&crate::clock::SystemClock);
    let said = catch_unwind(AssertUnwindSafe(|| backup_step(&st, now, last_backup)));
    if let Some(m) = said.unwrap_or_else(|_| Some("panicked".into())) {
        eprintln!("backup: {m}");
    }
    let Ok(enabled) = foundation::enabled(&st, modules) else {
        return;
    };
    let Ok(catalog) = modules::catalog(modules, |m| enabled.contains(m)) else {
        return;
    };
    let find = |n: &str| catalog.actions().iter().find(|a| a.name == n);
    let (status, refresh) = (find("anvil.source.status"), find("anvil.source.refresh"));
    let input = || Value::Object(Default::default());
    let call_as_system = |a| call::call(a, input(), Author::System, modules, &st);
    tick(
        status.is_some() && refresh.is_some(),
        || status.is_some_and(|a| due(&call_as_system(a))),
        || joined(|| refresh.map_or(Ok(input()), call_as_system)),
        || start.elapsed(),
        &mut |m| eprintln!("{m}"),
    );
}

/// Closes the runs a restart cut (`agents.exec.recover`, ST-37); a no-op without the agents module.
fn recover(path: &std::path::Path, modules: &Modules) {
    let Some(st) = here(path) else {
        return;
    };
    let Ok(enabled) = foundation::enabled(&st, modules) else {
        return;
    };
    let Ok(catalog) = modules::catalog(modules, |m| enabled.contains(m)) else {
        return;
    };
    if let Some(a) = catalog
        .actions()
        .iter()
        .find(|a| a.name == "agents.exec.recover")
        && let Err(e) = call::call(
            a,
            Value::Object(Default::default()),
            Author::System,
            modules,
            &st,
        )
    {
        eprintln!("recover failed: {}", e.message());
    }
}

/// One poll of the sessions (`agents.session.refresh`): its error text; `None` when it went well
/// or the agents module is off.
fn poll_sessions(path: &std::path::Path, modules: &Modules) -> Option<String> {
    let st = here(path)?;
    let enabled = foundation::enabled(&st, modules).ok()?;
    let catalog = modules::catalog(modules, |m| enabled.contains(m)).ok()?;
    let a = catalog
        .actions()
        .iter()
        .find(|a| a.name == "agents.session.refresh")?;
    let input = Value::Object(Default::default());
    call::call(a, input, Author::System, modules, &st)
        .err()
        .map(|e| e.message().to_string())
}

/// A message to log: the new error text, once until it changes or clears.
fn to_log(last: &mut Option<String>, now: Option<String>) -> Option<String> {
    if *last == now {
        return None;
    }
    last.clone_from(&now);
    now
}

/// The log line of a session poll ended at `at` (ISO) after `took`: a new error, or a slow success.
fn poll_line(
    last: &mut Option<String>,
    at: &str,
    error: Option<String>,
    took: Duration,
) -> Option<String> {
    let slow = error.is_none() && took > SLOW_POLL;
    let ms = took.as_millis();
    match to_log(last, error) {
        Some(m) => Some(format!("{at} session poll failed: {m} ({ms} ms)")),
        None => slow.then(|| format!("{at} session poll slow ({ms} ms)")),
    }
}

/// `agents.reconcile` as the system; `Ok` and empty when the store or the agents module is absent.
fn reconcile(path: &std::path::Path, modules: &Modules) -> Outcome {
    let none = || Ok(Value::Object(Default::default()));
    let Some(st) = here(path) else {
        return none();
    };
    let Ok(enabled) = foundation::enabled(&st, modules) else {
        return none();
    };
    let Ok(catalog) = modules::catalog(modules, |m| enabled.contains(m)) else {
        return none();
    };
    match catalog
        .actions()
        .iter()
        .find(|a| a.name == "agents.reconcile")
    {
        Some(a) => call::call(
            a,
            Value::Object(Default::default()),
            Author::System,
            modules,
            &st,
        ),
        None => none(),
    }
}

/// One reconcile run of the serve loops (RG-216-8): one flight per (action, store path), its
/// error text through `to_log`.
fn reconcile_step(
    last: &mut Option<String>,
    flights: &Flights,
    environment: &str,
    run: impl FnOnce() -> Outcome,
) -> Option<String> {
    let r = flights.joined("agents.reconcile", environment, run);
    to_log(last, r.err().map(|e| e.message().to_string()))
}

/// The reconcile run under `catch_unwind`, its error logged once.
fn reconcile_logged(path: &std::path::Path, modules: &Modules, last: &mut Option<String>) {
    let env = path.to_string_lossy();
    let run = || reconcile(path, modules);
    let r = catch_unwind(AssertUnwindSafe(|| {
        reconcile_step(last, &FLIGHTS, &env, run)
    }));
    let m = r.unwrap_or_else(|_| Some("reconcile panicked".into()));
    if let Some(m) = m {
        eprintln!("reconcile failed: {m}");
    }
}

/// The `refresh` thread's order (PD-5): recover, the start reconcile, then the wake-ups until
/// `wake` answers `false`.
fn refresh_order(
    recover: impl FnOnce(),
    start_reconcile: impl FnOnce(),
    mut wake: impl FnMut() -> bool,
) {
    recover();
    start_reconcile();
    while wake() {}
}

/// The session loop, named `session` (idle test), every `P_SESSION` (ST-38a RG-ST38a-2.5).
fn spawn_sessions(path: PathBuf) {
    let _ = std::thread::Builder::new()
        .name("session".into())
        .spawn(move || {
            let modules = modules::all();
            let (mut last, mut last_reconcile) = (None, None);
            loop {
                std::thread::sleep(Duration::from_secs(P_SESSION_SECS));
                let start = Instant::now();
                let r = catch_unwind(AssertUnwindSafe(|| poll_sessions(&path, &modules)));
                let r = r.unwrap_or_else(|_| Some("session poll panicked".into()));
                let at = jiff::Timestamp::now().to_string();
                if let Some(line) = poll_line(&mut last, &at, r, start.elapsed()) {
                    eprintln!("{line}");
                }
                reconcile_logged(&path, &modules, &mut last_reconcile);
            }
        });
}

/// The loop thread, named `refresh` (in the documented thread set of the idle test); it first
/// recovers cut runs, once.
pub fn spawn(path: PathBuf) {
    spawn_sessions(path.clone());
    let _ = std::thread::Builder::new()
        .name("refresh".into())
        .spawn(move || {
            let modules = modules::all();
            let start = Instant::now();
            let mut last_backup = None;
            refresh_order(
                || recover(&path, &modules),
                || reconcile_logged(&path, &modules, &mut None),
                || {
                    wake(&path, &modules, start, &mut last_backup);
                    std::thread::sleep(PACE);
                    true
                },
            );
        });
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::atomic::AtomicUsize;
    use std::thread;
    use std::time::Duration;

    use anvil_core::Value;

    use super::*;

    #[test]
    fn calls_during_one_run_of_a_flight_share_it_and_another_flight_is_apart() {
        let (a, b) = (Flight::new(), Flight::new());
        let runs = AtomicUsize::new(0);
        let slow = || {
            runs.fetch_add(1, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(300));
            Ok(Value::Int(1))
        };
        thread::scope(|s| {
            let calls: Vec<_> = (0..3).map(|_| s.spawn(|| a.joined(slow))).collect();
            thread::sleep(Duration::from_millis(100));
            assert_eq!(b.joined(|| Ok(Value::Int(2))), Ok(Value::Int(2)));
            for c in calls {
                assert_eq!(c.join().unwrap(), Ok(Value::Int(1)));
            }
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_call_during_a_run_returns_its_result_and_runs_nothing() {
        let runs = AtomicUsize::new(0);
        let slow = || {
            runs.fetch_add(1, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(300));
            Ok(Value::Int(7))
        };
        thread::scope(|s| {
            let a = s.spawn(|| joined(slow));
            thread::sleep(Duration::from_millis(100));
            let b = s.spawn(|| {
                joined(|| {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Ok(Value::Int(8))
                })
            });
            assert_eq!(a.join().unwrap(), Ok(Value::Int(7)));
            assert_eq!(b.join().unwrap(), Ok(Value::Int(7)));
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        // Nothing in flight: the next call runs.
        assert_eq!(joined(|| Ok(Value::Int(9))), Ok(Value::Int(9)));
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_wake_up_runs_only_with_a_source_module_and_a_due_reading() {
        let ran = Cell::new(0);
        let run = || {
            ran.set(ran.get() + 1);
            Ok(Value::Int(1))
        };
        let mut log = |_: &str| panic!("nothing to log");
        let mut t = |s, d: bool| tick(s, || d, run, || secs(0), &mut log);
        assert_eq!(t(false, true), Tick::NoSource);
        assert_eq!(t(true, false), Tick::NotDue);
        assert_eq!(ran.get(), 0);
        assert_eq!(t(true, true), Tick::Ran);
        assert_eq!(ran.get(), 1);
    }

    #[test]
    fn a_slow_run_is_logged_once_at_twenty_seconds_not_before() {
        let clock = Cell::new(0);
        let mut lines = Vec::new();
        let now = || secs(clock.get());
        for took in [19, 20] {
            clock.set(0);
            let run = || {
                clock.set(took);
                Ok(Value::Int(1))
            };
            tick(true, || true, run, now, &mut |m: &str| {
                lines.push(m.to_string())
            });
        }
        assert_eq!(lines, ["refresh slow: 20 s"]);
    }

    #[test]
    fn a_failing_or_panicking_run_is_contained_and_logged() {
        let mut lines = Vec::new();
        let mut log = |m: &str| lines.push(m.to_string());
        let boom = || -> Outcome { panic!("boom") };
        assert_eq!(
            tick(true, || true, boom, || secs(0), &mut log),
            Tick::Failed
        );
        let err = || Err(anvil_core::ActionError::tool_error("x", "forge down"));
        assert_eq!(tick(true, || true, err, || secs(0), &mut log), Tick::Failed);
        assert_eq!(lines, ["refresh panicked", "refresh failed: forge down"]);
    }

    #[test]
    fn a_poll_line_carries_its_time_and_its_duration() {
        let mut last = None;
        let at = "2026-12-22T16:20:00Z";
        let mut line = |error: Option<&str>, ms| {
            let took = Duration::from_millis(ms);
            poll_line(&mut last, at, error.map(String::from), took)
        };
        let some = |s: &str| Some(s.to_string());
        assert_eq!(line(None, 4000), None);
        let slow = some("2026-12-22T16:20:00Z session poll slow (4001 ms)");
        assert_eq!(line(None, 4001), slow);
        let failed = some("2026-12-22T16:20:00Z session poll failed: timed out (8003 ms)");
        assert_eq!(line(Some("timed out"), 8003), failed);
        // the same error again, however long: said once
        assert_eq!(line(Some("timed out"), 8010), None);
        assert_eq!(line(None, 10), None);
        let again = some("2026-12-22T16:20:00Z session poll failed: timed out (5 ms)");
        assert_eq!(line(Some("timed out"), 5), again);
    }

    #[test]
    fn a_failing_poll_is_logged_once_until_it_changes_or_clears() {
        let mut last = None;
        let e = |m: &str| Some(m.to_string());
        assert_eq!(to_log(&mut last, None), None);
        assert_eq!(to_log(&mut last, e("down")), e("down"));
        assert_eq!(to_log(&mut last, e("down")), None);
        assert_eq!(to_log(&mut last, e("other")), e("other"));
        assert_eq!(to_log(&mut last, None), None);
        assert_eq!(to_log(&mut last, e("down")), e("down"));
    }

    #[test]
    fn due_reads_the_status_document() {
        let v = |d: bool| Ok(Value::Object([("due".to_string(), Value::Bool(d))].into()));
        assert!(due(&v(true)));
        assert!(!due(&v(false)));
        assert!(!due(&Ok(Value::Int(1))));
        assert!(!due(&Err(anvil_core::ActionError::tool_error("x", "y"))));
    }

    fn flights_and_env() -> (Flights, &'static str) {
        (Flights::new(), "/data/anvil.db")
    }

    #[test]
    fn two_simultaneous_system_calls_share_one_flight() {
        let (flights, env) = flights_and_env();
        let runs = AtomicUsize::new(0);
        let slow = || {
            runs.fetch_add(1, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(300));
            Ok(Value::Int(1))
        };
        thread::scope(|s| {
            let a = s.spawn(|| reconcile_step(&mut None, &flights, env, slow));
            thread::sleep(Duration::from_millis(100));
            let b = s.spawn(|| {
                reconcile_step(&mut None, &flights, env, || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Ok(Value::Int(2))
                })
            });
            assert_eq!((a.join().unwrap(), b.join().unwrap()), (None, None));
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        // another store path is another flight
        let other = reconcile_step(&mut None, &flights, "/other/anvil.db", || {
            runs.fetch_add(1, Ordering::SeqCst);
            Ok(Value::Int(3))
        });
        assert_eq!((other, runs.load(Ordering::SeqCst)), (None, 2));
    }

    #[test]
    fn error_logged_once_until_it_changes() {
        let (flights, env) = flights_and_env();
        let mut last = None;
        let mut step = |r: Outcome| reconcile_step(&mut last, &flights, env, || r);
        let down = || Err(anvil_core::ActionError::tool_error("x", "tool down"));
        let other = || Err(anvil_core::ActionError::tool_error("x", "store busy"));
        let said = |m: &str| Some(m.to_string());
        assert_eq!(step(Ok(Value::Int(1))), None);
        assert_eq!(step(down()), said("tool down"));
        assert_eq!(step(down()), None);
        assert_eq!(step(other()), said("store busy"));
        assert_eq!(step(Ok(Value::Int(1))), None);
        assert_eq!(step(down()), said("tool down"));
    }

    #[test]
    fn start_run_called_once_before_the_first_wake() {
        let events = std::cell::RefCell::new(Vec::new());
        let mut wakes = 0;
        refresh_order(
            || events.borrow_mut().push("recover"),
            || events.borrow_mut().push("reconcile"),
            || {
                events.borrow_mut().push("wake");
                wakes += 1;
                wakes < 3
            },
        );
        assert_eq!(
            events.into_inner(),
            ["recover", "reconcile", "wake", "wake", "wake"]
        );
    }

    #[test]
    fn start_and_first_tick_share_the_flight() {
        let (flights, env) = flights_and_env();
        let runs = AtomicUsize::new(0);
        thread::scope(|s| {
            let start = s.spawn(|| {
                reconcile_step(&mut None, &flights, env, || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(300));
                    Err(anvil_core::ActionError::tool_error("x", "tool down"))
                })
            });
            thread::sleep(Duration::from_millis(100));
            let tick = s.spawn(|| {
                reconcile_step(&mut None, &flights, env, || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Ok(Value::Int(9))
                })
            });
            // the tick got the start run's result: its error, logged by its own `last`
            let said = Some("tool down".to_string());
            assert_eq!(
                (start.join().unwrap(), tick.join().unwrap()),
                (said.clone(), said)
            );
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    /// 2026-12-13T12:00:00Z and the next day.
    const D13: u64 = 1_797_163_200_000;
    const D14: u64 = 1_797_249_600_000;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("anvil-tick-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn copies(d: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".bak"))
            .collect();
        names.sort();
        names
    }

    #[test]
    fn each_new_day_gets_one_copy_while_serving() {
        let d = dir("days");
        let st = store::open(&d.join("anvil.db")).expect("store");
        let mut last = None;
        assert_eq!(backup_step(&st, D13, &mut last), None);
        assert_eq!(backup_step(&st, D13 + 30_000, &mut last), None);
        assert_eq!(copies(&d), ["anvil.db.2026-12-13.bak"]);
        assert_eq!(backup_step(&st, D14, &mut last), None);
        assert_eq!(
            copies(&d),
            ["anvil.db.2026-12-13.bak", "anvil.db.2026-12-14.bak"]
        );
    }

    #[test]
    fn a_failed_backup_is_said_once_and_retried() {
        use std::os::unix::fs::PermissionsExt;
        let d = dir("failing");
        let st = store::open(&d.join("anvil.db")).expect("store");
        let mode = |m| std::fs::set_permissions(&d, std::fs::Permissions::from_mode(m)).unwrap();
        let mut last = None;
        mode(0o555);
        let why = crate::backup::at_start(&st, D13).map_err(|e| e.message().to_string());
        let first = backup_step(&st, D13, &mut last);
        let second = backup_step(&st, D13, &mut last);
        mode(0o755);
        assert_eq!(first, Some(why.expect_err("read-only directory")));
        assert_eq!(second, None);
        assert_eq!(backup_step(&st, D13, &mut last), None);
        assert_eq!(copies(&d), ["anvil.db.2026-12-13.bak"]);
        assert_eq!(last, None, "cleared: the next failure is said again");
    }

    #[test]
    fn a_copy_of_a_store_gets_no_backup() {
        let (home, away) = (dir("home"), dir("away"));
        drop(store::open(&home.join("anvil.db")).expect("store"));
        for name in ["anvil.db", "anvil.db.home"] {
            std::fs::copy(home.join(name), away.join(name)).unwrap();
        }
        let st = store::open_existing(&away.join("anvil.db"))
            .expect("readable")
            .expect("a store");
        assert_eq!(backup_step(&st, D13, &mut None), None);
        assert_eq!(copies(&away), Vec::<String>::new());
        // the same call on the store at its place does copy
        let st = store::open(&home.join("anvil.db")).expect("store");
        assert_eq!(backup_step(&st, D13, &mut None), None);
        assert_eq!(copies(&home), ["anvil.db.2026-12-13.bak"]);
    }

    #[test]
    fn one_wake_up_leaves_the_copy_of_today() {
        let d = dir("wake");
        let path = d.join("anvil.db");
        drop(store::open(&path).expect("store"));
        let day = || {
            let now = anvil_core::Clock::now(&crate::clock::SystemClock);
            crate::backup::day_of(now)
        };
        let before = day();
        wake(&path, &modules::all(), Instant::now(), &mut None);
        let name = |day| format!("anvil.db.{day}.bak");
        let got = copies(&d);
        // the day may turn during the call
        assert!(
            got == [name(before)] || got == [name(day())],
            "today's copy, once: {got:?}"
        );
    }
}
