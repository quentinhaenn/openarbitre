//! The lease and the command's process group (ST-37 RG-ST37-2.1, 3.1, 3.5, 1.3): the one I/O
//! file of the crate, std only. The lease is an advisory lock on the gesture's output file,
//! shared with the command and its descendants by inheritance; the kernel frees it when the
//! last holder exits. Why and ceilings: `docs/decisions/ST-37-executor.md`.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::exec::{PROMPT_OFF, Probe, STOP_GRACE_SECS, id_is_file_name};

const TICK: Duration = Duration::from_millis(50);
/// After a stop was sent, how long the envelope still waits for the lease to free.
const GIVE_UP: Duration = Duration::from_secs(STOP_GRACE_SECS + 10);

/// `<data>/exec/<id>.log`; `None` unless `id` is a plain file name (INV-ST37-6).
pub fn log_path(data_dir: &Path, id: &str) -> Option<PathBuf> {
    id_is_file_name(id).then(|| data_dir.join("exec").join(format!("{id}.log")))
}

/// `<data>/sessions/<id>.lease`; `None` unless `id` is a plain file name (RG-216-13).
pub fn session_lease_path(data_dir: &Path, id: &str) -> Option<PathBuf> {
    id_is_file_name(id).then(|| data_dir.join("sessions").join(format!("{id}.lease")))
}

#[derive(Debug)]
pub enum TakeError {
    /// Another process of this gesture holds the lease.
    Busy,
    /// The file cannot be opened or locked (permissions, full disk).
    Unavailable(String),
}

/// The lease taken, nothing launched yet. Dropping it releases the lock (RAII).
#[derive(Debug)]
pub struct Taken {
    file: File,
    path: PathBuf,
}

pub fn take(path: &Path) -> Result<Taken, TakeError> {
    let un = |e: std::io::Error| TakeError::Unavailable(format!("{}: {e}", path.display()));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(un)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
        .map_err(un)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
        .map_err(un)?;
    match file.try_lock() {
        Ok(()) => Ok(Taken {
            file,
            path: path.into(),
        }),
        Err(TryLockError::WouldBlock) => Err(TakeError::Busy),
        Err(TryLockError::Error(e)) => Err(un(e)),
    }
}

/// What a run starts.
#[derive(Debug, Clone, Copy)]
pub enum Run<'a> {
    /// The authorized command, byte for byte (INV-ST37-2), given to `sh -c`.
    Shell(&'a str),
    /// A program Anvil chose, with its own arguments and no shell (ST-208 N-a). `env` replaces
    /// or, with `None`, removes a variable.
    Fixed {
        program: &'a str,
        args: &'a [String],
        env: &'a [(&'a str, Option<&'a str>)],
    },
}

pub struct Launch<'a> {
    pub run: Run<'a>,
    pub cwd: &'a Path,
    /// For the header line of the run.
    pub started: i64,
}

impl Taken {
    /// Starts `l.run` in a new process group with stdin closed and output in the
    /// lease file; the environment is this process's minus `ANVIL_*`. The lock then lives
    /// in the command only: this process holds nothing, so the lease is the group's.
    pub fn launch(self, l: &Launch) -> std::io::Result<Running> {
        writeln!(&self.file, "--- run {} ---", l.started)?;
        let mut cmd = match l.run {
            Run::Shell(command) => {
                let mut cmd = Command::new("sh");
                cmd.arg("-c").arg(command);
                cmd
            }
            Run::Fixed { program, args, .. } => {
                let mut cmd = Command::new(program);
                cmd.args(args);
                cmd
            }
        };
        cmd.current_dir(l.cwd);
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("ANVIL_") {
                cmd.env_remove(k);
            }
        }
        cmd.envs(PROMPT_OFF);
        if let Run::Fixed { env, .. } = l.run {
            for (k, v) in env {
                match v {
                    Some(v) => cmd.env(k, v),
                    None => cmd.env_remove(k),
                };
            }
        }
        cmd.stdin(Stdio::null())
            .stdout(self.file.try_clone()?)
            .stderr(self.file.try_clone()?)
            .process_group(0);
        let child = cmd.spawn()?;
        Ok(Running {
            pgid: i64::from(child.id()),
            child,
            path: self.path,
        })
    }
}

/// A launched command.
#[derive(Debug)]
pub struct Running {
    child: Child,
    path: PathBuf,
    pub pgid: i64,
}

/// How the wait ended. `guard` holds the lease again until it is dropped, so no other take
/// can start before the outcome is written (`None` if it could not be re-taken).
#[derive(Debug)]
pub struct Ended {
    /// `None` when the shell died by a signal.
    pub code: Option<i32>,
    pub timed_out: bool,
    pub guard: Option<Taken>,
}

impl Running {
    /// Waits for the shell and for every holder of the lease; at `limit` stops the group.
    // ponytail: 50 ms polling in a short-lived process; a `waitpid` wait if CPU use shows.
    pub fn wait(mut self, limit: Duration) -> Ended {
        let t0 = Instant::now();
        let (mut code, mut exited, mut timed_out) = (None, false, false);
        let mut stopped_at = None;
        loop {
            if !exited && let Ok(Some(st)) = self.child.try_wait() {
                (code, exited) = (st.code(), true);
            }
            if exited && probe(&self.path) == Probe::Free {
                break;
            }
            if stopped_at.is_none() && t0.elapsed() >= limit {
                timed_out = stop_group(self.pgid, &self.path) != Stop::NotHeld;
                stopped_at = Some(Instant::now());
                continue;
            }
            if stopped_at.is_some_and(|s| s.elapsed() >= GIVE_UP) {
                break;
            }
            std::thread::sleep(TICK);
        }
        let guard = take(&self.path).ok();
        Ended {
            code,
            timed_out,
            guard,
        }
    }

    /// Reaps the child alone: the parent of a detached run waits for it, so a long-lived
    /// parent keeps no zombie (ST-251 RG-3).
    pub fn reap(mut self) {
        let _ = self.child.wait();
    }
}

/// The lease from outside: held iff some process of the command still has the file open.
/// A missing file is `Free` and is not created (F-11); an unreadable one counts as `Held`
/// (the safe side: nothing is recovered, nothing is signalled by a stale reading).
pub fn probe(path: &Path) -> Probe {
    match File::open(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Probe::Free,
        Err(_) => Probe::Held,
        Ok(f) => match f.try_lock_shared() {
            Ok(()) => Probe::Free,
            Err(_) => Probe::Held,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// The lease was free: nothing signalled (PROP-ST37-7).
    NotHeld,
    /// The group is gone.
    Gone,
    /// Still held after `SIGKILL` (a descendant left the group).
    Survives,
}

/// Arguments of `kill -SIG -- -pgid`; none for `pgid <= 1` (never a broadcast).
pub(crate) fn kill_args(sig: &str, pgid: i64) -> Option<[String; 3]> {
    (pgid > 1).then(|| [format!("-{sig}"), "--".into(), format!("-{pgid}")])
}

pub(crate) fn signal(sig: &str, pgid: i64) -> bool {
    kill_args(sig, pgid).is_some_and(|a| {
        Command::new("kill")
            .args(a)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

fn wait_free(path: &Path, max: Duration) -> bool {
    let t0 = Instant::now();
    while probe(path) == Probe::Held {
        if t0.elapsed() >= max {
            return false;
        }
        std::thread::sleep(TICK);
    }
    true
}

/// `SIGTERM`, `STOP_GRACE_SECS` of grace, then `SIGKILL`; only while the lease is held, so a
/// recycled group id is never signalled.
pub fn stop_group(pgid: i64, path: &Path) -> Stop {
    if probe(path) == Probe::Free {
        return Stop::NotHeld;
    }
    signal("TERM", pgid);
    if wait_free(path, Duration::from_secs(STOP_GRACE_SECS)) {
        return Stop::Gone;
    }
    if probe(path) == Probe::Free {
        return Stop::Gone;
    }
    signal("KILL", pgid);
    if wait_free(path, Duration::from_secs(2)) {
        Stop::Gone
    } else {
        Stop::Survives
    }
}

/// The outcome of stopping one classified process (ST-254 RG-254-4, da A1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidStop {
    /// Signals were sent and the process is gone (`still` stopped holding).
    Stopped,
    /// Still alive after `SIGKILL`.
    Survives,
    /// `still` stopped holding before any signal: nothing was sent.
    Unverified,
}

/// `SIGTERM`, `STOP_GRACE_SECS` of grace, then `SIGKILL` to the one pid, never the group
/// (ST-254 RG-254-4, da A1): the orphan sweep stops a classified process only, and `still`
/// re-verifies it (command line and working folder) immediately before each signal, so a
/// recycled pid is never signalled. No lease guard, unlike `stop_group`: the sweep runs on a
/// free lease by definition, so the two-condition classification and `still` are the only
/// protections (da A1).
// Stub: nothing is signalled.
// ponytail: polling `still` at the TICK, as `wait_free` does.
pub fn stop_pid(pid: i64, still: &dyn Fn() -> bool) -> PidStop {
    let _ = (pid, still);
    PidStop::Survives
}

#[cfg(test)]
mod tests {
    use super::kill_args;

    #[test]
    fn a_group_id_below_two_is_never_signalled() {
        for bad in [i64::MIN, -5, -1, 0, 1] {
            assert_eq!(kill_args("TERM", bad), None, "{bad}");
        }
        let want = ["-KILL".to_string(), "--".into(), "-1234".into()];
        assert_eq!(kill_args("KILL", 1234), Some(want));
        assert!(kill_args("TERM", 2).is_some());
    }
}
