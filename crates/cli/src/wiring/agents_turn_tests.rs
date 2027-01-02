//! ST-254 T-3, T-5, T-9: the red tests of the `anvil turn` wiring (RG-254-1..3). Red until the
//! coder writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly above
//! `#[test]`. Throwaway processes and folders only. T-5 is option a (pilot note of round 3):
//! the caller of `run_sealed` holds the lane in process through `hold_lane`, no second anvil
//! is spawned.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use anvil_agents::exec::Probe;
use anvil_agents::lease;
use anvil_agents::turn as rules;

use super::*;

fn dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-turn-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// A throwaway `cargo` script in `dir`: prints its arguments on both streams, exits `code`.
fn fake_cargo(dir: &Path, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join("cargo");
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).unwrap();
    p
}

/// A world: a shim folder holding a fake cargo, a `bin` folder holding the real one, and
/// the PATH that names the shim first.
struct World {
    data: PathBuf,
    shim: PathBuf,
    real: PathBuf,
    path: OsString,
}

fn world(tag: &str, body: &str) -> World {
    let data = dir(tag);
    let shim = data.join("shim");
    let bin = data.join("bin");
    std::fs::create_dir_all(&shim).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    fake_cargo(&shim, "exit 0");
    let real = fake_cargo(&bin, body);
    let path = OsString::from(format!("{}:{}", shim.display(), bin.display()));
    World {
        data,
        shim,
        real,
        path,
    }
}

impl World {
    fn turn(&self, lanes: usize) -> Turn<'_> {
        Turn {
            data: &self.data,
            lanes,
            path: &self.path,
            shim_dir: &self.shim,
            marked: false,
            jobs: None,
            processors: 8,
        }
    }
}

/// A `Write` that shares its bytes with the test, for the waiting message of a thread.
struct Shared(Arc<Mutex<Vec<u8>>>);
impl Write for Shared {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// CTDD: RG-254-1
#[test]
fn the_shim_execs_the_absolute_anvil_with_the_store_and_the_arguments() {
    let script = shim_script(
        Path::new("/opt/anvil/bin/anvil"),
        Path::new("/data/anvil.db"),
    );
    // red against the stub: the script is empty
    assert!(script.starts_with("#!/bin/sh"), "{script:?}");
    assert!(script.contains("/opt/anvil/bin/anvil"), "{script:?}");
    assert!(script.contains("exec"), "{script:?}");
    assert!(script.contains("turn"), "{script:?}");
    assert!(script.contains("--store"), "{script:?}");
    assert!(script.contains("/data/anvil.db"), "{script:?}");
    assert!(script.contains("cargo"), "{script:?}");
    assert!(script.contains("\"$@\""), "{script:?}");
}

// CTDD: RG-254-1
#[test]
fn the_real_cargo_is_found_past_the_shim_folder() {
    let w = world("real", "exit 0");
    // red against the stub: no real cargo is found
    assert_eq!(real_cargo(&w.path, &w.shim), Some(w.real.clone()));
    // none when the shim folder is the only entry
    let only = OsString::from(format!("{}", w.shim.display()));
    assert_eq!(real_cargo(&only, &w.shim), None);
}

// CTDD: RG-254-1
#[test]
fn a_heavy_command_takes_the_lowest_free_lane() {
    let w = world("lane", "exit 0");
    // lane 0 is held by another process
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("lane 0 held");
    let mut err = Vec::new();
    let p = prepare(&w.turn(2), &args(&["build"]), &mut err).expect("prepared");
    // red against the stub: no lane is taken, the program is not the real cargo
    let lane = p.lane.expect("a lane is taken");
    assert_eq!(lane.path, rules::lock_path(&w.data, 1));
    assert_eq!(lease::probe(&lane.path), Probe::Held);
    assert_eq!(p.program, w.real);
    assert_eq!(p.args, args(&["build"]));
    drop(held);
}

// CTDD: RG-254-1
#[test]
fn a_held_lane_waits_and_says_so_on_standard_error() {
    let w = world("wait", "exit 0");
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("the only lane held");
    let err = Arc::new(Mutex::new(Vec::new()));
    let (tx, rx) = mpsc::channel();
    let (data, shim, path) = (w.data.clone(), w.shim.clone(), w.path.clone());
    let err2 = err.clone();
    let handle = std::thread::spawn(move || {
        let t = Turn {
            data: &data,
            lanes: 1,
            path: &path,
            shim_dir: &shim,
            marked: false,
            jobs: None,
            processors: 8,
        };
        let mut sink = Shared(err2);
        let r = prepare(&t, &args(&["build"]), &mut sink);
        let _ = tx.send(r.map(|p| p.lane.map(|l| l.path)));
    });
    // the waiting message arrives on standard error while the lane is held
    let t0 = Instant::now();
    loop {
        if !err.lock().unwrap().is_empty() {
            break;
        }
        // red against the stub: nothing is ever written
        assert!(
            t0.elapsed() < Duration::from_secs(5),
            "no waiting message on standard error"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let text = String::from_utf8_lossy(&err.lock().unwrap()).to_string();
    assert!(text.contains("waiting"), "{text:?}");
    // the lane freed, the wait ends on it
    drop(held);
    let lane = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the wait ends")
        .expect("prepared");
    assert_eq!(lane, Some(rules::lock_path(&w.data, 0)));
    handle.join().unwrap();
}

// CTDD: RG-254-1
#[test]
fn the_lane_stays_open_in_the_execed_cargo_and_the_kernel_gives_it_back() {
    let w = world("exec", "sleep 2");
    let p = prepare(&w.turn(1), &args(&["build"]), &mut Vec::new()).expect("prepared");
    // red against the stub: no lane is taken
    let lane_path = p.lane.as_ref().expect("a lane is taken").path.clone();
    // spawn the prepared cargo as a child (the real command execs; the descriptor
    // inheritance is the same mechanism)
    let mut child = Command::new(&p.program)
        .args(&p.args)
        .envs(p.env.iter().cloned())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the cargo runs");
    // the parent lets go of its own handle: only the child holds the lane now
    drop(p);
    assert_eq!(
        lease::probe(&lane_path),
        Probe::Held,
        "the execed cargo holds the lane"
    );
    child.wait().expect("waited");
    // the kernel gives the turn back when the command ends
    let t0 = Instant::now();
    while lease::probe(&lane_path) == Probe::Held {
        assert!(t0.elapsed() < Duration::from_secs(5), "the lane stays held");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// CTDD: RG-254-1
#[test]
fn the_execed_cargo_keeps_its_arguments_output_and_exit_code() {
    let w = world("keep", "echo \"out: $@\"\necho \"err: $@\" >&2\nexit 3");
    let p = prepare(&w.turn(1), &args(&["build", "--release"]), &mut Vec::new()).expect("prepared");
    // red against the stub: the program is not the real cargo
    assert_eq!(p.program, w.real);
    let out = Command::new(&p.program)
        .args(&p.args)
        .envs(p.env.iter().cloned())
        .stdin(Stdio::null())
        .output()
        .expect("the cargo runs");
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "out: build --release\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "err: build --release\n"
    );
}

// CTDD: RG-254-1
#[test]
fn a_nested_cargo_under_the_marker_takes_no_turn() {
    let w = world("nested", "exit 0");
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("the only lane held");
    // the marker is in the environment: no turn, no wait, even with the only lane held
    let mut t = w.turn(1);
    t.marked = true;
    let t0 = Instant::now();
    let p = prepare(&t, &args(&["test"]), &mut Vec::new()).expect("prepared");
    // red against the stub: the program is not the real cargo
    assert_eq!(p.program, w.real);
    assert!(p.lane.is_none(), "no lane is taken under the marker");
    assert!(
        t0.elapsed() < Duration::from_secs(2),
        "no wait under the marker"
    );
    // the holder sets the marker on the execed cargo
    drop(held);
    let p = prepare(&w.turn(1), &args(&["test"]), &mut Vec::new()).expect("prepared");
    assert!(p.lane.is_some(), "a free lane is taken");
    assert!(
        p.env.iter().any(|(k, v)| k == rules::MARKER && v == "1"),
        "the holder sets the marker: {:?}",
        p.env
    );
}

// CTDD: RG-254-2
#[test]
fn a_fast_command_execs_the_real_cargo_with_no_lane() {
    let w = world("fast", "exit 0");
    // the only lane is held: a command that took a turn would wait
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("the only lane held");
    for fast in [
        vec!["fmt"],
        vec!["fmt", "--check"],
        vec!["metadata"],
        vec!["--version"],
        vec!["tree"],
    ] {
        let t0 = Instant::now();
        let p = prepare(&w.turn(1), &args(&fast), &mut Vec::new()).expect("prepared");
        // red against the stub: the program is not the real cargo
        assert_eq!(p.program, w.real, "{fast:?}");
        assert!(p.lane.is_none(), "{fast:?}");
        assert!(t0.elapsed() < Duration::from_secs(2), "{fast:?} waits");
    }
    drop(held);
    // da A7: flags before the subcommand are not fast
    assert!(!rules::is_fast(&args(&["--quiet", "fmt"])));
    assert!(!rules::is_fast(&args(&["build"])));
}

// CTDD: RG-254-3
#[test]
fn cargo_build_jobs_is_set_at_exec_time_unless_present() {
    let w = world("jobs", "exit 0");
    // absent: set from the processor count and the lanes (da A6)
    let mut t = w.turn(2);
    t.processors = 8;
    let p = prepare(&t, &args(&["build"]), &mut Vec::new()).expect("prepared");
    // red against the stub: the environment is empty
    assert_eq!(
        p.env
            .iter()
            .find(|(k, _)| k == "CARGO_BUILD_JOBS")
            .map(|(_, v)| v.as_str()),
        Some("4")
    );
    // present: left to the ambient environment, not overwritten
    let mut t = w.turn(2);
    t.jobs = Some(2);
    let p = prepare(&t, &args(&["build"]), &mut Vec::new()).expect("prepared");
    assert!(
        !p.env.iter().any(|(k, _)| k == "CARGO_BUILD_JOBS"),
        "a present CARGO_BUILD_JOBS is kept: {:?}",
        p.env
    );
}

// CTDD: RG-254-3
#[test]
fn the_sealed_run_holds_the_lane_in_process_for_its_whole_duration() {
    let w = world("sealed", "exit 0");
    // another command holds the only lane: the caller waits and says so on standard error
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("the only lane held");
    let err = Arc::new(Mutex::new(Vec::new()));
    let (tx, rx) = mpsc::channel();
    let (data, err2) = (w.data.clone(), err.clone());
    let handle = std::thread::spawn(move || {
        let mut sink = Shared(err2);
        let r = hold_lane(&data, 1, &mut sink);
        let _ = tx.send(r);
    });
    // the waiting message arrives while the lane is held
    let t0 = Instant::now();
    loop {
        if !err.lock().unwrap().is_empty() {
            break;
        }
        // red against the stub: hold_lane refuses at once, nothing is ever written
        assert!(
            t0.elapsed() < Duration::from_secs(5),
            "no waiting message on standard error"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let text = String::from_utf8_lossy(&err.lock().unwrap()).to_string();
    assert!(text.contains("waiting"), "{text:?}");
    // the lane freed, the caller takes it for the whole run
    drop(held);
    let lane = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the wait ends")
        .expect("a lane is taken");
    assert_eq!(lane.path, rules::lock_path(&w.data, 0));
    // the run in progress: an outside probe sees the lane held
    assert_eq!(
        lease::probe(&lane.path),
        Probe::Held,
        "the lane is held during the run"
    );
    // the run ends, the caller drops the guard: the kernel gives the turn back
    drop(lane);
    let t1 = Instant::now();
    while lease::probe(&rules::lock_path(&w.data, 0)) == Probe::Held {
        assert!(t1.elapsed() < Duration::from_secs(5), "the lane stays held");
        std::thread::sleep(Duration::from_millis(20));
    }
    handle.join().unwrap();
}

/// The shim runs from folders whose names hold spaces and a quote (the data folder of macOS
/// is under `Application Support`).
#[test]
fn the_shim_runs_from_folders_with_spaces() {
    use std::os::unix::fs::PermissionsExt;
    let d = dir("shim-space").join("it's a folder");
    std::fs::create_dir_all(&d).unwrap();
    let exec = std::fs::Permissions::from_mode(0o700);
    let anvil = d.join("anvil");
    std::fs::write(&anvil, "#!/bin/sh\nprintf '%s|' \"$@\"\n").unwrap();
    std::fs::set_permissions(&anvil, exec.clone()).unwrap();
    let shim = d.join("cargo");
    let store = d.join("anvil.db");
    std::fs::write(&shim, shim_script(&anvil, &store)).unwrap();
    std::fs::set_permissions(&shim, exec).unwrap();
    let out = Command::new(&shim).args(["build", "-p", "a b"]).output();
    let out = String::from_utf8(out.unwrap().stdout).unwrap();
    let want = format!("turn|--store|{}|cargo|build|-p|a b|", store.display());
    assert_eq!(out, want);
}

/// The wait is said once, not at each tick.
#[test]
fn the_wait_is_said_once() {
    let w = world("once", "exit 0");
    let held = lease::take(&rules::lock_path(&w.data, 0)).expect("the only lane is held");
    let said = Arc::new(Mutex::new(Vec::new()));
    let (data, out) = (w.data.clone(), Shared(said.clone()));
    let waiter = std::thread::spawn(move || {
        let mut out = out;
        hold_lane(&data, 1, &mut out).map(|_| ())
    });
    std::thread::sleep(Duration::from_millis(400));
    drop(held);
    waiter.join().unwrap().expect("the lane is taken");
    let text = String::from_utf8(said.lock().unwrap().clone()).unwrap();
    assert_eq!(text, rules::WAITING);
}
