//! Claude Code as a `Launcher` (ST-38a, S7): the only door to `claude`. Formats are not a
//! contract of the tool; fixtures in `tests/fixtures/` are the oracle (`docs/decisions/ST-38a-launcher.md`).

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::launcher::{Capability, LaunchError, LaunchSpec, Launcher, Observation, ReadError};

/// Variable naming the `claude` executable (default `claude`).
pub const BIN_VAR: &str = "ARBITRE_CLAUDE";
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(60);
const STOP_TIMEOUT: Duration = Duration::from_secs(15);

/// Variable giving `--max-budget-usd` to every launch (the local contract run).
pub const BUDGET_VAR: &str = "ARBITRE_CLAUDE_BUDGET_USD";

pub struct ClaudeCode {
    bin: String,
    budget: Option<String>,
}

impl ClaudeCode {
    pub fn new(bin: impl Into<String>) -> Self {
        Self {
            bin: bin.into(),
            budget: None,
        }
    }

    pub fn from_env() -> Self {
        let var = |k| std::env::var(k).ok().filter(|v| !v.is_empty());
        Self {
            bin: var(BIN_VAR).unwrap_or_else(|| "claude".into()),
            budget: var(BUDGET_VAR),
        }
    }
}

/// Name given to the tool for a session (stable second key, S7).
pub fn tool_name(session: &str) -> String {
    format!("oa-{session}")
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
            "default",
        ]
        .map(String::from),
    );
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
            })
        })
        .collect())
}

enum Ran {
    Done {
        ok: bool,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    SpawnFailed(String),
}

fn drain(mut r: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = r.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    })
}

/// Runs `cmd` for at most `limit`; killed beyond it. Pipes are drained on threads.
fn run(mut cmd: Command, limit: Duration) -> Ran {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Ran::SpawnFailed(e.to_string()),
    };
    let out = child.stdout.take().map(drain);
    let err = child.stderr.take().map(drain);
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let join = |h: Option<std::thread::JoinHandle<String>>| {
        h.map(|h| h.join().unwrap_or_default()).unwrap_or_default()
    };
    let (stdout, stderr) = (join(out), join(err));
    match status {
        Some(s) => Ran::Done {
            ok: s.success(),
            stdout,
            stderr,
        },
        None => Ran::TimedOut,
    }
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
            Ran::SpawnFailed(e) => Err(ReadError::Failed(e)),
        }
    }
}

impl Launcher for ClaudeCode {
    fn capabilities(&self) -> Vec<Capability> {
        use Capability::*;
        vec![Launch, ReadState, Restrict, Stop, Memory]
    }

    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        let mut spec = spec.clone();
        spec.max_budget_usd = spec.max_budget_usd.or_else(|| self.budget.clone());
        let mut cmd = Command::new(&self.bin);
        cmd.args(launch_args(&spec))
            .current_dir(&spec.copy)
            .envs(spec.env.iter().cloned());
        let (stdout, short) = match run(cmd, LAUNCH_TIMEOUT) {
            Ran::Done {
                ok: true, stdout, ..
            } => {
                let short = parse_backgrounded(&stdout).map(|(s, _)| s);
                (stdout, short)
            }
            Ran::Done { stderr, stdout, .. } => return Err(launch_failure(&stderr, &stdout)),
            Ran::TimedOut => return Err(LaunchError::Other("the tool did not answer".into())),
            Ran::SpawnFailed(e) => return Err(LaunchError::Other(e)),
        };
        // The entry named after the session is the reference; the stdout id is the fallback.
        let by_name = self
            .list(Duration::from_secs(8))
            .ok()
            .and_then(|l| l.into_iter().find(|o| o.name == spec.name))
            .map(|o| o.tool_ref);
        by_name
            .or(short)
            .ok_or_else(|| LaunchError::Other(format!("no session reference in: {stdout}")))
    }

    fn read(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        self.list(timeout)
    }

    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        match run(self.command(&["stop", tool_ref]), STOP_TIMEOUT) {
            Ran::Done { ok: true, .. } => Ok(()),
            Ran::Done { stderr, .. } => Err(stderr.trim().to_string()),
            Ran::TimedOut => Err("the tool did not answer".into()),
            Ran::SpawnFailed(e) => Err(e),
        }
    }
}
