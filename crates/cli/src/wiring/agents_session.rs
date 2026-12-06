//! Sessions: launch, list, stop, refresh and the settings (ST-38a). The rules live in
//! `arbitre_agents::session`; this file reads, sequences and writes. Specs and decisions:
//! `.ctdd/stories/ST-38a/`, `docs/decisions/ST-38a-launcher.md`.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use arbitre_agents::adapters::claude_code::tool_name;
use arbitre_agents::launcher::{Capability, LaunchError, LaunchSpec};
use arbitre_agents::session::{
    Alert, Identity, State, T_READ_SECS, Tracked, branch_name, check_cap, check_start, copy_path,
    identify, launch_message, plan_poll, state_now, valid_name, watched_rules,
};
use arbitre_agents::settings::SessionSettings;
use arbitre_core::{Status, decode};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::exec::{data_dir, store_path};
use super::*;

pub const LAUNCH: &str = "agents.session.launch";
pub const LIST: &str = "agents.session.list";
pub const STOP: &str = "agents.session.stop";
pub const REFRESH: &str = "agents.session.refresh";
pub const SESSION_LIMIT: &str = "agents.settings.session-limit";

const CAT: &str = "session";
const TOKEN_VAR: &str = "ARBITRE_SESSION_TOKEN";
const TMP_NOTE: &str = "sandbox on, writes under /tmp stay allowed";
/// Alerts kept per session (the oldest go first).
const KEEP_ALERTS: usize = 50;

fn int(min: i64, max: i64) -> Schema {
    Schema::Integer {
        minimum: Some(min),
        maximum: Some(max),
    }
}

fn yes_no() -> Schema {
    Schema::Enum(["yes", "no"].map(String::from).into())
}

fn list_rows() -> Vec<Property> {
    let info = [
        "id",
        "chantier",
        "role",
        "model_assigned",
        "model_effective",
        "state",
        "sandbox",
        "alert",
        "tool",
        "copy",
        "branch",
        "base",
    ];
    let mut rows: Vec<Property> = info.map(|n| word(n, "Session fact.", true)).into();
    rows.push(prop(
        "watched",
        "Rules that can only be reported, with the reason.",
        true,
        list(string(None)),
    ));
    rows.push(prop("alerts", "Alerts raised.", true, int(0, i64::MAX)));
    rows
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let start = vec![
        named("chantier", "Chantier id, [a-z0-9-]+."),
        named("repo", "Path of the repository."),
        named("role", "Role of the session (free text)."),
        word("model", "Model to ask for.", false),
        word("effort", "Effort to ask for.", false),
        word(
            "base",
            "Commit the copy starts from (the repository head).",
            false,
        ),
        word("prompt", "First instruction.", false),
        prop(
            "sandbox",
            "yes or no (default: the setting).",
            false,
            yes_no(),
        ),
    ];
    let started = vec![
        word("result", "started.", true),
        word("session", "Session id.", true),
        word("chantier", "Chantier id.", true),
        word("copy", "Working copy.", true),
        word("branch", "Branch of the copy.", true),
        word("tool_ref", "The tool's reference.", true),
        word("sandbox", "Sandbox note.", true),
        word(
            "memory",
            "`tools` when the session is told about the shared memory, else `none: <why>`.",
            true,
        ),
    ];
    let limit = vec![
        prop(
            "n_sessions",
            "Live sessions per chantier.",
            true,
            int(1, 100),
        ),
        prop(
            "a_session_secs",
            "Longest age of a report.",
            false,
            int(1, 3600),
        ),
        prop("default_sandbox", "yes or no.", false, yes_no()),
    ];
    vec![
        mutating(action(
            LAUNCH,
            "Starts an agent session in its own copy.",
            start,
            started,
        )),
        action(
            LIST,
            "Lists sessions with their real state.",
            vec![],
            vec![prop(
                "sessions",
                "Sessions.",
                true,
                list(Schema::Object(list_rows())),
            )],
        ),
        mutating(action(
            STOP,
            "Stops a session; its copy stays.",
            vec![named("id", "Session id.")],
            vec![
                word("id", "Session id.", true),
                word("state", "stopped.", true),
            ],
        )),
        mutating(action(
            REFRESH,
            "Reads the tool once and records what changed.",
            vec![],
            vec![
                prop("changed", "Sessions updated.", true, int(0, i64::MAX)),
                prop("alerts", "Alerts raised.", true, int(0, i64::MAX)),
            ],
        )),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                SESSION_LIMIT,
                "Sets the session cap, the report age and the default sandbox.",
                limit,
                vec![
                    prop(
                        "n_sessions",
                        "Live sessions per chantier.",
                        true,
                        int(1, 100),
                    ),
                    prop(
                        "a_session_secs",
                        "Longest age of a report.",
                        true,
                        int(1, 3600),
                    ),
                    word("default_sandbox", "yes or no.", true),
                ],
            ))
        },
    ]
}

fn refuse(id: &'static str, message: impl Into<String>) -> ActionError {
    ActionError::refusal(id, message)
}

/// A started session, as stored.
#[derive(Debug, Clone)]
pub(super) struct Rec {
    pub(super) id: String,
    pub(super) chantier: String,
    pub(super) role: String,
    pub(super) repo: String,
    base: String,
    branch: String,
    pub(super) copy: String,
    model: String,
    tool: String,
    pub(super) tool_ref: Option<String>,
    digest: String,
    sandbox: bool,
    pub(super) state: Option<State>,
    vocabulary_unknown: bool,
    alerts: Vec<(String, i64)>,
    /// Its private files are removed and it no longer counts (ST-39 RG-ST39-4.2).
    pub(super) released: bool,
}

fn alerts_of(text: &str) -> Vec<(String, i64)> {
    let Some(Value::List(items)) = decode(text) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|v| {
            let Value::Object(o) = v else { return None };
            match (o.get("kind"), o.get("at")) {
                (Some(Value::Str(k)), Some(Value::Int(at))) => Some((k.clone(), *at)),
                _ => None,
            }
        })
        .collect()
}

fn alerts_text(alerts: &[(String, i64)]) -> String {
    let rows = alerts
        .iter()
        .map(|(k, at)| object([("kind", Value::Str(k.clone())), ("at", Value::Int(*at))]));
    encode(&Value::List(rows.collect()))
}

pub(super) async fn recs<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Rec>, ActionError> {
    let mut out = Vec::new();
    for (id, st) in view.records(CAT).await.map_err(map_store)? {
        if st.status != Status::Present {
            continue;
        }
        let t = |k: &str| st.text(k).unwrap_or_default();
        out.push(Rec {
            id,
            chantier: t("chantier"),
            role: t("role"),
            repo: t("repo"),
            base: t("base"),
            branch: t("branch"),
            copy: t("copy"),
            model: t("model"),
            tool: t("tool"),
            tool_ref: st.text("tool_ref").filter(|r| !r.is_empty()),
            digest: t("digest"),
            sandbox: t("sandbox") == "1",
            state: State::parse(&t("state")),
            vocabulary_unknown: t("vocabulary") == "1",
            alerts: alerts_of(&t("alerts")),
            released: t("released") == "1",
        });
    }
    Ok(out)
}

/// Every started session with its state now (`state_now`): the one definition of `live`.
async fn recs_now<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    now: u64,
) -> Result<Vec<(Rec, State)>, ActionError> {
    let (cfg, at) = (settings(view).await?, read_at(data));
    let all = recs(view).await?;
    Ok(all
        .into_iter()
        .map(|r| {
            let state = state_now(r.state, at, now, cfg.a_session_ms);
            (r, state)
        })
        .collect())
}

/// A started session as plain facts (ST-49 RG-ST49-2.1).
#[derive(Debug, Clone)]
pub(crate) struct SessionFact {
    pub id: String,
    pub repo: String,
    pub live: bool,
}

/// The started sessions with their liveness, as `session list` shows them.
pub(crate) async fn session_facts<S: Store>(
    view: &ModuleStore<'_, S>,
    now: u64,
) -> Result<Vec<SessionFact>, ActionError> {
    let data = data_dir(&store_path()?);
    let all = recs_now(view, &data, now).await?;
    Ok(all
        .into_iter()
        .map(|(r, state)| SessionFact {
            live: state.live(),
            id: r.id,
            repo: r.repo,
        })
        .collect())
}

async fn settings<S: Store>(view: &ModuleStore<'_, S>) -> Result<SessionSettings, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let t = |k: &str| st.as_ref().and_then(|s| s.text(k));
    Ok(SessionSettings::from_texts(
        t("n_sessions").as_deref(),
        t("a_session_secs").as_deref(),
        t("default_sandbox").as_deref(),
    ))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn random_hex(n: usize) -> Result<String, ActionError> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b)
        .map_err(|e| ActionError::tool_error("random_unavailable", e.to_string()))?;
    Ok(hex(&b))
}

pub(super) fn token_digest(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

/// Digest of the token presented in the environment (read here only, RG-ST38a-1.4).
fn claimed_digest() -> Option<String> {
    let t = std::env::var(TOKEN_VAR).ok().filter(|t| !t.is_empty())?;
    Some(token_digest(&t))
}

/// Who calls: a started session proven by its token, the pilot or any other caller (`None`), or
/// a wrong claim (`identity_mismatch`).
pub(super) async fn caller<S: Store>(
    view: &ModuleStore<'_, S>,
    caller: Option<&str>,
) -> Result<Option<Rec>, ActionError> {
    let Some(c) = caller else { return Ok(None) };
    caller_with(view, c, claimed_digest().as_deref()).await
}

async fn caller_with<S: Store>(
    view: &ModuleStore<'_, S>,
    caller: &str,
    claimed: Option<&str>,
) -> Result<Option<Rec>, ActionError> {
    let rec = recs(view).await?.into_iter().find(|r| r.id == caller);
    let stored = rec.as_ref().map(|r| r.digest.as_str());
    match identify(stored, claimed) {
        Identity::Verified => Ok(rec),
        Identity::Unstarted => Ok(None),
        Identity::Mismatch => Err(refuse(
            "identity_mismatch",
            format!("{caller} is a started session and the token presented is not its own"),
        )),
    }
}

/// A session proven by its token, as the memory needs it (ST-42 RG-ST42-4.3).
#[derive(Debug, Clone)]
pub(crate) struct Proven {
    pub repo: String,
    pub copy: String,
}

/// The started session that `caller` names, proven by the token presented; `None` for the pilot
/// or an unstarted identity.
pub(crate) async fn proven<S: Store>(
    view: &ModuleStore<'_, S>,
    caller_id: Option<&str>,
) -> Result<Option<Proven>, ActionError> {
    Ok(caller(view, caller_id).await?.map(|r| Proven {
        repo: r.repo,
        copy: r.copy,
    }))
}

fn read_at_path(data: &Path) -> PathBuf {
    data.join("sessions").join("read-at")
}

/// Time (ms) of the last good read of the tool on this device.
fn read_at(data: &Path) -> Option<u64> {
    std::fs::read_to_string(read_at_path(data))
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn write_read_at(data: &Path, ms: u64) -> std::io::Result<()> {
    let p = read_at_path(data);
    let tmp = p.with_extension("tmp");
    std::fs::create_dir_all(data.join("sessions"))?;
    std::fs::write(&tmp, ms.to_string())?;
    std::fs::rename(tmp, p)
}

/// Exclusive lock from the live count to the insert (RG-ST38a-1.1 step 3); ST-39 also holds it
/// around every write of a work item record (RG-ST39-1.11). Not re-entrant: take it once.
pub(super) fn lock(data: &Path) -> Result<File, ActionError> {
    let io = |e: std::io::Error| ActionError::tool_error("session_lock_failed", e.to_string());
    std::fs::create_dir_all(data).map_err(io)?;
    let f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.join("sessions.lock"))
        .map_err(io)?;
    f.lock().map_err(io)?;
    Ok(f)
}

/// A private file or directory (mode 0600/0700) outside the copy.
fn private_write(path: &Path, text: &str) -> std::io::Result<()> {
    let dir = path.parent().expect("a file has a parent");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let mut f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(text.as_bytes())
}

/// What `launch` was asked.
struct Start {
    chantier: String,
    repo: String,
    role: String,
    model: String,
    effort: String,
    base: String,
    prompt: String,
    sandbox: Option<bool>,
}

fn start_of(input: &Value) -> Start {
    Start {
        chantier: s(input, "chantier"),
        repo: s(input, "repo"),
        role: s(input, "role"),
        model: s(input, "model"),
        effort: s(input, "effort"),
        base: s(input, "base"),
        prompt: s(input, "prompt"),
        sandbox: input_text(input, "sandbox").map(|v| v == "yes"),
    }
}

fn opt(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

/// Files of one session: the tool-server config and the settings, identity in `env`.
fn write_files(
    dir: &Path,
    id: &str,
    token: &str,
    store: &Path,
    sandbox: bool,
) -> std::io::Result<(PathBuf, PathBuf)> {
    let env = json!({"ARBITRE_SESSION": id, TOKEN_VAR: token});
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    let mcp = json!({"mcpServers": {"arbitre": {
        "command": exe,
        "args": ["mcp", "--store", store.to_string_lossy()],
        "env": env,
    }}});
    let mut settings = json!({"env": env});
    if sandbox {
        settings["sandbox"] = json!({"enabled": true});
    }
    let (mcp_file, settings_file) = (dir.join("mcp.json"), dir.join("settings.json"));
    private_write(&mcp_file, &mcp.to_string())?;
    private_write(&settings_file, &settings.to_string())?;
    Ok((mcp_file, settings_file))
}

fn tool_ref_error(e: LaunchError) -> ActionError {
    match e {
        LaunchError::Untrusted => refuse(
            "repo_not_trusted",
            "the tool does not trust this repository: open it once with the tool and accept the trust prompt",
        ),
        LaunchError::Refused(why) => refuse("launch_refused", why),
        LaunchError::Other(why) => ActionError::tool_error("launch_failed", why),
    }
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// Steps 1 to 7 of RG-ST38a-1.1; a refusal at any step leaves nothing behind.
    // ponytail: a crash between the record insert and the launch leaves a record and a copy
    // (shown `unknown`); the end of the work item returns them (`agents_end.rs`).
    pub(super) async fn session_launch<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let ask = start_of(input);
        if !valid_name(&ask.chantier) {
            return Err(refuse("chantier_invalid", "chantier must match [a-z0-9-]+"));
        }
        let by = caller(&ctx.store, ctx.caller.as_deref()).await?;
        let cfg = settings(&ctx.store).await?;
        let sandbox = ask.sandbox.unwrap_or(cfg.default_sandbox);
        let caps = self.launcher.capabilities();
        check_start(&caps, sandbox, by.as_ref().is_some_and(|c| c.sandbox))
            .map_err(|r| refuse(r.id, r.message))?;
        let base = self.base_of(&ask).await?;
        let store = store_path()?;
        let data = data_dir(&store);
        let (id, token) = (format!("s-{}", random_hex(6)?), random_hex(16)?);
        let rec = Reserved {
            copy: copy_path(&data.to_string_lossy(), &ask.chantier, &id),
            branch: branch_name(&ask.chantier, &id),
            id,
            token,
            base,
            sandbox,
        };
        let created = self.reserve(ctx, &ask, &rec, &data).await?;
        let memory = caps.contains(&Capability::Memory);
        let spec = match self.make_copy(&ask, &rec, &store, &data, memory).await {
            Ok(spec) => spec,
            Err(e) => return self.undo(ctx, &ask, &rec, &data, created, e).await,
        };
        match self.launcher.launch(&spec) {
            Ok(tool_ref) => self.started(ctx, &ask, &rec, tool_ref, memory).await,
            Err(e) => {
                let why = tool_ref_error(e);
                self.undo(ctx, &ask, &rec, &data, created, why).await
            }
        }
    }

    /// The commit the copy starts from: the repository head. A `base` other than the head is
    /// refused until the `Repo` port takes one (`docs/decisions/ST-38a-launcher.md`).
    async fn base_of(&self, ask: &Start) -> Result<String, ActionError> {
        let head = self.repo.head(&ask.repo).await.map_err(|e| {
            refuse(
                "copy_failed",
                format!("the repository cannot be read ({e:?})"),
            )
        })?;
        if !ask.base.is_empty() && ask.base != head {
            return Err(refuse(
                "base_unsupported",
                format!(
                    "the copy starts at the repository head {head}, not {}",
                    ask.base
                ),
            ));
        }
        Ok(head)
    }

    /// Step 3: under the lock, the phase check (ST-39 RG-ST39-1.4), the cap, then the session
    /// record (no tool reference yet) with the work item's record when this launch creates it.
    /// `true` when it did.
    async fn reserve<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ask: &Start,
        rec: &Reserved,
        data: &Path,
    ) -> Result<bool, ActionError> {
        let _lock = lock(data)?;
        let (cfg, at) = (settings(&ctx.store).await?, read_at(data));
        let now = ctx.clock.now();
        let new = self
            .launch_gate(ctx, &ask.chantier, &ask.repo, &ask.role)
            .await?;
        let live = recs(&ctx.store)
            .await?
            .iter()
            .filter(|r| r.chantier == ask.chantier && !r.released)
            .filter(|r| state_now(r.state, at, now, cfg.a_session_ms).live())
            .count();
        check_cap(live, cfg.n_sessions).map_err(|r| refuse(r.id, r.message))?;
        let fields = vec![
            ("chantier", ask.chantier.clone()),
            ("role", ask.role.clone()),
            ("repo", ask.repo.clone()),
            ("base", rec.base.clone()),
            ("branch", rec.branch.clone()),
            ("copy", rec.copy.clone()),
            ("model", ask.model.clone()),
            ("effort", ask.effort.clone()),
            ("tool", "claude".into()),
            ("digest", token_digest(&rec.token)),
            ("sandbox", if rec.sandbox { "1" } else { "0" }.into()),
            ("started_at", now.to_string()),
        ];
        let created = !new.is_empty();
        let writes = [record(CAT, &rec.id, fields), new].concat();
        ctx.store.apply(&writes).await.map_err(map_apply)?;
        Ok(created)
    }

    /// Steps 4 and 5: the copy, then the private files.
    async fn make_copy(
        &self,
        ask: &Start,
        rec: &Reserved,
        store: &Path,
        data: &Path,
        memory: bool,
    ) -> Result<LaunchSpec, ActionError> {
        let failed = |why: String| refuse("copy_failed", why);
        if let Some(parent) = Path::new(&rec.copy).parent() {
            std::fs::create_dir_all(parent).map_err(|e| failed(e.to_string()))?;
        }
        self.repo
            .worktree_add(&ask.repo, &rec.copy, &rec.branch)
            .await
            .map_err(|e| failed(format!("{e:?}")))?;
        let dir = data.join("sessions").join(&rec.id);
        let (mcp, settings) = write_files(&dir, &rec.id, &rec.token, store, rec.sandbox)
            .map_err(|e| failed(format!("session files: {e}")))?;
        Ok(LaunchSpec {
            name: tool_name(&rec.id),
            copy: rec.copy.clone(),
            model: opt(&ask.model),
            effort: opt(&ask.effort),
            sandbox: rec.sandbox,
            settings_file: settings.to_string_lossy().into_owned(),
            mcp_config: mcp.to_string_lossy().into_owned(),
            env: vec![
                ("ARBITRE_SESSION".into(), rec.id.clone()),
                (TOKEN_VAR.into(), rec.token.clone()),
            ],
            prompt: launch_message(&ask.prompt, memory),
            max_budget_usd: None,
        })
    }

    /// A refused start leaves no record and no copy (PROP-ST38a-3), then returns `why`; the work
    /// item record this launch created goes too, unless another session references it.
    async fn undo<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ask: &Start,
        rec: &Reserved,
        data: &Path,
        created: bool,
        why: ActionError,
    ) -> Result<Output, ActionError> {
        if Path::new(&rec.copy).exists() {
            let _ = self.repo.worktree_remove(&ask.repo, &rec.copy).await;
        }
        let _ = std::fs::remove_dir_all(data.join("sessions").join(&rec.id));
        let gone = vec![(CAT.to_string(), rec.id.clone(), Change::Delete)];
        ctx.store.apply(&gone).await.map_err(map_apply)?;
        if created {
            self.forget_chantier(ctx, &ask.chantier, data).await?;
        }
        Err(why)
    }

    /// Step 7: the tool reference is stored.
    async fn started<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ask: &Start,
        rec: &Reserved,
        tool_ref: String,
        memory: bool,
    ) -> Result<Output, ActionError> {
        let w = record(CAT, &rec.id, vec![("tool_ref", tool_ref.clone())]);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("result", Value::Str("started".into())),
            ("session", Value::Str(rec.id.clone())),
            ("chantier", Value::Str(ask.chantier.clone())),
            ("copy", Value::Str(rec.copy.clone())),
            ("branch", Value::Str(rec.branch.clone())),
            ("tool_ref", Value::Str(tool_ref)),
            ("sandbox", Value::Str(sandbox_text(rec.sandbox).into())),
            (
                "memory",
                Value::Str(if memory {
                    "tools".into()
                } else {
                    "none: launcher without memory capability".into()
                }),
            ),
        ]))
    }

    pub(super) async fn session_list<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let data = data_dir(&store_path()?);
        let caps = self.launcher.capabilities();
        let rows = recs_now(&ctx.store, &data, ctx.clock.now())
            .await?
            .into_iter()
            .map(|(r, state)| {
                let watched = watched_rules(&caps, r.vocabulary_unknown)
                    .iter()
                    .map(|w| Value::Str(format!("{}: {}", w.rule, w.reason)))
                    .collect();
                let alert = match state {
                    State::WaitingPermission => Alert::WaitingPermission.as_str(),
                    State::NotFound => Alert::NotFound.as_str(),
                    _ => "",
                };
                let text = |v: &str| Value::Str(v.into());
                object([
                    ("id", text(&r.id)),
                    ("chantier", text(&r.chantier)),
                    ("role", text(&r.role)),
                    ("model_assigned", text(&r.model)),
                    ("model_effective", text("unknown")),
                    ("state", text(state.as_str())),
                    ("sandbox", text(sandbox_text(r.sandbox))),
                    ("alert", text(alert)),
                    ("tool", text(&r.tool)),
                    ("copy", text(&r.copy)),
                    ("branch", text(&r.branch)),
                    ("base", text(&r.base)),
                    ("watched", Value::List(watched)),
                    ("alerts", Value::Int(r.alerts.len() as i64)),
                ])
            });
        Ok(object([("sessions", Value::List(rows.collect()))]))
    }

    /// RG-ST38a-1.6: the pilot or a session of the same chantier; the copy stays.
    pub(super) async fn session_stop<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let by = caller(&ctx.store, ctx.caller.as_deref()).await?;
        let all = recs(&ctx.store).await?;
        let not_live = || refuse("session_not_live", format!("{id} is not a live session"));
        let rec = all.iter().find(|r| r.id == id).ok_or_else(not_live)?;
        if by.as_ref().is_some_and(|b| b.chantier != rec.chantier) {
            return Err(refuse(
                "stop_not_allowed",
                "a session stops only its own chantier's sessions",
            ));
        }
        let tool_ref = rec.tool_ref.clone().ok_or_else(not_live)?;
        if matches!(rec.state, Some(State::Stopped | State::NotFound)) {
            return Err(not_live());
        }
        self.copy_in_use(ctx, rec).await?;
        self.launcher
            .stop(&tool_ref)
            .map_err(|e| ActionError::tool_error("stop_failed", e))?;
        let w = record(
            CAT,
            &rec.id,
            vec![("state", State::Stopped.as_str().into())],
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("id", Value::Str(rec.id.clone())),
            ("state", Value::Str(State::Stopped.as_str().into())),
        ]))
    }

    /// `copy_in_use`: a gesture Authorized or Running still references the copy (ST-37 AC-4.3).
    async fn copy_in_use<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        rec: &Rec,
    ) -> Result<(), ActionError> {
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        for (gid, st) in ctx.store.records("gesture").await.map_err(map_store)? {
            let active = items
                .iter()
                .any(|i| i.id == gid && i.stored == StoredStatus::Active);
            let held = ["authorized", "executing"]
                .iter()
                .any(|k| st.text(k).is_some_and(|v| !v.is_empty()));
            if active && held && st.text("copy").as_deref() == Some(rec.copy.as_str()) {
                return Err(refuse(
                    "copy_in_use",
                    format!("gesture {gid} is authorized or running in this copy"),
                ));
            }
        }
        Ok(())
    }

    /// One poll: one read under `T_read`, the pure rules, one apply of what changed.
    pub(super) async fn session_refresh<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let data = data_dir(&store_path()?);
        let all = recs(&ctx.store).await?;
        let tracked: Vec<Tracked> = all
            .iter()
            .map(|r| Tracked {
                id: r.id.clone(),
                tool_ref: r.tool_ref.clone(),
                state: r.state,
                vocabulary_unknown: r.vocabulary_unknown,
            })
            .collect();
        if tracked.iter().all(|t| t.tool_ref.is_none()) {
            return Ok(object([
                ("changed", Value::Int(0)),
                ("alerts", Value::Int(0)),
            ]));
        }
        let read = self.launcher.read(Duration::from_secs(T_READ_SECS));
        if let Err(e) = &read {
            return Err(ActionError::tool_error(
                "session_read_failed",
                format!("{e:?}"),
            ));
        }
        let updates = plan_poll(&tracked, &read);
        let now = ctx.clock.now();
        let mut writes = Vec::new();
        let mut raised = 0;
        for u in &updates {
            let mut alerts = all
                .iter()
                .find(|r| r.id == u.id)
                .map(|r| r.alerts.clone())
                .unwrap_or_default();
            let mut fields = vec![
                ("state", u.state.as_str().to_string()),
                (
                    "vocabulary",
                    if u.vocabulary_unknown { "1" } else { "" }.into(),
                ),
            ];
            if let Some(a) = u.alert {
                raised += 1;
                alerts.push((a.as_str().to_string(), now as i64));
                let skip = alerts.len().saturating_sub(KEEP_ALERTS);
                fields.push(("alerts", alerts_text(&alerts[skip..])));
            }
            writes.extend(record(CAT, &u.id, fields));
        }
        if !writes.is_empty() {
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        write_read_at(&data, now)
            .map_err(|e| ActionError::tool_error("session_read_failed", e.to_string()))?;
        Ok(object([
            ("changed", Value::Int(updates.len() as i64)),
            ("alerts", Value::Int(raised)),
        ]))
    }
}

/// What a start has decided before anything exists.
struct Reserved {
    id: String,
    token: String,
    copy: String,
    branch: String,
    base: String,
    sandbox: bool,
}

fn sandbox_text(on: bool) -> &'static str {
    if on { TMP_NOTE } else { "no sandbox" }
}

/// `agents.settings.session-limit` (pilot only): the cap, the age of a report, the default sandbox.
pub(super) async fn session_limit<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let Some(&Value::Int(n)) = o.get("n_sessions") else {
        unreachable!("n_sessions is required")
    };
    let mut fields = vec![("n_sessions", n.to_string())];
    if let Some(Value::Int(a)) = o.get("a_session_secs") {
        fields.push(("a_session_secs", a.to_string()));
    }
    if let Some(sandbox) = input_text(input, "default_sandbox") {
        fields.push((
            "default_sandbox",
            if sandbox == "yes" { "1" } else { "0" }.into(),
        ));
    }
    ctx.store
        .apply(&record("settings", "pilot", fields))
        .await
        .map_err(map_apply)?;
    let cfg = settings(&ctx.store).await?;
    Ok(object([
        ("n_sessions", Value::Int(cfg.n_sessions as i64)),
        (
            "a_session_secs",
            Value::Int((cfg.a_session_ms / 1000) as i64),
        ),
        (
            "default_sandbox",
            Value::Str(if cfg.default_sandbox { "yes" } else { "no" }.into()),
        ),
    ]))
}
