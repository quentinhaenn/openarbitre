//! ST-202 T-2: `FaultyLauncher` over a `SimLauncher`, one test per fault, literal expectations.
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use anvil_agents::launcher::{LaunchError, LaunchSpec, Launcher, ReadError, Resumed, SimLauncher};

#[path = "common/mvp_fault_launcher.rs"]
mod faulty;
use faulty::{Calls, Fault, FaultyLauncher, ReadKind, SimCrash};

const T: Duration = Duration::from_secs(1);

fn spec(name: &str) -> LaunchSpec {
    LaunchSpec {
        name: name.into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    }
}

fn names(l: &impl Launcher) -> Vec<String> {
    l.read(T).unwrap().into_iter().map(|o| o.name).collect()
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_launcher_with_no_fault_behaves_like_the_wrapped_one() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone());
    assert_eq!(f.launch(&spec("a")), Ok("sim-1".to_string()));
    let seen = f.read(T).unwrap();
    assert_eq!(
        (seen[0].name.as_str(), seen[0].tool_ref.as_str()),
        ("a", "sim-1")
    );
    assert_eq!(
        f.resume("sim-1", None, Default::default()),
        Ok(Resumed {
            tool_ref: "sim-2".into(),
            copy: true
        })
    );
    assert_eq!(f.stop("sim-1"), Ok(()));
    assert_eq!(f.capabilities(), sim.capabilities());
    assert_eq!(sim.launched().len(), 1);
    assert_eq!(sim.stopped(), strs(&["sim-1"]));
    assert_eq!(
        f.calls(),
        Calls {
            launch: 1,
            read: 1,
            resume: 1,
            stop: 1
        }
    );
    assert!(!f.crashed());
}

#[test]
fn a_launch_error_with_the_session_started_hides_it_then_lists_it_s4_v10() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::LaunchErrStarted {
        times: 1,
        listed_after_reads: 2,
    });
    assert_eq!(
        f.launch(&spec("a")),
        Err(LaunchError::Unconfirmed("sim: no reference".into()))
    );
    assert_eq!(sim.launched().len(), 1, "the session exists");
    assert_eq!(names(&f), Vec::<String>::new(), "read 1");
    assert_eq!(names(&f), Vec::<String>::new(), "read 2");
    assert_eq!(names(&f), strs(&["a"]), "read 3");
    assert_eq!(f.launch(&spec("b")), Ok("sim-2".to_string()), "fault spent");
    assert_eq!(names(&f), strs(&["a", "b"]));
}

#[test]
fn a_launch_error_with_the_session_started_lists_it_at_once_when_zero_reads() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim).with(Fault::LaunchErrStarted {
        times: 1,
        listed_after_reads: 0,
    });
    assert_eq!(
        f.launch(&spec("a")),
        Err(LaunchError::Unconfirmed("sim: no reference".into()))
    );
    assert_eq!(names(&f), strs(&["a"]));
}

#[test]
fn a_launch_that_answers_but_is_listed_late_returns_the_reference() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::LaunchOkListedLate { reads: 1 });
    assert_eq!(f.launch(&spec("a")), Ok("sim-1".to_string()));
    assert_eq!(names(&f), Vec::<String>::new(), "read 1");
    assert_eq!(names(&f), strs(&["a"]), "read 2");
}

#[test]
fn a_launch_refused_calls_nothing_and_fires_exactly_its_times() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::LaunchErrNothing { times: 5 });
    for call in 1..=5 {
        assert_eq!(
            f.launch(&spec("a")),
            Err(LaunchError::Refused("sim: exits 1".into())),
            "call {call}"
        );
    }
    assert_eq!(sim.launched().len(), 0);
    assert_eq!(
        f.launch(&spec("a")),
        Ok("sim-1".to_string()),
        "the 6th call succeeds"
    );
    assert_eq!(f.calls().launch, 6);
    assert_eq!(sim.launched().len(), 1);
}

#[test]
fn a_crash_before_launch_panics_with_the_marker_and_leaves_the_state_readable() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::CrashBeforeLaunch);
    assert!(!f.crashed());
    let caught = catch_unwind(AssertUnwindSafe(|| f.launch(&spec("a"))));
    let payload = caught.expect_err("the launch panics");
    assert_eq!(payload.downcast_ref::<SimCrash>(), Some(&SimCrash));
    assert!(f.crashed());
    assert_eq!(sim.launched().len(), 0, "inner never called");
    assert_eq!(
        f.calls().launch,
        1,
        "the crashing call is counted, no poisoned lock"
    );
    assert_eq!(f.launch(&spec("a")), Ok("sim-1".to_string()), "single shot");
    assert!(f.crashed(), "stays set");
}

#[test]
fn a_crash_after_launch_starts_the_session_then_panics_with_the_marker() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::CrashAfterLaunch);
    assert!(!f.crashed());
    let caught = catch_unwind(AssertUnwindSafe(|| f.launch(&spec("a"))));
    let payload = caught.expect_err("the launch panics");
    assert_eq!(payload.downcast_ref::<SimCrash>(), Some(&SimCrash));
    assert!(f.crashed());
    assert_eq!(sim.launched().len(), 1, "the inner launch ran first");
    assert_eq!(names(&f), strs(&["a"]), "the session is listed at once");
    assert_eq!(f.calls().launch, 1);
    assert_eq!(f.launch(&spec("b")), Ok("sim-2".to_string()), "single shot");
}

#[test]
fn a_read_timeout_fires_its_reads_then_the_tool_answers() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::ReadUnavailable {
        reads: 2,
        kind: ReadKind::Timeout,
    });
    f.launch(&spec("a")).unwrap();
    assert_eq!(f.read(T), Err(ReadError::Timeout));
    assert_eq!(f.read(T), Err(ReadError::Timeout));
    assert_eq!(sim.reads(), 0, "the tool was not reached");
    assert_eq!(names(&f), strs(&["a"]));
    assert_eq!(f.calls().read, 3);
}

#[test]
fn a_read_failure_is_not_a_timeout() {
    let f = FaultyLauncher::new(SimLauncher::new()).with(Fault::ReadUnavailable {
        reads: 1,
        kind: ReadKind::Failed,
    });
    assert_eq!(f.read(T), Err(ReadError::Failed("sim: read failed".into())));
    assert_eq!(f.read(T).unwrap().len(), 0);
}

#[test]
fn a_resume_refused_fires_once_without_reaching_the_tool() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::ResumeErr { times: 1 });
    f.launch(&spec("a")).unwrap();
    assert_eq!(
        f.resume("sim-1", Some("go"), Default::default()),
        Err(LaunchError::Refused("sim: resume refused".into()))
    );
    assert_eq!(sim.resumed(), Vec::<(String, Option<String>)>::new());
    assert_eq!(
        f.resume("sim-1", Some("go"), Default::default()),
        Ok(Resumed {
            tool_ref: "sim-2".into(),
            copy: true
        })
    );
}

#[test]
fn a_stop_error_fires_once_without_reaching_the_tool() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone()).with(Fault::StopErr { times: 1 });
    f.launch(&spec("a")).unwrap();
    assert_eq!(f.stop("sim-1"), Err("sim: stop failed".to_string()));
    assert_eq!(sim.stopped(), Vec::<String>::new());
    assert_eq!(f.stop("sim-1"), Ok(()));
    assert_eq!(sim.stopped(), strs(&["sim-1"]));
}

#[test]
fn faults_queue_per_call_kind_one_fault_per_call() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone())
        .with(Fault::LaunchErrNothing { times: 1 })
        .with(Fault::LaunchErrStarted {
            times: 1,
            listed_after_reads: 1,
        })
        .with(Fault::ReadUnavailable {
            reads: 1,
            kind: ReadKind::Timeout,
        });
    assert_eq!(f.read(T), Err(ReadError::Timeout), "read queue is its own");
    assert_eq!(
        f.launch(&spec("a")),
        Err(LaunchError::Refused("sim: exits 1".into())),
        "first fault, first call"
    );
    assert_eq!(sim.launched().len(), 0);
    assert_eq!(
        f.launch(&spec("b")),
        Err(LaunchError::Unconfirmed("sim: no reference".into())),
        "second fault, second call"
    );
    assert_eq!(sim.launched().len(), 1);
    assert_eq!(f.launch(&spec("c")), Ok("sim-2".to_string()), "queue empty");
    assert_eq!(
        names(&f),
        strs(&["c"]),
        "b hidden for 1 read after its launch"
    );
    assert_eq!(names(&f), strs(&["b", "c"]), "then listed");
}

#[test]
fn late_listing_counts_reads_from_the_launch_not_from_the_start() {
    let f = FaultyLauncher::new(SimLauncher::new()).with(Fault::LaunchOkListedLate { reads: 2 });
    assert_eq!(names(&f), Vec::<String>::new(), "read 1, before the launch");
    assert_eq!(names(&f), Vec::<String>::new(), "read 2, before the launch");
    assert_eq!(f.launch(&spec("a")), Ok("sim-1".to_string()));
    assert_eq!(
        names(&f),
        Vec::<String>::new(),
        "read 3: 1st after the launch"
    );
    assert_eq!(
        names(&f),
        Vec::<String>::new(),
        "read 4: 2nd after the launch"
    );
    assert_eq!(names(&f), strs(&["a"]), "read 5");
}

#[test]
fn a_clone_boxed_as_the_launcher_shares_state_with_the_one_the_test_keeps() {
    let sim = SimLauncher::new();
    let f = FaultyLauncher::new(sim.clone())
        .with(Fault::LaunchErrNothing { times: 1 })
        .with(Fault::CrashBeforeLaunch);
    let keep = f.clone();
    let boxed: Box<dyn Launcher> = Box::new(f);
    assert_eq!(
        boxed.launch(&spec("a")),
        Err(LaunchError::Refused("sim: exits 1".into()))
    );
    let caught = catch_unwind(AssertUnwindSafe(|| boxed.launch(&spec("a"))));
    assert!(caught.is_err());
    assert_eq!(keep.calls().launch, 2);
    assert!(keep.crashed());
    assert_eq!(boxed.launch(&spec("a")), Ok("sim-1".to_string()));
    assert_eq!(keep.calls().launch, 3);
}
