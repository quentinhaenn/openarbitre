//! ST-37 T-2: the lease and the process group, with real `sh` (PROP-ST37-1, 2, 7; INV-ST37-2, 6).
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use anvil_agents::exec::Probe;
use anvil_agents::lease::*;

fn dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-lease-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Kills the group of a test command whatever the test did (R-5).
struct Reaper(i64);
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", self.0)])
            .output();
    }
}

fn launch(path: &Path, cwd: &Path, command: &str) -> (anvil_agents::lease::Running, Reaper) {
    start(path, cwd, Run::Shell(command))
}

fn start(path: &Path, cwd: &Path, run: Run) -> (anvil_agents::lease::Running, Reaper) {
    // A parallel test's fork can hold the previous run's lock fd for an instant (#149).
    let mut taken = None;
    until("lease free to take", || match take(path) {
        Err(TakeError::Busy) => false,
        t => {
            taken = Some(t);
            true
        }
    });
    let taken = taken.unwrap().expect("take");
    let l = Launch {
        run,
        cwd,
        started: 42,
    };
    let r = taken.launch(&l).expect("launch");
    let reaper = Reaper(r.pgid);
    (r, reaper)
}

/// The lease is free within 10 s: a parallel test's fork can hold the lock fd for an instant (#149).
fn free(p: &Path, what: &str) {
    until(what, || probe(p) == Probe::Free);
}

fn until(what: &str, mut ok: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !ok() {
        assert!(t0.elapsed() < Duration::from_secs(10), "timed out: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

const LONG: Duration = Duration::from_secs(60);

#[test]
fn probe_of_a_missing_file_is_free_and_creates_nothing() {
    let d = dir("missing");
    let p = d.join("exec").join("g-1.log");
    assert_eq!(probe(&p), Probe::Free);
    assert!(!p.exists() && !d.join("exec").exists());
}

#[test]
fn r1_the_lease_survives_the_envelope_and_frees_with_the_last_holder() {
    let d = dir("r1");
    let p = log_path(&d, "g-1").unwrap();
    // the shell exits at once, its background child keeps the file open
    let (run, _reap) = launch(&p, &d, "sleep 30 & exit 0");
    until("shell reaped", || probe(&p) == Probe::Held);
    let pgid = run.pgid;
    drop(run); // the envelope is gone: nothing but the grandchild holds the lease
    assert_eq!(probe(&p), Probe::Held);
    assert!(matches!(take(&p), Err(TakeError::Busy)));
    assert_eq!(stop_group(pgid, &p), Stop::Gone);
    free(&p, "the last holder is gone");
    assert!(take(&p).is_ok());
}

#[test]
fn output_header_cwd_stdin_and_file_mode() {
    let d = dir("out");
    let p = log_path(&d, "g-2").unwrap();
    let (run, _reap) = launch(&p, &d, "echo out; echo err >&2; pwd; cat; echo \"pid $$\"");
    let e = run.wait(LONG);
    assert_eq!((e.code, e.timed_out), (Some(0), false));
    let text = std::fs::read_to_string(&p).unwrap();
    let canon = std::fs::canonicalize(&d).unwrap();
    let want = format!("--- run 42 ---\nout\nerr\n{}\npid ", canon.display());
    assert!(text.starts_with(&want), "{text:?}");
    // stdin is /dev/null: `cat` returned at once; the file is private
    assert_eq!(
        std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

// CTDD: ST-208 N-a: no shell reads the arguments of a program Anvil chose
#[test]
fn a_fixed_program_gets_its_arguments_as_they_are_and_its_own_environment() {
    let d = dir("fixed");
    let p = log_path(&d, "g-8").unwrap();
    let show = r#"printf '[%s]' "$@"; echo " token=$GH_TOKEN home=${HOME-unset}""#;
    let args = ["-c", show, "x", "a b", "$(id); echo no", ""].map(String::from);
    let fixed = |program| Run::Fixed {
        program,
        args: &args,
        env: &[("GH_TOKEN", Some("tok-1")), ("HOME", None)],
    };
    let (run, _r) = start(&p, &d, fixed("sh"));
    assert_eq!(run.wait(LONG).code, Some(0));
    let text = std::fs::read_to_string(&p).unwrap();
    let want = "--- run 42 ---\n[a b][$(id); echo no][] token=tok-1 home=unset\n";
    assert_eq!(text, want);
}

#[test]
fn a_second_run_appends_with_its_own_header() {
    let d = dir("append");
    let p = log_path(&d, "g-3").unwrap();
    for n in ["one", "two"] {
        let (run, _r) = launch(&p, &d, &format!("echo {n}"));
        assert_eq!(run.wait(LONG).code, Some(0));
    }
    let text = std::fs::read_to_string(&p).unwrap();
    assert_eq!(text, "--- run 42 ---\none\n--- run 42 ---\ntwo\n");
}

#[test]
fn exit_code_and_signal_death() {
    let d = dir("code");
    let p = log_path(&d, "g-4").unwrap();
    let (run, _r) = launch(&p, &d, "exit 3");
    assert_eq!(run.wait(LONG).code, Some(3));
    let (run, _r) = launch(&p, &d, "kill -9 $$");
    assert_eq!(run.wait(LONG).code, None);
}

#[test]
fn prompts_are_switched_off() {
    let d = dir("env");
    let p = log_path(&d, "g-5").unwrap();
    let (run, _r) = launch(&p, &d, "env");
    run.wait(LONG);
    let text = std::fs::read_to_string(&p).unwrap();
    for v in [
        "GIT_TERMINAL_PROMPT=0",
        "GH_PROMPT_DISABLED=1",
        "TF_INPUT=0",
    ] {
        assert!(text.lines().any(|l| l == v), "{v} in {text}");
    }
}

#[test]
fn eight_parallel_takes_give_one() {
    let d = dir("race");
    let p = log_path(&d, "g-6").unwrap();
    let barrier = std::sync::Barrier::new(8);
    let wins: usize = std::thread::scope(|s| {
        let hs: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(|| {
                    barrier.wait();
                    take(&p).map(|t| {
                        std::thread::sleep(Duration::from_millis(300));
                        drop(t);
                    })
                })
            })
            .collect();
        hs.into_iter()
            .map(|h| usize::from(h.join().unwrap().is_ok()))
            .sum()
    });
    assert_eq!(wins, 1);
}

#[test]
fn timeout_stops_the_whole_group_with_its_grandchild() {
    let d = dir("timeout");
    let p = log_path(&d, "g-7").unwrap();
    let (run, _r) = launch(&p, &d, "sleep 300 & sleep 300");
    let t0 = Instant::now();
    let e = run.wait(Duration::from_secs(1));
    assert!(e.timed_out);
    assert!(t0.elapsed() < Duration::from_secs(8));
    assert_eq!(probe(&p), Probe::Held, "the guard holds it again");
    assert!(e.guard.is_some());
    drop(e);
    free(&p, "no process of the group is left");
}

#[test]
fn a_command_ignoring_sigterm_is_killed_after_the_grace() {
    let d = dir("term");
    let p = log_path(&d, "g-8").unwrap();
    let (run, _r) = launch(&p, &d, "trap '' TERM; while :; do sleep 1; done");
    let t0 = Instant::now();
    let e = run.wait(Duration::from_secs(1));
    let took = t0.elapsed();
    assert!(e.timed_out && took >= Duration::from_secs(5), "{took:?}");
    drop(e);
    free(&p, "the stubborn group is gone");
}

#[test]
fn a_free_lease_signals_nothing() {
    let d = dir("free");
    let p = log_path(&d, "g-9").unwrap();
    // an unrelated process group, alive, whose id we pass while the lease file is free
    let (other, _reap) = launch(&d.join("exec").join("other.log"), &d, "sleep 30");
    assert_eq!(probe(&p), Probe::Free);
    assert_eq!(stop_group(other.pgid, &p), Stop::NotHeld);
    assert_eq!(
        probe(&d.join("exec").join("other.log")),
        Probe::Held,
        "still alive"
    );
}

#[test]
fn hostile_ids_have_no_path() {
    let d = dir("ids");
    assert!(log_path(&d, "g-0123456789abcdef").is_some());
    for bad in ["", ".", "..", "../x", "a/b", "a b", "g\0"] {
        assert_eq!(log_path(&d, bad), None, "{bad:?}");
    }
}

#[test]
fn an_unopenable_log_is_unavailable_not_busy() {
    let d = dir("ro");
    let sub = d.join("exec");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o500)).unwrap();
    let r = take(&sub.join("g-11.log"));
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o700)).unwrap();
    let root = std::process::Command::new("id")
        .arg("-u")
        .output()
        .unwrap()
        .stdout
        == b"0\n";
    match r {
        Err(TakeError::Unavailable(_)) => {}
        Ok(_) if root => {} // root ignores directory modes
        other => panic!("{other:?}"),
    }
}

#[test]
fn session_lease_path_sits_beside_the_session_directory() {
    let d = Path::new("/data");
    assert_eq!(
        session_lease_path(d, "s-1a2b"),
        Some(PathBuf::from("/data/sessions/s-1a2b.lease"))
    );
}

#[test]
fn session_lease_path_refuses_an_id_that_is_a_path() {
    let d = Path::new("/data");
    for bad in ["", ".", "..", "../x", "a/b", "a b"] {
        assert_eq!(session_lease_path(d, bad), None, "{bad:?}");
    }
}
