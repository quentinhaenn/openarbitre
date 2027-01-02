//! ST-251 T-2 (RG-3..10): the Vibe adapter against a fake `vibe` executable. No real tool, no
//! network. The fake imitates the real facts of `docs/decisions/vibe-headless.md`: it writes
//! `<--output-dir>/export.json` by rename, and with `--output streaming` its stdout is one JSON
//! object per line, the final answer the last assistant `message`, stderr mixed in the same log.
//! Rules: `.ctdd/stories/ST-251/01_sheet.md`.

use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anvil_agents::adapters::vibe::{Vibe, mcp_servers};
use anvil_agents::exec::Probe;
use anvil_agents::launcher::{LaunchError, LaunchSpec, Launcher, Observation, Read, Resumed};
use anvil_agents::lease;
use anvil_agents::provider::{RunEnd, RunReport, Tokens};
use anvil_agents::session::{State, map_observation};
use serde_json::json;

/// Anvil's mcp.json for the session (RG-6): the identity travels inside it.
const MCP_JSON: &str = "{\"mcpServers\":{\"anvil\":{\"command\":\"/usr/bin/anvil\",\"args\":[\"mcp\",\"serve\"],\"env\":{\"ANVIL_SESSION_TOKEN\":\"session-token-1\"}}}}";
/// Anvil's settings.json for the session (RG-5), read for its permissions only.
const SETTINGS_JSON: &str = "{\"permissions\":{\"allow\":[\"mcp__anvil__agents_report\",\"mcp__anvil__kg_search\"],\"deny\":[\"Bash(gh:*)\",\"Bash(anvil:*)\"]}}";

/// The fake's prologue: record the invocation (count, args, env, pid, a copy of the
/// session's `state.json` as it is at the start of the run), then parse the flags into
/// `UUID`, `OUTDIR`, `MODEL`, `PROMPT_FILE` and `RESUME`.
const TEMPLATE: &str = r#"
SCRATCH='__SCRATCH__'
N=$(cat "$SCRATCH/count" 2>/dev/null || echo 0)
N=$((N+1))
echo "$N" > "$SCRATCH/count"
echo "$$" > "$SCRATCH/pids/$N.pid"
cp "$SCRATCH/sessions/s-1/vibe/state.json" "$SCRATCH/state-$N.json" 2>/dev/null || true
printf '%s\n' "$@" > "$SCRATCH/args.tmp" && mv "$SCRATCH/args.tmp" "$SCRATCH/args-$N.txt"
env > "$SCRATCH/env.tmp" && mv "$SCRATCH/env.tmp" "$SCRATCH/env-$N.txt"
UUID=''; OUTDIR=''; MODEL=''; PROMPT_FILE=''; RESUME=0
while [ $# -gt 0 ]; do
  case "$1" in
    --session-id) UUID="$2"; shift 2;;
    --resume) UUID="$2"; RESUME=1; shift 2;;
    --output-dir) OUTDIR="$2"; shift 2;;
    --model) MODEL="$2"; shift 2;;
    --prompt-file) PROMPT_FILE="$2"; shift 2;;
    *) shift;;
  esac
done
"#;

/// Writes the export template (`__UUID__` expanded) by rename, as real Vibe does.
const WRITE_EXPORT: &str = r#"
sed "s/__UUID__/$UUID/g" "$SCRATCH/export-template.json" > "$OUTDIR/export.json.tmp"
mv "$OUTDIR/export.json.tmp" "$OUTDIR/export.json"
"#;

/// A scratch directory holding a fake `vibe`, Anvil's per-session inputs and a copy;
/// removed on drop, its recorded processes killed.
struct Fake {
    dir: PathBuf,
    exe: PathBuf,
    sessions: PathBuf,
    copy: PathBuf,
}

impl Fake {
    /// `body` is the sh run after the prologue.
    fn new(tag: &str, body: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("an-st251-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("pids")).unwrap();
        std::fs::create_dir_all(dir.join("sessions/s-1")).unwrap();
        std::fs::create_dir_all(dir.join("copy")).unwrap();
        std::fs::write(dir.join("sessions/s-1/mcp.json"), MCP_JSON).unwrap();
        std::fs::write(dir.join("sessions/s-1/settings.json"), SETTINGS_JSON).unwrap();
        let exe = dir.join("vibe");
        let script = format!(
            "#!/bin/sh\n{}\n{body}\n",
            TEMPLATE.replace("__SCRATCH__", &dir.display().to_string())
        );
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        Fake {
            exe,
            sessions: dir.join("sessions"),
            copy: dir.join("copy"),
            dir,
        }
    }

    /// Wraps an existing scratch directory (the ambient child process).
    fn open(dir: PathBuf) -> Self {
        Fake {
            exe: dir.join("vibe"),
            sessions: dir.join("sessions"),
            copy: dir.join("copy"),
            dir,
        }
    }

    fn adapter(&self) -> Vibe {
        Vibe::new(self.exe.display().to_string(), self.sessions.clone())
    }

    fn spec(&self) -> LaunchSpec {
        LaunchSpec {
            name: "an-s-1".into(),
            copy: self.copy.display().to_string(),
            model: Some("mistral-test".into()),
            effort: Some("high".into()),
            settings_file: self
                .sessions
                .join("s-1/settings.json")
                .display()
                .to_string(),
            mcp_config: self.sessions.join("s-1/mcp.json").display().to_string(),
            prompt: Some("do the thing".into()),
            max_budget_usd: Some("2.50".into()),
            ..LaunchSpec::default()
        }
    }

    fn vibe_dir(&self, id: &str) -> PathBuf {
        self.sessions.join(id).join("vibe")
    }

    fn state_path(&self, id: &str) -> PathBuf {
        self.vibe_dir(id).join("state.json")
    }

    fn run_log(&self, id: &str) -> PathBuf {
        self.vibe_dir(id).join("run.log")
    }

    fn run_dir(&self, id: &str, n: u32) -> PathBuf {
        self.vibe_dir(id).join("runs").join(n.to_string())
    }

    fn count(&self) -> usize {
        std::fs::read_to_string(self.dir.join("count"))
            .ok()
            .and_then(|t| t.trim().parse().ok())
            .unwrap_or(0)
    }

    fn args(&self, n: usize) -> Vec<String> {
        std::fs::read_to_string(self.dir.join(format!("args-{n}.txt")))
            .unwrap()
            .lines()
            .map(String::from)
            .collect()
    }

    fn env(&self, n: usize) -> HashMap<String, String> {
        std::fs::read_to_string(self.dir.join(format!("env-{n}.txt")))
            .unwrap()
            .lines()
            .filter_map(|l| {
                l.split_once('=')
                    .map(|(k, v)| (k.to_string(), v.to_string()))
            })
            .collect()
    }

    fn state(&self, id: &str) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(self.state_path(id)).unwrap()).unwrap()
    }

    /// The state when it exists and parses (for wait loops).
    fn state_opt(&self, id: &str) -> Option<serde_json::Value> {
        std::fs::read_to_string(self.state_path(id))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
    }

    /// Writes a session by hand: `state.json`, `run.log`, and `runs/<n>/` with an optional
    /// `export.json` (`None`: the run directory exists, the export does not).
    fn craft(&self, id: &str, state: &str, run_log: &str, runs: &[(&str, Option<String>)]) {
        let v = self.vibe_dir(id);
        std::fs::create_dir_all(v.join("runs")).unwrap();
        std::fs::write(v.join("state.json"), state).unwrap();
        std::fs::write(v.join("run.log"), run_log).unwrap();
        for (n, export) in runs {
            let d = v.join("runs").join(n);
            std::fs::create_dir_all(&d).unwrap();
            if let Some(e) = export {
                std::fs::write(d.join("export.json"), e).unwrap();
            }
        }
    }

    fn set_export_template(&self, value: serde_json::Value) {
        std::fs::write(self.dir.join("export-template.json"), value.to_string()).unwrap();
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        if let Ok(entries) = std::fs::read_dir(self.dir.join("pids")) {
            for e in entries.flatten() {
                if let Ok(pid) = std::fs::read_to_string(e.path()) {
                    let _ = Command::new("kill")
                        .args(["-KILL", "--", &format!("-{}", pid.trim())])
                        .status();
                }
            }
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Waits on a condition (a file, the lease) with a bounded loop, never a bare sleep.
fn wait_for(what: &str, f: impl Fn() -> bool) {
    let t0 = Instant::now();
    while !f() {
        if t0.elapsed() > Duration::from_secs(10) {
            panic!("timed out waiting for {what}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_lease_free(f: &Fake, id: &str) {
    wait_for("the lease to free", || {
        lease::probe(&f.run_log(id)) == Probe::Free
    });
}

fn is_uuid_v4(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    let lens = [8usize, 4, 4, 4, 12];
    if parts.len() != 5
        || !parts.iter().zip(lens).all(|(p, l)| {
            p.len() == l
                && p.chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        })
    {
        return false;
    }
    parts[2].starts_with('4') && matches!(parts[3].as_bytes()[0], b'8' | b'9' | b'a' | b'b')
}

fn state_json(
    f: &Fake,
    id: &str,
    uuid: &str,
    group: Option<i64>,
    run: u32,
    stopped: bool,
) -> String {
    let group = group
        .map(|g| g.to_string())
        .unwrap_or_else(|| "null".into());
    format!(
        "{{\"name\":\"an-{id}\",\"session_id\":\"{uuid}\",\"group\":{group},\"model\":\"mistral-test\",\"effort\":\"high\",\"max_price\":\"2.50\",\"copy\":\"{}\",\"read_only\":false,\"run\":{run},\"stopped\":{stopped}}}",
        f.copy.display()
    )
}

fn base_export(uuid: &str) -> serde_json::Value {
    json!({
        "schema_version": 1,
        "session_id": uuid,
        "outcome": "finished",
        "stop_reason": null,
        "error": null,
        "exit_code": 0,
        "usage": {"input_tokens": 100, "output_tokens": 20, "cached_input_tokens": 60, "total_tokens": 120},
        "cost_usd": 0.5,
        "steps": 2,
        "started_at": "2026-12-30T10:00:00Z",
        "ended_at": "2026-12-30T10:00:05Z",
        "config": {"active_model": "mistral-test"},
        "warnings": []
    })
}

fn answer_line(text: &str) -> String {
    format!(
        "{{\"type\":\"message\",\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"{text}\"}}]}}"
    )
}

/// `cwd` is the session's copy: Vibe caches the tools of a server under its command, arguments
/// and folder, never its token (ST-252, docs/decisions/vibe-headless.md).
fn expected_mcp_servers(copy: &str) -> serde_json::Value {
    json!([{
        "name": "anvil",
        "transport": "stdio",
        "command": "/usr/bin/anvil",
        "args": ["mcp", "serve"],
        "env": {"ANVIL_SESSION_TOKEN": "session-token-1"},
        "cwd": copy,
        "tool_timeout_sec": 1800
    }])
}

/// The observation of `vibe-<id>`, its mapped session state, and its report.
fn observe(f: &Fake, id: &str) -> (Observation, (State, bool), RunReport) {
    let adapter = f.adapter();
    let seen = adapter.read(Duration::ZERO).unwrap();
    let o = seen
        .iter()
        .find(|o| o.tool_ref == format!("vibe-{id}"))
        .unwrap_or_else(|| panic!("no observation for vibe-{id}: {seen:?}"))
        .clone();
    let mapped = map_observation(
        o.status.as_deref(),
        o.state.as_deref(),
        o.waiting_for.as_deref(),
        None,
    );
    let report = match adapter.report(&format!("vibe-{id}")) {
        Read::Seen(r) => r,
        Read::Unread => panic!("report of vibe-{id} is unread"),
    };
    (o, mapped, report)
}

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

// --- RG-7: every row, observed through read() + map_observation and report() ---------------

#[test]
fn rg7_working_lease_held_even_with_an_export() {
    let f = Fake::new("rg7-working", "exit 0");
    let mut e = base_export("UUID-1");
    e["warnings"] = json!([{"message": "w", "source": "s"}]);
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    let _taken = lease::take(&f.run_log("s-1")).unwrap();
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("busy"));
    assert_eq!(o.state, None);
    assert_eq!(mapped, (State::Active, false));
    assert_eq!(report.end, RunEnd::Working);
}

#[test]
fn rg7_finished() {
    let f = Fake::new("rg7-finished", "exit 0");
    let mut e = base_export("UUID-1");
    e["warnings"] = json!([
        {
            "message": "Tool call denied: file_system.bash (needs approval, which a headless run cannot give)",
            "source": "file_system.bash"
        },
        // not a denial: left out of `denied` (RG-8)
        {"message": "a plain warning", "source": "file_system.read"}
    ]);
    let log = format!(
        "--- run 1 ---\n{}\na line on stderr\n",
        answer_line("the answer")
    );
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        &log,
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("idle"));
    assert_eq!(o.state, None);
    assert_eq!(mapped, (State::Inactive, false));
    assert_eq!(report.end, RunEnd::Finished);
    assert_eq!(report.detail, "");
    assert_eq!(report.answer, "the answer");
    assert_eq!(report.model, "mistral-test");
    assert_eq!(report.runs, 1);
    assert_eq!(
        report.tokens,
        Some(Tokens {
            input: 100,
            output: 20,
            cached: 60
        })
    );
    assert_eq!(report.cost_usd, Some(0.5));
    assert_eq!(report.ran_ms, Some(5000));
    assert_eq!(
        report.denied,
        ["Tool call denied: file_system.bash (needs approval, which a headless run cannot give)"]
    );
}

#[test]
fn rg7_interrupted() {
    let f = Fake::new("rg7-interrupted", "exit 0");
    let mut e = base_export("UUID-1");
    e["outcome"] = json!("terminated");
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status, None);
    assert_eq!(o.state.as_deref(), Some("failed"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Interrupted);
}

#[test]
fn rg7_stopped_by_anvil_reads_stopped() {
    let f = Fake::new("rg7-stopped", "exit 0");
    let mut e = base_export("UUID-1");
    e["outcome"] = json!("aborted");
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, true),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Interrupted);
}

#[test]
fn rg7_budget() {
    let f = Fake::new("rg7-budget", "exit 0");
    let mut e = base_export("UUID-1");
    e["outcome"] = json!("turn_limit");
    e["stop_reason"] = json!("turn limit reached");
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("failed"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Budget);
    assert_eq!(report.detail, "turn limit reached");
}

#[test]
fn rg7_quota() {
    let f = Fake::new("rg7-quota", "exit 0");
    let mut e = base_export("UUID-1");
    // the real word of a failed run; the quota row precedes the failed row (RG-7)
    e["outcome"] = json!("infrastructure_failure");
    e["error"] = json!({"message": "Usage limit reached", "code": "usage_limit"});
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("failed"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Quota);
    assert_eq!(report.detail, "Usage limit reached");
}

#[test]
fn rg7_failed_usage_error() {
    let f = Fake::new("rg7-failed", "exit 0");
    // A run that could not start: session_id, usage, cost_usd and config are null (RG-7).
    let e = json!({
        "schema_version": 1,
        "session_id": null,
        "outcome": "usage_error",
        "stop_reason": null,
        "error": {"message": "Unknown model: x", "code": null},
        "exit_code": 1,
        "usage": null,
        "cost_usd": null,
        "steps": 0,
        "started_at": "2026-12-30T10:00:00Z",
        "ended_at": "2026-12-30T10:00:05Z",
        "config": null,
        "warnings": []
    });
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("failed"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Failed);
    assert_eq!(report.detail, "Unknown model: x");
    assert_eq!(report.tokens, None);
    assert_eq!(report.cost_usd, None);
    assert_eq!(report.model, "mistral-test");
    assert_eq!(report.ran_ms, Some(5000));
    assert_eq!(report.answer, "");
    assert!(report.denied.is_empty());
}

#[test]
fn rg7_undetermined_cases() {
    let f = Fake::new("rg7-undetermined", "exit 0");
    // no readable export: counts for nothing
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "--- run 1 ---\n",
        &[("1", None)],
    );
    // a corrupt export: counts for nothing
    f.craft(
        "s-2",
        &state_json(&f, "s-2", "UUID-2", Some(4242), 1, false),
        "",
        &[("1", Some("this is not json".into()))],
    );
    // an export of another session: counts for nothing
    f.craft(
        "s-3",
        &state_json(&f, "s-3", "UUID-3", Some(4242), 1, false),
        "",
        &[("1", Some(base_export("UUID-OTHER").to_string()))],
    );
    // an unknown outcome word of the same session: the end stays undetermined, the
    // consumption still counts (RG-8)
    let mut e = base_export("UUID-4");
    e["outcome"] = json!("mystery");
    e["warnings"] = json!([{"message": "Tool call denied: four", "source": "file_system.bash"}]);
    f.craft(
        "s-4",
        &state_json(&f, "s-4", "UUID-4", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    // a finished export with a non-zero exit code is not the clean finish (RG-7)
    let mut e = base_export("UUID-5");
    e["exit_code"] = json!(2);
    f.craft(
        "s-5",
        &state_json(&f, "s-5", "UUID-5", Some(4242), 1, false),
        "",
        &[("1", Some(e.to_string()))],
    );
    for id in ["s-1", "s-2", "s-3", "s-4", "s-5"] {
        let (o, mapped, report) = observe(&f, id);
        assert_eq!(o.status.as_deref(), Some("undetermined"), "{id}");
        assert_eq!(o.state, None, "{id}");
        assert_eq!(mapped, (State::Unknown, true), "{id}");
        assert_eq!(report.end, RunEnd::Undetermined, "{id}");
        assert_eq!(report.model, "mistral-test", "{id}");
    }
    // no export, a corrupt one, another session's: nothing counts
    for id in ["s-1", "s-2", "s-3"] {
        let (_, _, report) = observe(&f, id);
        assert_eq!(report.tokens, None, "{id}");
        assert_eq!(report.cost_usd, None, "{id}");
        assert_eq!(report.ran_ms, None, "{id}");
        assert!(report.denied.is_empty(), "{id}");
    }
    // the unknown word of the same session still counts for the consumption (RG-8)
    let (_, _, report) = observe(&f, "s-4");
    assert_eq!(
        report.tokens,
        Some(Tokens {
            input: 100,
            output: 20,
            cached: 60
        })
    );
    assert_eq!(report.cost_usd, Some(0.5));
    assert_eq!(report.ran_ms, Some(5000));
    assert_eq!(report.denied, ["Tool call denied: four"]);
}

#[test]
fn run_2_without_export_reads_undetermined_with_run_1_tokens() {
    let f = Fake::new("rg7-run2", "exit 0");
    // run 2 is the current run and has no export; run 1 finished (RG-10: a resume cut in
    // between reads undetermined, never the previous run's end)
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 2, false),
        "",
        &[("1", Some(base_export("UUID-1").to_string())), ("2", None)],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("undetermined"));
    assert_eq!(mapped, (State::Unknown, true));
    assert_eq!(report.end, RunEnd::Undetermined);
    assert_eq!(report.runs, 2);
    // the consumption of the runs that have an export: run 1's
    assert_eq!(
        report.tokens,
        Some(Tokens {
            input: 100,
            output: 20,
            cached: 60
        })
    );
}

#[test]
fn a_killed_process_without_export_is_undetermined() {
    let f = Fake::new("killed", "sleep 30");
    let adapter = f.adapter();
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the group id", || {
        f.state_opt("s-1")
            .and_then(|s| s["group"].as_i64())
            .is_some()
    });
    let group = f.state("s-1")["group"].as_i64().unwrap();
    let status = Command::new("kill")
        .args(["-KILL", "--", &format!("-{group}")])
        .status()
        .unwrap();
    assert!(status.success());
    wait_lease_free(&f, "s-1");
    assert!(!f.run_dir("s-1", 1).join("export.json").exists());
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("undetermined"));
    assert_eq!(mapped, (State::Unknown, true));
    assert_eq!(report.end, RunEnd::Undetermined);
}

// --- RG-3, RG-4: the launch -----------------------------------------------------------------

#[test]
fn exact_arguments_and_state() {
    let f = Fake::new("args", "exit 0");
    let adapter = f.adapter();
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    let state = f.state("s-1");
    let uuid = state["session_id"].as_str().unwrap().to_string();
    assert!(is_uuid_v4(&uuid), "{uuid}");
    assert_eq!(state["name"], json!("an-s-1"));
    assert_eq!(state["run"], json!(1));
    assert_eq!(state["model"], json!("mistral-test"));
    assert_eq!(state["effort"], json!("high"));
    assert_eq!(state["max_price"], json!("2.50"));
    assert_eq!(state["copy"], json!(f.copy.display().to_string()));
    assert_eq!(state["read_only"], json!(false));
    assert_eq!(state["stopped"], json!(false));
    assert!(state["group"].as_i64().is_some(), "{state}");
    // the fake's copy of the state, taken at its start: already run 1, and its group is
    // null or the fake's own pid (the pre-start write, or the post-start one that won the race)
    let pid = std::fs::read_to_string(f.dir.join("pids/1.pid"))
        .unwrap()
        .trim()
        .parse::<i64>()
        .unwrap();
    let copied: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(f.dir.join("state-1.json")).unwrap())
            .unwrap();
    assert_eq!(copied["run"], json!(1));
    assert!(
        copied["group"].is_null() || copied["group"].as_i64() == Some(pid),
        "{copied}"
    );
    let run_dir = f.run_dir("s-1", 1).display().to_string();
    let mandate = f.run_dir("s-1", 1).join("mandate.md").display().to_string();
    let copy = f.copy.display().to_string();
    let expected: Vec<String> = [
        "--session-id",
        uuid.as_str(),
        "--model",
        "mistral-test",
        "--thinking",
        "high",
        "--approval-policy",
        "accept-edits",
        "--enabled-tools",
        "read_file",
        "--enabled-tools",
        "bash",
        "--enabled-tools",
        "todo",
        "--enabled-tools",
        "anvil_*",
        "--enabled-tools",
        "write_file",
        "--enabled-tools",
        "edit",
        "--workdir",
        copy.as_str(),
        "--trust",
        "--output",
        "streaming",
        "--output-dir",
        run_dir.as_str(),
        "--prompt-file",
        mandate.as_str(),
        "--time-limit",
        "3600",
        "--max-tokens",
        "20000000",
        "--max-price",
        "2.50",
    ]
    .map(String::from)
    .to_vec();
    let args = f.args(1);
    assert_eq!(args, expected);
    // the exact policy value, and no approving policy ever
    let p = args
        .iter()
        .position(|a| a == "--approval-policy")
        .expect("--approval-policy");
    assert_eq!(args[p + 1], "accept-edits");
    for a in &args {
        let low = a.to_lowercase();
        assert!(
            !low.contains("auto-approve")
                && !low.contains("smart-approve")
                && !low.contains("--auto-approve")
                && !low.contains("--yolo"),
            "{a}"
        );
    }
}

#[test]
fn default_arguments() {
    let f = Fake::new("args-default", "exit 0");
    let adapter = f.adapter();
    let mut spec = f.spec();
    spec.effort = None;
    spec.max_budget_usd = None;
    spec.prompt = None;
    assert_eq!(adapter.launch(&spec), Ok("vibe-s-1".into()));
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    let uuid = f.state("s-1")["session_id"].as_str().unwrap().to_string();
    let run_dir = f.run_dir("s-1", 1).display().to_string();
    let mandate = f.run_dir("s-1", 1).join("mandate.md").display().to_string();
    let copy = f.copy.display().to_string();
    let expected: Vec<String> = [
        "--session-id",
        uuid.as_str(),
        "--model",
        "mistral-test",
        "--approval-policy",
        "accept-edits",
        "--enabled-tools",
        "read_file",
        "--enabled-tools",
        "bash",
        "--enabled-tools",
        "todo",
        "--enabled-tools",
        "anvil_*",
        "--enabled-tools",
        "write_file",
        "--enabled-tools",
        "edit",
        "--workdir",
        copy.as_str(),
        "--trust",
        "--output",
        "streaming",
        "--output-dir",
        run_dir.as_str(),
        "--prompt-file",
        mandate.as_str(),
        "--time-limit",
        "3600",
        "--max-tokens",
        "20000000",
        "--max-price",
        "0",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(f.args(1), expected);
}

#[test]
fn the_mandate_file() {
    let f = Fake::new("mandate", "exit 0");
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the mandate", || {
        f.run_dir("s-1", 1).join("mandate.md").exists()
    });
    let expected = format!(
        "Working copy: {}\n\
         A denied call cannot be approved: do not retry it, report it.\n\
         Run git alone in its shell call: another command after a commit is denied.\n\
         `mcp__anvil__` reads `mcp_anvil.` in this session.\n\
         \n\
         do the thing\n",
        f.copy.display()
    );
    assert_eq!(
        std::fs::read_to_string(f.run_dir("s-1", 1).join("mandate.md")).unwrap(),
        expected
    );
}

#[test]
fn the_files_are_0600_and_the_directories_0700() {
    let f = Fake::new("modes", "exit 0");
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the group id", || {
        f.state_opt("s-1")
            .and_then(|s| s["group"].as_i64())
            .is_some()
    });
    assert_eq!(mode(&f.vibe_dir("s-1")), 0o700);
    assert_eq!(mode(&f.vibe_dir("s-1").join("runs")), 0o700);
    assert_eq!(mode(&f.run_dir("s-1", 1)), 0o700);
    assert_eq!(mode(&f.state_path("s-1")), 0o600);
    assert_eq!(mode(&f.run_log("s-1")), 0o600);
    assert_eq!(mode(&f.run_dir("s-1", 1).join("mandate.md")), 0o600);
}

#[test]
fn the_detached_process_outlives_the_adapter_value() {
    let f = Fake::new("detached", "sleep 30");
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the pid file", || f.dir.join("pids/1.pid").exists());
    wait_for("the group id", || {
        f.state_opt("s-1")
            .and_then(|s| s["group"].as_i64())
            .is_some()
    });
    let pid = std::fs::read_to_string(f.dir.join("pids/1.pid"))
        .unwrap()
        .trim()
        .to_string();
    // its own process group
    assert_eq!(
        f.state("s-1")["group"].as_i64().unwrap(),
        pid.parse::<i64>().unwrap()
    );
    drop(adapter);
    assert_eq!(lease::probe(&f.run_log("s-1")), Probe::Held);
    assert!(
        Command::new("kill")
            .args(["-0", &pid])
            .status()
            .unwrap()
            .success(),
        "the run did not outlive the adapter"
    );
    let (o, _, report) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("busy"));
    assert_eq!(report.end, RunEnd::Working);
}

#[test]
fn a_second_launch_of_the_same_id_is_refused_without_a_second_process() {
    let f = Fake::new("second", "sleep 30");
    let adapter = f.adapter();
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the first process", || f.count() == 1);
    assert!(matches!(
        adapter.launch(&f.spec()),
        Err(LaunchError::Refused(_))
    ));
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(3) {
        assert_eq!(f.count(), 1, "a second process started");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_sandbox_launch_is_refused_and_starts_nothing() {
    let f = Fake::new("refuse-sandbox", "exit 0");
    let adapter = f.adapter();
    let mut spec = f.spec();
    spec.sandbox = true;
    assert!(matches!(
        adapter.launch(&spec),
        Err(LaunchError::Refused(_))
    ));
    assert!(!f.vibe_dir("s-1").exists());
    assert!(!f.dir.join("count").exists());
}

#[test]
fn a_confined_launch_is_refused_and_starts_nothing() {
    let f = Fake::new("refuse-tools", "exit 0");
    let adapter = f.adapter();
    let mut spec = f.spec();
    spec.tools = Some("read_file".into());
    assert!(matches!(
        adapter.launch(&spec),
        Err(LaunchError::Refused(_))
    ));
    assert!(!f.vibe_dir("s-1").exists());
    assert!(!f.dir.join("count").exists());
}

#[test]
fn a_copy_holding_dot_vibe_is_refused_and_starts_nothing() {
    let f = Fake::new("refuse-dotvibe", "exit 0");
    std::fs::create_dir_all(f.copy.join(".vibe")).unwrap();
    let adapter = f.adapter();
    assert!(matches!(
        adapter.launch(&f.spec()),
        Err(LaunchError::Refused(_))
    ));
    assert!(!f.vibe_dir("s-1").exists());
    assert!(!f.dir.join("count").exists());
}

// --- RG-5, RG-6: rights and environment, observed in the run's env --------------------------

fn allow_prefixes(env: &HashMap<String, String>) -> Vec<String> {
    let ts: serde_json::Value =
        serde_json::from_str(env.get("VIBE_TOOLS").expect("VIBE_TOOLS")).unwrap();
    ts["bash"]["allowlist"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

/// The values of the repeated flag `flag` in `args`.
fn flag_values(args: &[String], flag: &str) -> Vec<String> {
    args.iter()
        .zip(args.iter().skip(1))
        .filter(|(a, _)| a.as_str() == flag)
        .map(|(_, v)| v.clone())
        .collect()
}

/// The seven `VIBE_*` settings of RG-5 with their literal values, and no other `VIBE_*`
/// variable but those, `VIBE_TOOLS` and `VIBE_MCP_SERVERS`.
fn assert_vibe_settings(env: &HashMap<String, String>) {
    for (k, v) in [
        ("VIBE_OUTSIDE_WORKDIR", "deny"),
        ("VIBE_ENABLE_CONNECTORS", "false"),
        ("VIBE_ENABLE_SUBAGENTS", "false"),
        ("VIBE_ENABLE_TELEMETRY", "false"),
        ("VIBE_ENABLE_UPDATE_CHECKS", "false"),
        ("VIBE_HEADLESS_KEEP_PROCESSES", "false"),
        ("VIBE_INCLUDE_COMMIT_SIGNATURE", "false"),
    ] {
        assert_eq!(env.get(k).map(String::as_str), Some(v), "{k}");
    }
    let mut vibe: Vec<&str> = env
        .keys()
        .filter(|k| k.starts_with("VIBE_"))
        .map(String::as_str)
        .collect();
    vibe.sort_unstable();
    assert_eq!(
        vibe,
        [
            "VIBE_ENABLE_CONNECTORS",
            "VIBE_ENABLE_SUBAGENTS",
            "VIBE_ENABLE_TELEMETRY",
            "VIBE_ENABLE_UPDATE_CHECKS",
            "VIBE_HEADLESS_KEEP_PROCESSES",
            "VIBE_INCLUDE_COMMIT_SIGNATURE",
            "VIBE_MCP_SERVERS",
            "VIBE_OUTSIDE_WORKDIR",
            "VIBE_TOOLS",
        ]
    );
}

// CTDD: RG-252-12
#[test]
fn the_rights_of_a_read_write_launch_reach_the_run() {
    let f = Fake::new("rights-rw", "exit 0");
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    wait_for("the env dump", || f.dir.join("env-1.txt").exists());
    let args = f.args(1);
    // the policy and the closed list travel as flags
    let p = args
        .iter()
        .position(|a| a == "--approval-policy")
        .expect("--approval-policy");
    assert_eq!(args[p + 1], "accept-edits");
    assert_eq!(
        flag_values(&args, "--enabled-tools"),
        ["read_file", "bash", "todo", "anvil_*", "write_file", "edit"]
    );
    let env = f.env(1);
    let ts: serde_json::Value =
        serde_json::from_str(env.get("VIBE_TOOLS").expect("VIBE_TOOLS")).unwrap();
    assert_eq!(ts["bash"]["denylist"], json!(["gh", "anvil", "git push"]));
    assert_eq!(ts["bash"]["allowlist_extra"], json!([]));
    assert_eq!(ts["anvil_agents_report"], json!({"permission": "always"}));
    assert_eq!(ts["anvil_kg_search"], json!({"permission": "always"}));
    let allow = allow_prefixes(&env);
    let copy = f.copy.display().to_string();
    for want in [
        "git status".to_string(),
        format!("git -C {copy} status"),
        "git ls-files".to_string(),
        "git blame".to_string(),
        "cd".to_string(),
        "sort".to_string(),
        "uniq".to_string(),
        "cut".to_string(),
        "sed -n".to_string(),
        "git add".to_string(),
        format!("git -C {copy} add"),
        "mkdir".to_string(),
        "cargo fmt".to_string(),
        "cargo test".to_string(),
        "cat".to_string(),
    ] {
        assert!(
            allow.contains(&want),
            "missing prefix {want:?} in {allow:?}"
        );
    }
    for unwanted in ["find", "git branch", "cargo fmt --check"] {
        assert!(
            !allow.contains(&unwanted.to_string()),
            "allows {unwanted:?}"
        );
    }
    assert_vibe_settings(&env);
    let mcp: serde_json::Value =
        serde_json::from_str(env.get("VIBE_MCP_SERVERS").expect("VIBE_MCP_SERVERS")).unwrap();
    assert_eq!(mcp, expected_mcp_servers(&copy));
}

#[test]
fn the_rights_of_a_read_only_launch_reach_the_run() {
    let f = Fake::new("rights-ro", "exit 0");
    let adapter = f.adapter();
    let mut spec = f.spec();
    spec.read_only = true;
    adapter.launch(&spec).unwrap();
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    wait_for("the env dump", || f.dir.join("env-1.txt").exists());
    let args = f.args(1);
    let p = args
        .iter()
        .position(|a| a == "--approval-policy")
        .expect("--approval-policy");
    assert_eq!(args[p + 1], "ask");
    assert_eq!(
        flag_values(&args, "--enabled-tools"),
        ["read_file", "bash", "todo", "anvil_*"]
    );
    let env = f.env(1);
    let ts: serde_json::Value =
        serde_json::from_str(env.get("VIBE_TOOLS").expect("VIBE_TOOLS")).unwrap();
    assert_eq!(ts["bash"]["denylist"], json!(["gh", "anvil", "git push"]));
    let allow = allow_prefixes(&env);
    let copy = f.copy.display().to_string();
    assert!(allow.contains(&format!("git -C {copy} status")));
    assert!(allow.contains(&"cargo fmt --check".to_string()));
    for unwanted in [
        "git add",
        "git commit",
        "git mv",
        "git rm",
        "mkdir",
        "cargo fmt",
    ] {
        assert!(
            !allow.contains(&unwanted.to_string()),
            "read-only run allows {unwanted:?}"
        );
    }
    assert_vibe_settings(&env);
}

// CTDD: RG-252-12
#[test]
fn ambient_tokens_never_reach_the_run() {
    if std::env::var("ANVIL_ST251_AMBIENT_CHILD").is_ok() {
        ambient_child();
        return;
    }
    let f = Fake::new("ambient", "exit 0");
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "ambient_tokens_never_reach_the_run",
            "--nocapture",
        ])
        .env("ANVIL_ST251_AMBIENT_CHILD", "1")
        .env("ANVIL_ST251_SCRATCH", &f.dir)
        .env("GH_TOKEN", "gh-secret")
        .env("ANVIL_SESSION_TOKEN", "anvil-secret")
        .env("VIBE_DEFAULT_APPROVAL_POLICY", "always")
        .env("AWS_SECRET_ACCESS_KEY", "aws-secret")
        .env("HTTP_PROXY", "http://proxy:8080")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "child failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Runs inside the child process, with the ambient variables set.
fn ambient_child() {
    let f = Fake::open(PathBuf::from(std::env::var("ANVIL_ST251_SCRATCH").unwrap()));
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the env dump", || f.dir.join("env-1.txt").exists());
    let env = f.env(1);
    // only the proxy arrives among the ambient variables
    assert_eq!(
        env.get("HTTP_PROXY").map(String::as_str),
        Some("http://proxy:8080")
    );
    for absent in [
        "GH_TOKEN",
        "ANVIL_SESSION_TOKEN",
        "AWS_SECRET_ACCESS_KEY",
        "ANVIL_VIBE",
        "ANVIL_ST251_AMBIENT_CHILD",
        "VIBE_DEFAULT_APPROVAL_POLICY",
    ] {
        assert!(!env.contains_key(absent), "{absent} reached the run");
    }
    // no ambient VIBE_* setting arrives at all
    assert_vibe_settings(&env);
    assert!(env.contains_key("HOME"));
    assert!(env.contains_key("PATH"));
    let mcp: serde_json::Value =
        serde_json::from_str(env.get("VIBE_MCP_SERVERS").expect("VIBE_MCP_SERVERS")).unwrap();
    assert_eq!(mcp, expected_mcp_servers(&f.spec().copy));
}

// --- RG-3: the observation -------------------------------------------------------------------

#[test]
fn observation_identity_and_foreign_entries() {
    let body = format!("cat \"$SCRATCH/answer-line.txt\"\n{WRITE_EXPORT}\nexit 0");
    let f = Fake::new("observation", &body);
    f.set_export_template(base_export("__UUID__"));
    std::fs::write(f.dir.join("answer-line.txt"), answer_line("hi")).unwrap();
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the export", || {
        f.run_dir("s-1", 1).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    // foreign entries of the sessions directory
    std::fs::create_dir_all(f.sessions.join("s-9")).unwrap();
    std::fs::write(f.sessions.join("stray.txt"), "x").unwrap();
    std::fs::write(f.sessions.join("s-1.lease"), "x").unwrap();
    let seen = adapter.read(Duration::ZERO).unwrap();
    assert_eq!(seen.len(), 1, "{seen:?}");
    let o = &seen[0];
    let copy = f.copy.display().to_string();
    assert_eq!(o.tool_ref, "vibe-s-1");
    assert_eq!(o.name, "an-s-1");
    assert_eq!(o.session_id.as_deref(), Some("vibe-s-1"));
    assert_eq!(o.cwd.as_deref(), Some(copy.as_str()));
    assert_eq!(o.status.as_deref(), Some("idle"));
    assert_eq!(o.state, None);
    assert_eq!(o.waiting_for, None);
}

#[test]
fn a_reference_that_is_not_a_file_name() {
    let f = Fake::new("badref", "exit 0");
    let adapter = f.adapter();
    assert!(adapter.stop("vibe-../escape").is_err());
    assert!(adapter.stop("vibe-a/b").is_err());
    assert!(adapter.stop("vibe-nope").is_err());
    assert!(matches!(
        adapter.resume("vibe-../x", None, Default::default()),
        Err(LaunchError::Refused(_))
    ));
    assert!(matches!(
        adapter.resume("vibe-nope", None, Default::default()),
        Err(LaunchError::Refused(_))
    ));
    assert_eq!(adapter.report("vibe-a/b"), Read::Unread);
    assert_eq!(adapter.report("vibe-nope"), Read::Unread);
    assert_eq!(adapter.effective_model("vibe-../x"), None);
}

#[test]
fn limit_event_of_a_vibe_session_is_unread() {
    let f = Fake::new("limit-event", "exit 0");
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, false),
        "",
        &[("1", Some(base_export("UUID-1").to_string()))],
    );
    let adapter = f.adapter();
    // Vibe's export says nothing of a window: never "no limit" (RG-8)
    assert!(matches!(adapter.limit_event("vibe-s-1"), Read::Unread));
}

#[test]
fn an_unreadable_state_is_listed_undetermined_and_its_report_unread() {
    let f = Fake::new("bad-state", "exit 0");
    let vibe = f.vibe_dir("s-9");
    std::fs::create_dir_all(&vibe).unwrap();
    std::fs::write(vibe.join("state.json"), "this is not json").unwrap();
    let adapter = f.adapter();
    let seen = adapter.read(Duration::ZERO).unwrap();
    assert_eq!(seen.len(), 1, "{seen:?}");
    let o = &seen[0];
    assert_eq!(o.tool_ref, "vibe-s-9");
    assert_eq!(o.name, "an-s-9");
    assert_eq!(o.status.as_deref(), Some("undetermined"));
    assert_eq!(o.state, None);
    assert_eq!(o.cwd, None);
    assert_eq!(adapter.report("vibe-s-9"), Read::Unread);
}

// --- RG-9: stop -------------------------------------------------------------------------------

#[test]
fn stop_kills_a_child_of_the_run_and_reads_stopped() {
    let body = r#"
sleep 100 &
CHILD=$!
trap 'sed "s/__UUID__/$UUID/g" "$SCRATCH/export-template.json" > "$OUTDIR/export.json.tmp"; mv "$OUTDIR/export.json.tmp" "$OUTDIR/export.json"; exit 0' TERM
echo "$CHILD" > "$SCRATCH/child.pid"
wait
"#;
    let f = Fake::new("stop", body);
    let mut e = base_export("__UUID__");
    e["outcome"] = json!("terminated");
    f.set_export_template(e);
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the child pid", || f.dir.join("child.pid").exists());
    let child = std::fs::read_to_string(f.dir.join("child.pid"))
        .unwrap()
        .trim()
        .to_string();
    adapter.stop("vibe-s-1").unwrap();
    wait_for("the child to die", || {
        !Command::new("kill")
            .args(["-0", &child])
            .status()
            .unwrap()
            .success()
    });
    assert!(f.run_dir("s-1", 1).join("export.json").exists());
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(mapped, (State::Stopped, false));
    assert_eq!(report.end, RunEnd::Interrupted);
}

#[test]
fn stop_on_a_free_lease_signals_nothing_and_settles_the_session() {
    let f = Fake::new("stop-free", "exit 0");
    let adapter = f.adapter();
    // an innocent process in its own group, named as the session's group
    let mut innocent = Command::new("sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .unwrap();
    let pgid = i64::from(innocent.id());
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(pgid), 1, false),
        "",
        &[("1", None)],
    );
    let (o, _, _) = observe(&f, "s-1");
    assert_eq!(o.status.as_deref(), Some("undetermined"));
    adapter.stop("vibe-s-1").unwrap();
    assert!(
        Command::new("kill")
            .args(["-0", &pgid.to_string()])
            .status()
            .unwrap()
            .success(),
        "a free lease was signalled"
    );
    let (o, mapped, _) = observe(&f, "s-1");
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(mapped, (State::Stopped, false));
    let _ = innocent.kill();
    let _ = innocent.wait();
}

#[test]
fn stop_with_a_held_lease_and_no_group_id_is_an_error() {
    let f = Fake::new("stop-nogroup", "exit 0");
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", None, 1, false),
        "",
        &[("1", None)],
    );
    let _taken = lease::take(&f.run_log("s-1")).unwrap();
    let adapter = f.adapter();
    let err = adapter.stop("vibe-s-1").unwrap_err();
    assert!(err.contains("group"), "{err}");
}

// --- RG-10: resume ----------------------------------------------------------------------------

#[test]
fn resume_same_uuid_new_run_summed_tokens_previous_end_replaced() {
    let body = r#"
if [ "$RESUME" = 1 ]; then T=2; else T=1; fi
if [ "$T" = 1 ]; then cat "$SCRATCH/answer-line-1.txt"; fi
echo 'a line on stderr' >&2
sed "s/__UUID__/$UUID/g" "$SCRATCH/export-template-$T.json" > "$OUTDIR/export.json.tmp"
mv "$OUTDIR/export.json.tmp" "$OUTDIR/export.json"
exit 0
"#;
    let f = Fake::new("resume", body);
    // run 1: finished
    let mut e1 = base_export("__UUID__");
    e1["warnings"] = json!([{"message": "Tool call denied: one", "source": "file_system.bash"}]);
    std::fs::write(f.dir.join("export-template-1.json"), e1.to_string()).unwrap();
    std::fs::write(f.dir.join("answer-line-1.txt"), answer_line("first answer")).unwrap();
    // run 2: budget, another consumption, no assistant message
    let mut e2 = base_export("__UUID__");
    e2["outcome"] = json!("turn_limit");
    e2["usage"] = json!({"input_tokens": 50, "output_tokens": 5, "cached_input_tokens": 10, "total_tokens": 55});
    e2["cost_usd"] = json!(0.25);
    e2["started_at"] = json!("2026-12-30T11:00:00Z");
    e2["ended_at"] = json!("2026-12-30T11:00:07Z");
    e2["warnings"] = json!([{"message": "Tool call denied: two", "source": "file_system.bash"}]);
    std::fs::write(f.dir.join("export-template-2.json"), e2.to_string()).unwrap();

    let adapter = f.adapter();
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the first export", || {
        f.run_dir("s-1", 1).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    let uuid = f.state("s-1")["session_id"].as_str().unwrap().to_string();
    let group1 = f.state("s-1")["group"].as_i64().unwrap();
    let (_, _, report) = observe(&f, "s-1");
    assert_eq!(report.end, RunEnd::Finished);
    assert_eq!(report.answer, "first answer");
    assert_eq!(report.runs, 1);
    assert_eq!(report.denied, ["Tool call denied: one"]);

    let resumed = adapter
        .resume("vibe-s-1", Some("continue"), Default::default())
        .unwrap();
    assert_eq!(
        resumed,
        Resumed {
            tool_ref: "vibe-s-1".into(),
            copy: false
        }
    );
    wait_for("the second export", || {
        f.run_dir("s-1", 2).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");

    // the fake's copy of the state at the start of run 2: already run 2, its group null or
    // the fake's own pid, never the first run's group (RG-10)
    let pid2 = std::fs::read_to_string(f.dir.join("pids/2.pid"))
        .unwrap()
        .trim()
        .parse::<i64>()
        .unwrap();
    let copied: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(f.dir.join("state-2.json")).unwrap())
            .unwrap();
    assert_eq!(copied["run"], json!(2));
    assert!(
        copied["group"].is_null() || copied["group"].as_i64() == Some(pid2),
        "{copied}"
    );
    assert_ne!(copied["group"].as_i64(), Some(group1), "{copied}");

    // same uuid, new run directory; a resumed run has neither --model nor --thinking
    let args = f.args(2);
    assert!(!args.iter().any(|a| a == "--model"));
    assert!(!args.iter().any(|a| a == "--thinking"));
    assert!(!args.iter().any(|a| a == "--session-id"));
    let run_dir2 = f.run_dir("s-1", 2).display().to_string();
    let mandate2 = f.run_dir("s-1", 2).join("mandate.md").display().to_string();
    let copy = f.copy.display().to_string();
    let expected: Vec<String> = [
        "--resume",
        uuid.as_str(),
        "--approval-policy",
        "accept-edits",
        "--enabled-tools",
        "read_file",
        "--enabled-tools",
        "bash",
        "--enabled-tools",
        "todo",
        "--enabled-tools",
        "anvil_*",
        "--enabled-tools",
        "write_file",
        "--enabled-tools",
        "edit",
        "--workdir",
        copy.as_str(),
        "--trust",
        "--output",
        "streaming",
        "--output-dir",
        run_dir2.as_str(),
        "--prompt-file",
        mandate2.as_str(),
        "--time-limit",
        "3600",
        "--max-tokens",
        "20000000",
        "--max-price",
        "2.50",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(args, expected);
    // the resume's mandate
    let mandate = format!(
        "Working copy: {}\n\
         A denied call cannot be approved: do not retry it, report it.\n\
         Run git alone in its shell call: another command after a commit is denied.\n\
         `mcp__anvil__` reads `mcp_anvil.` in this session.\n\
         \n\
         continue\n",
        f.copy.display()
    );
    assert_eq!(
        std::fs::read_to_string(f.run_dir("s-1", 2).join("mandate.md")).unwrap(),
        mandate
    );
    assert_eq!(f.state("s-1")["run"], json!(2));

    // the next run's end replaces the previous one; consumption adds up
    let (_, _, report) = observe(&f, "s-1");
    assert_eq!(report.end, RunEnd::Budget);
    assert_eq!(report.runs, 2);
    assert_eq!(
        report.tokens,
        Some(Tokens {
            input: 150,
            output: 25,
            cached: 70
        })
    );
    assert_eq!(report.cost_usd, Some(0.75));
    assert_eq!(report.ran_ms, Some(12000));
    // the second run had no assistant message: empty, not the first run's (RG-8)
    assert_eq!(report.answer, "");
    assert_eq!(
        report.denied,
        ["Tool call denied: one", "Tool call denied: two"]
    );
}

#[test]
fn resume_is_refused_while_the_lease_is_held() {
    let f = Fake::new("resume-busy", "sleep 30");
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the first process", || f.count() == 1);
    assert!(matches!(
        adapter.resume("vibe-s-1", Some("again"), Default::default()),
        Err(LaunchError::Refused(_))
    ));
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(2) {
        assert_eq!(f.count(), 1, "a second process started");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Makes a directory read-only, restoring its mode on drop, even when a test panics, so the
/// fixture's Drop can always clean up.
struct ReadOnly<'a> {
    path: &'a Path,
    mode: u32,
}

impl<'a> ReadOnly<'a> {
    fn new(path: &'a Path) -> Self {
        let mode = mode(path);
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o500)).unwrap();
        ReadOnly { path, mode }
    }
}

impl Drop for ReadOnly<'_> {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.path, std::fs::Permissions::from_mode(self.mode));
    }
}

#[test]
fn a_resume_that_cannot_write_its_state_starts_nothing() {
    let body = format!("{WRITE_EXPORT}\nexit 0");
    let f = Fake::new("resume-ro", &body);
    f.set_export_template(base_export("__UUID__"));
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the first export", || {
        f.run_dir("s-1", 1).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    // the vibe directory read-only: the pre-start state write (temporary file then rename)
    // cannot create its temporary file, so the resume is refused before any start
    let vibe = f.vibe_dir("s-1");
    let _ro = ReadOnly::new(&vibe);
    assert!(matches!(
        adapter.resume("vibe-s-1", Some("again"), Default::default()),
        Err(LaunchError::Refused(_))
    ));
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(2) {
        assert_eq!(f.count(), 1, "a second process started");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_resume_whose_program_is_missing_is_not_unconfirmed_and_keeps_the_previous_end() {
    let body = format!("{WRITE_EXPORT}\nexit 0");
    let f = Fake::new("resume-missing", &body);
    f.set_export_template(base_export("__UUID__"));
    let adapter = f.adapter();
    adapter.launch(&f.spec()).unwrap();
    wait_for("the export", || {
        f.run_dir("s-1", 1).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    // an adapter built on a program that does not exist
    let gone = Vibe::new(
        f.dir.join("no-such-vibe").display().to_string(),
        f.sessions.clone(),
    );
    match gone.resume("vibe-s-1", Some("again"), Default::default()) {
        Err(LaunchError::Unconfirmed(w)) => panic!("must not be Unconfirmed: {w}"),
        Err(_) => {}
        Ok(r) => panic!("expected an error, got {r:?}"),
    }
    // the session reads its previous end
    let (_, _, report) = observe(&f, "s-1");
    assert_eq!(report.end, RunEnd::Finished);
    assert_eq!(report.runs, 1);
}

// CTDD: RG-252-12
#[test]
fn the_anvil_server_carries_a_long_tool_timeout() {
    let mcp: serde_json::Value = serde_json::from_str(MCP_JSON).unwrap();
    assert_eq!(
        mcp_servers(&mcp, "/w/copy"),
        expected_mcp_servers("/w/copy")
    );
}

// --- ST-253 RG-253-1: the run limits of a launch -------------------------------------------

// CTDD: RG-253-1
#[test]
fn the_launch_argues_the_limits_of_the_spec() {
    // red against the stub: the adapter argues the literals of tool_args whatever the spec
    let f = Fake::new("rg253-limits", "exit 0");
    let adapter = f.adapter();
    let mut spec = f.spec();
    spec.max_tokens = Some(1000);
    spec.time_limit_secs = Some(60);
    assert_eq!(adapter.launch(&spec), Ok("vibe-s-1".into()));
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    let args = f.args(1);
    let at = |flag: &str| {
        args.iter()
            .position(|a| a.as_str() == flag)
            .map(|i| args[i + 1].clone())
    };
    assert_eq!(at("--max-tokens").as_deref(), Some("1000"));
    assert_eq!(at("--time-limit").as_deref(), Some("60"));
}

/// Green against the stub: an absent limit reads as today's constant (RG-253-1 plumbing).
#[test]
fn a_spec_without_limits_keeps_todays_constants() {
    // green against the stub: an absent limit reads as today's constant
    let f = Fake::new("rg253-defaults", "exit 0");
    let adapter = f.adapter();
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the args dump", || f.dir.join("args-1.txt").exists());
    let args = f.args(1);
    let at = |flag: &str| {
        args.iter()
            .position(|a| a.as_str() == flag)
            .map(|i| args[i + 1].clone())
    };
    assert_eq!(at("--max-tokens").as_deref(), Some("20000000"));
    assert_eq!(at("--time-limit").as_deref(), Some("3600"));
}

// --- ST-253 RG-253-7: a stopped session leaves the cap -------------------------------------

// CTDD: RG-253-7
#[test]
fn a_session_stopped_after_a_finished_run_reads_stopped() {
    // red against the stub: a finished run reads idle whatever the stopped state says
    let f = Fake::new("rg253-stopped-finished", "exit 0");
    let e = base_export("UUID-1"); // outcome finished, exit code 0
    f.craft(
        "s-1",
        &state_json(&f, "s-1", "UUID-1", Some(4242), 1, true),
        "",
        &[("1", Some(e.to_string()))],
    );
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status, None, "no status: the session is not idle");
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(mapped, (State::Stopped, false));
    assert!(
        !mapped.0.live(),
        "a stopped session does not count toward the cap"
    );
    // the report is unchanged: the result still says finished
    assert_eq!(report.end, RunEnd::Finished);
    // the whole chain (a launched run, Anvil's stop, a resume that wakes the session) is
    // the next test
}

// CTDD: RG-253-7
#[test]
fn a_session_stopped_by_anvil_after_a_finished_run_reads_stopped_and_a_resume_wakes_it() {
    // the fake writes each run's export finished, as real Vibe does
    let body = format!("{WRITE_EXPORT}\nexit 0");
    let f = Fake::new("rg253-stopped-wake", &body);
    f.set_export_template(base_export("__UUID__"));
    let adapter = f.adapter();
    // a run that finished well
    assert_eq!(adapter.launch(&f.spec()), Ok("vibe-s-1".into()));
    wait_for("the export of the first run", || {
        f.run_dir("s-1", 1).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    let (_, mapped, report) = observe(&f, "s-1");
    assert_eq!(mapped.0, State::Inactive, "a finished run reads idle");
    assert_eq!(report.end, RunEnd::Finished);
    // Anvil stops the session after its run ended well (RG-9: no signal on a free lease)
    adapter.stop("vibe-s-1").unwrap();
    // red against the stub: a finished run reads idle whatever the stopped state says
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(o.status, None, "no status: the session is not idle");
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(mapped, (State::Stopped, false));
    assert!(
        !mapped.0.live(),
        "a stopped session does not count toward the cap"
    );
    // the report is unchanged: the result still says finished
    assert_eq!(report.end, RunEnd::Finished);
    // a resume makes the session live again: next_run clears stopped and the new run reads
    // by its own end (RG-10, unchanged)
    let resumed = adapter
        .resume("vibe-s-1", Some("again"), Default::default())
        .unwrap();
    assert_eq!(resumed.tool_ref, "vibe-s-1");
    assert!(!resumed.copy);
    wait_for("the export of the second run", || {
        f.run_dir("s-1", 2).join("export.json").exists()
    });
    wait_lease_free(&f, "s-1");
    let (o, mapped, report) = observe(&f, "s-1");
    assert_eq!(
        o.status.as_deref(),
        Some("idle"),
        "the new run reads by its own end"
    );
    assert_eq!(o.state.as_deref(), None);
    assert_eq!(mapped.0, State::Inactive);
    assert!(mapped.0.live(), "a resumed session is live again");
    assert_eq!(report.end, RunEnd::Finished);
}

// --- ST-254 RG-254-1: the turn reaches the run ------------------------------------------------

/// The shim folder comes first in the PATH of the run, at the launch and at each resume.
#[test]
fn the_shim_folder_is_first_in_the_path_of_every_run() {
    let f = Fake::new("shim-path", &format!("{WRITE_EXPORT}\nexit 0"));
    f.set_export_template(base_export("__UUID__"));
    let adapter = f.adapter();
    let spec = LaunchSpec {
        turn_shim_dir: Some("/with space/turn".into()),
        ..f.spec()
    };
    adapter.launch(&spec).unwrap();
    wait_for("the first run", || f.dir.join("env-1.txt").exists());
    wait_lease_free(&f, "s-1");
    let ambient = std::env::var("PATH").unwrap();
    let want = format!("/with space/turn:{ambient}");
    assert_eq!(f.env(1)["PATH"], want);
    adapter
        .resume("vibe-s-1", Some("go on"), Default::default())
        .unwrap();
    wait_for("the second run", || f.dir.join("env-2.txt").exists());
    wait_lease_free(&f, "s-1");
    assert_eq!(f.env(2)["PATH"], want);
}
