//! The Mistral Vibe adapter (ST-251): one headless `vibe -p` run per session.
//! Transport: `docs/decisions/vibe-headless.md`. Rules: `.ctdd/stories/ST-251/01_sheet.md`.
//!
//! Files of a session live in `<sessions>/<id>/vibe/` (0700, files 0600), created once:
//! `state.json` (`name`, `session_id`, `group` — null until after the start —, `model`,
//! `effort`, `max_price`, `copy`, `read_only`, `run`, `stopped`), `run.log` (the kernel lease
//! of the run and its streaming log, stdout and stderr mixed), and `runs/<n>/` holding the
//! run's `mandate.md` (`--prompt-file`) and the tool's `export.json` (`--output-dir`).

// ST-251 skeleton: the new bodies are todo!(); the code phase removes this.
#![allow(unused_variables, dead_code)]

use std::path::PathBuf;
use std::time::Duration;

use crate::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read, ReadError, Resumed,
};
use crate::limit::LimitFact;
use crate::provider::RunReport;

/// The environment variable that names the `vibe` executable.
pub const BIN_VAR: &str = "ANVIL_VIBE";
/// The tool reference prefix of a Vibe session: `vibe-<id>` (RG-3).
pub const REF_PREFIX: &str = "vibe-";

/// The Vibe launcher. `sessions` is `<data>/sessions`.
pub struct Vibe {
    bin: String,
    sessions: PathBuf,
}

impl Vibe {
    pub fn new(bin: impl Into<String>, sessions: PathBuf) -> Self {
        todo!("ST-251")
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
pub fn rights(copy: &str, read_only: bool, settings: &serde_json::Value) -> Rights {
    todo!("ST-251")
}

/// Anvil's `mcp.json` (`{"mcpServers":{"anvil":{"command":..,"args":[..],"env":{..}}}}`) as
/// Vibe's server list (`[{"name":"anvil","transport":"stdio","command":..,"args":..,"env":..}]`,
/// RG-6).
pub fn mcp_servers(mcp: &serde_json::Value) -> serde_json::Value {
    todo!("ST-251")
}

/// The mandate file (RG-4): the absolute working copy first, then that a denied call cannot
/// be approved, then that `mcp__anvil__` reads `mcp_anvil.` in it, then the prompt.
pub fn mandate(copy: &str, prompt: &str) -> String {
    todo!("ST-251")
}

/// Whether the ambient variable `name` passes to the run (RG-6): a fixed list (home, path,
/// locale, shell, cargo homes, proxies, certificates). No token of the caller, no ambient
/// `VIBE_*` setting; the adapter sets its own.
pub fn kept_env(name: &str) -> bool {
    todo!("ST-251")
}

impl Launcher for Vibe {
    fn capabilities(&self) -> Vec<Capability> {
        todo!("ST-251")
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
    /// removed.
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        todo!("ST-251")
    }

    /// RG-3, RG-7: every directory of `sessions` that holds `vibe/state.json`, ended ones
    /// included. `tool_ref` and `session_id` are `vibe-<id>`, `name` is the state's `name`.
    /// Words: `working` status `busy`, `finished` status `idle`, `interrupted`/`budget`/
    /// `quota`/`failed` state `failed` (`stopped` when the state says Anvil stopped it),
    /// `undetermined` status `undetermined`.
    fn read(&self, _timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        todo!("ST-251")
    }

    /// RG-9: never signals on a free lease; an error when the lease is held and no group id
    /// was written; then the session reads `stopped` (an undetermined session is settled).
    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        todo!("ST-251")
    }

    /// RG-10: the lease is taken first and decides (`Refused` while held); same uuid
    /// (`--resume` alone, neither `--model` nor `--thinking`), copy and rights, new run
    /// directory. `state.json` is written before the start (new run number, `group` null)
    /// and again with the group id after it, always by temporary file then rename: a resume
    /// cut in between reads `undetermined`, never the previous run's end, and never signals
    /// the previous group.
    fn resume(&self, reference: &str, message: Option<&str>) -> Result<Resumed, LaunchError> {
        todo!("ST-251")
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        todo!("ST-251")
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        todo!("ST-251")
    }

    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>> {
        todo!("ST-251")
    }

    /// RG-8: the end from the lease and the last run's export, the last run's last assistant
    /// message of `run.log`, sums over the runs; absent facts stay `None`. `denied` holds
    /// only the warnings that start with `Tool call denied`.
    fn report(&self, tool_ref: &str) -> Read<RunReport> {
        todo!("ST-251")
    }
}

/// Every write that follows a start goes through it (RG-3, RG-10): the reference when the
/// write succeeded, `Unconfirmed` carrying the reason when it failed — the process may have
/// started, never `Refused`.
fn confirmed(reference: &str, written: Result<(), String>) -> Result<String, LaunchError> {
    todo!("ST-251")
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
            prefixes.extend(["git add", "git commit", "git mv", "git rm", "mkdir"]);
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

    #[test]
    fn mcp_servers_of_anvil() {
        let mcp = json!({"mcpServers": {"anvil": {
            "command": "/usr/bin/anvil",
            "args": ["mcp", "serve"],
            "env": {"ANVIL_SESSION_TOKEN": "tok"}
        }}});
        assert_eq!(
            mcp_servers(&mcp),
            json!([{
                "name": "anvil",
                "transport": "stdio",
                "command": "/usr/bin/anvil",
                "args": ["mcp", "serve"],
                "env": {"ANVIL_SESSION_TOKEN": "tok"}
            }])
        );
        assert_eq!(mcp_servers(&json!({"mcpServers": {}})), json!([]));
    }

    #[test]
    fn the_mandate() {
        assert_eq!(
            mandate("/w/copy", "do the thing"),
            "Working copy: /w/copy\n\
             A denied call cannot be approved: do not retry it, report it.\n\
             `mcp__anvil__` reads `mcp_anvil.` in this session.\n\
             \n\
             do the thing\n"
        );
        assert_eq!(
            mandate("/w/copy", ""),
            "Working copy: /w/copy\n\
             A denied call cannot be approved: do not retry it, report it.\n\
             `mcp__anvil__` reads `mcp_anvil.` in this session.\n"
        );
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
