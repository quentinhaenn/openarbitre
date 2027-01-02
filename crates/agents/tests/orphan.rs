//! ST-254 T-6, T-9: the red tests of the pure orphan rules and the per-pid stop (RG-254-4/5).
//! Red until the coder writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly
//! above `#[test]`. Throwaway processes and folders only.

use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use anvil_agents::exec::STOP_GRACE_SECS;
use anvil_agents::orphan::*;

fn dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-orphan-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn live(pgid: i64, command: &str, cwd: Option<PathBuf>) -> Live {
    Live {
        pgid,
        command: command.into(),
        cwd,
    }
}

fn record(pgid: Option<i64>, copy: PathBuf) -> Record {
    Record {
        pgid,
        copy,
        ended: true,
        lease_free: true,
    }
}

/// Whether `pid` is a live process: `ps` prints nothing for a gone one and `Z` for a zombie,
/// which is dead for the sweep.
fn alive(pid: i64) -> bool {
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let stat = String::from_utf8_lossy(&out.stdout);
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

/// Kills the throwaway process group whatever the test did, so nothing is left running.
struct Reaper(i64);
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", self.0)])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output();
    }
}

/// A throwaway sleeper in its own process group. A Vibe session hands SIGTERM down ignored
/// and a plain `sleep` inherits the disposition, so the TERM test would never see it die:
/// perl resets the handler to the default first (pilot note, round 3).
fn sleeper(tag: &str) -> (std::process::Child, i64, Reaper) {
    let child = Command::new("perl")
        .args(["-e", "$SIG{TERM}=\"DEFAULT\"; sleep 60"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap_or_else(|e| panic!("{tag}: {e}"));
    let pid = i64::from(child.id());
    (child, pid, Reaper(pid))
}

// CTDD: RG-254-4
#[test]
fn both_conditions_make_an_orphan() {
    let copy = std::fs::canonicalize(dir("both")).unwrap();
    // the working folder inside the copy
    let l = live(42, "sleep 30", Some(copy.join("sub")));
    // red against the stub: nothing is ever an orphan
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::Orphan
    );
    assert!(in_copy("sleep 30", Some(&copy.join("sub")), &copy));
    // the command line alone carries the copy
    let cmd = format!("cargo test --manifest-path {}/Cargo.toml", copy.display());
    let l = live(42, &cmd, None);
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::Orphan
    );
    assert!(in_copy(&cmd, None, &copy));
    // the copy itself, not only below it
    let l = live(42, "sleep 30", Some(copy.clone()));
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::Orphan
    );
}

// CTDD: RG-254-5
#[test]
fn one_condition_only_is_reported_and_never_signalled() {
    let copy = std::fs::canonicalize(dir("one")).unwrap();
    let outside = std::fs::canonicalize(dir("outside")).unwrap();
    // the group matches, the copy does not
    let l = live(42, "sleep 30", Some(outside.clone()));
    // red against the stub: nothing is ever report-only
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::ReportOnly
    );
    assert!(!in_copy("sleep 30", Some(&outside), &copy));
    // the copy matches, the group does not
    let l = live(43, "sleep 30", Some(copy.clone()));
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::ReportOnly
    );
    // neither condition
    let l = live(43, "sleep 30", Some(outside));
    assert_eq!(
        classify(&l, &record(Some(42), copy.clone())),
        Verdict::NotMine
    );
    // no recorded group (da A2: the Claude Code adapter records none)
    let l = live(42, "sleep 30", Some(copy.clone()));
    assert_eq!(classify(&l, &record(None, copy.clone())), Verdict::NotMine);
    // the session has not ended, or its lease is still held: never touched
    let mut rec = record(Some(42), copy.clone());
    rec.ended = false;
    let l = live(42, "sleep 30", Some(copy.clone()));
    assert_eq!(classify(&l, &rec), Verdict::NotMine);
    let mut rec = record(Some(42), copy.clone());
    rec.lease_free = false;
    assert_eq!(classify(&l, &rec), Verdict::NotMine);
}

// CTDD: RG-254-4
#[test]
fn a_cooperative_orphan_dies_on_the_term_within_the_grace() {
    let (mut child, pid, _reaper) = sleeper("term");
    assert!(alive(pid));
    let t0 = Instant::now();
    // red against the stub: nothing is signalled
    assert_eq!(stop_pid(pid, &|| alive(pid)), PidStop::Stopped);
    assert!(
        t0.elapsed() < Duration::from_secs(STOP_GRACE_SECS),
        "a cooperative process dies on the TERM, not after the grace"
    );
    assert!(!alive(pid));
    let _ = child.wait();
}

// CTDD: RG-254-4
#[test]
fn a_stubborn_orphan_is_killed_after_the_grace() {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg("trap '' TERM; while :; do sleep 1; done")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("sh runs");
    let pid = i64::from(child.id());
    let _reaper = Reaper(pid);
    assert!(alive(pid));
    let t0 = Instant::now();
    // red against the stub: nothing is signalled
    assert_eq!(stop_pid(pid, &|| alive(pid)), PidStop::Stopped);
    assert!(
        t0.elapsed() >= Duration::from_secs(STOP_GRACE_SECS),
        "the grace of {STOP_GRACE_SECS}s is kept"
    );
    assert!(!alive(pid));
    let _ = child.wait();
}

// CTDD: RG-254-5
#[test]
fn a_process_that_no_longer_matches_is_never_signalled() {
    let (mut child, pid, _reaper) = sleeper("unverified");
    assert!(alive(pid));
    // da A1: `still` re-verifies before each signal; a false answer sends nothing
    // red against the stub: the answer is not Unverified
    assert_eq!(stop_pid(pid, &|| false), PidStop::Unverified);
    assert!(alive(pid), "never signalled");
    let _ = child.kill();
    let _ = child.wait();
}
