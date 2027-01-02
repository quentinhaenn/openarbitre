//! The Mistral Vibe adapter (ST-251): one headless `vibe -p` run per session.
//! Transport: `docs/decisions/vibe-headless.md`. Rules: `.ctdd/stories/ST-251/01_sheet.md`.
//!
//! Files of a session live in `<sessions>/<id>/vibe/` (0700, files 0600), created once:
//! `state.json` (`name`, `session_id`, `group` — null until after the start —, `model`,
//! `effort`, `max_price`, `copy`, `read_only`, `run`, `stopped`, `settings_file`, `mcp_config`),
//! `run.log` (the kernel lease of the run and its streaming log, stdout and stderr mixed), and
//! `runs/<n>/` holding the run's `mandate.md` (`--prompt-file`) and the tool's `export.json`
//! (`--output-dir`).

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;
use serde_json::json;

use crate::adapters::claude_code::{ms, tail, tool_name};
use crate::exec::{PROMPT_OFF, Probe, id_is_file_name};
use crate::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read as Answer, ReadError, Resumed,
};
use crate::lease;
use crate::limit::{LimitFact, iso_ms};
use crate::provider::{RunEnd, RunReport, Tokens, end_of};
use crate::settings::RunLimits;

/// The environment variable that names the `vibe` executable.
pub const BIN_VAR: &str = "ANVIL_VIBE";
/// The tool reference prefix of a Vibe session: `vibe-<id>` (RG-3).
pub const REF_PREFIX: &str = "vibe-";

/// The Vibe launcher. `sessions` is `<data>/sessions`.
pub struct Vibe {
    bin: String,
    sessions: PathBuf,
}

/// What one run starts with (RG-4, RG-10).
struct RunSpec<'a> {
    /// The tool reference returned on success (`vibe-<id>`).
    reference: &'a str,
    /// The `--session-id …` or `--resume …` pair with its options.
    args: Vec<String>,
    rights: &'a Rights,
    mcp: &'a Value,
    run_dir: &'a Path,
    /// The mandate prompt: the launch's prompt, the resume's message.
    prompt: &'a str,
    /// The run's limits (ST-253 RG-253-1), argued into `--max-tokens` and `--time-limit`.
    limits: RunLimits,
    /// The shim folder first in the PATH of the run (ST-254 RG-254-1); `None` leaves the
    /// ambient PATH untouched.
    turn_shim_dir: Option<&'a str>,
}

impl Vibe {
    pub fn new(bin: impl Into<String>, sessions: PathBuf) -> Self {
        Self {
            bin: bin.into(),
            sessions,
        }
    }

    /// The detached start (RG-3, RG-4, RG-10): the mandate, the environment, the process in its
    /// own group reaped by a thread, then the state with the group id through `confirmed`.
    /// `state` is the pre-start state (no group id) of this run.
    fn start(
        &self,
        taken: lease::Taken,
        vibe: &Path,
        state: &SessionState,
        spec: RunSpec,
    ) -> Result<String, LaunchError> {
        let RunSpec {
            reference,
            mut args,
            rights,
            mcp,
            run_dir,
            prompt,
            limits,
            turn_shim_dir,
        } = spec;
        let mandate_path = run_dir.join("mandate.md");
        write_file(&mandate_path, &mandate(&state.copy, prompt)).map_err(LaunchError::Refused)?;
        args.extend(tool_args(
            &state.copy,
            rights,
            run_dir,
            &mandate_path,
            &state.max_price,
            limits,
        ));
        let env = run_env(rights, mcp, &state.copy, turn_shim_dir);
        let env_refs: Vec<(&str, Option<&str>)> = env
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_deref()))
            .collect();
        let running = taken
            .launch(&lease::Launch {
                run: lease::Run::Fixed {
                    program: &self.bin,
                    args: &args,
                    env: &env_refs,
                },
                cwd: Path::new(&state.copy),
                started: now_ms(),
            })
            .map_err(|e| LaunchError::Other(format!("cannot start {}: {e}", self.bin)))?;
        let pgid = running.pgid;
        // Reap the child in a thread: a long-lived parent keeps no zombie (RG-3).
        std::thread::spawn(move || running.reap());
        let mut next = state.clone();
        next.group = Some(pgid);
        confirmed(reference, write_state(vibe, &next))
    }
}

/// The rights of a session (RG-5): the approval policy, the closed tool list and the tool
/// settings derived from Anvil's `settings.json`.
pub struct Rights {
    policy: &'static str,
    tools: Vec<String>,
    tool_settings: serde_json::Value,
}

/// The rights of a launch (RG-5). `settings` is Anvil's `settings.json`
/// (`{"permissions":{"allow":[..],"deny":[..]}}`), read for its permissions only: each
/// `mcp__anvil__X` allow rule becomes `anvil_X` with `{"permission":"always"}`, each
/// `Bash(P:*)` denial becomes the denylist prefix `P`, and `git push` is always denied. The
/// policy is `accept-edits`, or `ask` without the edit tools when `read_only`; bash runs a
/// fixed allowlist prefix list (read, git read, checks; `git add/commit/mv/rm` and `mkdir`
/// unless read-only), each git prefix also as `git -C <copy> …`. `tool_settings` is the
/// `VIBE_TOOLS` object: `{"bash":{"allowlist":[..],"allowlist_extra":[],"denylist":[..]}`,
/// `"anvil_X":{"permission":"always"}}`.
pub fn rights(copy: &str, read_only: bool, settings: &Value) -> Rights {
    // RG-5: the fixed bash prefix list, each git prefix also as `git -C <copy> …`.
    let fmt = if read_only {
        "cargo fmt --check"
    } else {
        "cargo fmt"
    };
    let mut prefixes: Vec<&str> = vec![
        "cat",
        "head",
        "tail",
        "grep",
        "rg",
        "cd",
        "sort",
        "uniq",
        "cut",
        "sed -n",
        "ls",
        "pwd",
        "wc",
        "diff",
        "stat",
        "file",
        "echo",
        "git status",
        "git log",
        "git diff",
        "git show",
        "git ls-files",
        "git blame",
        "git rev-parse",
        fmt,
        "cargo clippy",
        "cargo test",
        "cargo nextest run",
        "cargo build",
        "cargo check",
        "npm test",
        "make",
    ];
    if !read_only {
        // RG-253-15: `git cherry-pick` lets a write session take back a previous hand-over.
        prefixes.extend([
            "git add",
            "git commit",
            "git mv",
            "git rm",
            "git cherry-pick",
            "mkdir",
        ]);
    }
    let mut allowlist: Vec<Value> = Vec::new();
    for p in prefixes {
        allowlist.push(json!(p));
        if let Some(rest) = p.strip_prefix("git ") {
            allowlist.push(json!(format!("git -C {copy} {rest}")));
        }
    }
    // Each `Bash(P:*)` denial becomes the prefix `P`; `git push` is always denied (RG-5).
    let mut denylist: Vec<String> = settings
        .get("permissions")
        .and_then(|p| p.get("deny"))
        .and_then(Value::as_array)
        .map(|ds| {
            ds.iter()
                .filter_map(|d| bash_deny_prefix(d.as_str()?))
                .collect()
        })
        .unwrap_or_default();
    denylist.push("git push".into());
    // Each `mcp__anvil__X` allow rule becomes `anvil_X` with `{"permission":"always"}` (RG-5).
    let mut tool_settings = serde_json::Map::new();
    tool_settings.insert(
        "bash".into(),
        json!({
            "allowlist": allowlist,
            "allowlist_extra": [],
            "denylist": denylist,
        }),
    );
    if let Some(allow) = settings
        .get("permissions")
        .and_then(|p| p.get("allow"))
        .and_then(Value::as_array)
    {
        for rule in allow.iter().filter_map(Value::as_str) {
            if let Some(rest) = rule.strip_prefix("mcp__anvil__") {
                let key = format!("anvil_{}", rest.replace('.', "_"));
                tool_settings.insert(key, json!({"permission": "always"}));
            }
        }
    }
    let tools: Vec<String> = if read_only {
        vec!["read_file", "bash", "todo", "anvil_*"]
    } else {
        vec!["read_file", "bash", "todo", "anvil_*", "write_file", "edit"]
    }
    .into_iter()
    .map(String::from)
    .collect();
    Rights {
        policy: if read_only { "ask" } else { "accept-edits" },
        tools,
        tool_settings: Value::Object(tool_settings),
    }
}

/// The prefix of a `Bash(P:*)` denial rule (RG-5).
fn bash_deny_prefix(rule: &str) -> Option<String> {
    let inner = rule.strip_prefix("Bash(")?.strip_suffix(')')?;
    Some(inner.strip_suffix(":*").unwrap_or(inner).to_string())
}

/// Anvil's `mcp.json` (`{"mcpServers":{"anvil":{"command":..,"args":[..],"env":{..}}}}`) as
/// Vibe's server list (`[{"name":"anvil","transport":"stdio","command":..,"args":..,"env":..,"cwd":..}]`,
/// RG-6). `copy` is the session's working copy: each server gets `"cwd": copy` (ST-252).
pub fn mcp_servers(mcp: &Value, copy: &str) -> Value {
    let Some(servers) = mcp.get("mcpServers").and_then(Value::as_object) else {
        return Value::Array(Vec::new());
    };
    Value::Array(
        servers
            .iter()
            .map(|(name, s)| {
                let mut o = serde_json::Map::new();
                o.insert("name".into(), json!(name));
                o.insert("transport".into(), json!("stdio"));
                for k in ["command", "args", "env"] {
                    if let Some(v) = s.get(k) {
                        o.insert(k.into(), v.clone());
                    }
                }
                // ST-252: Vibe caches a server's tools without its token; the copy keeps each session's own (docs/decisions/vibe-headless.md)
                o.insert("cwd".into(), json!(copy));
                // ST-252 RG-252-12: a submit compiles, Vibe's default 60 s is too short
                o.insert("tool_timeout_sec".into(), json!(1800));
                Value::Object(o)
            })
            .collect(),
    )
}

/// The mandate file (RG-4): the absolute working copy first, then the denied-call and git
/// rules, then that `mcp__anvil__` reads `mcp_anvil.` in it, then the prompt.
pub fn mandate(copy: &str, prompt: &str) -> String {
    let mut m = format!(
        "Working copy: {copy}\n\
         A denied call cannot be approved: do not retry it, report it.\n\
         Run git alone in its shell call: another command after a commit is denied.\n\
         `mcp__anvil__` reads `mcp_anvil.` in this session.\n"
    );
    if !prompt.is_empty() {
        m.push('\n');
        m.push_str(prompt);
        m.push('\n');
    }
    m
}

/// Whether the ambient variable `name` passes to the run (RG-6): a fixed list (home, path,
/// locale, shell, cargo homes, proxies, certificates). No token of the caller, no ambient
/// `VIBE_*` setting; the adapter sets its own. `CARGO_BUILD_JOBS` is kept (ST-254 da A6): a
/// pilot-set value passes through and is not overwritten at exec time.
pub fn kept_env(name: &str) -> bool {
    const KEPT: [&str; 27] = [
        "HOME",
        "PATH",
        "LANG",
        "LC_ALL",
        "LC_CTYPE",
        "LC_MESSAGES",
        "SHELL",
        "TERM",
        "TMPDIR",
        "USER",
        "LOGNAME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CARGO_BUILD_JOBS",
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "NO_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
        "no_proxy",
        "SSL_CERT_FILE",
        "SSL_CERT_DIR",
        "NODE_EXTRA_CA_CERTS",
        "GIT_SSL_CAINFO",
        "CURL_CA_BUNDLE",
    ];
    KEPT.contains(&name)
}

/// The session's `state.json` (RG-3, RG-10).
#[derive(Debug, Clone)]
struct SessionState {
    name: String,
    session_id: String,
    group: Option<i64>,
    model: Option<String>,
    effort: Option<String>,
    max_price: String,
    copy: String,
    read_only: bool,
    run: u32,
    stopped: bool,
    /// Anvil's `settings.json` and `mcp.json` of the session, re-read at each start (RG-5, RG-6).
    settings_file: Option<String>,
    mcp_config: Option<String>,
    /// The shim folder first in the PATH of every run (ST-254 RG-254-1), kept in the state
    /// so a resume prefixes the same folder as the launch.
    turn_shim_dir: Option<String>,
}

impl SessionState {
    fn to_json(&self) -> Value {
        let mut v = json!({
            "name": self.name,
            "session_id": self.session_id,
            "group": self.group,
            "model": self.model,
            "effort": self.effort,
            "max_price": self.max_price,
            "copy": self.copy,
            "read_only": self.read_only,
            "run": self.run,
            "stopped": self.stopped,
            "settings_file": self.settings_file,
            "mcp_config": self.mcp_config,
        });
        // ST-254 RG-254-1: the field is absent when None, so a state written before the
        // shim keeps its old shape and old files still read.
        if let Some(d) = &self.turn_shim_dir {
            v["turn_shim_dir"] = json!(d);
        }
        v
    }

    /// The state of the next run, before its start (RG-10).
    fn next_run(&self) -> Self {
        let mut next = self.clone();
        next.run += 1;
        next.group = None;
        next.stopped = false;
        next
    }
}

/// The state of a session; `None` when the file is unreadable or malformed.
fn read_state(vibe: &Path) -> Option<SessionState> {
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(vibe.join("state.json")).ok()?).ok()?;
    Some(SessionState {
        name: v.get("name")?.as_str()?.to_string(),
        session_id: v.get("session_id")?.as_str()?.to_string(),
        group: v.get("group").and_then(Value::as_i64),
        model: v.get("model").and_then(Value::as_str).map(String::from),
        effort: v.get("effort").and_then(Value::as_str).map(String::from),
        max_price: v
            .get("max_price")
            .and_then(Value::as_str)
            .unwrap_or("0")
            .to_string(),
        copy: v.get("copy")?.as_str()?.to_string(),
        read_only: v.get("read_only").and_then(Value::as_bool).unwrap_or(false),
        run: u32::try_from(v.get("run")?.as_u64()?).ok()?,
        stopped: v.get("stopped").and_then(Value::as_bool).unwrap_or(false),
        settings_file: v
            .get("settings_file")
            .and_then(Value::as_str)
            .map(String::from),
        mcp_config: v
            .get("mcp_config")
            .and_then(Value::as_str)
            .map(String::from),
        turn_shim_dir: v
            .get("turn_shim_dir")
            .and_then(Value::as_str)
            .map(String::from),
    })
}

static STATE_SEQ: AtomicU64 = AtomicU64::new(0);

/// `state.json` by a private temporary file then rename, 0600 (RG-3, RG-10).
fn write_state(vibe: &Path, state: &SessionState) -> Result<(), String> {
    let n = STATE_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = vibe.join(format!(".state-{}-{n}.tmp", std::process::id()));
    let result = (|| {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(state.to_json().to_string().as_bytes())
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.set_permissions(std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, vibe.join("state.json"))
            .map_err(|e| format!("{}: {e}", tmp.display()))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// One run's `export.json`, the facts the report reads (RG-7, RG-8).
struct Export {
    outcome: String,
    /// `error.code`, the quota codes of which decide the end (RG-7).
    error_code: Option<String>,
    /// The export's error message, else its stop reason, else empty (RG-8).
    detail: String,
    exit_code: Option<i64>,
    /// `None` when the export's `session_id` is null: the run never started (RG-7).
    session_id: Option<String>,
    usage: Option<Tokens>,
    cost_usd: Option<f64>,
    ran_ms: Option<u64>,
    /// `config.active_model` (RG-8).
    active_model: Option<String>,
    /// The warnings that start with `Tool call denied` (RG-8).
    denied: Vec<String>,
}

/// The export of a run; `None` when unreadable or not a JSON object.
fn read_export(path: &Path) -> Option<Export> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let outcome = v.get("outcome")?.as_str()?.to_string();
    let error = v.get("error");
    let usage = v.get("usage").and_then(|u| {
        Some(Tokens {
            input: u.get("input_tokens")?.as_u64()?,
            output: u.get("output_tokens")?.as_u64()?,
            cached: u.get("cached_input_tokens")?.as_u64()?,
        })
    });
    let ran_ms = v
        .get("started_at")
        .and_then(Value::as_str)
        .and_then(iso_ms)
        .zip(v.get("ended_at").and_then(Value::as_str).and_then(iso_ms))
        .and_then(|(a, b)| b.checked_sub(a));
    let denied = v
        .get("warnings")
        .and_then(Value::as_array)
        .map(|ws| {
            ws.iter()
                .filter_map(|w| w.get("message").and_then(Value::as_str))
                .filter(|m| m.starts_with("Tool call denied"))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    Some(Export {
        outcome,
        error_code: error
            .and_then(|e| e.get("code"))
            .and_then(Value::as_str)
            .map(String::from),
        detail: error
            .and_then(|e| e.get("message"))
            .and_then(Value::as_str)
            .or_else(|| v.get("stop_reason").and_then(Value::as_str))
            .unwrap_or("")
            .to_string(),
        exit_code: v.get("exit_code").and_then(Value::as_i64),
        session_id: v
            .get("session_id")
            .and_then(Value::as_str)
            .map(String::from),
        usage,
        cost_usd: v.get("cost_usd").and_then(Value::as_f64),
        ran_ms,
        active_model: v
            .get("config")
            .and_then(|c| c.get("active_model"))
            .and_then(Value::as_str)
            .map(String::from),
        denied,
    })
}

/// The end an export gives, and whether it counts at all: another session's export, or an
/// unknown outcome word, counts for nothing (RG-7). A `finished` export with a non-zero exit
/// code is not the clean finish.
fn export_end(e: &Export, session: &str) -> Option<RunEnd> {
    if e.session_id.as_deref().is_some_and(|s| s != session) {
        return None;
    }
    let word = if e.outcome == "finished" && e.exit_code != Some(0) {
        ""
    } else {
        &e.outcome
    };
    let end = end_of(word, e.error_code.as_deref());
    (end != RunEnd::Undetermined).then_some(end)
}

/// The last run's export when it counts, with its end (RG-7, RG-10).
fn last_counted(vibe: &Path, state: &SessionState) -> Option<(Export, RunEnd)> {
    let path = vibe
        .join("runs")
        .join(state.run.to_string())
        .join("export.json");
    let e = read_export(&path)?;
    let end = export_end(&e, &state.session_id)?;
    Some((e, end))
}

/// The end of the current run: the lease first, then the last run's export (RG-7).
fn session_end(vibe: &Path, state: &SessionState) -> RunEnd {
    if lease::probe(&vibe.join("run.log")) == Probe::Held {
        return RunEnd::Working;
    }
    last_counted(vibe, state)
        .map(|(_, end)| end)
        .unwrap_or(RunEnd::Undetermined)
}

/// The observation words of an end (RG-7): `working` and `finished` as status, the stopped
/// ends as state, `undetermined` as status; `stopped` when Anvil stopped the session (RG-9).
/// RG-253-7: a session Anvil stopped reads `stopped` whatever the end of its last run.
fn words(end: RunEnd, stopped: bool) -> (Option<&'static str>, Option<&'static str>) {
    match end {
        RunEnd::Working => (Some("busy"), None),
        RunEnd::Finished if stopped => (None, Some("stopped")),
        RunEnd::Finished => (Some("idle"), None),
        RunEnd::Interrupted | RunEnd::Budget | RunEnd::Quota | RunEnd::Failed => {
            (None, Some(if stopped { "stopped" } else { "failed" }))
        }
        RunEnd::Undetermined => match stopped {
            true => (None, Some("stopped")),
            false => (Some("undetermined"), None),
        },
    }
}

/// The run report of a session (RG-8).
fn build_report(vibe: &Path, state: &SessionState) -> RunReport {
    let end = session_end(vibe, state);
    let last = last_counted(vibe, state);
    // Every readable export of the session counts for the consumption, whatever its end
    // word (RG-8); another session's export counts for nothing (RG-7).
    let counted: Vec<Export> = (1..=state.run)
        .filter_map(|n| read_export(&vibe.join("runs").join(n.to_string()).join("export.json")))
        .filter(|e| {
            e.session_id
                .as_deref()
                .is_none_or(|s| s == state.session_id.as_str())
        })
        .collect();
    let tokens = counted
        .iter()
        .filter_map(|e| e.usage)
        .fold(None, |acc: Option<Tokens>, t| {
            Some(match acc {
                None => t,
                Some(a) => Tokens {
                    input: a.input + t.input,
                    output: a.output + t.output,
                    cached: a.cached + t.cached,
                },
            })
        });
    let cost_usd = counted
        .iter()
        .filter_map(|e| e.cost_usd)
        .fold(None, |acc: Option<f64>, c| Some(acc.unwrap_or(0.0) + c));
    let ran_ms = counted
        .iter()
        .filter_map(|e| e.ran_ms)
        .fold(None, |acc: Option<u64>, r| Some(acc.unwrap_or(0) + r));
    RunReport {
        end,
        detail: last
            .as_ref()
            .map(|(e, _)| e.detail.clone())
            .unwrap_or_default(),
        answer: answer(vibe),
        model: last
            .as_ref()
            .and_then(|(e, _)| e.active_model.clone())
            .or_else(|| state.model.clone())
            .unwrap_or_default(),
        runs: state.run,
        tokens,
        cost_usd,
        ran_ms,
        denied: counted
            .iter()
            .flat_map(|e| e.denied.iter().cloned())
            .collect(),
    }
}

/// The last run's last assistant message of the run log's tail (RG-8); empty when none.
fn answer(vibe: &Path) -> String {
    const TAIL_BYTES: u64 = 256 * 1024;
    let Some(text) = tail(&vibe.join("run.log"), TAIL_BYTES) else {
        return String::new();
    };
    // The last run's section: everything after the last `--- run ` header.
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .rposition(|l| l.starts_with("--- run "))
        .map(|i| i + 1)
        .unwrap_or(0);
    for line in lines[start..].iter().rev() {
        // The log mixes stdout (one JSON object per line) and stderr: a line can hold a
        // JSON object glued to other text, so the first value of the line is the message.
        let Some(Ok(v)) = serde_json::Deserializer::from_str(line)
            .into_iter::<Value>()
            .next()
        else {
            continue;
        };
        if v.get("type").and_then(Value::as_str) == Some("message")
            && v.get("role").and_then(Value::as_str) == Some("assistant")
            && let Some(content) = v.get("content").and_then(Value::as_array)
        {
            return content
                .iter()
                .filter(|c| c.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|c| c.get("text").and_then(Value::as_str))
                .collect();
        }
    }
    String::new()
}

/// The session id of a `vibe-<id>` reference; `None` unless it is a plain file name (RG-3).
fn id_of(tool_ref: &str) -> Option<String> {
    let id = tool_ref.strip_prefix(REF_PREFIX)?;
    id_is_file_name(id).then(|| id.to_string())
}

/// A JSON object file; `None` when unreadable.
fn read_json(path: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    v.is_object().then_some(v)
}

/// A directory of a session's files, 0700 (RG-3).
fn mkdir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))?;
    private_dir(path)
}

/// 0700 on a directory of a session's files (RG-3).
fn private_dir(path: &Path) -> Result<(), String> {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// A file of a session, 0600 (RG-3).
fn write_file(path: &Path, content: &str) -> Result<(), String> {
    let mut f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(content.as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// A UUID v4 from 16 bytes of `/dev/urandom` (RG-4); the crate is Unix only, no dependency.
/// `None` when `/dev/urandom` cannot be read: never zeros.
fn uuid_v4() -> Option<String> {
    let mut b = [0u8; 16];
    let mut f = std::fs::File::open("/dev/urandom").ok()?;
    f.read_exact(&mut b).ok()?;
    b[6] = (b[6] & 0x0f) | 0x40; // version 4
    b[8] = (b[8] & 0x3f) | 0x80; // variant 1
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Some(format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    ))
}

/// Now, ms since the epoch (the run header's `started`).
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// RG-4's arguments after the session-id/resume pair, in order. The run limits
/// (ST-253 RG-253-1) are argued from `limits`, never from literals.
fn tool_args(
    copy: &str,
    rights: &Rights,
    run_dir: &Path,
    mandate: &Path,
    max_price: &str,
    limits: RunLimits,
) -> Vec<String> {
    let mut a = vec!["--approval-policy".into(), rights.policy.into()];
    for t in &rights.tools {
        a.push("--enabled-tools".into());
        a.push(t.clone());
    }
    a.extend([
        "--workdir".into(),
        copy.into(),
        "--trust".into(),
        "--output".into(),
        "streaming".into(),
        "--output-dir".into(),
        run_dir.display().to_string(),
        "--prompt-file".into(),
        mandate.display().to_string(),
        "--time-limit".into(),
        limits.time_limit_secs.to_string(),
        "--max-tokens".into(),
        limits.max_tokens.to_string(),
        "--max-price".into(),
        max_price.into(),
    ]);
    a
}

/// The run's environment (RG-6): only the kept ambient variables pass, then the `VIBE_*`
/// settings; every other ambient variable is removed through the lease's `Run::Fixed` env
/// list, which is applied last. `shim` (ST-254 RG-254-1) comes first in the PATH, so every
/// cargo the session runs goes through the turn.
fn run_env(
    rights: &Rights,
    mcp: &Value,
    copy: &str,
    shim: Option<&str>,
) -> Vec<(String, Option<String>)> {
    // ponytail: non-UTF-8 variable names are removed lossily; they never carry a token.
    let mut env: Vec<(String, Option<String>)> = std::env::vars_os()
        .filter(|(k, _)| !kept_env(&k.to_string_lossy()))
        .map(|(k, _)| (k.to_string_lossy().into_owned(), None))
        .collect();
    // The lease sets these before the env list; re-assert them here.
    env.extend(
        PROMPT_OFF
            .iter()
            .map(|(k, v)| (k.to_string(), Some(v.to_string()))),
    );
    env.push(("VIBE_TOOLS".into(), Some(rights.tool_settings.to_string())));
    env.push((
        "VIBE_MCP_SERVERS".into(),
        Some(mcp_servers(mcp, copy).to_string()),
    ));
    env.push(("VIBE_OUTSIDE_WORKDIR".into(), Some("deny".into())));
    for k in [
        "VIBE_ENABLE_CONNECTORS",
        "VIBE_ENABLE_SUBAGENTS",
        "VIBE_ENABLE_TELEMETRY",
        "VIBE_ENABLE_UPDATE_CHECKS",
        "VIBE_HEADLESS_KEEP_PROCESSES",
        "VIBE_INCLUDE_COMMIT_SIGNATURE",
    ] {
        env.push((k.into(), Some("false".into())));
    }
    // ST-254 RG-254-1: the shim folder first in the PATH, so the session's cargo takes a
    // turn; the ambient PATH follows it, and the real cargo is found past the shim folder.
    if let Some(shim) = shim {
        let ambient = std::env::var_os("PATH").unwrap_or_default();
        env.push((
            "PATH".into(),
            Some(format!("{shim}:{}", ambient.to_string_lossy())),
        ));
    }
    env
}

impl Launcher for Vibe {
    fn capabilities(&self) -> Vec<Capability> {
        use Capability::*;
        vec![Launch, ReadState, Stop, Resume, ModelEffective]
    }

    /// RG-3, RG-4: refuses before any start on `spec.sandbox`, `spec.tools`, a copy holding
    /// `.vibe`, or an existing `<id>/vibe/`; writes `state.json` (by temporary file then
    /// rename) before the start and again with the group id after it; every write that
    /// follows a start goes through `confirmed`, so an error once the process is started is
    /// `Unconfirmed`.
    /// The arguments are exactly RG-4's, in order: `--session-id <uuid> --model <m>
    /// [--thinking <e>]` (or `--resume <uuid>` alone), `--approval-policy <policy>`, one
    /// `--enabled-tools <name>` per tool of the closed list, then `--workdir`, `--trust`,
    /// `--output streaming`, `--output-dir`, `--prompt-file`, `--time-limit 3600`,
    /// `--max-tokens 20000000`, `--max-price`. The environment is the kept ambient variables
    /// plus `VIBE_TOOLS` (the tool settings), `VIBE_MCP_SERVERS`, `VIBE_OUTSIDE_WORKDIR=deny`
    /// and `false` for `VIBE_ENABLE_CONNECTORS`, `VIBE_ENABLE_SUBAGENTS`,
    /// `VIBE_ENABLE_TELEMETRY`, `VIBE_ENABLE_UPDATE_CHECKS`, `VIBE_HEADLESS_KEEP_PROCESSES`,
    /// `VIBE_INCLUDE_COMMIT_SIGNATURE`; no `VIBE_DEFAULT_APPROVAL_POLICY`, everything else
    /// removed. ST-254 RG-254-1: `spec.turn_shim_dir` comes first in the PATH, at the launch
    /// and at each resume (kept in the state), so the session's cargo takes a turn.
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        // RG-5: refused before any start.
        if spec.sandbox {
            return Err(LaunchError::Refused(
                "a sandbox launch is not a Vibe launch".into(),
            ));
        }
        if spec.tools.is_some() {
            return Err(LaunchError::Refused(
                "a confined launch is not a Vibe launch".into(),
            ));
        }
        if Path::new(&spec.copy).join(".vibe").exists() {
            return Err(LaunchError::Refused(
                "the copy holds a .vibe directory".into(),
            ));
        }
        let id = spec.name.strip_prefix("an-").unwrap_or(&spec.name);
        if !id_is_file_name(id) {
            return Err(LaunchError::Refused(format!(
                "{}: not a session id",
                spec.name
            )));
        }
        let uuid =
            uuid_v4().ok_or_else(|| LaunchError::Refused("cannot read /dev/urandom".into()))?;
        let settings = read_json(&spec.settings_file)
            .ok_or_else(|| LaunchError::Refused(format!("cannot read {}", spec.settings_file)))?;
        let mcp = read_json(&spec.mcp_config)
            .ok_or_else(|| LaunchError::Refused(format!("cannot read {}", spec.mcp_config)))?;
        let rights = rights(&spec.copy, spec.read_only, &settings);
        // `<id>/vibe` is created atomically: an existing directory is the refusal (RG-3).
        let session_dir = self.sessions.join(id);
        std::fs::create_dir_all(&session_dir)
            .map_err(|e| LaunchError::Refused(format!("{}: {e}", session_dir.display())))?;
        private_dir(&session_dir).map_err(LaunchError::Refused)?;
        let vibe = session_dir.join("vibe");
        std::fs::create_dir(&vibe).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => {
                LaunchError::Refused(format!("the session {id} was already launched"))
            }
            _ => LaunchError::Refused(format!("{}: {e}", vibe.display())),
        })?;
        private_dir(&vibe).map_err(LaunchError::Refused)?;
        let runs = vibe.join("runs");
        let run_dir = runs.join("1");
        mkdir(&runs).map_err(LaunchError::Refused)?;
        mkdir(&run_dir).map_err(LaunchError::Refused)?;
        // The lease is taken before any write: it decides a concurrent start (RG-3, RG-10).
        let log = vibe.join("run.log");
        let taken = lease::take(&log).map_err(|e| match e {
            lease::TakeError::Busy => LaunchError::Refused(format!("the run log of {id} is held")),
            lease::TakeError::Unavailable(w) => LaunchError::Refused(w),
        })?;
        // The first state, before the start (RG-3).
        let state = SessionState {
            name: spec.name.clone(),
            session_id: uuid.clone(),
            group: None,
            model: spec.model.clone(),
            effort: spec.effort.clone(),
            max_price: spec.max_budget_usd.clone().unwrap_or_else(|| "0".into()),
            copy: spec.copy.clone(),
            read_only: spec.read_only,
            run: 1,
            stopped: false,
            settings_file: Some(spec.settings_file.clone()),
            mcp_config: Some(spec.mcp_config.clone()),
            turn_shim_dir: spec.turn_shim_dir.clone(),
        };
        write_state(&vibe, &state).map_err(LaunchError::Refused)?;
        // The detached start (RG-3, RG-4): the arguments exactly as RG-4 lists them.
        let mut args = vec!["--session-id".into(), uuid];
        if let Some(m) = &spec.model {
            args.push("--model".into());
            args.push(m.clone());
        }
        if let Some(e) = &spec.effort {
            args.push("--thinking".into());
            args.push(e.clone());
        }
        let reference = format!("{REF_PREFIX}{id}");
        let d = RunLimits::default();
        let limits = RunLimits {
            max_tokens: spec.max_tokens.unwrap_or(d.max_tokens),
            time_limit_secs: spec.time_limit_secs.unwrap_or(d.time_limit_secs),
        };
        self.start(
            taken,
            &vibe,
            &state,
            RunSpec {
                reference: &reference,
                args,
                rights: &rights,
                mcp: &mcp,
                run_dir: &run_dir,
                prompt: spec.prompt.as_deref().unwrap_or(""),
                limits,
                turn_shim_dir: spec.turn_shim_dir.as_deref(),
            },
        )
    }

    /// RG-3, RG-7: every directory of `sessions` that holds `vibe/state.json`, ended ones
    /// included. `tool_ref` and `session_id` are `vibe-<id>`, `name` is the state's `name`.
    /// Words: `working` status `busy`, `finished` status `idle`, `interrupted`/`budget`/
    /// `quota`/`failed` state `failed` (`stopped` when the state says Anvil stopped it),
    /// `undetermined` status `undetermined`.
    fn read(&self, _timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        let entries = match std::fs::read_dir(&self.sessions) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => {
                return Err(ReadError::Failed(format!(
                    "{}: {e}",
                    self.sessions.display()
                )));
            }
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let vibe = path.join("vibe");
            if !vibe.join("state.json").is_file() {
                continue;
            }
            let id = entry.file_name().to_string_lossy().into_owned();
            let reference = format!("{REF_PREFIX}{id}");
            let Some(state) = read_state(&vibe) else {
                // Listed but unreadable: `an-<id>`, undetermined, no cwd (RG-3).
                out.push(Observation {
                    tool_ref: reference.clone(),
                    name: tool_name(&id),
                    status: Some("undetermined".into()),
                    state: None,
                    waiting_for: None,
                    session_id: Some(reference),
                    cwd: None,
                });
                continue;
            };
            let (status, st) = words(session_end(&vibe, &state), state.stopped);
            out.push(Observation {
                tool_ref: reference.clone(),
                name: state.name,
                status: status.map(String::from),
                state: st.map(String::from),
                waiting_for: None,
                session_id: Some(reference),
                cwd: Some(state.copy),
            });
        }
        Ok(out)
    }

    /// RG-9: never signals on a free lease; an error when the lease is held and no group id
    /// was written; then the session reads `stopped` (an undetermined session is settled).
    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        let id = id_of(tool_ref).ok_or_else(|| format!("{tool_ref} is not a Vibe reference"))?;
        let vibe = self.sessions.join(&id).join("vibe");
        let log = vibe.join("run.log");
        // The lease first: never signal on a free lease (RG-9); the state is read after.
        let held = lease::probe(&log) == Probe::Held;
        let mut state = read_state(&vibe).ok_or_else(|| format!("no Vibe session {tool_ref}"))?;
        if held {
            let Some(group) = state.group else {
                return Err(format!(
                    "the lease of {tool_ref} is held but no group id was written"
                ));
            };
            if lease::stop_group(group, &log) == lease::Stop::Survives {
                return Err(format!("the group {group} of {tool_ref} survives the stop"));
            }
        }
        // The session reads `stopped` from now on (RG-9).
        state.stopped = true;
        write_state(&vibe, &state)
    }

    /// RG-10: the lease is taken first and decides (`Refused` while held); same uuid
    /// (`--resume` alone, neither `--model` nor `--thinking`), copy and rights, new run
    /// directory. `state.json` is written before the start (new run number, `group` null)
    /// and again with the group id after it, always by temporary file then rename: a resume
    /// cut in between reads `undetermined`, never the previous run's end, and never signals
    /// the previous group.
    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: RunLimits,
    ) -> Result<Resumed, LaunchError> {
        let id = id_of(reference)
            .ok_or_else(|| LaunchError::Refused(format!("{reference} is not a Vibe reference")))?;
        let vibe = self.sessions.join(&id).join("vibe");
        // A reference without a `state.json` is refused before the lease is taken, so that
        // nothing is created for it (`lease::take` creates the directory and the file).
        if !vibe.join("state.json").is_file() {
            return Err(LaunchError::Refused(format!("no Vibe session {reference}")));
        }
        // The lease is taken first and decides (RG-10).
        let log = vibe.join("run.log");
        let taken = lease::take(&log).map_err(|e| match e {
            lease::TakeError::Busy => {
                LaunchError::Refused(format!("the session {reference} is running"))
            }
            lease::TakeError::Unavailable(w) => LaunchError::Refused(w),
        })?;
        let state = read_state(&vibe)
            .ok_or_else(|| LaunchError::Refused(format!("no Vibe session {reference}")))?;
        let (Some(settings_file), Some(mcp_config)) =
            (state.settings_file.clone(), state.mcp_config.clone())
        else {
            return Err(LaunchError::Refused(format!(
                "the session {reference} does not carry its inputs"
            )));
        };
        let settings = read_json(&settings_file)
            .ok_or_else(|| LaunchError::Refused(format!("cannot read {settings_file}")))?;
        let mcp = read_json(&mcp_config)
            .ok_or_else(|| LaunchError::Refused(format!("cannot read {mcp_config}")))?;
        let rights = rights(&state.copy, state.read_only, &settings);
        // The new run's directory and state, named before the start: no group id, not
        // stopped (RG-10).
        let next = state.next_run();
        let run_dir = vibe.join("runs").join(next.run.to_string());
        mkdir(&run_dir).map_err(LaunchError::Refused)?;
        write_state(&vibe, &next).map_err(LaunchError::Refused)?;
        // `--resume <uuid>` alone: Vibe keeps the model and the thinking (RG-4, RG-10).
        let args = vec!["--resume".into(), state.session_id.clone()];
        match self.start(
            taken,
            &vibe,
            &next,
            RunSpec {
                reference,
                args,
                rights: &rights,
                mcp: &mcp,
                run_dir: &run_dir,
                prompt: message.unwrap_or(""),
                limits,
                turn_shim_dir: next.turn_shim_dir.as_deref(),
            },
        ) {
            Ok(tool_ref) => Ok(Resumed {
                tool_ref,
                copy: false,
            }),
            // The process may have started: the record stays (RG-3).
            Err(e @ LaunchError::Unconfirmed(_)) => Err(e),
            // Nothing started: put the previous state back (RG-10).
            Err(e) => {
                let _ = write_state(&vibe, &state);
                Err(e)
            }
        }
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        let id = id_of(tool_session)?;
        let vibe = self.sessions.join(&id).join("vibe");
        let state = read_state(&vibe)?;
        last_counted(&vibe, &state)
            .and_then(|(e, _)| e.active_model)
            .or(state.model)
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        let id = id_of(tool_session)?;
        let vibe = self.sessions.join(&id).join("vibe");
        // The later of `run.log` and `state.json` (RG-1).
        [vibe.join("run.log"), vibe.join("state.json")]
            .into_iter()
            .filter_map(ms)
            .max()
    }

    fn limit_event(&self, _tool_session: &str) -> Answer<Option<LimitFact>> {
        // Vibe's export carries no window or reset data: never "no limit", the quota end
        // travels in the report instead (RG-7, RG-8).
        Answer::Unread
    }

    /// RG-8: the end from the lease and the last run's export, the last run's last assistant
    /// message of `run.log`, sums over the runs; absent facts stay `None`. `denied` holds
    /// only the warnings that start with `Tool call denied`.
    fn report(&self, tool_ref: &str) -> Answer<RunReport> {
        let Some(id) = id_of(tool_ref) else {
            return Answer::Unread;
        };
        let vibe = self.sessions.join(&id).join("vibe");
        let Some(state) = read_state(&vibe) else {
            return Answer::Unread;
        };
        Answer::Seen(build_report(&vibe, &state))
    }
}

/// Every write that follows a start goes through it (RG-3, RG-10): the reference when the
/// write succeeded, `Unconfirmed` carrying the reason when it failed — the process may have
/// started, never `Refused`.
fn confirmed(reference: &str, written: Result<(), String>) -> Result<String, LaunchError> {
    match written {
        Ok(()) => Ok(reference.to_string()),
        Err(why) => Err(LaunchError::Unconfirmed(why)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings() -> serde_json::Value {
        json!({"permissions": {
            "allow": [
                "mcp__anvil__agents_report",
                "mcp__anvil__kg_search",
                "Bash(cargo test:*)"
            ],
            "deny": ["Bash(gh:*)", "Bash(anvil:*)"]
        }})
    }

    fn allow(read_only: bool) -> Vec<serde_json::Value> {
        let fmt = if read_only {
            "cargo fmt --check"
        } else {
            "cargo fmt"
        };
        let mut prefixes = vec![
            "cat",
            "head",
            "tail",
            "grep",
            "rg",
            "cd",
            "sort",
            "uniq",
            "cut",
            "sed -n",
            "ls",
            "pwd",
            "wc",
            "diff",
            "stat",
            "file",
            "echo",
            "git status",
            "git log",
            "git diff",
            "git show",
            "git ls-files",
            "git blame",
            "git rev-parse",
            fmt,
            "cargo clippy",
            "cargo test",
            "cargo nextest run",
            "cargo build",
            "cargo check",
            "npm test",
            "make",
        ];
        if !read_only {
            // RG-253-15: the coder adds `git cherry-pick` to the write prefixes of rights();
            // this expectation is red until then, so the coder never touches a test.
            prefixes.extend([
                "git add",
                "git commit",
                "git mv",
                "git rm",
                "git cherry-pick",
                "mkdir",
            ]);
        }
        let mut out = Vec::new();
        for p in prefixes {
            out.push(json!(p));
            if let Some(rest) = p.strip_prefix("git ") {
                out.push(json!(format!("git -C /w/copy {rest}")));
            }
        }
        out
    }

    #[test]
    fn rights_of_a_read_write_launch() {
        let r = rights("/w/copy", false, &settings());
        assert_eq!(r.policy, "accept-edits");
        assert_eq!(
            r.tools,
            ["read_file", "bash", "todo", "anvil_*", "write_file", "edit"]
        );
        assert_eq!(
            r.tool_settings,
            json!({
                "bash": {
                    "allowlist": allow(false),
                    "allowlist_extra": [],
                    "denylist": ["gh", "anvil", "git push"]
                },
                "anvil_agents_report": {"permission": "always"},
                "anvil_kg_search": {"permission": "always"}
            })
        );
    }

    #[test]
    fn rights_of_a_read_only_launch() {
        let r = rights("/w/copy", true, &settings());
        assert_eq!(r.policy, "ask");
        assert_eq!(r.tools, ["read_file", "bash", "todo", "anvil_*"]);
        assert_eq!(
            r.tool_settings,
            json!({
                "bash": {
                    "allowlist": allow(true),
                    "allowlist_extra": [],
                    "denylist": ["gh", "anvil", "git push"]
                },
                "anvil_agents_report": {"permission": "always"},
                "anvil_kg_search": {"permission": "always"}
            })
        );
    }

    #[test]
    fn each_bash_denial_becomes_a_prefix_and_git_push_is_always_denied() {
        let s = json!({"permissions": {"allow": [], "deny": ["Bash(docker:*)"]}});
        let r = rights("/w/copy", false, &s);
        assert_eq!(
            r.tool_settings,
            json!({"bash": {
                "allowlist": allow(false),
                "allowlist_extra": [],
                "denylist": ["docker", "git push"]
            }})
        );
    }

    #[test]
    fn a_failed_write_after_the_start_is_unconfirmed() {
        assert_eq!(confirmed("vibe-s-1", Ok(())), Ok("vibe-s-1".to_string()));
        match confirmed("vibe-s-1", Err("disk full".to_string())) {
            Err(LaunchError::Unconfirmed(why)) => assert!(why.contains("disk full"), "{why}"),
            other => panic!("expected Unconfirmed, got {other:?}"),
        }
    }

    // CTDD: RG-252-12
    #[test]
    fn mcp_servers_of_anvil() {
        let mcp = json!({"mcpServers": {"anvil": {
            "command": "/usr/bin/anvil",
            "args": ["mcp", "serve"],
            "env": {"ANVIL_SESSION_TOKEN": "tok"}
        }}});
        assert_eq!(
            mcp_servers(&mcp, "/w/copy"),
            json!([{
                "name": "anvil",
                "transport": "stdio",
                "command": "/usr/bin/anvil",
                "args": ["mcp", "serve"],
                "env": {"ANVIL_SESSION_TOKEN": "tok"},
                "cwd": "/w/copy",
                "tool_timeout_sec": 1800
            }])
        );
        assert_eq!(
            mcp_servers(&json!({"mcpServers": {}}), "/w/copy"),
            json!([])
        );
    }

    #[test]
    fn the_mandate() {
        assert_eq!(
            mandate("/w/copy", "do the thing"),
            "Working copy: /w/copy\n\
             A denied call cannot be approved: do not retry it, report it.\n\
             Run git alone in its shell call: another command after a commit is denied.\n\
             `mcp__anvil__` reads `mcp_anvil.` in this session.\n\
             \n\
             do the thing\n"
        );
        assert_eq!(
            mandate("/w/copy", ""),
            "Working copy: /w/copy\n\
             A denied call cannot be approved: do not retry it, report it.\n\
             Run git alone in its shell call: another command after a commit is denied.\n\
             `mcp__anvil__` reads `mcp_anvil.` in this session.\n"
        );
    }

    #[test]
    fn the_next_run_has_its_number_no_group_and_is_not_stopped() {
        let state = SessionState {
            name: "an-s-1".into(),
            session_id: "uuid-1".into(),
            group: Some(4242),
            model: Some("mistral-large-latest".into()),
            effort: Some("high".into()),
            max_price: "12.5".into(),
            copy: "/w/copy".into(),
            read_only: true,
            run: 3,
            stopped: true,
            settings_file: Some("/w/settings.json".into()),
            mcp_config: Some("/w/mcp.json".into()),
            turn_shim_dir: None,
        };
        let next = state.next_run();
        assert_eq!(next.run, 4);
        assert_eq!(next.group, None);
        assert!(!next.stopped);
        // Every other field is kept: the JSON of both, apart from the three keys.
        let mut before = state.to_json();
        let mut after = next.to_json();
        for v in [&mut before, &mut after] {
            let o = v.as_object_mut().expect("a state is a JSON object");
            for k in ["run", "group", "stopped"] {
                o.remove(k);
            }
        }
        assert_eq!(before, after);
    }

    #[test]
    fn kept_environment() {
        for name in [
            "HOME",
            "PATH",
            "LANG",
            "LC_ALL",
            "LC_CTYPE",
            "LC_MESSAGES",
            "SHELL",
            "TERM",
            "TMPDIR",
            "USER",
            "LOGNAME",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "CARGO_BUILD_JOBS",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "NO_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "no_proxy",
            "SSL_CERT_FILE",
            "SSL_CERT_DIR",
            "NODE_EXTRA_CA_CERTS",
            "GIT_SSL_CAINFO",
            "CURL_CA_BUNDLE",
        ] {
            assert!(kept_env(name), "{name}");
        }
        for name in [
            "GH_TOKEN",
            "ANVIL_SESSION_TOKEN",
            "ANVIL_VIBE",
            "VIBE_DEFAULT_APPROVAL_POLICY",
            "VIBE_TOOLS",
            "VIBE_MCP_SERVERS",
            "AWS_SECRET_ACCESS_KEY",
            "DATABASE_URL",
            "",
            "HOME ",
            "home",
        ] {
            assert!(!kept_env(name), "{name}");
        }
    }
}

// At the top level of the file, not inside `mod tests`: the seal attributes a run by the
// test's last name segment, and an inline module would prefix the symbol (`tests::`).
#[cfg(test)]
// CTDD: RG-253-15
#[test]
fn a_write_session_may_cherry_pick_and_a_read_only_one_may_not() {
    let s = json!({"permissions": {"allow": [], "deny": ["Bash(docker:*)"]}});
    let has = |r: &Rights, prefix: &str| {
        r.tool_settings["bash"]["allowlist"]
            .as_array()
            .expect("an allowlist")
            .contains(&json!(prefix))
    };
    let r = rights("/w/copy", false, &s);
    assert!(
        has(&r, "git cherry-pick"),
        "the write allowlist carries git cherry-pick: {}",
        r.tool_settings["bash"]["allowlist"]
    );
    assert!(
        has(&r, "git -C /w/copy cherry-pick"),
        "with its git -C form: {}",
        r.tool_settings["bash"]["allowlist"]
    );
    let ro = rights("/w/copy", true, &s);
    assert!(
        !has(&ro, "git cherry-pick"),
        "a read-only session keeps today's list: {}",
        ro.tool_settings["bash"]["allowlist"]
    );
    assert!(!has(&ro, "git -C /w/copy cherry-pick"));
    // git push stays always denied
    let denied = |r: &Rights| {
        r.tool_settings["bash"]["denylist"]
            .as_array()
            .expect("a denylist")
            .contains(&json!("git push"))
    };
    assert!(denied(&r));
    assert!(denied(&ro));
}
