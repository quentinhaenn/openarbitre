//! The `Launcher` port: how a tool starts, shows and stops sessions (ST-38a, RG-ST38a-1.1, 2.x).
//! Blocking calls, run under the action thread. The tool is data: no rule names it.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::limit::LimitFact;
use crate::provider::RunReport;
use crate::settings::RunLimits;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Launch,
    ReadState,
    SendReply,
    Restrict,
    Stop,
    Resume,
    /// The tool's report carries its own timestamp.
    FreshReport,
    /// The tool reports the model in use.
    ModelEffective,
    /// The session reaches the shared memory (tools) and is told so in its launch message.
    Memory,
    /// A reply reaches a session while it works. Declared by no launcher in V1.
    ReplyToBusy,
    /// The tool runs Anvil's status line command in a launched session (ST-43).
    UsageReport,
}

/// What the tool answered to a resume: the reference now, and whether it started a copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumed {
    pub tool_ref: String,
    pub copy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LaunchSpec {
    pub name: String,
    pub copy: String,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub sandbox: bool,
    pub settings_file: String,
    pub mcp_config: String,
    pub prompt: Option<String>,
    pub max_budget_usd: Option<String>,
    /// `Some(list)`: a confined session (`--restricted --tools <list>`, ST-78 RG-78-3).
    pub tools: Option<String>,
    /// Permission mode of the launch, from the role's card (ST-192 RG-192-2).
    pub mode: crate::card::Mode,
    /// Read-only rights of the launch (ST-251 RG-5): no edit tools, `ask` policy.
    pub read_only: bool,
    /// The run's token limit (ST-253 RG-253-1); `None` reads as today's constant.
    pub max_tokens: Option<u64>,
    /// The run's time limit in seconds (ST-253 RG-253-1); `None` reads as today's constant.
    pub time_limit_secs: Option<u64>,
    /// The shim folder to prepend to the session PATH (ST-254 RG-254-1); `None` leaves the
    /// ambient PATH untouched.
    pub turn_shim_dir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchError {
    Refused(String),
    Untrusted,
    Other(String),
    /// The tool may have started the session but gave no reference (RG-216-14).
    Unconfirmed(String),
    /// A resume started the tool but the delivery of the message is uncertain (ST-221): never retried.
    DeliveryUnconfirmed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    Timeout,
    Failed(String),
    Unparsable(String),
}

/// One session as the tool shows it: raw words, mapped by `session::map_observation`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Observation {
    pub tool_ref: String,
    pub name: String,
    pub status: Option<String>,
    pub state: Option<String>,
    pub waiting_for: Option<String>,
    /// The tool's full conversation id (`sessionId`), when it gives one.
    pub session_id: Option<String>,
    pub cwd: Option<String>,
}

/// An answer that may not be had: a failed read is never "nothing there" (ST-43 RG-ST43-3.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read<T> {
    Seen(T),
    Unread,
}

pub trait Launcher {
    fn capabilities(&self) -> Vec<Capability>;
    /// Starts a session in `spec.copy`; the tool reference on success.
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError>;
    /// Every session the tool lists, within `timeout`.
    fn read(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError>;
    fn stop(&self, tool_ref: &str) -> Result<(), String>;
    /// Starts the conversation `reference` again in the background, with `message` as its next
    /// prompt (ST-38b RG-ST38b-2.3). `limits` are the run's limits (ST-253 RG-253-1); the
    /// default is today's constants.
    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: RunLimits,
    ) -> Result<Resumed, LaunchError>;
    /// The model the conversation's last own turn ran with; `None` = not read (ST-38b RG-ST38b-1.5).
    fn effective_model(&self, tool_session: &str) -> Option<String>;
    /// Latest write time (ms since the epoch) of the conversation and its sub-agents; `None` =
    /// not read (ST-70 RG-ST70-3.1).
    fn last_sign(&self, _tool_session: &str) -> Option<u64> {
        None
    }
    /// The usage-limit rejection the conversation ends on, if any (ST-43 RG-ST43-3.1).
    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>>;
    /// The run report of the session `tool_ref` (ST-251 RG-8); `Read::Unread` for a launcher
    /// without reports.
    fn report(&self, _tool_ref: &str) -> Read<RunReport> {
        Read::Unread
    }
}

/// How `SimLauncher::launch` answers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Accept,
    Refuse(String),
    Untrusted,
}

/// `(at ms, status, state, waiting_for)`.
type Row = (u64, Option<String>, Option<String>, Option<String>);

#[derive(Debug, Default)]
struct Entry {
    obs: Observation,
    /// The last row not after `now` applies.
    script: Vec<Row>,
    vanish_at: Option<u64>,
    stopped: bool,
}

#[derive(Debug, Default)]
struct Sim {
    caps: Vec<Capability>,
    mode: Mode,
    read_error: Option<ReadError>,
    now: u64,
    entries: Vec<Entry>,
    launched: Vec<LaunchSpec>,
    stopped: Vec<String>,
    /// `(tool session id, model)`.
    models: Vec<(String, String)>,
    /// `(tool session id, ms)`.
    signs: Vec<(String, u64)>,
    /// `(tool session id, answer)`; a conversation not scripted ends on no limit.
    limits: Vec<(String, Read<Option<LimitFact>>)>,
    /// `(tool reference, report)` of each scripted session (ST-251 RG-8).
    reports: Vec<(String, RunReport)>,
    /// `(reference, message)` of each resume.
    resumed: Vec<(String, Option<String>)>,
    /// The run limits of each resume (ST-253 RG-253-1).
    resumed_limits: Vec<RunLimits>,
    reads: usize,
    /// `(read number, session name, status, state, waiting_for)`: applied when that read is made.
    after: Vec<(usize, String, [String; 3])>,
    /// A resume always starts a copy.
    force_copy: bool,
}

/// Scripted launcher; clones share one state. Time is set by the test (`set_now`).
#[derive(Debug, Clone)]
pub struct SimLauncher(Arc<Mutex<Sim>>);

impl Default for SimLauncher {
    fn default() -> Self {
        Self::new()
    }
}

impl SimLauncher {
    /// Every capability, accepting launches.
    pub fn new() -> Self {
        use Capability::*;
        let caps = vec![
            Launch,
            ReadState,
            SendReply,
            Restrict,
            Stop,
            Resume,
            FreshReport,
            ModelEffective,
            Memory,
            UsageReport,
        ];
        Self(Arc::new(Mutex::new(Sim {
            caps,
            ..Sim::default()
        })))
    }

    fn with<T>(&self, f: impl FnOnce(&mut Sim) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn without(self, cap: Capability) -> Self {
        self.with(|s| s.caps.retain(|c| *c != cap));
        self
    }

    pub fn set_mode(&self, mode: Mode) {
        self.with(|s| s.mode = mode);
    }

    /// Every read fails with `e` (a hang is `Timeout`); `None` restores it.
    pub fn set_read_error(&self, e: Option<ReadError>) {
        self.with(|s| s.read_error = e);
    }

    pub fn set_now(&self, ms: u64) {
        self.with(|s| s.now = ms);
    }

    /// From `at` ms the session `name` shows these words (empty = absent).
    pub fn script(&self, name: &str, at: u64, status: &str, state: &str, waiting_for: &str) {
        let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
        let row = (at, some(status), some(state), some(waiting_for));
        self.with(|s| {
            if let Some(e) = s.entries.iter_mut().find(|e| e.obs.name == name) {
                e.script.push(row);
            }
        });
    }

    /// From `at` ms the session `name` is absent from the tool's list.
    pub fn vanish(&self, name: &str, at: u64) {
        self.with(|s| {
            if let Some(e) = s.entries.iter_mut().find(|e| e.obs.name == name) {
                e.vanish_at = Some(at);
            }
        });
    }

    /// The conversation of the session `name` ran its last turn with `model`.
    pub fn set_model(&self, name: &str, model: &str) {
        self.with(|s| {
            let id = s.entries.iter().find(|e| e.obs.name == name);
            if let Some(id) = id.and_then(|e| e.obs.session_id.clone()) {
                s.models.retain(|(i, _)| *i != id);
                s.models.push((id, model.into()));
            }
        });
    }

    /// The conversation of the session `name` last wrote at `ms`.
    pub fn set_last_sign(&self, name: &str, ms: u64) {
        self.with(|s| {
            let id = s.entries.iter().find(|e| e.obs.name == name);
            if let Some(id) = id.and_then(|e| e.obs.session_id.clone()) {
                s.signs.retain(|(i, _)| *i != id);
                s.signs.push((id, ms));
            }
        });
    }

    /// What the conversation of the session `name` ends on, as `limit_event` answers it.
    pub fn set_limit(&self, name: &str, answer: Read<Option<LimitFact>>) {
        self.with(|s| {
            let id = s.entries.iter().find(|e| e.obs.name == name);
            if let Some(id) = id.and_then(|e| e.obs.session_id.clone()) {
                s.limits.retain(|(i, _)| *i != id);
                s.limits.push((id, answer));
            }
        });
    }

    pub fn resumed(&self) -> Vec<(String, Option<String>)> {
        self.with(|s| s.resumed.clone())
    }

    /// The run limits each resume was given (ST-253 RG-253-1).
    pub fn resumed_limits(&self) -> Vec<RunLimits> {
        self.with(|s| s.resumed_limits.clone())
    }

    /// The run report of the session `name`, as `report` answers it by tool reference
    /// (ST-251 RG-8); a session without one reads `Read::Unread`.
    pub fn set_report(&self, name: &str, r: RunReport) {
        self.with(|s| {
            let id = s.entries.iter().find(|e| e.obs.name == name);
            if let Some(id) = id.map(|e| e.obs.tool_ref.clone()) {
                s.reports.retain(|(i, _)| *i != id);
                s.reports.push((id, r));
            }
        });
    }

    /// From the `reads`-th read of the tool the session `name` shows these words (empty = absent).
    pub fn script_after_reads(&self, name: &str, reads: usize, status: &str, state: &str, w: &str) {
        let words = [status, state, w].map(String::from);
        self.with(|s| s.after.push((reads, name.into(), words)));
    }

    /// Every resume starts a copy, as the tool does for a running session.
    pub fn set_force_copy(&self, on: bool) {
        self.with(|s| s.force_copy = on);
    }

    /// How many times the tool was read.
    pub fn reads(&self) -> usize {
        self.with(|s| s.reads)
    }

    pub fn launched(&self) -> Vec<LaunchSpec> {
        self.with(|s| s.launched.clone())
    }

    pub fn stopped(&self) -> Vec<String> {
        self.with(|s| s.stopped.clone())
    }
}

impl Launcher for SimLauncher {
    fn capabilities(&self) -> Vec<Capability> {
        self.with(|s| s.caps.clone())
    }

    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        self.with(|s| match s.mode.clone() {
            Mode::Refuse(why) => Err(LaunchError::Refused(why)),
            Mode::Untrusted => Err(LaunchError::Untrusted),
            Mode::Accept => {
                let tool_ref = format!("sim-{}", s.entries.len() + 1);
                s.launched.push(spec.clone());
                let first = (s.now, Some("busy".into()), Some("blocked".into()), None);
                s.entries.push(Entry {
                    obs: Observation {
                        tool_ref: tool_ref.clone(),
                        name: spec.name.clone(),
                        session_id: Some(format!("sim-sid-{}", s.entries.len() + 1)),
                        cwd: Some(spec.copy.clone()),
                        ..Observation::default()
                    },
                    script: vec![first],
                    ..Entry::default()
                });
                Ok(tool_ref)
            }
        })
    }

    fn read(&self, _timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        self.with(|s| {
            s.reads += 1;
            let (reads, now) = (s.reads, s.now);
            let some = |w: &String| (!w.is_empty()).then(|| w.clone());
            let (due, later): (Vec<_>, Vec<_>) = s.after.drain(..).partition(|a| a.0 <= reads);
            s.after = later;
            for (_, name, [status, state, w]) in due {
                if let Some(e) = s.entries.iter_mut().find(|e| e.obs.name == name) {
                    e.script.push((now, some(&status), some(&state), some(&w)));
                }
            }
            if let Some(e) = &s.read_error {
                return Err(e.clone());
            }
            let now = s.now;
            Ok(s.entries
                .iter()
                .filter(|e| e.vanish_at.is_none_or(|v| now < v))
                .map(|e| {
                    let mut o = e.obs.clone();
                    if let Some((_, st, state, w)) = e.script.iter().rfind(|r| r.0 <= now) {
                        (o.status, o.state, o.waiting_for) = (st.clone(), state.clone(), w.clone());
                    }
                    if e.stopped {
                        (o.status, o.state, o.waiting_for) = (None, Some("stopped".into()), None);
                    }
                    o
                })
                .collect())
        })
    }

    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        self.with(|s| {
            let Some(e) = s.entries.iter_mut().find(|e| e.obs.tool_ref == tool_ref) else {
                return Err(format!("no session {tool_ref}"));
            };
            e.stopped = true;
            s.stopped.push(tool_ref.into());
            Ok(())
        })
    }

    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: RunLimits,
    ) -> Result<Resumed, LaunchError> {
        self.with(|s| {
            s.resumed
                .push((reference.into(), message.map(String::from)));
            s.resumed_limits.push(limits);
            match s.mode.clone() {
                Mode::Refuse(why) => Err(LaunchError::Refused(why)),
                Mode::Untrusted => Err(LaunchError::Untrusted),
                Mode::Accept => {
                    let now = s.now;
                    let i = s.entries.iter().position(|e| e.obs.tool_ref == reference);
                    let Some(i) = i else {
                        return Err(LaunchError::Refused(format!("no session {reference}")));
                    };
                    let busy = (now, Some("busy".into()), Some("blocked".into()), None);
                    let force = s.force_copy;
                    let e = &mut s.entries[i];
                    let shown = e
                        .script
                        .iter()
                        .rfind(|r| r.0 <= now)
                        .and_then(|r| r.2.as_deref());
                    let ended = e.stopped
                        || e.vanish_at.is_some_and(|v| v <= now)
                        || matches!(shown, Some("stopped" | "failed"));
                    if ended && !force {
                        // an ended conversation wakes in place, as the tool does
                        (e.stopped, e.vanish_at) = (false, None);
                        e.script.push(busy);
                        return Ok(Resumed {
                            tool_ref: reference.into(),
                            copy: false,
                        });
                    }
                    // a running one (or any, when forced) is not resumed: the tool starts a copy
                    let mut obs = e.obs.clone();
                    let n = s.entries.len() + 1;
                    obs.name = format!("{}-copy", obs.name);
                    (obs.tool_ref, obs.session_id) =
                        (format!("sim-{n}"), Some(format!("sim-sid-{n}")));
                    let tool_ref = obs.tool_ref.clone();
                    s.entries.push(Entry {
                        obs,
                        script: vec![busy],
                        ..Entry::default()
                    });
                    Ok(Resumed {
                        tool_ref,
                        copy: true,
                    })
                }
            }
        })
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        self.with(|s| {
            let found = s.models.iter().find(|(i, _)| i == tool_session);
            found.map(|(_, m)| m.clone())
        })
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        self.with(|s| {
            s.signs
                .iter()
                .find(|(i, _)| i == tool_session)
                .map(|(_, t)| *t)
        })
    }

    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>> {
        self.with(|s| {
            let found = s.limits.iter().find(|(i, _)| i == tool_session);
            found.map_or(Read::Seen(None), |(_, a)| a.clone())
        })
    }

    fn report(&self, tool_ref: &str) -> Read<RunReport> {
        self.with(|s| {
            s.reports
                .iter()
                .find(|(i, _)| i == tool_ref)
                .map_or(Read::Unread, |(_, r)| Read::Seen(r.clone()))
        })
    }
}
