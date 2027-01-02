//! The hidden `anvil turn` command (ST-254 RG-254-1..3): the wiring. The pure rules are in
//! `anvil_agents::turn`, the advisory lock pattern in `anvil_agents::lease`. Why and ceilings:
//! the sheet of ST-254 and its da (A4: one lock set per store, A5: the CLOEXEC step and the
//! store path, A6: `CARGO_BUILD_JOBS` at exec time, A7: the fast default).

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anvil_agents::turn as rules;

/// The hidden first word (the ST-37 decision 2 pattern): handled before parsing, like `mcp`
/// and `serve`.
pub const TURN: &str = "turn";

/// The poll tick while every lane is taken, as `lease.rs` uses for its own waits.
const TICK: Duration = Duration::from_millis(50);

/// Single-quotes one path for the shim script, an embedded quote closed and reopened
/// (`'` → `'\''`), so a folder name holding spaces or a quote survives (the data folder of
/// macOS sits under `Application Support`).
fn sh_quote(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', "'\\''"))
}

/// The shim script Anvil writes as `<data>/turn/cargo` (RG-254-1): it execs the absolute
/// path of the running anvil — `std::env::current_exe` when the shim is written, never a
/// PATH lookup — with `turn`, the store (da A5: the shim embeds `--store`, it is written per
/// `<data>`) and `cargo`, then the arguments. `turn` is the first word after the anvil path
/// so `turn_if_asked` sees it before parsing.
pub fn shim_script(anvil: &Path, store: &Path) -> String {
    format!(
        "#!/bin/sh\nexec {} turn --store {} cargo \"$@\"\n",
        sh_quote(anvil),
        sh_quote(store)
    )
}

/// Writes the shim of `<data>/turn/cargo` (RG-254-1): the folder and the file 0700, the
/// script from `shim_script` naming this anvil (`current_exe`, never a PATH lookup) and
/// `store`, by a temporary file then a rename, so a session that starts reads a whole
/// script. Called before a launch and before a resume, so the shim always names the
/// running anvil.
pub fn write_shim(data: &Path, store: &Path) -> std::io::Result<()> {
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let turn = data.join("turn");
    std::fs::create_dir_all(&turn)?;
    std::fs::set_permissions(&turn, std::fs::Permissions::from_mode(0o700))?;
    let anvil = std::env::current_exe()?;
    let tmp = turn.join(format!(
        ".cargo-{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let written = (|| {
        let mut f = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o700)
            .open(&tmp)?;
        f.write_all(shim_script(&anvil, store).as_bytes())
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let shim = turn.join("cargo");
    std::fs::rename(&tmp, &shim)?;
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}

/// The real cargo further in PATH, past the shim folder (RG-254-1): the first `cargo` of the
/// PATH entries after the shim folder.
pub fn real_cargo(path: &OsStr, shim_dir: &Path) -> Option<PathBuf> {
    let shim = shim_dir.to_string_lossy();
    for entry in std::env::split_paths(path) {
        if entry.to_string_lossy() == shim {
            continue;
        }
        let candidate = entry.join("cargo");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// A lane taken for one heavy command (RG-254-1): the lock file held open, so the kernel
/// gives the turn back whenever the holder ends, killed or not. In the exec path (`prepare`)
/// its CLOEXEC flag is cleared (da A5) so the execed cargo inherits it; in the in-process
/// hold (`hold_lane`) it stays as opened, and dropping the guard gives the turn back.
#[derive(Debug)]
pub struct Lane {
    /// The lock file, held open by the holder.
    pub file: File,
    /// The lock file path, for the report and the tests.
    #[allow(dead_code)] // read by the tests and the report wiring
    pub path: PathBuf,
}

/// What `anvil turn cargo <args>` runs: the real cargo, its arguments, the environment the
/// holder sets (the marker, RG-254-1; `CARGO_BUILD_JOBS` when absent, da A6) and the lane
/// held open across the exec.
#[derive(Debug)]
pub struct Prepared {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub lane: Option<Lane>,
}

/// The facts of one `anvil turn` call, read by the wiring and injected by the tests.
pub struct Turn<'a> {
    /// The data dir of the store: the lock files live under it (da A4: one lock set per
    /// store).
    pub data: &'a Path,
    /// The lanes N, from the pilot setting `turn_lanes` (default 1).
    pub lanes: usize,
    /// The PATH of the caller, shim folder first.
    pub path: &'a OsStr,
    /// The shim folder Anvil wrote (the PATH prefix of the session).
    pub shim_dir: &'a Path,
    /// The marker is in the environment: a nested cargo takes no turn (RG-254-1).
    pub marked: bool,
    /// The ambient `CARGO_BUILD_JOBS`, when set (da A6).
    pub jobs: Option<usize>,
    /// The processor count of the machine.
    pub processors: usize,
}

/// The outcome of trying to take one lane's lock file. `lease::take` keeps its `File`
/// private, and the exec path needs the raw file to clear CLOEXEC (da A5), so the wiring
/// opens and locks the file itself on the same pattern (`lease.rs`: create the parent,
/// mode 0600, `try_lock`).
enum LaneTake {
    Taken(File),
    Busy,
    Error(String),
}

fn try_take_lane(path: &Path) -> LaneTake {
    let un = |e: std::io::Error| LaneTake::Error(format!("{}: {e}", path.display()));
    if let Some(dir) = path.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        return un(e);
    }
    let file = match OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
    {
        Ok(f) => f,
        Err(e) => return un(e),
    };
    if let Err(e) = file.set_permissions(std::fs::Permissions::from_mode(0o600)) {
        return un(e);
    }
    match file.try_lock() {
        Ok(()) => LaneTake::Taken(file),
        Err(std::fs::TryLockError::WouldBlock) => LaneTake::Busy,
        Err(std::fs::TryLockError::Error(e)) => un(e),
    }
}

/// Takes the lowest free lane of `lanes` under `data`, writing the waiting message on
/// `stderr` once (the first time every lane is taken) and polling at the tick while every
/// lane is taken (RG-254-1). The returned file is held open; dropping it gives the turn back.
fn take_lowest(data: &Path, lanes: usize, stderr: &mut dyn Write) -> Result<Lane, String> {
    let paths = rules::lock_paths(data, lanes);
    let mut said = false;
    loop {
        for path in &paths {
            match try_take_lane(path) {
                LaneTake::Taken(file) => {
                    return Ok(Lane {
                        file,
                        path: path.clone(),
                    });
                }
                LaneTake::Busy => continue,
                LaneTake::Error(e) => return Err(e),
            }
        }
        if !said {
            let _ = stderr.write_all(rules::WAITING.as_bytes());
            let _ = stderr.flush();
            said = true;
        }
        std::thread::sleep(TICK);
    }
}

/// Clears the CLOEXEC flag on the lane's file so the execed cargo inherits the lock (da A5):
/// std opens every file with O_CLOEXEC, and the descriptor would die at exec otherwise.
fn clear_cloexec(file: &File) {
    unsafe {
        libc::fcntl(file.as_raw_fd(), libc::F_SETFD, 0);
    }
}

/// The prepared cargo of `anvil turn cargo <args>` (RG-254-1..3): a fast command or a nested
/// cargo under the marker execs the real cargo directly, no lane; otherwise the lowest free
/// lane is taken, and while all are taken the waiting message goes to `stderr` and the call
/// polls at the lease tick. The holder sets the marker and `CARGO_BUILD_JOBS` (when absent,
/// da A6) on the execed cargo.
pub fn prepare(t: &Turn, args: &[String], stderr: &mut dyn Write) -> Result<Prepared, String> {
    let real = real_cargo(t.path, t.shim_dir)
        .ok_or_else(|| "anvil turn: no real cargo found past the shim folder".to_string())?;
    // a fast command or a nested cargo under the marker: no turn, no lane
    if rules::is_fast(args) || t.marked {
        return Ok(Prepared {
            program: real,
            args: args.to_vec(),
            env: Vec::new(),
            lane: None,
        });
    }
    // a heavy command: take the lowest free lane
    let lane = take_lowest(t.data, t.lanes, stderr)?;
    clear_cloexec(&lane.file);
    // the holder sets the marker and CARGO_BUILD_JOBS when absent (da A6)
    let mut env: Vec<(String, String)> = rules::holder_env()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if t.jobs.is_none() {
        let jobs = rules::cargo_build_jobs(t.processors, t.lanes);
        env.push(("CARGO_BUILD_JOBS".to_string(), jobs.to_string()));
    }
    Ok(Prepared {
        program: real,
        args: args.to_vec(),
        env,
        lane: Some(lane),
    })
}

/// The hidden command entry: `anvil turn [--store <path>] cargo <args...>`. It prepares and
/// then execs (the lock descriptor stays open in the execed cargo, da A5); a fast or nested
/// call execs directly. Exit code, output and arguments are those of cargo (RG-254-1).
pub fn run(args: &[&str]) -> u8 {
    // parse: [--store <path>] cargo <args...>
    let mut store: Option<PathBuf> = None;
    let mut rest: &[&str] = args;
    if rest.len() >= 2 && rest[0] == "--store" {
        store = Some(PathBuf::from(rest[1]));
        rest = &rest[2..];
    }
    if rest.is_empty() || rest[0] != "cargo" {
        eprintln!("anvil turn: expected 'cargo' after the options");
        return 1;
    }
    let cargo_args: Vec<String> = rest[1..].iter().map(|s| s.to_string()).collect();
    // the store path: the embedded --store, else the process's own selection
    let store = store.unwrap_or_else(|| PathBuf::from("anvil.db"));
    let data = store
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    // the lanes N from the pilot setting; absent or unreadable reads as the default 1
    let lanes = read_turn_lanes(&store).unwrap_or(1);
    let shim_dir = data.join("turn");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let marked = std::env::var_os(rules::MARKER).is_some();
    let jobs = std::env::var("CARGO_BUILD_JOBS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok());
    let processors = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let t = Turn {
        data: &data,
        lanes,
        path: &path,
        shim_dir: &shim_dir,
        marked,
        jobs,
        processors,
    };
    let mut stderr = std::io::stderr();
    let prepared = match prepare(&t, &cargo_args, &mut stderr) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    // exec the real cargo: the lane's descriptor stays open in it (da A5)
    use std::os::unix::process::CommandExt;
    let mut cmd = std::process::Command::new(&prepared.program);
    cmd.args(&prepared.args);
    for (k, v) in &prepared.env {
        cmd.env(k, v);
    }
    // keep the lane alive across the exec: the Prepared (and its Lane) is dropped when the
    // exec replaces this process, and the kernel gives the turn back when the cargo ends
    let _lane = prepared.lane;
    let err = cmd.exec();
    eprintln!(
        "anvil turn: cannot exec {}: {err}",
        prepared.program.display()
    );
    1
}

/// Reads `turn_lanes` from the pilot settings record of the store at `store`. Absent or
/// unreadable reads as the default 1 (RG-254-1).
fn read_turn_lanes(store: &Path) -> Option<usize> {
    let store = crate::store::open_existing(store).ok()??;
    let clock = crate::clock::SystemClock;
    let view = anvil_core::ModuleStore::new(&store, "agents", anvil_core::Author::System, &clock);
    let outer = crate::store::block_on(view.state("settings", "pilot")).ok()?;
    let inner = outer.ok()?;
    let st = inner?;
    let text = st.text("turn_lanes")?;
    let settings = anvil_agents::settings::TurnSettings::from_texts(Some(&text));
    Some(settings.turn_lanes)
}

/// The lane a sealed run holds in process for its whole duration (RG-254-3, T-5 option a,
/// pilot note of round 3): the caller of `run_sealed` takes the lowest free lane before the
/// run and drops this guard after it, so the sealed tests queue on the same locks as the
/// session commands without spawning a second anvil. `run_sealed` keeps its signature (the
/// sealed REF-01 test stays) and sets the held marker of `anvil_agents::turn::holder_env` on
/// its cargo, so a nested cargo takes no turn. While every lane is taken, the waiting message
/// goes to `stderr` and the call polls at the lease tick, as `prepare` does.
pub fn hold_lane(data: &Path, lanes: usize, stderr: &mut dyn Write) -> Result<Lane, String> {
    take_lowest(data, lanes, stderr)
}

#[cfg(test)]
#[path = "agents_turn_tests.rs"]
mod tests;
