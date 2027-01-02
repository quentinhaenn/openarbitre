//! Sessions: launch, list, stop, refresh and the settings (ST-38a). The rules live in
//! `anvil_agents::session`; this file reads, sequences and writes. Specs and decisions:
//! `.ctdd/stories/ST-38a/`, `docs/decisions/ST-38a-launcher.md`.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use anvil_agents::adapters::claude_code::tool_name;
pub(super) use anvil_agents::app::observe::KEEP_ALERTS;
use anvil_agents::app::observe::{self, Pending, PollDetails};
use anvil_agents::card::{self, RoleCard, card_of};
use anvil_agents::identity::{self, Standing};
use anvil_agents::launcher::{Capability, LaunchError, LaunchSpec, Read};
use anvil_agents::lease;
use anvil_agents::orchestrator::{self, check_plain_role, check_unique, reserved};
use anvil_agents::provider::{Provider, RunReport, provider_of};
use anvil_agents::reconcile::{Prereq, SessionVerbFacts};
use anvil_agents::refusal::{LAUNCH_EXISTS, MY_AGENT_NO_LAUNCH};
use anvil_agents::role::Declaration;
use anvil_agents::role::{ModelSource, validate_effort, validate_model, validate_role};
use anvil_agents::router::{self, Tiers};
use anvil_agents::session::{
    Alert, Identity, State, Tracked, branch_name, check_cap, check_start, copy_path,
    ended_without_return, identify, launch_message, scoped_copy_path, state_now, valid_name,
    watched_rules,
};
use anvil_agents::session::{EndedAs, Lifecycle};
use anvil_agents::settings::{RunLimits, SessionSettings};
use anvil_agents::setup;
use anvil_agents::story;
use anvil_agents::triage;
use anvil_agents::wake::resuming;
use anvil_core::{Status, decode};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::chantier::Route;
use super::exec::{data_dir, store_path};
use super::shown::{Shown, asks, shown};
use super::wake::{Link, links_of};
use super::*;

pub const LAUNCH: &str = "agents.session.launch";
pub const LIST: &str = "agents.session.list";
pub const STOP: &str = "agents.session.stop";
pub const REFRESH: &str = "agents.session.refresh";
pub const STORY_DRAFT: &str = "agents.story.draft";
pub const INBOX_TRIAGE: &str = "agents.inbox.triage";
pub const SESSION_LIMIT: &str = "agents.settings.session-limit";
pub const RUN_LIMITS: &str = "agents.settings.run-limits";
pub const TIER_SET: &str = "agents.settings.tier";
pub const PROVIDERS: &str = "agents.settings.providers";

pub(super) const CAT: &str = "session";
const TOKEN_VAR: &str = "ANVIL_SESSION_TOKEN";
const TMP_NOTE: &str = "sandbox on, writes under /tmp stay allowed";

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
        "model_source",
        "model_gap",
        "tier",
        "parent",
        "orchestrates",
        "state",
        "sandbox",
        "alert",
        "tool",
        "copy",
        "branch",
        "base",
    ];
    let mut rows: Vec<Property> = info.map(|n| word(n, "Session fact.", true)).into();
    rows.push(word(
        "run_end",
        "The end of the session's last run (ST-251 RG-7), empty when unread.",
        true,
    ));
    rows.push(word(
        "project",
        "Project the session was started for, empty when it has none.",
        true,
    ));
    rows.push(prop(
        "watched",
        "Rules that can only be reported, with the reason.",
        true,
        list(string(None)),
    ));
    rows.push(prop("alerts", "Alerts raised.", true, int(0, i64::MAX)));
    let link = ["from", "to", "by"].map(|n| word(n, "Link fact.", true));
    rows.push(prop(
        "links",
        "Tool references the session went through, oldest first.",
        true,
        list(Schema::Object(link.into())),
    ));
    rows.push(prop(
        "pending_replies",
        "Pushes waiting for this session.",
        true,
        int(0, i64::MAX),
    ));
    rows.push(prop(
        "unconfirmed_replies",
        "Pushes of this session whose delivery is unconfirmed.",
        true,
        int(0, i64::MAX),
    ));
    rows.push(word("shown", "The word the screen shows (ST-70).", true));
    let more = [
        ("lifecycle", "reserved, running, ended, lost or released."),
        ("ended_as", "stopped or not_found when ended, else empty."),
        (
            "observation",
            "The poll's word while running, or unavailable; else empty.",
        ),
        (
            "lost_why",
            "launcher_died, no_reference, timed_out or declared when lost.",
        ),
    ];
    rows.extend(more.map(|(n, d)| word(n, d, true)));
    rows.push(prop(
        "fenced",
        "The attempt is superseded.",
        true,
        Schema::Boolean,
    ));
    let ms = [
        (
            "observation_since",
            "Last good read (ms) while unavailable.",
        ),
        ("attempt", "Attempt the session was launched for."),
        ("lost_since", "When it was marked lost (ms)."),
        ("observed_at", "Last good read of the tool (ms)."),
    ];
    rows.extend(ms.map(|(n, d)| prop(n, d, false, int(0, i64::MAX))));
    rows.push(prop(
        "declared",
        "What the session said it does: `doing`, `doing_at`.",
        false,
        Schema::Object(vec![
            word("doing", "Its activity line.", false),
            prop("doing_at", "When it said it (ms).", false, int(0, i64::MAX)),
        ]),
    ));
    let input = vec![
        word("id", "Session id.", false),
        prop("confirm", "Always true.", false, Schema::Boolean),
        word("chantier", "Work item.", false),
        word("option", "Decision option.", false),
        prop("rev", "Revision to send.", false, int(0, i64::MAX)),
    ];
    let entry = ["action", "label", "reason"].map(|n| word(n, "Action fact.", true));
    let mut entry: Vec<Property> = entry.into();
    entry.push(prop("enabled", "Offered now.", true, Schema::Boolean));
    entry.push(prop(
        "expects",
        "The action to call and its input.",
        true,
        Schema::Object(vec![
            word("action", "Action name.", true),
            prop("input", "Its input.", true, Schema::Object(input)),
        ]),
    ));
    rows.push(prop(
        "other_actions",
        "The five gestures of the row, in a fixed order.",
        true,
        list(Schema::Object(entry)),
    ));
    rows.push(prop(
        "silent_secs",
        "Seconds since the last sign, present when shown is silent.",
        false,
        int(0, i64::MAX),
    ));
    rows.push(prop(
        "limit",
        "The open usage-limit hit: `kind` and `resets_at` (ms); empty when none.",
        true,
        Schema::Object(vec![
            word("kind", "Window of the limit.", false),
            prop("resets_at", "Lift time (ms).", false, int(0, i64::MAX)),
        ]),
    ));
    rows
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let start = vec![
        named("chantier", "Chantier id, [a-z0-9-]+."),
        named("repo", "Path of the repository."),
        named(
            "role",
            "Role word [a-z0-9-], 1 to 32 characters; its declared model is used.",
        ),
        word(
            "effort",
            "low, medium, high, xhigh or max (default: the role's).",
            false,
        ),
        word(
            "model",
            "Alias or full model name; with `effort` it overrides the role's declaration for this launch (ST-251 RG-2).",
            false,
        ),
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
        word("model", "The role's model, or `tool default (...)`.", true),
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
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                STORY_DRAFT,
                "Starts a story-writer session on a friction; the text is data, not instructions.",
                vec![
                    named(
                        "text",
                        "The friction: 1 to 1000 characters, no closing marker.",
                    ),
                    named("repo", "Path of the repository."),
                ],
                [
                    "result", "session", "chantier", "copy", "branch", "tool_ref", "sandbox",
                    "model", "memory",
                ]
                .map(|k| word(k, "As agents.session.launch.", true))
                .to_vec(),
            ))
        },
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                INBOX_TRIAGE,
                "Starts a confined inbox-triager session that proposes, per new note, a target, a text and a group.",
                vec![named("repo", "Path of the repository.")],
                [
                    "result", "session", "chantier", "copy", "branch", "tool_ref", "sandbox",
                    "model", "memory",
                ]
                .map(|k| word(k, "As agents.session.launch.", true))
                .to_vec(),
            ))
        },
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
                TIER_SET,
                "Sets the model and the effort of a difficulty tier (1 cheapest, 3 dearest).",
                vec![
                    prop("tier", "Tier, 1 to 3.", true, int(1, 3)),
                    named("model", "Alias or full model name."),
                    named("effort", "low, medium, high, xhigh or max."),
                ],
                vec![
                    prop("tier", "Tier set.", true, int(1, 3)),
                    word("model", "Model now stored.", true),
                    word("effort", "Effort now stored.", true),
                ],
            ))
        },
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
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                RUN_LIMITS,
                "Sets the limits of one run: its tokens and its seconds (RG-253-1).",
                vec![
                    prop("max_tokens", "Tokens of one run.", true, int(1, i64::MAX)),
                    prop(
                        "time_limit_secs",
                        "Seconds of one run.",
                        true,
                        int(1, i64::MAX),
                    ),
                ],
                vec![
                    prop("max_tokens", "Tokens of one run.", true, int(1, i64::MAX)),
                    prop(
                        "time_limit_secs",
                        "Seconds of one run.",
                        true,
                        int(1, i64::MAX),
                    ),
                ],
            ))
        },
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                PROVIDERS,
                "Names the providers a project's code may be sent to (RG-253-8).",
                vec![
                    named("project", "Registered project."),
                    prop(
                        "providers",
                        "Unique words among claude and vibe; empty allows none.",
                        true,
                        list(string(None)),
                    ),
                ],
                vec![
                    word("project", "Project set.", true),
                    prop(
                        "providers",
                        "Providers now allowed.",
                        true,
                        list(string(None)),
                    ),
                ],
            ))
        },
    ]
}

pub(super) fn refuse(id: &'static str, message: impl Into<String>) -> ActionError {
    ActionError::refusal(id, message)
}

/// A started session, as stored.
#[derive(Debug, Clone)]
pub(super) struct Rec {
    pub(super) id: String,
    pub(super) chantier: String,
    pub(super) role: String,
    pub(super) repo: String,
    pub(super) base: String,
    pub(super) branch: String,
    pub(super) copy: String,
    pub(super) model: String,
    /// `None` on a session started before ST-38b.
    model_source: Option<ModelSource>,
    model_effective: String,
    pub(super) gap: bool,
    /// The tool's conversation id, read from the poll.
    pub(super) tool_session: String,
    pub(super) parent: String,
    /// The project this session orchestrates, else empty (ST-50).
    pub(super) orchestrates: String,
    /// Its own activity line and the time (ms) it said it (ST-50 `say`).
    pub(super) doing: String,
    pub(super) doing_at: Option<u64>,
    pub(super) tool: String,
    pub(super) tool_ref: Option<String>,
    digest: String,
    pub(super) sandbox: bool,
    pub(super) state: Option<State>,
    vocabulary_unknown: bool,
    pub(super) alerts: Vec<(String, i64)>,
    pub(super) links: Vec<Link>,
    /// Stamp (ms) while a resume or a wake runs; the poll skips the session for `RESUMING_MS`.
    pub(super) resuming: Option<u64>,
    /// Its private files are removed and it no longer counts (ST-39 RG-ST39-4.2).
    pub(super) released: bool,
    /// Launch key with `chantier` (ST-76 RG-76-6); empty and 0 before ST-76.
    pub(super) phase: String,
    /// Display only since ST-208 (the launch key is the attempt).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) round: u32,
    /// The attempt this session was launched for (ST-208 RG-208-18); `None` when absent.
    pub(super) attempt: Option<u32>,
    /// `pilot` when the pilot stopped it by hand, `agent` when a session did, else empty (RG-138-4).
    pub(super) stopped_by: String,
    /// Digest of the role card at launch (ST-192 RG-192-17).
    pub(super) card: String,
    /// Difficulty tier `1|2|3` of a routed launch, else empty (ST-138).
    pub(super) tier: String,
    /// The tool may have started it without a reference (RG-216-14); never deleted.
    pub(super) lost: bool,
    /// `launcher_died`, `no_reference`, `timed_out` or `declared`, else empty.
    pub(super) lost_why: String,
    /// When it was marked lost (ms).
    pub(super) lost_at: Option<u64>,
    /// A verified session acted on its item: it is running without a reference (RG-216-15).
    pub(super) adopted: bool,
    /// The pilot declared a ref-less lost session ended (RG-216-19).
    pub(super) ended_by_pilot: bool,
    /// Launch time (ms), stamped at the reserve.
    pub(super) started_at: Option<u64>,
    /// `launching = "1"`: a launch was possible (RG-216-13); an absent field reads as present.
    pub(super) launching: bool,
    /// The figures kept in the record (ST-253 RG-253-2); all absent when never kept.
    /// Read by the spend and the cost read (RG-253-4, 6).
    pub(super) figures: anvil_agents::provider::Figures,
    /// The one line of facts why the session has its model (RG-253-9); empty when none.
    pub(super) why: String,
    /// The class kept of the ended run that handed nothing over (RG-253-12);
    /// an absent word reads `Unknown`.
    pub(super) class: anvil_agents::delegation::Class,
    /// The refusal id of a refused code hand-over (RG-253-11); empty when none.
    pub(super) hand_over_refused: String,
    /// The head read at a contested code hand-over: the fallback of the previous range (RG-253-15).
    pub(super) head: String,
    /// `1` while the ended session waits for the pilot's answer (RG-253-13);
    /// re-armed when the wait leaves.
    pub(super) question_wait: bool,
}

impl Rec {
    /// RG-216-1: the one reader of the lifecycle facts.
    pub(super) fn lifecycle(&self) -> anvil_agents::session::Lifecycle {
        anvil_agents::session::lifecycle(&anvil_agents::session::SessionFacts {
            released: self.released,
            lost: self.lost,
            adopted: self.adopted,
            ended_by_pilot: self.ended_by_pilot,
            has_tool_ref: self.tool_ref.is_some(),
            state: self.state,
        })
    }
}

/// Records of the work item `chantier` of `repo` that count toward the cap: `counts_toward_cap`
/// of `Rec::lifecycle`, released ones apart (RG-216-1). `reserve` counts through it.
pub(super) fn cap_count(
    all: &[Rec],
    reg: &impl scope::ProjectOf,
    chantier: &str,
    repo: &str,
) -> usize {
    let key = super::chantier::key_of(reg, repo, chantier);
    all.iter()
        .filter(|r| scope::works_for(reg, r, &key, repo))
        .filter(|r| r.lifecycle().counts_toward_cap())
        .count()
}

/// RG-216-25: the five `other_actions` of a `session.list` row, in the fixed order. `unavailable`
/// is `observation_since(..).is_some()`; `resume` is `resume_guard` for the row's work item.
pub(super) fn other_actions(
    rec: &Rec,
    unavailable: bool,
    resume: Result<(), &'static str>,
) -> Value {
    let [stop, lost, ended] = anvil_agents::reconcile::session_verbs(&SessionVerbFacts {
        lifecycle: rec.lifecycle(),
        has_ref: rec.tool_ref.is_some(),
        observation_since: unavailable.then_some(0), // only presence is read
    });
    let confirm = [
        ("id", Value::Str(rec.id.clone())),
        ("confirm", Value::Bool(true)),
    ];
    let id = [("id", Value::Str(rec.id.clone()))];
    let item = [("chantier", Value::Str(rec.chantier.clone()))];
    let resume_in = [item[0].clone(), ("option", Value::Str("resume".into()))];
    let entry =
        |action: &str, label: &str, on: Result<(), &str>, to: &str, input: &[(&str, Value)]| {
            let expects = object([
                ("action", Value::Str(to.into())),
                ("input", object(input.iter().cloned())),
            ]);
            object([
                ("action", Value::Str(action.into())),
                ("label", Value::Str(label.into())),
                ("enabled", Value::Bool(on.is_ok())),
                ("reason", Value::Str(on.err().unwrap_or_default().into())),
                ("expects", expects),
            ])
        };
    Value::List(vec![
        entry("stop", "Stop", stop.1, "agents.session.stop", &id),
        entry(
            "declare_lost",
            "Declare lost",
            lost.1,
            "agents.session.declare-lost",
            &confirm,
        ),
        entry(
            "declare_ended",
            "Declare ended",
            ended.1,
            "agents.session.declare-ended",
            &confirm,
        ),
        entry(
            "reconcile_now",
            "Reconcile now",
            Ok(()),
            "agents.reconcile",
            &item,
        ),
        entry(
            "resume",
            "Resume",
            resume,
            "agents.chantier.decide",
            &resume_in,
        ),
    ])
}

/// Adds the work item's `rev` to the `resume` entry's `expects.input`.
fn with_rev(actions: Value, rev: u64) -> Value {
    let Value::List(entries) = actions else {
        return actions;
    };
    let patch = |mut e: Value| {
        if let Value::Object(o) = &mut e
            && o.get("action") == Some(&Value::Str("resume".into()))
            && let Some(Value::Object(x)) = o.get_mut("expects")
            && let Some(Value::Object(i)) = x.get_mut("input")
        {
            i.insert("rev".into(), Value::Int(rev as i64));
        }
        e
    };
    Value::List(entries.into_iter().map(patch).collect())
}

/// RG-216-17: when the tool list was last seen, if that is older than `D_OBSERVE_SECS`.
pub(super) fn observed_since<'a>(
    all: impl Iterator<Item = &'a Rec>,
    read_at: Option<u64>,
    now: u64,
) -> Option<u64> {
    let running = all.filter(|r| r.lifecycle() == Lifecycle::Running);
    anvil_agents::session::observation_since(
        read_at,
        running.filter_map(|r| r.started_at).min(),
        now,
    )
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

pub(super) fn alerts_text(alerts: &[(String, i64)]) -> String {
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
            model_source: ModelSource::parse(&t("model_source")),
            model_effective: t("model_effective"),
            gap: t("gap") == "1",
            tool_session: t("tool_session"),
            parent: t("parent"),
            orchestrates: t("orchestrates"),
            doing: t("doing"),
            doing_at: t("doing_at").parse().ok(),
            tool: t("tool"),
            tool_ref: st.text("tool_ref").filter(|r| !r.is_empty()),
            digest: t("digest"),
            sandbox: t("sandbox") == "1",
            state: State::parse(&t("state")),
            vocabulary_unknown: t("vocabulary") == "1",
            alerts: alerts_of(&t("alerts")),
            links: links_of(&t("links")),
            resuming: t("resuming").parse().ok(),
            released: t("released") == "1",
            phase: t("phase"),
            round: t("round").parse().unwrap_or(0),
            attempt: t("attempt").parse().ok(),
            stopped_by: t("stopped_by"),
            card: t("card"),
            tier: t("tier"),
            lost: t("lost") == "1",
            lost_why: t("lost_why"),
            lost_at: t("lost_at").parse().ok(),
            adopted: t("adopted") == "1",
            ended_by_pilot: t("ended_by_pilot") == "1",
            started_at: t("started_at").parse().ok(),
            launching: t("launching") != "0",
            figures: anvil_agents::provider::Figures::of_texts(|k| st.text(k)),
            why: t("why"),
            class: anvil_agents::delegation::Class::parse(&t("class")),
            hand_over_refused: t("hand_over_refused"),
            head: t("head"),
            question_wait: t("question_wait") == "1",
        });
    }
    Ok(out)
}

/// Every started session with its state now (`state_now`): the one definition of `live`.
pub(super) async fn recs_now<S: Store>(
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

pub(super) async fn settings<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<SessionSettings, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let t = |k: &str| st.as_ref().and_then(|s| s.text(k));
    Ok(SessionSettings::from_texts(
        t("n_sessions").as_deref(),
        t("a_session_secs").as_deref(),
        t("default_sandbox").as_deref(),
    ))
}

/// The run limits of the pilot settings record (ST-253 RG-253-1), read at each launch and
/// each resume.
pub(super) async fn run_limits<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<RunLimits, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let t = |k: &str| st.as_ref().and_then(|s| s.text(k));
    Ok(RunLimits::from_texts(
        t("run_max_tokens").as_deref(),
        t("run_time_limit_secs").as_deref(),
    ))
}

/// The providers a project's code may be sent to (RG-253-8), from the record `settings`
/// keyed `key::scoped(project, "providers")`; no project or no setting reads as both allowed.
pub(super) async fn allowed_providers<S: Store>(
    view: &ModuleStore<'_, S>,
    project: Option<&str>,
) -> Result<anvil_agents::settings::AllowedProviders, ActionError> {
    let Some(project) = project else {
        return Ok(anvil_agents::settings::AllowedProviders::default());
    };
    let key = anvil_agents::key::scoped(project, "providers");
    let st = view.state("settings", &key).await.map_err(map_store)?;
    let text = st.as_ref().and_then(|s| s.text("allowed"));
    Ok(anvil_agents::settings::AllowedProviders::from_text(
        text.as_deref(),
    ))
}

/// The provider of a session record when the project does not allow it (RG-253-8), `None`
/// when allowed; one answer for the resume, the continuation and the late push alert.
pub(super) async fn refused_provider<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl super::scope::ProjectOf,
    rec: &Rec,
) -> Result<Option<Provider>, ActionError> {
    let project = super::scope::session_project(projects, rec);
    let allowed = allowed_providers(view, project.as_deref()).await?;
    let provider = if rec.model.is_empty() {
        if rec.tool == Provider::Vibe.as_str() {
            Provider::Vibe
        } else {
            Provider::ClaudeCode
        }
    } else {
        provider_of(&rec.model)
    };
    Ok((!allowed.allows(provider)).then_some(provider))
}

/// The write that keeps a seen report's figures in the session record (ST-253 RG-253-2):
/// the report's figures when its end is not `working`, no write otherwise, through one
/// helper at every site that reads a report and already writes.
pub(super) fn keep_write(
    id: &str,
    report: &Read<RunReport>,
) -> Vec<(String, String, anvil_core::Change)> {
    let Read::Seen(r) = report else {
        return Vec::new();
    };
    let Some(figures) = anvil_agents::provider::figures_of(r) else {
        return Vec::new();
    };
    let fields: Vec<(&str, String)> = figures.fields().into_iter().collect();
    if fields.is_empty() {
        return Vec::new();
    }
    record("session", id, fields)
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn random_hex(n: usize) -> Result<String, ActionError> {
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

pub(super) async fn caller_with<S: Store>(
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
    /// The session's working copy (RG-209-36).
    pub copy: String,
    /// My agent, not released: reads every scope, writes none (ST-71 RG-ST71-2.1).
    pub reads_all: bool,
}

/// The record of a started session, borrowed as an identity session (ST-249).
fn as_session(r: &Rec) -> identity::Session<'_> {
    identity::Session {
        digest: r.digest.as_str(),
        role: r.role.as_str(),
        card: r.card.as_str(),
        orchestrates: r.orchestrates.as_str(),
        released: r.released,
    }
}

/// The started session that `caller` names, proven by the token presented; `None` for the pilot
/// or an unstarted identity.
pub(crate) async fn proven<S: Store>(
    view: &ModuleStore<'_, S>,
    caller_id: Option<&str>,
) -> Result<Option<Proven>, ActionError> {
    Ok(caller(view, caller_id).await?.map(|r| Proven {
        reads_all: identity::reads_all(as_session(&r)),
        repo: r.repo,
        copy: r.copy,
    }))
}

/// How a caller stands against the role cards (ST-192 RG-192-6, 7, 17).
pub(crate) enum Who {
    /// The pilot, no session, or an identity no session started.
    Unproven,
    /// A started session, wrong token: the card of its record, and the refusal.
    Mismatch(Option<&'static RoleCard>, ActionError),
    /// Proven, its role has no card.
    NoCard(String),
    /// Proven, its card changed since it started.
    Stale(&'static RoleCard),
    Card(&'static RoleCard),
}

pub(crate) async fn who<S: Store>(
    view: &ModuleStore<'_, S>,
    caller_id: Option<&str>,
) -> Result<Who, ActionError> {
    let Some(c) = caller_id else {
        return Ok(Who::Unproven);
    };
    let rec = recs(view).await?.into_iter().find(|r| r.id == c);
    Ok(
        match identity::who(rec.as_ref().map(as_session), claimed_digest().as_deref()) {
            Standing::Unproven => Who::Unproven,
            Standing::Mismatch(card) => {
                let e = refuse(
                    "identity_mismatch",
                    format!("{c} is a started session and the token presented is not its own"),
                );
                Who::Mismatch(card, e)
            }
            Standing::NoCard(role) => Who::NoCard(role),
            Standing::Stale(k) => Who::Stale(k),
            Standing::Card(k) => Who::Card(k),
        },
    )
}

fn read_at_path(data: &Path) -> PathBuf {
    data.join("sessions").join("read-at")
}

/// Time (ms) of the last good read of the tool on this device.
pub(super) fn read_at(data: &Path) -> Option<u64> {
    std::fs::read_to_string(read_at_path(data))
        .ok()?
        .trim()
        .parse()
        .ok()
}

pub(super) fn write_read_at(data: &Path, ms: u64) -> std::io::Result<()> {
    let p = read_at_path(data);
    let tmp = p.with_extension("tmp");
    std::fs::create_dir_all(data.join("sessions"))?;
    std::fs::write(&tmp, ms.to_string())?;
    std::fs::rename(tmp, p)
}

/// Exclusive lock from the live count to the insert (RG-ST38a-1.1 step 3); ST-39 also holds it
/// around every write of a work item record (RG-ST39-1.11). Not re-entrant: take it once.
pub(super) fn lock(data: &Path) -> Result<File, ActionError> {
    lock_named(data, "sessions.lock")
}

/// An exclusive lock on `<data>/<name>`, held until the file is dropped.
pub(super) fn lock_named(data: &Path, name: &str) -> Result<File, ActionError> {
    let io = |e: std::io::Error| ActionError::tool_error("session_lock_failed", e.to_string());
    std::fs::create_dir_all(data).map_err(io)?;
    let f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.join(name))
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
    /// The launch's own model; empty when none is given.
    model: String,
    source: ModelSource,
    effort: String,
    base: String,
    prompt: String,
    sandbox: Option<bool>,
    /// The project of an orchestrator start (ST-50), else empty.
    orchestrates: String,
    /// A machine launch (ST-76): `base` is a stored commit the copy starts at. Never set from input.
    machine: bool,
    /// `(key, project)` of a setup launch (ST-78): no gate, no cap, `setup` stamped on the record.
    setup: Option<(String, String)>,
    /// The attempt a driver was told (ST-208 RG-208-19), `None` for a hand launch.
    expected: Option<u32>,
}

fn start_of(input: &Value) -> Start {
    // RG-2: the launch's own model, stored with the source `launch`.
    let model = s(input, "model");
    Start {
        chantier: s(input, "chantier"),
        repo: s(input, "repo"),
        role: s(input, "role"),
        source: if model.is_empty() {
            ModelSource::ToolDefault
        } else {
            ModelSource::Launch
        },
        model,
        effort: s(input, "effort"),
        base: s(input, "base"),
        prompt: s(input, "prompt"),
        sandbox: input_text(input, "sandbox").map(|v| v == "yes"),
        orchestrates: String::new(),
        machine: false,
        setup: None,
        expected: None,
    }
}

/// The pseudo-project of a launch whose repository is in no project (ST-192 Q-4).
pub(super) const UNASSIGNED: &str = "unassigned";

fn as_refusal(r: anvil_agents::session::Refused) -> ActionError {
    refuse(r.id, r.message)
}

fn opt(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}

/// Files of one session: the tool-server config and the settings, identity in `env`.
pub(super) fn write_files(
    dir: &Path,
    id: &str,
    token: &str,
    store: &Path,
    sandbox: bool,
    allow: &[String],
    deny: &[String],
) -> std::io::Result<(PathBuf, PathBuf)> {
    let env = json!({"ANVIL_SESSION": id, TOKEN_VAR: token});
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    let mcp = json!({"mcpServers": {"anvil": {
        "command": exe,
        "args": ["mcp", "--store", store.to_string_lossy()],
        "env": env,
    }}});
    let store_text = store.to_string_lossy();
    let status = crate::status_line::command(&exe, &store_text);
    let mut settings = json!({"env": env, "statusLine": {"type": "command", "command": status}});
    if sandbox {
        settings["sandbox"] = json!({"enabled": true});
    }
    if !allow.is_empty() {
        settings["permissions"] = json!({"allow": allow});
        if !deny.is_empty() {
            settings["permissions"]["deny"] = json!(deny);
        }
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
        LaunchError::Unconfirmed(why) | LaunchError::DeliveryUnconfirmed(why) => refuse(
            anvil_agents::refusal::SESSION_LOST,
            format!("{why}: the session may be running"),
        ),
    }
}

/// The stories `chantier` comes after in the epics `mine` holds (`project`, `repo`), in epic
/// order, each with the `(project, repo)` that declares it: `mine` first, else another project.
fn deps_of(
    listed: &Value,
    chantier: &str,
    mine: impl Fn(&str, &str) -> bool,
) -> Vec<(String, String, String)> {
    let field = |v: &Value, k: &str| match v {
        Value::Object(o) => o.get(k).cloned(),
        _ => None,
    };
    let list = |v: Option<Value>| match v {
        Some(Value::List(l)) => l,
        _ => Vec::new(),
    };
    let text = |v: &Value, k: &str| match field(v, k) {
        Some(Value::Str(t)) => t,
        _ => String::new(),
    };
    // (own epic, story, project, repo)
    let mut stories: Vec<(bool, Value, String, String)> = Vec::new();
    for e in list(field(listed, "epics")) {
        let (project, repo) = (text(&e, "project"), text(&e, "repo"));
        let own = mine(&project, &repo);
        let of = |s| (own, s, project.clone(), repo.clone());
        stories.extend(list(field(&e, "stories")).into_iter().map(of));
    }
    let after: Vec<String> = stories
        .iter()
        .filter(|(own, s, ..)| *own && text(s, "id").eq_ignore_ascii_case(chantier))
        .flat_map(|(_, s, ..)| list(field(s, "after")))
        .filter_map(|d| match d {
            Value::Str(d) => Some(d.to_lowercase()),
            _ => None,
        })
        .collect();
    let named = |s: &Value| text(s, "id").to_lowercase();
    let owned = |id: &str| stories.iter().any(|(own, s, ..)| *own && named(s) == id);
    let mut deps = Vec::new();
    for (own, s, project, repo) in &stories {
        let id = named(s);
        let dep = (id.clone(), project.clone(), repo.clone());
        if after.contains(&id) && (*own || !owned(&id)) && !deps.contains(&dep) {
            deps.push(dep);
        }
    }
    deps
}

impl<R: anvil_core::Repo> Agents<R> {
    /// Steps 1 to 7 of RG-ST38a-1.1; a refusal at any step leaves nothing behind.
    // ponytail: a crash between the record insert and the launch leaves a record and a copy
    // (shown `unknown`); the end of the work item returns them (`agents_end.rs`).
    pub(super) async fn session_launch<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        if by.is_some_and(|r| r.orchestrates == orchestrator::MY_AGENT) {
            return Err(refuse(
                MY_AGENT_NO_LAUNCH,
                "my agent reads and proposes; it launches no session",
            ));
        }
        let ask = start_of(input);
        if reserved(&ask.chantier)
            || setup::reserved(&ask.chantier)
            || triage::reserved(&ask.chantier)
        {
            return Err(refuse(
                "chantier_invalid",
                "orch-, setup- and triage- are reserved",
            ));
        }
        check_plain_role(&ask.role).map_err(|r| refuse(r.id, r.message))?;
        setup::check_plain_role(&ask.role).map_err(|r| refuse(r.id, r.message))?;
        triage::check_plain_role(&ask.role).map_err(|r| refuse(r.id, r.message))?;
        self.launch_of(ask, ctx, None).await
    }

    /// RG-216-22: before any write, the first `after` story of the epic that is not `Finished`
    /// (by its work item's `End`) refuses `story_blocked` with data `cause`. Work-item launches only.
    async fn prerequisites<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ask: &Start,
    ) -> Result<(), ActionError> {
        let reg = scope::Registry(ctx.projects);
        let home = scope::ProjectOf::of_repo(&reg, &ask.repo);
        // whoever asks: the waits of the project the launch lands in, on any project's stories
        let who = scope::Scope::Pilot;
        let listed = super::epic::epics_in(who, "", "", ctx).await?;
        let mine = |project: &str, repo: &str| match project {
            "" => scope::same_scope(&reg, repo, &ask.repo),
            p => home.as_deref() == Some(p),
        };
        for (name, project, repo) in deps_of(&listed, &ask.chantier, mine) {
            let st = match project.as_str() {
                "" => super::chantier::load_of(&ctx.store, &reg, &repo, &name).await?,
                p if home.as_deref() == Some(p) => {
                    super::chantier::load_of(&ctx.store, &reg, &ask.repo, &name).await?
                }
                p => {
                    let key = anvil_agents::key::scoped(p, &name);
                    super::chantier::load(&ctx.store, &key).await?
                }
            };
            let cause = match anvil_agents::reconcile::prerequisite(st.as_ref().map(|s| &s.rec)) {
                Prereq::Finished => continue,
                Prereq::Open => ("prerequisite_open", "open"),
                Prereq::Abandoned => ("prerequisite_abandoned", "abandoned"),
                Prereq::NotStarted => ("prerequisite_not_started", "not started"),
            };
            let data = object([
                ("cause", Value::Str(cause.0.into())),
                ("after", Value::Str(name.clone())),
            ]);
            let why = format!("{} is after {name} ({})", ask.chantier, cause.1);
            return Err(refuse("story_blocked", why).with_data(data));
        }
        Ok(())
    }

    /// `agents.orchestrator.start` after its own checks: a launch of the role `orchestrator` in the
    /// pseudo work item of `project` (ST-50 RG-ST50-1.1, 1.4).
    pub(super) async fn launch_orchestrator<S: Store>(
        &self,
        project: &str,
        repo: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let ask = Start {
            chantier: orchestrator::chantier_of(project),
            repo: repo.into(),
            role: orchestrator::ROLE.into(),
            prompt: orchestrator::prompt(project),
            orchestrates: project.into(),
            ..start_of(&Value::Object(Default::default()))
        };
        self.launch_of(ask, ctx, None).await
    }

    /// `agents.setup.start` after its checks: a confined launch of the role `setup` in the pseudo
    /// work item of `(project, repo)` (ST-78 RG-78-2, RG-78-3).
    pub(super) async fn launch_setup<S: Store>(
        &self,
        key: &str,
        project: &str,
        repo: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let ask = Start {
            chantier: setup::chantier_of(key),
            repo: repo.into(),
            role: setup::ROLE.into(),
            prompt: setup::prompt(project, repo),
            setup: Some((key.into(), project.into())),
            ..start_of(&Value::Object(Default::default()))
        };
        self.launch_of(ask, ctx, None).await
    }

    /// `agents.inbox.triage` after its checks: a confined launch of the role `inbox-triager` in the
    /// pseudo work item of `repo`; one live at a time (ST-94, B-1).
    pub(super) async fn launch_triage<S: Store>(
        &self,
        repo: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let ask = Start {
            chantier: triage::chantier_of(repo),
            repo: repo.into(),
            role: triage::ROLE.into(),
            prompt: triage::prompt(repo),
            ..start_of(&Value::Object(Default::default()))
        };
        self.launch_of(ask, ctx, None).await
    }

    /// `agents.story.draft`: a `story-writer` launch whose first instruction frames the friction
    /// as data (ST-67). A refused text or launch starts nothing.
    pub(super) async fn launch_story<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let prompt = story::prompt(&s(input, "text")).map_err(|r| refuse(r.id, r.message))?;
        let ask = Start {
            chantier: format!("story-{}", random_hex(4)?),
            repo: s(input, "repo"),
            role: story::ROLE.into(),
            prompt,
            ..start_of(&Value::Object(Default::default()))
        };
        self.launch_of(ask, ctx, None).await
    }

    /// The machine's launch (ST-76 RG-76-3): the same path and gate as `session start`, in the
    /// work item's `role`, the copy at the stored commit `base` (empty: the repository head).
    #[allow(clippy::too_many_arguments)] // ponytail: group role, base, prompt into `Launch` when S-A2 reshapes the driver
    pub(super) async fn launch_machine<S: Store>(
        &self,
        name: &str,
        repo: &str,
        role: &str,
        base: &str,
        prompt: &str,
        expected: Option<u32>,
        ctx: &Context<'_, S>,
        run: Option<&crate::modules::review_port::StoreReviews>,
    ) -> Result<Output, ActionError> {
        let ask = Start {
            chantier: name.into(),
            repo: repo.into(),
            role: role.into(),
            base: base.into(),
            prompt: prompt.into(),
            machine: true,
            expected,
            ..start_of(&Value::Object(Default::default()))
        };
        self.launch_of(ask, ctx, run).await
    }

    async fn launch_of<S: Store>(
        &self,
        mut ask: Start,
        ctx: &Context<'_, S>,
        run: Option<&crate::modules::review_port::StoreReviews>,
    ) -> Result<Output, ActionError> {
        if !valid_name(&ask.chantier) {
            return Err(refuse("chantier_invalid", "chantier must match [a-z0-9-]+"));
        }
        self.prerequisites(ctx, &ask).await?;
        validate_role(&ask.role).map_err(|r| refuse(r.id, r.message))?;
        if !ask.model.is_empty() {
            validate_model(&ask.model).map_err(|r| refuse(r.id, r.message))?;
        }
        let card = self.launch_card(ctx, &ask).await?;
        ask.prompt = card::launch_prompt(card, &ask.prompt);
        if !ask.effort.is_empty() {
            validate_effort(&ask.effort).map_err(|r| refuse(r.id, r.message))?;
        }
        let pin = super::role::declaration(&ctx.store, &ask.role).await?;
        let tiers = tiers(&ctx.store).await?;
        let mode = super::limit::quota_mode(&ctx.store, ctx.clock.now()).await?;
        let gesture = matches!(
            ctx.principal,
            anvil_core::Principal::Pilot | anvil_core::Principal::LocalCli
        );
        // RG-2: the Claude quota gate does not hold a launch whose explicit or declared model
        // is Vibe's; only the router's choice comes after the gate.
        let known = match ask.source {
            ModelSource::Launch => Some(ask.model.as_str()),
            _ => pin.as_ref().map(|p| p.model.as_str()),
        };
        if !known.is_some_and(|m| provider_of(m) == Provider::Vibe) {
            router::gate(mode, &ask.role, gesture).map_err(|id| {
                let why = match id {
                    "quota_economy" => "quota at 75 percent or more: background launches wait",
                    _ => "quota at 90 percent or more: only the pilot launches",
                };
                refuse(id, why)
            })?;
        }
        // RG-2: an agent may name a Mistral model only.
        if ask.source == ModelSource::Launch
            && !gesture
            && !known.is_some_and(|m| provider_of(m) == Provider::Vibe)
        {
            return Err(refuse(
                "model_reserved",
                "only the pilot names a Claude model at launch; declare it for the role, or name a mistral- model",
            ));
        }
        let pick = Pick { pin, tiers, mode };
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let cfg = settings(&ctx.store).await?;
        // the caller's sandbox, else the setting (INV-ST38b-9)
        let inherited = by.as_ref().map_or(cfg.default_sandbox, |c| c.sandbox);
        let sandbox = ask.sandbox.unwrap_or(inherited);
        let caps = self.launcher.capabilities();
        check_start(&caps, sandbox, by.as_ref().is_some_and(|c| c.sandbox))
            .map_err(|r| refuse(r.id, r.message))?;
        let base = self.base_of(&ask).await?;
        let store = self.store_file()?;
        let data = data_dir(&store);
        let (id, token) = (format!("s-{}", random_hex(6)?), random_hex(16)?);
        let home = scope::ProjectOf::of_repo(&scope::Registry(ctx.projects), &ask.repo);
        let (dir, name) = (data.to_string_lossy(), &ask.chantier);
        let rec = Reserved {
            copy: match &home {
                Some(p) => scoped_copy_path(&dir, p, name, &id),
                None => copy_path(&dir, name, &id),
            },
            branch: branch_name(&ask.chantier, &id),
            id,
            token,
            base,
            sandbox,
            parent: by.as_ref().map(|c| c.id.clone()).unwrap_or_default(),
            card: card::digest(card),
        };
        let (created, routed, coding, _lease) = self.reserve(ctx, &ask, &rec, &data, &pick).await?;
        if let Some((c, sheet)) = coding {
            let root = Path::new(&ask.repo);
            let sheet = sheet.as_deref();
            // RG-253-15: a contested code hand-over stores no commit on its entry; the range
            // then takes the head the wiring stored on that session's record at the hand-over.
            let fallback = {
                let all = recs(&ctx.store).await?;
                c.history
                    .iter()
                    .rev()
                    .find(|e| e.kind == "submitted" && e.phase == "code")
                    .and_then(|e| all.iter().find(|r| r.id == e.by))
                    .and_then(|r| opt(&r.head))
            };
            ask.prompt += &super::pack::pack_for(
                root,
                &ask.chantier,
                &c,
                sheet,
                &rec.base,
                &store,
                fallback.as_deref(),
            );
        }
        ask.prompt += &self
            .launch_review(ctx, &ask.repo, &ask.chantier, &rec.id, run)
            .await?;
        (ask.model, ask.source, ask.effort) = (routed.model, routed.source, routed.effort);
        let memory = caps.contains(&Capability::Memory);
        let limits = run_limits(&ctx.store).await?;
        let spec = match self
            .make_copy(&ask, &rec, card, &store, &data, memory, limits)
            .await
        {
            Ok(spec) => spec,
            Err(e) => return self.undo(ctx, &ask, &rec, &data, created, e).await,
        };
        self.seam("marker");
        // the marker is persisted before the call; the call happens only if it is (RG-216-13)
        let marker = record(CAT, &rec.id, vec![("launching", "1".into())]);
        if self.fails("marker") || ctx.store.apply(&marker).await.is_err() {
            let why =
                ActionError::tool_error("launch_failed", "the launch marker cannot be written");
            return self.undo(ctx, &ask, &rec, &data, created, why).await;
        }
        match self.launcher.launch(&spec) {
            Ok(tool_ref) => {
                self.seam("launched");
                self.started(ctx, &ask, &rec, tool_ref, memory).await
            }
            Err(LaunchError::Unconfirmed(why)) => {
                // possibly running: the record stays `lost`, copy and files kept (RG-216-14)
                let kind = if why.contains("did not answer") {
                    "timed_out"
                } else {
                    "no_reference"
                };
                let w = record(
                    CAT,
                    &rec.id,
                    vec![
                        ("lost", "1".into()),
                        ("lost_at", ctx.clock.now().to_string()),
                        ("lost_why", kind.into()),
                    ],
                );
                ctx.store.apply(&w).await.map_err(map_apply)?;
                Err(refuse(
                    anvil_agents::refusal::SESSION_LOST,
                    format!("{}: {why}; the session may be running", rec.id),
                ))
            }
            Err(e) => {
                let why = tool_ref_error(e);
                self.undo(ctx, &ask, &rec, &data, created, why).await
            }
        }
    }

    /// The role card of a launch, accepted for the launch's project (RG-192-5, 10), before anything exists.
    async fn launch_card<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ask: &Start,
    ) -> Result<&'static RoleCard, ActionError> {
        let card = card_of(&ask.role, &ask.orchestrates)
            .ok_or_else(|| as_refusal(card::role_has_no_card(&ask.role)))?;
        let project = if !ask.orchestrates.is_empty() {
            match ask.orchestrates.as_str() {
                orchestrator::MY_AGENT => UNASSIGNED.to_string(),
                p => p.to_string(),
            }
        } else if ask.setup.is_some() {
            UNASSIGNED.to_string()
        } else {
            let reg = scope::Registry(ctx.projects);
            match reg.owners(&ask.repo) {
                0 => UNASSIGNED.to_string(),
                1 => scope::ProjectOf::of_repo(&reg, &ask.repo).unwrap_or_default(),
                _ => {
                    return Err(refuse(
                        "project_ambiguous",
                        format!("{} belongs to more than one project", ask.repo),
                    ));
                }
            }
        };
        let stored = ctx
            .store
            .state(
                super::card::CAT,
                &anvil_agents::key::scoped(&project, card.role),
            )
            .await
            .map_err(map_store)?
            .and_then(|st| st.text("digest"));
        let gate = card::CardGate {
            role: &ask.role,
            project: &project,
        };
        gate.check(&ask.orchestrates, stored.as_deref())
            .map_err(as_refusal)
    }

    /// The commit the copy starts from: the repository head. A hand `base` other than the head is
    /// refused (`docs/decisions/ST-38a-launcher.md`); a machine launch starts at its stored commit.
    async fn base_of(&self, ask: &Start) -> Result<String, ActionError> {
        if ask.machine && !ask.base.is_empty() {
            return match is_commit(&ask.base) {
                true => Ok(ask.base.clone()),
                false => Err(refuse(
                    "base_unsupported",
                    "the stored base is not a commit id",
                )),
            };
        }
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
        pick: &Pick,
    ) -> Result<
        (
            bool,
            Routed,
            Option<(anvil_agents::chantier::Chantier, Option<String>)>,
            lease::Taken,
        ),
        ActionError,
    > {
        let _lock = lock(data)?;
        let (cfg, at) = (settings(&ctx.store).await?, read_at(data));
        let now = ctx.clock.now();
        let all = recs(&ctx.store).await?;
        // RG-254-21: no start without room on the machine, whatever the path that funnels
        // through reserve; the refusal names the reason, and machine_full is never stored
        // against the item, so the next tick retries by itself once there is room.
        if let Some(reason) = self.room_verdict(ctx, &all, true).await? {
            return Err(refuse(
                anvil_agents::room::MACHINE_FULL,
                format!("no room on the machine: {}", reason.as_str()),
            ));
        }
        let state_of = |r: &Rec| state_now(r.state, at, now, cfg.a_session_ms);
        let mut extra = Vec::new();
        let mut route = Route::default();
        let mut coding = None;
        // The gate of the item this launch works for, for the cap alert of RG-253-10.
        let mut cap = None;
        let (new, key) = if let Some((setup_key, project)) = &ask.setup {
            // no gate, no cap: one live session per (project, repo) instead (ST-78 RG-78-2)
            let prior = ctx
                .store
                .state(super::setup::SETUP, setup_key)
                .await
                .map_err(map_store)?;
            let prior = prior.and_then(|p| p.text("session")).unwrap_or_default();
            if all
                .iter()
                .any(|r| r.id == prior && !r.released && super::setup::running(state_of(r)))
            {
                return Err(refuse(LAUNCH_EXISTS, format!("{prior} is still running")));
            }
            extra = super::setup::start_writes(setup_key, project, &ask.repo, &rec.id, now);
            (Vec::new(), vec![("setup", setup_key.clone())])
        } else if ask.role == triage::ROLE {
            // no gate, no cap: one live triager instead (ST-94, B-1)
            let live = all
                .iter()
                .find(|r| r.role == triage::ROLE && !r.released && state_of(r).live());
            if let Some(r) = live {
                return Err(refuse(LAUNCH_EXISTS, format!("{} is still running", r.id)));
            }
            (Vec::new(), Vec::new())
        } else if ask.orchestrates.is_empty() {
            let gate = self
                .launch_gate(ctx, &ask.chantier, &ask.repo, &ask.role, ask.expected)
                .await?;
            let reg = scope::Registry(ctx.projects);
            // RG-253-5: no start while the budget is spent.
            if super::chantier::budget_spent(gate.rec.budget, &gate.key, &ask.repo, &all, &reg) {
                return Err(refuse("budget_spent", "the work item's budget is spent"));
            }
            let live = cap_count(&all, &reg, &ask.chantier, &ask.repo);
            check_cap(live, cfg.n_sessions).map_err(|r| refuse(r.id, r.message))?;
            route = gate.route;
            if ask.role == "codeur" && gate.phase == "code" {
                coding = Some((gate.rec.clone(), gate.sheet.clone()));
            }
            let task = task_of(&ask.role, &route);
            if router::tier_in(&task, pick.mode).is_err() {
                super::chantier::raise_cap(ctx, &gate.key, &gate.rec, &gate.project).await?;
                let why = format!(
                    "{} of {}: three failed passes at every tier, the pilot arbitrates and analyses the cause",
                    gate.phase, ask.chantier
                );
                return Err(refuse("escalation_exhausted", why));
            }
            cap = Some((gate.key.clone(), gate.rec.clone(), gate.project.clone()));
            let key = [
                ("phase", gate.phase),
                ("round", gate.round.to_string()),
                ("attempt", gate.attempt.to_string()),
            ];
            (gate.writes, key.to_vec())
        } else {
            // no gate, no cap: one per project instead (ST-50 RG-ST50-1.2, 1.3)
            let same: Vec<_> = all
                .iter()
                .filter(|r| r.orchestrates == ask.orchestrates && !r.released)
                .map(|r| (r.id.clone(), state_of(r)))
                .collect();
            check_unique(&same).map_err(|r| refuse(r.id, r.message))?;
            (Vec::new(), Vec::new())
        };
        self.seam("reserved");
        // RG-253-10: a routed tier left without a model stops the launch and asks the pilot,
        // through the same path as the exhausted escalation above; it never takes a costlier
        // model by itself.
        let routed = match pick.route(ask, &route) {
            Ok(r) => r,
            Err(tier) => {
                if let Some((k, r, p)) = &cap {
                    super::chantier::raise_cap(ctx, k, r, p).await?;
                }
                let why = format!(
                    "tier {} of {}: the pilot left the tier without a model, the launch stops and asks the pilot",
                    tier as u8 + 1,
                    ask.chantier
                );
                return Err(refuse("escalation_exhausted", why));
            }
        };
        // RG-253-8: the project's allowed providers bound the model's provider. The refusal
        // happens before the lease is taken: nothing starts and no lease file leaks (da A4).
        let reg = scope::Registry(ctx.projects);
        let project = scope::ProjectOf::of_repo(&reg, &ask.repo);
        let allowed = allowed_providers(&ctx.store, project.as_deref()).await?;
        let provider = provider_of(&routed.model);
        if !allowed.allows(provider) {
            return Err(refuse(
                anvil_agents::refusal::PROVIDER_NOT_ALLOWED,
                format!(
                    "the project allows no launch towards {}: the pilot's provider setting refuses it",
                    provider.as_str()
                ),
            ));
        }
        // ponytail: advisory flock on one device; a second machine on the store is out of scope (RA-T6)
        let lease_path = lease::session_lease_path(data, &rec.id).ok_or_else(|| {
            ActionError::tool_error("launch_failed", "the session id is not a file name")
        })?;
        let held = lease::take(&lease_path).map_err(|e| {
            ActionError::tool_error(
                "launch_failed",
                format!("the launch lease cannot be taken: {e:?}"),
            )
        })?;
        let fields = vec![
            ("chantier", ask.chantier.clone()),
            ("role", ask.role.clone()),
            ("repo", ask.repo.clone()),
            ("base", rec.base.clone()),
            ("branch", rec.branch.clone()),
            ("copy", rec.copy.clone()),
            ("model", routed.model.clone()),
            ("model_source", routed.source.as_str().into()),
            ("tier", routed.tier.clone()),
            ("parent", rec.parent.clone()),
            ("effort", routed.effort.clone()),
            ("tool", provider_of(&routed.model).as_str().into()),
            ("digest", token_digest(&rec.token)),
            ("sandbox", if rec.sandbox { "1" } else { "0" }.into()),
            ("started_at", now.to_string()),
            ("card", rec.card.clone()),
            ("launching", "0".into()),
        ];
        let created = !new.is_empty();
        let mut fields = [fields, key].concat();
        if !ask.orchestrates.is_empty() {
            fields.push(("orchestrates", ask.orchestrates.clone()));
        }
        if routed.source == ModelSource::ToolDefault {
            let alert = [(Alert::RoleUndeclared.as_str().to_string(), now as i64)];
            fields.push(("alerts", alerts_text(&alert)));
        }
        // RG-253-9: the why line of the choice, kept on the record at the reserve.
        if !routed.why.is_empty() {
            fields.push(("why", routed.why.clone()));
        }
        let writes = [record(CAT, &rec.id, fields), new, extra].concat();
        if let Err(e) = ctx.store.apply(&writes).await {
            let _ = std::fs::remove_file(&lease_path);
            return Err(map_apply(e));
        }
        Ok((created, routed, coding, held))
    }

    /// Steps 4 and 5: the copy, then the private files.
    // ponytail: group the copy inputs (store, data, memory, limits) when the driver is reshaped
    #[allow(clippy::too_many_arguments)]
    async fn make_copy(
        &self,
        ask: &Start,
        rec: &Reserved,
        card: &RoleCard,
        store: &Path,
        data: &Path,
        memory: bool,
        limits: RunLimits,
    ) -> Result<LaunchSpec, ActionError> {
        let failed = |why: String| refuse("copy_failed", why);
        if let Some(parent) = Path::new(&rec.copy).parent() {
            std::fs::create_dir_all(parent).map_err(|e| failed(e.to_string()))?;
        }
        let added = if ask.machine {
            let at = self
                .repo
                .worktree_add_at(&ask.repo, &rec.copy, &rec.branch, &rec.base);
            at.await
        } else {
            self.repo
                .worktree_add(&ask.repo, &rec.copy, &rec.branch)
                .await
        };
        added.map_err(|e| failed(format!("{e:?}")))?;
        let dir = data.join("sessions").join(&rec.id);
        let (allow, deny) = (card::allow_rules(card), card::deny_rules(card));
        let (mcp, settings) =
            write_files(&dir, &rec.id, &rec.token, store, rec.sandbox, &allow, &deny)
                .map_err(|e| failed(format!("session files: {e}")))?;
        // ST-254 RG-254-1: the shim folder Anvil writes, first in the session PATH — the
        // cargo shim naming this anvil and the store the launch names, by a temporary file
        // then a rename (write_shim of modules::turn).
        crate::modules::turn::write_shim(data, &self.shim_store()?)
            .map_err(|e| failed(format!("shim: {e}")))?;
        Ok(LaunchSpec {
            name: tool_name(&rec.id),
            copy: rec.copy.clone(),
            model: opt(&ask.model),
            effort: opt(&ask.effort),
            sandbox: rec.sandbox,
            settings_file: settings.to_string_lossy().into_owned(),
            mcp_config: mcp.to_string_lossy().into_owned(),
            // the memory line only for a card that writes memory (RG-192-12)
            prompt: launch_message(
                &ask.prompt,
                memory && card::card_allows(card, "anvil.kg.node.add"),
            ),
            max_budget_usd: None,
            tools: card.tools.map(String::from),
            mode: card.mode,
            read_only: card::read_only(card),
            max_tokens: Some(limits.max_tokens),
            time_limit_secs: Some(limits.time_limit_secs),
            // ST-254 RG-254-1: the shim folder Anvil writes, prepended to the session PATH.
            turn_shim_dir: Some(data.join("turn").to_string_lossy().into_owned()),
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
        // the record first: a cut leaves inert files, never a record (RG-216-13)
        let gone = vec![(CAT.to_string(), rec.id.clone(), Change::Delete)];
        ctx.store.apply(&gone).await.map_err(map_apply)?;
        self.seam("undone");
        // only the copy this launch made (`rec.copy` is new); a missing one is ignored
        let _ = self.repo.worktree_remove(&ask.repo, &rec.copy).await;
        let _ = std::fs::remove_dir_all(data.join("sessions").join(&rec.id));
        if let Some(l) = lease::session_lease_path(data, &rec.id) {
            let _ = std::fs::remove_file(l);
        }
        if created {
            self.forget_chantier(
                ctx,
                &chantier::key_of(&scope::Registry(ctx.projects), &ask.repo, &ask.chantier),
                data,
            )
            .await?;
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
            ("model", Value::Str(model_text(ask))),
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
        let data = self.data()?;
        let caps = self.launcher.capabilities();
        let waiting = self.push_sessions(&ctx.store, "pending").await?;
        let unconfirmed = self.push_sessions(&ctx.store, "unconfirmed").await?;
        let limits = super::limit::open_limits(&ctx.store).await?;
        let now = ctx.clock.now();
        let ask_of = asks(&super::waiting(&ctx.store).await?);
        let listed = recs_now(&ctx.store, &data, now).await?;
        let all: Vec<&Rec> = listed.iter().map(|(r, _)| r).collect();
        let (reg, observed) = (scope::Registry(ctx.projects), read_at(&data));
        let returned = returned_ids(&ctx.store, &reg, &listed).await?;
        let since = observed_since(all.iter().copied(), observed, now);
        // the work item of each row, read once per (item, project)
        let mut items = BTreeMap::new();
        for r in &all {
            let project = scope::session_project(&reg, r).unwrap_or_default();
            let key = (r.chantier.clone(), project);
            if let std::collections::btree_map::Entry::Vacant(v) = items.entry(key) {
                // a read: legacy, unresolved or no project is no work item, nothing is adopted
                let (name, project) = v.key();
                let found = match project.as_str() {
                    "" => Ok(scope::Found::None),
                    p => scope::resolve(ctx, "chantier", name, p).await,
                };
                let st = match found {
                    Ok(scope::Found::One {
                        key, legacy: false, ..
                    }) => super::chantier::load(&ctx.store, &key).await?,
                    _ => None,
                };
                v.insert(st.map(|s| s.rec));
            }
        }
        let rows = listed.iter().map(|(r, state)| {
            let state = *state;
            let age = observe::last_sign_age(self.launcher.as_ref(), state, &r.tool_session, now);
            let word = shown(state, ask_of.get(&r.id).copied(), age);
            let watched = watched_rules(&caps, r.vocabulary_unknown, !r.links.is_empty())
                .iter()
                .map(|w| Value::Str(format!("{}: {}", w.rule, w.reason)))
                .collect();
            let ended = ended_without_return(
                state,
                card::card_of(&r.role, &r.orchestrates)
                    .is_some_and(|c| matches!(c.mode, card::Mode::DontAsk)),
                !r.orchestrates.is_empty(),
                returned.contains(&r.id),
            );
            // RG-7/RG-11: the end of the last run, read only for a Vibe session (empty unread).
            let run_end = if r.tool == "vibe" {
                match r.tool_ref.as_deref().map(|t| self.launcher.report(t)) {
                    Some(Read::Seen(report)) => report.end.as_str(),
                    _ => "",
                }
            } else {
                ""
            };
            let mut alert = if ended {
                Alert::EndedWithoutReturn.as_str().to_string()
            } else {
                alert_word(state).to_string()
            };
            // RG-7: a run ended on budget, quota, failed or undetermined shows `run <end>`.
            if alert.is_empty() && matches!(run_end, "budget" | "quota" | "failed" | "undetermined")
            {
                alert = format!("run {run_end}");
            }
            let text = |v: &str| Value::Str(v.into());
            let project = scope::session_project(&reg, r).unwrap_or_default();
            let mut row = vec![
                ("id", text(&r.id)),
                ("chantier", text(&r.chantier)),
                ("project", text(&project)),
                ("role", text(&r.role)),
                ("model_assigned", text(&assigned_text(r))),
                ("model_effective", text(effective_text(r))),
                (
                    "model_source",
                    text(r.model_source.map_or("", ModelSource::as_str)),
                ),
                ("model_gap", text(if r.gap { "yes" } else { "no" })),
                ("tier", text(&r.tier)),
                ("parent", text(&r.parent)),
                ("orchestrates", text(&r.orchestrates)),
                ("state", text(state.as_str())),
                ("sandbox", text(sandbox_text(r.sandbox))),
                ("alert", text(&alert)),
                ("tool", text(&r.tool)),
                ("run_end", text(run_end)),
                ("copy", text(&r.copy)),
                ("branch", text(&r.branch)),
                ("base", text(&r.base)),
                ("watched", Value::List(watched)),
                ("alerts", Value::Int(r.alerts.len() as i64)),
                (
                    "links",
                    Value::List(r.links.iter().map(link_value).collect()),
                ),
                (
                    "pending_replies",
                    Value::Int(waiting.iter().filter(|s| **s == r.id).count() as i64),
                ),
                (
                    "unconfirmed_replies",
                    Value::Int(unconfirmed.iter().filter(|s| **s == r.id).count() as i64),
                ),
                ("limit", super::limit::limit_value(limits.get(&r.id))),
                ("shown", text(word.as_str())),
            ];
            if let Some(a) = age.filter(|_| word == Shown::Silent) {
                row.push(("silent_secs", Value::Int((a / 1000) as i64)));
            }
            let life = r.lifecycle();
            let unavailable = life == Lifecycle::Running && since.is_some();
            let item = items[&(r.chantier.clone(), project)].as_ref();
            let held = super::chantier::held_recs(
                &all.iter()
                    .copied()
                    .filter(|x| !x.released && scope::same_item(&reg, x, r))
                    .collect::<Vec<_>>(),
            );
            let resume = anvil_agents::reconcile::resume_guard(item, &held);
            let actions = with_rev(
                other_actions(r, unavailable, resume),
                item.map_or(0, |c| c.rev()),
            );
            let observation = match life {
                Lifecycle::Running if unavailable => "unavailable",
                Lifecycle::Running => state.as_str(),
                _ => "",
            };
            let ended_as = match life {
                Lifecycle::Ended(EndedAs::Stopped) => "stopped",
                Lifecycle::Ended(EndedAs::NotFound) => "not_found",
                _ => "",
            };
            let fenced = anvil_agents::session::session_fenced(item, r.attempt, r.released);
            row.extend([
                ("lifecycle", text(life.as_str())),
                ("ended_as", text(ended_as)),
                ("observation", text(observation)),
                ("fenced", Value::Bool(fenced)),
                (
                    "lost_why",
                    text(if life == Lifecycle::Lost {
                        &r.lost_why
                    } else {
                        ""
                    }),
                ),
                ("other_actions", actions),
            ]);
            let int = |n: u64| Value::Int(n as i64);
            let optional = [
                ("observation_since", since.filter(|_| unavailable).map(int)),
                ("attempt", r.attempt.map(|a| int(a.into()))),
                (
                    "lost_since",
                    r.lost_at.filter(|_| life == Lifecycle::Lost).map(int),
                ),
                ("observed_at", observed.map(int)),
            ];
            row.extend(optional.into_iter().filter_map(|(k, v)| Some((k, v?))));
            if !r.doing.is_empty() {
                let at = r.doing_at.map(|t| ("doing_at", int(t)));
                row.push((
                    "declared",
                    object([("doing", text(&r.doing))].into_iter().chain(at)),
                ));
            }
            object(row)
        });
        Ok(object([("sessions", Value::List(rows.collect()))]))
    }

    /// RG-216-15: a `Lost` (or lease-free `Reserved`) record that acts is adopted, before the fence.
    pub(super) async fn adopt_if_lost<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        rec: &Rec,
    ) -> Result<Rec, ActionError> {
        let data = self.data()?;
        let _held = match rec.lifecycle() {
            Lifecycle::Lost => None,
            Lifecycle::Reserved => {
                match lease::session_lease_path(&data, &rec.id).map(|p| lease::take(&p)) {
                    Some(Ok(g)) => Some(g),
                    _ => return Ok(rec.clone()),
                }
            }
            _ => return Ok(rec.clone()),
        };
        let _lock = lock(&data)?;
        let now = recs(&ctx.store).await?;
        let Some(cur) = now.into_iter().find(|r| r.id == rec.id) else {
            return Ok(rec.clone());
        };
        if !matches!(cur.lifecycle(), Lifecycle::Lost | Lifecycle::Reserved) {
            return Ok(cur);
        }
        let fields = vec![
            ("adopted", "1".into()),
            ("lost", String::new()),
            ("lost_why", String::new()),
        ];
        ctx.store
            .apply(&record(CAT, &rec.id, fields))
            .await
            .map_err(map_apply)?;
        let mut cur = cur;
        (cur.adopted, cur.lost) = (true, false);
        Ok(cur)
    }

    /// RG-ST38a-1.6: the pilot or a session of the same chantier; the copy stays.
    pub(super) async fn session_stop<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let all = recs(&ctx.store).await?;
        let not_live = || refuse("session_not_live", format!("{id} is not a live session"));
        let rec = all.iter().find(|r| r.id == id).ok_or_else(not_live)?;
        let reg = scope::Registry(ctx.projects);
        if by.as_ref().is_some_and(|b| !scope::same_item(&reg, b, rec)) {
            return Err(refuse(
                "stop_not_allowed",
                "a session stops only its own chantier's sessions",
            ));
        }
        let tool_ref = rec.tool_ref.clone().ok_or_else(not_live)?;
        if matches!(rec.state, Some(State::Stopped | State::NotFound)) {
            return Err(not_live());
        }
        self.stop_live(ctx, rec, &tool_ref).await?;
        Ok(object([
            ("id", Value::Str(rec.id.clone())),
            ("state", Value::Str(State::Stopped.as_str().into())),
        ]))
    }

    /// The stop itself: no gesture holds the copy, the tool stops, the state is stored (also
    /// `agents.orchestrator.retire`).
    pub(super) async fn stop_live<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        rec: &Rec,
        tool_ref: &str,
    ) -> Result<(), ActionError> {
        self.copy_in_use(ctx, rec).await?;
        self.launcher
            .stop(tool_ref)
            .map_err(|e| ActionError::tool_error("stop_failed", e))?;
        let by = match ctx.principal {
            anvil_core::Principal::Pilot | anvil_core::Principal::LocalCli => "pilot",
            anvil_core::Principal::Agent { session: None } => "system",
            _ => "agent",
        };
        let w = record(
            CAT,
            &rec.id,
            vec![
                ("state", State::Stopped.as_str().into()),
                ("stopped_by", by.into()),
            ],
        );
        ctx.store.apply(&w).await.map_err(map_apply).map(drop)
    }

    /// `copy_in_use`: a gesture Authorized or Running still references the copy (ST-37 AC-4.3).
    pub(super) async fn copy_in_use<S: Store>(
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
        let (mut changed, mut raised) = self.poll_once(ctx).await?;
        // the scan and the delivery (RG-ST38b-3.7); a delivery called the tool, so read it again
        if self.push_round(ctx).await?
            && let Ok((c, a)) = self.poll_once(ctx).await
        {
            (changed, raised) = (changed + c, raised + a);
        }
        raised += self.limit_scan(ctx).await?;
        Ok(object([
            ("changed", Value::Int(changed)),
            ("alerts", Value::Int(raised)),
        ]))
    }

    /// One read under `T_read`, the rules, one write of what changed: `(sessions changed, alerts)`.
    pub(super) async fn poll_once<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<(i64, i64), ActionError> {
        let data = self.data()?;
        let all = recs(&ctx.store).await?;
        let now = ctx.clock.now();
        let tool_refs: BTreeMap<String, String> = all
            .iter()
            .filter_map(|r| Some((r.id.clone(), r.tool_ref.clone()?)))
            .collect();
        let sessions = all.into_iter().map(|r| {
            let tracked = Tracked {
                id: r.id,
                tool_ref: r.tool_ref,
                state: r.state,
                vocabulary_unknown: r.vocabulary_unknown,
                resuming: resuming(r.resuming, now),
            };
            let details = PollDetails {
                started_at: r.started_at,
                released: r.released,
                tool_session: r.tool_session,
                model: r.model,
                model_source: r.model_source,
                model_effective: r.model_effective,
                gap: r.gap,
                alerts: r.alerts,
            };
            (tracked, details)
        });
        observe::poll_once(
            self.launcher.as_ref(),
            sessions,
            now,
            |e| ActionError::tool_error("session_read_failed", format!("{e:?}")),
            async |batch| {
                let mut writes = Vec::new();
                for (id, pending) in batch {
                    // RG-253-2: a session that stops keeps the figures of the run it ended.
                    if let Some((State::Stopped | State::Inactive, _)) = pending.state
                        && let Some(tool_ref) = tool_refs.get(&id)
                    {
                        writes.extend(keep_write(&id, &self.launcher.report(tool_ref)));
                    }
                    writes.extend(record(CAT, &id, poll_fields(pending)));
                }
                ctx.store.apply(&writes).await.map_err(map_apply)?;
                Ok(())
            },
            |at| {
                write_read_at(&data, at)
                    .map_err(|e| ActionError::tool_error("session_read_failed", e.to_string()))
            },
        )
        .await
    }
}

fn poll_fields(pending: Pending) -> Vec<(&'static str, String)> {
    let flag = |on| if on { "1".to_string() } else { String::new() };
    let mut fields = Vec::new();
    if let Some((state, unknown)) = pending.state {
        fields.push(("state", state.as_str().to_string()));
        fields.push(("vocabulary", flag(unknown)));
    }
    fields.extend(pending.tool_session.map(|id| ("tool_session", id)));
    fields.extend(
        pending
            .model_effective
            .map(|model| ("model_effective", model)),
    );
    fields.extend(pending.gap.map(|gap| ("gap", flag(gap))));
    fields.extend(
        pending
            .alerts
            .map(|alerts| ("alerts", alerts_text(&alerts))),
    );
    fields
}

/// What a start has decided before anything exists.
struct Reserved {
    id: String,
    token: String,
    copy: String,
    branch: String,
    base: String,
    sandbox: bool,
    parent: String,
    /// Digest of the role card, stamped on the record.
    card: String,
}

/// Sessions that handed something back since launch: a `submitted` entry of their work item,
/// a gesture they deposited, a report (ST-194 T-2).
pub(super) async fn returned_ids<S: Store>(
    view: &ModuleStore<'_, S>,
    reg: &scope::Registry<'_>,
    sessions: &[(Rec, State)],
) -> Result<std::collections::BTreeSet<String>, ActionError> {
    let mut out = std::collections::BTreeSet::new();
    let mut reported = std::collections::BTreeSet::new();
    for (_, st) in view.records("gesture").await.map_err(map_store)? {
        let session = st.text("session").unwrap_or_default();
        if st.text("form").as_deref() == Some("point") {
            // the project of the reporting session; a pilot's point (no session) names the item alone
            let by = sessions.iter().find(|(r, _)| r.id == session);
            let project = by.and_then(|(r, _)| scope::session_project(reg, r));
            if session.is_empty() || project.is_some() {
                reported.insert((project, st.text("chantier").unwrap_or_default()));
            }
        }
        if !session.is_empty() {
            out.insert(session);
        }
    }
    for (r, _) in sessions {
        // ponytail: a pilot's point (no session) still matches every homonym (ST-194)
        let mine = (scope::session_project(reg, r), r.chantier.clone());
        if reported.contains(&(None, r.chantier.clone())) || reported.contains(&mine) {
            out.insert(r.id.clone());
            continue;
        }
        let Some(work) = scope::session_item(view, reg, r).await? else {
            continue;
        };
        if work
            .rec
            .history
            .iter()
            .any(|e| e.kind == "submitted" && e.by == r.id)
        {
            out.insert(r.id.clone());
        }
    }
    Ok(out)
}

/// The alert a state shows in a listing, else empty.
pub(super) fn alert_word(state: State) -> &'static str {
    match state {
        State::WaitingPermission => Alert::WaitingPermission.as_str(),
        State::NotFound => Alert::NotFound.as_str(),
        _ => "",
    }
}

/// A commit id: hex only, so it is safe as a revision argument.
pub(super) fn is_commit(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn link_value(l: &Link) -> Value {
    let text = |v: &str| Value::Str(v.into());
    object([
        ("from", text(&l.from)),
        ("to", text(&l.to)),
        ("by", text(&l.by)),
    ])
}

/// What `launch_of` reads before the lock: the pin, the tiers, the quota mode (ST-138).
struct Pick {
    pin: Option<Declaration>,
    tiers: Tiers,
    mode: router::Mode,
}

/// Model, effort, tier and why line a launch starts with (RG-253-9).
struct Routed {
    model: String,
    source: ModelSource,
    effort: String,
    tier: String,
    /// The one line of facts why the launch has its model; empty for a `setup` launch.
    why: String,
}

fn task_of(role: &str, r: &Route) -> router::Task {
    router::Task {
        role: role.into(),
        has_skeleton: r.has_skeleton,
        zone: r.zone,
        fan_in: r.fan_in,
        failed_passes: r.failed_passes,
    }
}

impl Pick {
    /// A pin first; `setup` without a pin stays `sonnet`; else the router. The launch's own effort wins.
    /// `Err(tier)`: the routed tier was left without a model and no pin or model named at the
    /// launch wins (RG-253-10) — the launch stops and asks the pilot.
    fn route(&self, ask: &Start, r: &Route) -> Result<Routed, router::Tier> {
        let own = |e: Option<String>| {
            Some(ask.effort.clone())
                .filter(|e| !e.is_empty())
                .or(e)
                .unwrap_or_default()
        };
        if ask.setup.is_some() && self.pin.is_none() {
            return Ok(Routed {
                model: "sonnet".into(),
                source: ModelSource::Role,
                effort: own(None),
                tier: String::new(),
                why: String::new(),
            });
        }
        // `reserve` refused an exhausted task before this call
        let tier =
            router::tier_in(&task_of(&ask.role, r), self.mode).unwrap_or(router::Tier::Three);
        // RG-253-10: a tier left without a model stops the launch, unless a pin or a model
        // named at the launch wins; it never takes a costlier model by itself.
        if ask.source != ModelSource::Launch
            && self.pin.is_none()
            && router::declaration_of(&self.tiers, tier).is_none()
        {
            return Err(tier);
        }
        let (d, source) = router::choose(tier, self.pin.as_ref(), &self.tiers);
        // RG-2: the launch's own model overrides the declaration and the router's choice.
        let (model, source) = if ask.source == ModelSource::Launch {
            (ask.model.clone(), ModelSource::Launch)
        } else {
            (d.model, source)
        };
        // RG-253-9: the line of facts; a launch-named model is not the pin's doing.
        let pin = self
            .pin
            .as_ref()
            .filter(|_| ask.source != ModelSource::Launch);
        let why = router::why_line(&task_of(&ask.role, r), self.mode, pin, tier, source);
        Ok(Routed {
            model,
            source,
            effort: own(d.effort),
            tier: (tier as u8 + 1).to_string(),
            why,
        })
    }
}

fn model_text(ask: &Start) -> String {
    match ask.source {
        ModelSource::Role | ModelSource::Router | ModelSource::Launch => ask.model.clone(),
        ModelSource::ToolDefault => format!("tool default (role {} has no declaration)", ask.role),
    }
}

fn assigned_text(r: &Rec) -> String {
    match (r.model.is_empty(), r.model_source) {
        (true, Some(_)) => "tool default".into(),
        _ => r.model.clone(),
    }
}

fn effective_text(r: &Rec) -> &str {
    if r.model_effective.is_empty() {
        "unknown"
    } else {
        &r.model_effective
    }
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

/// `agents.settings.run-limits` (pilot only, RG-253-1): stores `max_tokens` and
/// `time_limit_secs` as `run_max_tokens` and `run_time_limit_secs` of the pilot settings
/// record.
pub(super) async fn run_limits_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let Some(&Value::Int(max_tokens)) = o.get("max_tokens") else {
        unreachable!("max_tokens is required")
    };
    let Some(&Value::Int(time_limit_secs)) = o.get("time_limit_secs") else {
        unreachable!("time_limit_secs is required")
    };
    let fields = vec![
        ("run_max_tokens", max_tokens.to_string()),
        ("run_time_limit_secs", time_limit_secs.to_string()),
    ];
    ctx.store
        .apply(&record("settings", "pilot", fields))
        .await
        .map_err(map_apply)?;
    let limits = run_limits(&ctx.store).await?;
    Ok(object([
        ("max_tokens", Value::Int(limits.max_tokens as i64)),
        ("time_limit_secs", Value::Int(limits.time_limit_secs as i64)),
    ]))
}

/// `agents.settings.providers` (pilot only, RG-253-8): stores the canonical-JSON list of
/// provider words as the field `allowed` of the record `settings` keyed
/// `key::scoped(project, "providers")`. An unknown project is refused `project_invalid`,
/// a word outside `claude`/`vibe` or a duplicate `input_invalid`.
pub(super) async fn providers_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let project = s(input, "project");
    let reg = scope::Registry(ctx.projects);
    if !scope::ProjectOf::names(&reg).iter().any(|n| n == &project) {
        return Err(refuse(
            anvil_agents::refusal::PROJECT_INVALID,
            format!("{project}: no registered project"),
        ));
    }
    let Some(Value::List(items)) = o.get("providers") else {
        return Err(refuse(
            anvil_agents::refusal::INPUT_INVALID,
            "providers is a list of provider words",
        ));
    };
    let mut words: Vec<Value> = Vec::new();
    for v in items {
        let Value::Str(w) = v else {
            return Err(refuse(
                anvil_agents::refusal::INPUT_INVALID,
                "providers is a list of provider words",
            ));
        };
        if !matches!(w.as_str(), "claude" | "vibe") || words.contains(v) {
            return Err(refuse(
                anvil_agents::refusal::INPUT_INVALID,
                format!("{w}: not a unique provider word among claude and vibe"),
            ));
        }
        words.push(v.clone());
    }
    let key = anvil_agents::key::scoped(&project, "providers");
    let json = encode(&Value::List(words.clone()));
    ctx.store
        .apply(&record("settings", &key, vec![("allowed", json)]))
        .await
        .map_err(map_apply)?;
    Ok(object([
        ("project", Value::Str(project)),
        ("providers", Value::List(words)),
    ]))
}

/// `agents.settings.tier` (pilot only): stores the tier's model and effort (RG-138-6).
pub(super) async fn tier_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let Some(&Value::Int(n)) = o.get("tier") else {
        unreachable!("tier is required")
    };
    let (model, effort) = (
        input_text(input, "model").unwrap_or_default().to_string(),
        input_text(input, "effort").unwrap_or_default().to_string(),
    );
    // RG-253-10 (da A1): the single word `-` leaves the tier without a model; every other
    // invalid text is still refused at the setting.
    if model != "-" {
        validate_model(&model).map_err(|r| ActionError::refusal(r.id, r.message))?;
    }
    validate_effort(&effort).map_err(|r| ActionError::refusal(r.id, r.message))?;
    let (km, ke) = (format!("tier{n}_model"), format!("tier{n}_effort"));
    let fields = vec![(km.as_str(), model.clone()), (ke.as_str(), effort.clone())];
    ctx.store
        .apply(&record("settings", "pilot", fields))
        .await
        .map_err(map_apply)?;
    Ok(object([
        ("tier", Value::Int(n)),
        ("model", Value::Str(model)),
        ("effort", Value::Str(effort)),
    ]))
}

/// The three tiers from `agents/settings/pilot` (RG-138-6).
pub(super) async fn tiers<S: Store>(view: &ModuleStore<'_, S>) -> Result<Tiers, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let t = |k: String| st.as_ref().and_then(|s| s.text(&k));
    let get = |n: u8| (t(format!("tier{n}_model")), t(format!("tier{n}_effort")));
    let (a, b, c) = (get(1), get(2), get(3));
    Ok(Tiers::from_texts(&[
        (a.0.as_deref(), a.1.as_deref()),
        (b.0.as_deref(), b.1.as_deref()),
        (c.0.as_deref(), c.1.as_deref()),
    ]))
}

#[cfg(test)]
#[path = "agents_story_tests.rs"]
mod story_tests;

#[cfg(test)]
#[path = "agents_triage_tests.rs"]
mod triage_tests;

#[cfg(test)]
#[path = "agents_recovery_launch_tests.rs"]
mod recovery_launch_tests;

#[cfg(test)]
#[path = "agents_recovery_prereq_tests.rs"]
mod recovery_prereq_tests;
