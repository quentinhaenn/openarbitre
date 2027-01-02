//! Claude Code as a `Launcher` (ST-38a, S7): the only door to `claude`. Formats are not a
//! contract of the tool; fixtures in `tests/fixtures/` are the oracle (`docs/decisions/ST-38a-launcher.md`).

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::card::Mode;

use crate::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read as Answer, ReadError, Resumed,
};
use crate::limit::{LimitFact, limit_in_tail};

/// Variable naming the `claude` executable (default `claude`).
pub const BIN_VAR: &str = "ANVIL_CLAUDE";
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(60);
const STOP_TIMEOUT: Duration = Duration::from_secs(15);

/// Variable giving `--max-budget-usd` to every launch (the local contract run).
pub const BUDGET_VAR: &str = "ANVIL_CLAUDE_BUDGET_USD";

pub struct ClaudeCode {
    bin: String,
    budget: Option<String>,
    launch_timeout: Duration,
}

impl ClaudeCode {
    pub fn new(bin: impl Into<String>) -> Self {
        Self {
            bin: bin.into(),
            budget: None,
            launch_timeout: LAUNCH_TIMEOUT,
        }
    }

    /// A shorter wait for the `--bg` call (tests).
    pub fn with_launch_timeout(mut self, limit: Duration) -> Self {
        self.launch_timeout = limit;
        self
    }

    pub fn from_env() -> Self {
        let var = |k| std::env::var(k).ok().filter(|v| !v.is_empty());
        Self {
            bin: var(BIN_VAR).unwrap_or_else(|| "claude".into()),
            budget: var(BUDGET_VAR),
            launch_timeout: LAUNCH_TIMEOUT,
        }
    }
}

/// Names among `vars` a session must not inherit, in input order (RG-135-1, ST-135).
pub fn inherited_to_remove(vars: &[(&str, &str)]) -> Vec<String> {
    const KEEP: [&str; 2] = ["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN"];
    const MARKS: [&str; 4] = ["TOKEN", "SECRET", "PASSWORD", "CREDENTIAL"];
    vars.iter()
        .map(|(k, _)| *k)
        .filter(|k| {
            let up = k.to_uppercase();
            !KEEP.contains(&up.as_str())
                && (MARKS.iter().any(|m| up.contains(m))
                    || up.ends_with("_KEY")
                    // a session id lives in the files only: the daemon keeps what it inherits (ST-192 D-6)
                    || up == "ANVIL_SESSION")
        })
        .map(String::from)
        .collect()
}

/// Marks on `cmd` the removals `inherited_to_remove` gives for `vars`.
pub fn scrub_from<K: AsRef<str>, V: AsRef<str>>(
    cmd: &mut Command,
    vars: impl IntoIterator<Item = (K, V)>,
) -> &mut Command {
    let vars: Vec<(K, V)> = vars.into_iter().collect();
    let pairs: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (k.as_ref(), v.as_ref())).collect();
    for k in inherited_to_remove(&pairs) {
        cmd.env_remove(k);
    }
    cmd
}

/// Removes the sensitive variables of the environment from what `cmd` will inherit.
pub fn scrub(cmd: &mut Command) -> &mut Command {
    scrub_from(cmd, std::env::vars())
}

/// Name given to the tool for a session (stable second key, S7).
pub fn tool_name(session: &str) -> String {
    format!("an-{session}")
}

/// Argument vector of `claude --bg ...`; the prompt comes after `--`, the token never appears.
pub fn launch_args(spec: &LaunchSpec) -> Vec<String> {
    let mut a: Vec<String> = ["--bg", "--name", &spec.name].map(String::from).into();
    for (flag, v) in [("--model", &spec.model), ("--effort", &spec.effort)] {
        if let Some(v) = v {
            a.extend([flag.to_string(), v.clone()]);
        }
    }
    if let Some(v) = &spec.max_budget_usd {
        a.extend(["--max-budget-usd".to_string(), v.clone()]);
    }
    a.extend(
        [
            "--strict-mcp-config",
            "--mcp-config",
            &spec.mcp_config,
            "--settings",
            &spec.settings_file,
            "--setting-sources",
            "project",
            "--permission-mode",
        ]
        .map(String::from),
    );
    a.push(
        match spec.mode {
            Mode::Auto => "auto",
            Mode::DontAsk => "dontAsk",
        }
        .into(),
    );
    if let Some(t) = &spec.tools {
        // One `--tools=<list>` argument: `claude --bg` drops an empty argument, leaving no MCP tool (ST-94 live test).
        a.extend(["--restricted".to_string(), format!("--tools={t}")]);
    }
    if let Some(p) = &spec.prompt {
        a.extend(["--".to_string(), p.clone()]);
    }
    a
}

/// `backgrounded · <short> · <name>`: the short id (cross-check and fallback).
pub fn parse_backgrounded(stdout: &str) -> Option<(String, String)> {
    let line = stdout.lines().find(|l| l.starts_with("backgrounded"))?;
    let mut p = line.split(" · ").skip(1);
    Some((p.next()?.trim().to_string(), p.next()?.trim().to_string()))
}

/// `claude --bg --resume <reference> [message]`: no other flag, or the tool starts a copy and
/// drops the saved options (S7).
pub fn resume_args(reference: &str, message: Option<&str>) -> Vec<String> {
    let mut a: Vec<String> = ["--bg", "--resume", reference].map(String::from).into();
    // a leading space keeps a dash-led message from being read as a flag (RG-135-2)
    a.extend(message.map(|m| {
        if m.starts_with('-') {
            format!(" {m}")
        } else {
            m.into()
        }
    }));
    a
}

/// `started a copy as <short>` (a copy) or `backgrounded · <short> · <name>` (the same session).
pub fn parse_resumed(out: &str) -> Option<Resumed> {
    const COPY: &str = "started a copy as ";
    if let Some(i) = out.find(COPY) {
        let short = out[i + COPY.len()..].split_whitespace().next()?;
        let tool_ref = short.trim_end_matches('.').to_string();
        return Some(Resumed {
            tool_ref,
            copy: true,
        });
    }
    let (tool_ref, _) = parse_backgrounded(out)?;
    Some(Resumed {
        tool_ref,
        copy: false,
    })
}

/// Failure of `--bg`: the tool's own refusal text decides `Untrusted`.
pub fn launch_failure(stderr: &str, stdout: &str) -> LaunchError {
    let text = format!("{stderr}\n{stdout}");
    if text.contains("not trusted") {
        return LaunchError::Untrusted;
    }
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    LaunchError::Refused(first.trim().to_string())
}

/// `claude agents --json [--all]`. Entries without a string `id` are not background sessions
/// and are skipped; anything but a JSON array is `Unparsable`.
pub fn parse_agents(stdout: &str) -> Result<Vec<Observation>, ReadError> {
    let bad = |why: &str| ReadError::Unparsable(why.into());
    let Value::Array(items) = serde_json::from_str(stdout).map_err(|_| bad("not JSON"))? else {
        return Err(bad("not an array"));
    };
    let text = |e: &Value, k: &str| e.get(k).and_then(Value::as_str).map(String::from);
    Ok(items
        .iter()
        .filter_map(|e| {
            Some(Observation {
                tool_ref: text(e, "id")?,
                name: text(e, "name").unwrap_or_default(),
                status: text(e, "status"),
                state: text(e, "state"),
                waiting_for: text(e, "waitingFor"),
                session_id: text(e, "sessionId"),
                cwd: text(e, "cwd"),
            })
        })
        .collect())
}

/// Last assistant line of the session's own (not a subagent's) with a real model, from the tail of
/// a transcript. Undocumented format: any miss is `None`. The first line may be cut: skipped.
pub fn model_from_transcript(tail: &str) -> Option<String> {
    tail.lines().rev().find_map(|l| {
        let v: Value = serde_json::from_str(l).ok()?;
        let own = v.get("type")? == "assistant" && v.get("isSidechain") != Some(&Value::Bool(true));
        let model = v.get("message")?.get("model")?.as_str()?;
        (own && !model.is_empty() && model != "<synthetic>").then(|| model.to_string())
    })
}

enum Ran {
    Done {
        ok: bool,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    SpawnFailed(String),
    /// An output could not be read in full (over the cap, or a read error).
    Unreadable(String),
}

/// Largest stream `run` returns; the pilot may change it.
const CAP: u64 = 1024 * 1024;

static RUN_SEQ: AtomicU64 = AtomicU64::new(0);

/// Unlinked private temp file standing in for a pipe; docs: .ctdd/stories/ST-215/03_design.md
fn scratch(root: &Path, tag: &str) -> std::io::Result<File> {
    let n = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = root.join(format!("anvil-claude-run-{}-{n}-{tag}", std::process::id()));
    let f = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .mode(0o600)
        .open(&path)?;
    std::fs::remove_file(&path)?;
    Ok(f)
}

/// Exactly the bytes present now (fstat length), or `Unreadable`; never truncated.
fn read_stream(f: &File, stream: &str) -> Result<String, String> {
    let len = f.metadata().map_err(|e| format!("{stream}: {e}"))?.len();
    if len > CAP {
        return Err(format!("{stream} is {len} bytes, over the {CAP} cap"));
    }
    let mut buf = vec![0u8; len as usize];
    f.read_exact_at(&mut buf, 0)
        .map_err(|e| format!("{stream}: {e}"))?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Runs `cmd` for at most `limit`; killed beyond it. Output goes to unlinked temp files.
fn run(cmd: Command, limit: Duration) -> Ran {
    run_in(&std::env::temp_dir(), cmd, limit)
}

/// `run` with an explicit temp root (test seam).
fn run_in(root: &Path, mut cmd: Command, limit: Duration) -> Ran {
    let files = (|| {
        let (o, e) = (scratch(root, "out")?, scratch(root, "err")?);
        cmd.stdout(Stdio::from(o.try_clone()?))
            .stderr(Stdio::from(e.try_clone()?));
        std::io::Result::Ok((o, e))
    })();
    let (out, err) = match files {
        Ok(f) => f,
        Err(e) => return Ran::SpawnFailed(e.to_string()),
    };
    cmd.stdin(Stdio::null()).process_group(0);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Ran::SpawnFailed(e.to_string()),
    };
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                crate::lease::signal("KILL", i64::from(child.id())); // whole group (RG-135-3)
                let _ = child.kill();
                let _ = child.wait();
                return Ran::TimedOut;
            }
        }
    };
    match (read_stream(&out, "stdout"), read_stream(&err, "stderr")) {
        (Ok(stdout), Ok(stderr)) => Ran::Done {
            ok: status.success(),
            stdout,
            stderr,
        },
        (Err(e), _) | (_, Err(e)) => Ran::Unreadable(e),
    }
}

/// Variable overriding the tool's home directory (default `~/.claude`), for tests.
pub const HOME_VAR: &str = "ANVIL_CLAUDE_HOME";
const TAIL_BYTES: u64 = 64 * 1024;

fn claude_home() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty());
    var(HOME_VAR)
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".claude")))
}

/// `<home>/projects/<cwd slug>/<tool session>.jsonl`; the id comes from the tool, never a path.
pub fn effective_model_in(home: &Path, tool_session: &str) -> Option<String> {
    model_from_transcript(&transcript_tail(home, tool_session)?)
}

/// The usage-limit rejection the conversation ends on; a transcript not found or not read is
/// `Unread` (ST-43 RG-ST43-3.1).
pub fn limit_event_in(home: &Path, tool_session: &str) -> Answer<Option<LimitFact>> {
    transcript_tail(home, tool_session).map_or(Answer::Unread, |t| limit_in_tail(&t))
}

fn transcript_tail(home: &Path, tool_session: &str) -> Option<String> {
    tail(&transcript_file(home, tool_session)?, TAIL_BYTES)
}

/// The conversation's transcript file, shared by every transcript reader.
fn transcript_file(home: &Path, tool_session: &str) -> Option<PathBuf> {
    if tool_session.is_empty() || tool_session.contains(['/', '\\', '.']) {
        return None;
    }
    std::fs::read_dir(home.join("projects"))
        .ok()?
        .flatten()
        .map(|d| d.path().join(format!("{tool_session}.jsonl")))
        .find(|p| p.is_file())
}

/// Latest write time (ms) over the transcript and `<id>/subagents/*.jsonl` (ST-70 RG-ST70-3.1).
// ponytail: a `read_dir` of `projects/` per call; cache per list call if it shows in a timing
// (`docs/decisions/ST-70-session-states.md`).
pub fn last_sign_in(home: &Path, tool_session: &str) -> Option<u64> {
    let main = transcript_file(home, tool_session)?;
    let subs = std::fs::read_dir(main.with_extension("").join("subagents"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl"));
    std::iter::once(main).chain(subs).filter_map(ms).max()
}

/// The last `n` bytes of a file as text; the first line may be cut (the parsers skip it).
// ponytail: one tail read per live session per poll; read only on a state change if it ever shows.
pub(super) fn tail(path: &Path, n: u64) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(n))).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

/// The modification time in ms since the epoch; `None` when unreadable.
pub(super) fn ms(p: PathBuf) -> Option<u64> {
    let t = std::fs::metadata(p).ok()?.modified().ok()?;
    Some(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64)
}

impl ClaudeCode {
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(&self.bin);
        c.args(args);
        c
    }

    fn list(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        match run(self.command(&["agents", "--json", "--all"]), timeout) {
            Ran::Done {
                ok: true, stdout, ..
            } => parse_agents(&stdout),
            Ran::Done { stderr, .. } => Err(ReadError::Failed(stderr.trim().to_string())),
            Ran::TimedOut => Err(ReadError::Timeout),
            Ran::SpawnFailed(e) | Ran::Unreadable(e) => Err(ReadError::Failed(e)),
        }
    }
}

impl Launcher for ClaudeCode {
    fn capabilities(&self) -> Vec<Capability> {
        use Capability::*;
        vec![
            Launch,
            ReadState,
            Restrict,
            Stop,
            Memory,
            ModelEffective,
            SendReply,
            Resume,
            // UsageReport: add after the A-1 live run (`docs/decisions/ST-43-usage.md`)
        ]
    }

    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        let mut spec = spec.clone();
        spec.max_budget_usd = spec.max_budget_usd.or_else(|| self.budget.clone());
        let mut cmd = Command::new(&self.bin);
        scrub(&mut cmd)
            .args(launch_args(&spec))
            .current_dir(&spec.copy);
        let (stdout, short) = match run(cmd, self.launch_timeout) {
            Ran::Done {
                ok: true, stdout, ..
            } => {
                let short = parse_backgrounded(&stdout).map(|(s, _)| s);
                (stdout, short)
            }
            Ran::Done { stderr, stdout, .. } => return Err(launch_failure(&stderr, &stdout)),
            Ran::TimedOut => {
                return Err(LaunchError::Unconfirmed("the tool did not answer".into()));
            }
            Ran::SpawnFailed(e) => return Err(LaunchError::Other(e)),
            // started, answer unread: may be running (RG-216-14)
            Ran::Unreadable(e) => {
                return Err(LaunchError::Unconfirmed(format!("answer not read: {e}")));
            }
        };
        // The entry named after the session is the reference; the stdout id is the fallback.
        let by_name = self
            .list(Duration::from_secs(8))
            .ok()
            .and_then(|l| l.into_iter().find(|o| o.name == spec.name))
            .map(|o| o.tool_ref);
        by_name
            .or(short)
            .ok_or_else(|| LaunchError::Unconfirmed(format!("no session reference in: {stdout}")))
    }

    fn read(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        self.list(timeout)
    }

    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: crate::settings::RunLimits,
    ) -> Result<Resumed, LaunchError> {
        // The Claude adapters ignore the run limits (RG-253-1).
        let _ = limits;
        let mut cmd = Command::new(&self.bin);
        scrub(&mut cmd).args(resume_args(reference, message));
        match run(cmd, self.launch_timeout) {
            Ran::Done {
                ok: true,
                stdout,
                stderr,
            } => parse_resumed(&format!("{stdout}\n{stderr}")).ok_or_else(|| {
                LaunchError::DeliveryUnconfirmed(format!("unrecognised answer: {stdout}"))
            }),
            Ran::Done { stderr, stdout, .. } => Err(launch_failure(&stderr, &stdout)),
            Ran::TimedOut => Err(LaunchError::DeliveryUnconfirmed(
                "the tool did not answer".into(),
            )),
            Ran::Unreadable(e) => Err(LaunchError::DeliveryUnconfirmed(format!(
                "answer not read: {e}"
            ))),
            Ran::SpawnFailed(e) => Err(LaunchError::Other(e)),
        }
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        effective_model_in(&claude_home()?, tool_session)
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        last_sign_in(&claude_home()?, tool_session)
    }

    fn limit_event(&self, tool_session: &str) -> Answer<Option<LimitFact>> {
        claude_home().map_or(Answer::Unread, |h| limit_event_in(&h, tool_session))
    }

    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        match run(self.command(&["stop", tool_ref]), STOP_TIMEOUT) {
            Ran::Done { ok: true, .. } => Ok(()),
            Ran::Done { stderr, .. } => Err(stderr.trim().to_string()),
            Ran::TimedOut => Err("the tool did not answer".into()),
            Ran::SpawnFailed(e) | Ran::Unreadable(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::mpsc;

    fn alive(pid: &str) -> bool {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    #[test]
    fn a_timeout_kills_the_grandchild_too() {
        let dir = std::env::temp_dir().join(format!("an-st135-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pidfile = dir.join("pid");
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg(format!("sleep 30 & echo $! > {}; wait", pidfile.display()));
        let t0 = Instant::now();
        let ran = run(cmd, Duration::from_millis(300));
        let took = t0.elapsed();
        let pid = std::fs::read_to_string(&pidfile)
            .unwrap()
            .trim()
            .to_string();
        let gone = (0..20).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            !alive(&pid)
        });
        if !gone {
            let _ = Command::new("kill").args(["-KILL", &pid]).status();
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(ran, Ran::TimedOut));
        assert!(took < Duration::from_secs(3), "run took {took:?}");
        assert!(gone, "the backgrounded sleep {pid} survived the timeout");
    }

    // ST-215: `run` must not wait for a background process that inherited the child's stdio.

    /// A fake `claude` that prints, backgrounds `sleep 30` on its own stdio, then exits 0.
    /// Drop kills the leftover sleeps (also on panic) and removes the directory.
    struct Fake {
        dir: PathBuf,
        exe: PathBuf,
        /// Private temp root handed to `run_in` (the machine temp root is never listed).
        root: PathBuf,
    }

    impl Fake {
        fn new(name: &str) -> Self {
            Self::with(name, "sleep 30 &")
        }

        /// `holder` is the shell line starting the background process (it inherits the stdio).
        fn with(name: &str, holder: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("an-st215-{name}-{}", std::process::id()));
            let root = dir.join("root");
            std::fs::create_dir_all(&root).unwrap();
            let exe = dir.join("fake-claude");
            let d = dir.display();
            let root_glob = format!("{}/", root.display());
            // Records the kind of fd 1 and the temp root entries seen while the child runs.
            let script = format!(
                "#!/bin/sh\necho out-text\necho err-text >&2\n\
                 if [ -p /dev/fd/1 ]; then echo PIPE; else echo FILE; fi > {d}/stdout_kind\n\
                 for f in {root_glob}anvil-claude-run-*; do [ -e \"$f\" ] && echo \"$f\"; done > {d}/during\n\
                 {holder}\necho $! >> {d}/pids\nexit 0\n"
            );
            std::fs::write(&exe, script).unwrap();
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
            Fake { dir, exe, root }
        }

        fn pids(&self) -> Vec<String> {
            std::fs::read_to_string(self.dir.join("pids"))
                .unwrap_or_default()
                .lines()
                .map(str::to_string)
                .collect()
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            for p in self.pids() {
                let _ = Command::new("kill").args(["-KILL", &p]).status();
            }
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// `run` on a thread with a 5 s safety net: a blocked `run` fails the test, not the suite.
    fn run_guarded(f: &Fake) -> Option<Ran> {
        let (tx, rx) = mpsc::channel();
        let (exe, root) = (f.exe.clone(), f.root.clone());
        std::thread::spawn(move || {
            let _ = tx.send(run_in(&root, Command::new(exe), Duration::from_secs(20)));
        });
        rx.recv_timeout(Duration::from_secs(5)).ok()
    }

    /// Thread count of this process: `ps -M` lines on macOS, `ps -o nlwp=` on Linux.
    fn threads() -> usize {
        let pid = std::process::id().to_string();
        let args: &[&str] = if cfg!(target_os = "macos") {
            &["-M", "-p"]
        } else {
            &["-o", "nlwp=", "-p"]
        };
        let out = Command::new("ps").args(args).arg(&pid).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        if cfg!(target_os = "macos") {
            text.lines().count() - 1
        } else {
            text.trim().parse().unwrap()
        }
    }

    fn leftovers(root: &Path) -> Vec<String> {
        std::fs::read_dir(root)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.starts_with("anvil-claude-run-"))
            .collect()
    }

    #[test]
    fn a_background_holder_of_the_stdio_does_not_block_run() {
        let f = Fake::new("holder");
        let t0 = Instant::now();
        let ran = run_guarded(&f).expect("run blocked on the inherited stdio (5 s)");
        assert!(
            t0.elapsed() < Duration::from_secs(2),
            "took {:?}",
            t0.elapsed()
        );
        match ran {
            Ran::Done { ok, stdout, stderr } => {
                assert!(ok);
                assert_eq!(stdout, "out-text\n");
                assert_eq!(stderr, "err-text\n");
            }
            _ => panic!("expected Ran::Done"),
        }
    }

    #[test]
    fn the_background_holder_survives_run() {
        let f = Fake::new("survives");
        run_guarded(&f).expect("run blocked on the inherited stdio (5 s)");
        let pids = f.pids();
        assert_eq!(pids.len(), 1);
        assert!(
            alive(&pids[0]),
            "run killed the daemon-like process {}",
            pids[0]
        );
    }

    #[test]
    fn twenty_calls_leave_the_thread_count_bounded() {
        let f = Fake::new("threads");
        let before = threads();
        for i in 0..20 {
            run_guarded(&f).unwrap_or_else(|| panic!("call {i} blocked (5 s)"));
        }
        let after = threads();
        assert!(after <= before + 2, "threads {before} -> {after}");
    }

    #[test]
    fn output_goes_to_unlinked_files_never_listed_in_the_temp_root() {
        let f = Fake::new("tempdir");
        run_guarded(&f).expect("run blocked on the inherited stdio (5 s)");
        let kind = std::fs::read_to_string(f.dir.join("stdout_kind")).unwrap();
        assert_eq!(kind.trim(), "FILE", "child stdout is a pipe");
        let during = std::fs::read_to_string(f.dir.join("during")).unwrap();
        assert_eq!(during, "", "entries visible while the child ran");
        assert!(
            leftovers(&f.root).is_empty(),
            "left over: {:?}",
            leftovers(&f.root)
        );
    }

    #[test]
    fn a_daemon_that_keeps_writing_neither_blocks_nor_grows_the_answer() {
        let f = Fake::with(
            "writer",
            "( while :; do echo tick; echo x >> BEAT; sleep 0.05; done ) &",
        );
        let script = std::fs::read_to_string(&f.exe)
            .unwrap()
            .replace("BEAT", &format!("{}/beat", f.dir.display()));
        std::fs::write(&f.exe, script).unwrap();
        let t0 = Instant::now();
        let ran = run_guarded(&f).expect("run blocked by a writing descendant (5 s)");
        assert!(
            t0.elapsed() < Duration::from_secs(2),
            "took {:?}",
            t0.elapsed()
        );
        let beat = || {
            std::fs::read_to_string(f.dir.join("beat"))
                .unwrap_or_default()
                .len()
        };
        let seen = beat();
        std::thread::sleep(Duration::from_millis(400));
        assert!(
            beat() > seen,
            "the daemon stopped writing (killed or EPIPE)"
        );
        match ran {
            Ran::Done { ok, stdout, stderr } => {
                assert!(ok);
                assert!(stdout.starts_with("out-text\n"), "{stdout:?}");
                assert!(stdout.len() < 4096, "answer kept growing: {}", stdout.len());
                assert_eq!(stderr, "err-text\n");
            }
            _ => panic!("expected Ran::Done"),
        }
    }

    #[test]
    fn an_answer_over_the_cap_is_an_error_not_a_truncation() {
        let f = Fake::with("big", "head -c 2000000 /dev/zero | tr '\\0' a");
        let ran = run_guarded(&f).expect("run blocked (5 s)");
        assert!(
            !matches!(ran, Ran::Done { .. }),
            "a 2 MB answer came back as Done (truncated or not)"
        );
    }
    /// `n` bytes of `a` on stdout after "out-text\n", then exit `code`.
    fn bytes_fake(name: &str, n: u64, code: u8) -> Fake {
        let f = Fake::with(name, &format!("head -c {n} /dev/zero | tr '\\0' a"));
        let script = std::fs::read_to_string(&f.exe)
            .unwrap()
            .replace("exit 0", &format!("exit {code}"));
        std::fs::write(&f.exe, script).unwrap();
        f
    }

    const HEAD: u64 = "out-text\n".len() as u64;

    #[test]
    fn an_answer_of_exactly_one_mebibyte_is_returned_verbatim() {
        let f = bytes_fake("cap-exact", 1_048_576 - HEAD, 0);
        match run_guarded(&f).expect("run blocked (5 s)") {
            Ran::Done { ok, stdout, .. } => {
                assert!(ok);
                assert_eq!(stdout.len(), 1_048_576);
                assert!(stdout.starts_with("out-text\naaaa"));
            }
            _ => panic!("exactly 1 MiB must be Done"),
        }
    }

    #[test]
    fn an_answer_one_byte_over_the_cap_is_unreadable() {
        let f = bytes_fake("cap-plus-one", 1_048_577 - HEAD, 0);
        match run_guarded(&f).expect("run blocked (5 s)") {
            Ran::Unreadable(m) => assert!(m.contains("1048577"), "{m}"),
            _ => panic!("1 MiB + 1 byte must be Unreadable"),
        }
    }

    #[test]
    fn a_missing_binary_is_a_spawn_failure_not_unreadable() {
        let f = Fake::new("missing");
        let ran = run_in(
            &f.root,
            Command::new(f.dir.join("no-such-binary")),
            Duration::from_secs(5),
        );
        assert!(matches!(ran, Ran::SpawnFailed(_)));
    }

    #[test]
    fn an_unwritable_temp_root_is_a_spawn_failure() {
        let f = Fake::new("noroot");
        let ran = run_in(
            &f.dir.join("absent"),
            Command::new(&f.exe),
            Duration::from_secs(5),
        );
        assert!(matches!(ran, Ran::SpawnFailed(_)));
    }

    #[test]
    fn a_failing_exit_with_short_output_is_done_not_unreadable() {
        let f = bytes_fake("exit1", 3, 1);
        match run_guarded(&f).expect("run blocked (5 s)") {
            Ran::Done { ok, stdout, stderr } => {
                assert!(!ok);
                assert_eq!(stdout, "out-text\naaa");
                assert_eq!(stderr, "err-text\n");
            }
            _ => panic!("expected Ran::Done with ok == false"),
        }
    }
    // The timeout still kills the whole group: `a_timeout_kills_the_grandchild_too` above.
}
