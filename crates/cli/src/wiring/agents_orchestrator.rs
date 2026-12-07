//! Orchestrator per project: start, retire, say, list, thread (ST-50). The rules live in
//! `arbitre_agents::orchestrator`; this file reads, sequences and writes. Specs and decisions:
//! `.ctdd/stories/ST-50/`, `docs/decisions/ST-50-orchestrator.md`.

use std::collections::BTreeMap;

use arbitre_agents::orchestrator::{
    MY_AGENT, Msg, Side, doing_shown, not_orchestrator, pilot_text, relay_body, thread,
    validate_cites, validate_project, validate_relay, validate_say,
};
use arbitre_agents::refusal::{
    ORCHESTRATOR_NO_MERGE, ORCHESTRATOR_UNKNOWN, RELAY_DONE, RELAY_UNKNOWN, THREAD_FORBIDDEN,
};
use arbitre_agents::session::State;
use arbitre_agents::wake::{PushKind, push_text};
use arbitre_core::{ActionDescriptor, Status};

use super::end::release_session;
use super::session::{Rec, alert_word, caller, lock, random_hex, recs, recs_now, refuse};
use super::wake::{new_push, pushes};
use super::*;

pub const START: &str = "agents.orchestrator.start";
pub const RETIRE: &str = "agents.orchestrator.retire";
pub const SAY: &str = "agents.orchestrator.say";
pub const LIST: &str = "agents.orchestrator.list";
pub const THREAD: &str = "agents.orchestrator.thread";
pub const PASS: &str = "agents.orchestrator.pass";

const CHAT: &str = "chat";

fn int() -> Schema {
    Schema::Integer {
        minimum: Some(0),
        maximum: None,
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |a: ActionDescriptor| ActionDescriptor {
        pilot_only: true,
        ..a
    };
    let started = vec![
        word("result", "started.", true),
        word("session", "Session id.", true),
        word("project", "The project.", true),
        word("chantier", "Pseudo work item of the project.", true),
        word("copy", "Working copy.", true),
        word("branch", "Branch of the copy.", true),
        word("tool_ref", "The tool's reference.", true),
        word("sandbox", "Sandbox note.", true),
        word("model", "The role's model, or `tool default (...)`.", true),
        word("memory", "`tools`, or `none: <why>`.", true),
    ];
    let rows = vec![
        word("project", "Project.", true),
        word("session", "Session id.", true),
        word("state", "State of the session now.", true),
        word(
            "doing",
            "Its own activity line while the session lives.",
            true,
        ),
        prop(
            "doing_age_secs",
            "Seconds since it said it; absent without a line.",
            false,
            int(),
        ),
        prop(
            "pending_messages",
            "Pilot messages not delivered.",
            true,
            int(),
        ),
        word(
            "alert",
            "`waiting for permission`, `session introuvable` or empty.",
            true,
        ),
        word(
            "role_gap",
            "`yes` when the model in use is not the role's.",
            true,
        ),
    ];
    let message = vec![
        word("from", "`pilot` or `orchestrator`.", true),
        word("id", "Push id or message id.", true),
        word("at", "Time (ms).", true),
        word("session", "Session id.", true),
        word("text", "The words.", true),
        word(
            "state",
            "Pilot messages: pending, delivered, failed or skipped.",
            true,
        ),
        prop("attempts", "Failed tries.", true, int()),
        word("error", "Last error or refusal id.", true),
        word(
            "waiting_on",
            "State of the session while a message is pending.",
            true,
        ),
        prop(
            "cites",
            "Notes cited, each `<id>@<scope>`, as stored.",
            true,
            list(string(None)),
        ),
        word(
            "relay_project",
            "Project of the proposed relay, or empty.",
            true,
        ),
        word("relay_text", "Text of the proposed relay, or empty.", true),
        word("relay_push", "Push id once passed, else empty.", true),
        word("relay_state", "State of that push, else empty.", true),
        word(
            "relay_waiting_on",
            "State of the target session while that push is pending.",
            true,
        ),
    ];
    vec![
        pilot(mutating(action(
            START,
            "Starts the orchestrator of a project.",
            vec![
                named("project", "Project name, 1 to 64 characters."),
                named("repo", "Path of the project's repository."),
            ],
            started,
        ))),
        pilot(mutating(action(
            RETIRE,
            "Stops the orchestrator of a project and releases it; its copy and thread stay.",
            vec![named("project", "Project name.")],
            vec![
                word("result", "retired.", true),
                word("project", "The project.", true),
                word("session", "Session id.", true),
                word("stopped", "`yes` when this call stopped it.", true),
                word("copy", "The kept copy.", true),
            ],
        ))),
        mutating(action(
            SAY,
            "The orchestrator's words to the pilot and its activity line.",
            vec![
                word("text", "A message, 1 to 4000 characters.", false),
                word("doing", "What it does now, 1 to 140 characters.", false),
                lines(
                    "cites",
                    "Notes cited, each `<id>@<scope>`, at most 5; needs text.",
                ),
                word(
                    "relay_project",
                    "My agent only: project whose orchestrator the pilot may pass a message to.",
                    false,
                ),
                word(
                    "relay_text",
                    "My agent only: that message, one line, 1 to 900 characters.",
                    false,
                ),
            ],
            vec![
                word("message", "New message id, or empty.", true),
                word("doing", "The stored activity line, or empty.", true),
            ],
        )),
        action(
            LIST,
            "Lists the orchestrators by project.",
            vec![],
            vec![prop(
                "orchestrators",
                "Orchestrators.",
                true,
                list(Schema::Object(rows)),
            )],
        ),
        action(
            THREAD,
            "The last 200 messages between the pilot and a project's orchestrators.",
            vec![named("project", "Project name.")],
            vec![prop(
                "messages",
                "Messages, oldest first.",
                true,
                list(Schema::Object(message)),
            )],
        ),
        pilot(mutating(action(
            PASS,
            "Passes the relay my agent proposed to its project's orchestrator, as a pilot message.",
            vec![named("message", "Id of the message holding the relay.")],
            vec![
                word("result", "passed.", true),
                word("push", "The push queued.", true),
                word("project", "The project.", true),
                word("session", "The orchestrator session.", true),
            ],
        ))),
    ]
}

/// A proven session that orchestrates a project, else `None`.
pub(super) async fn orchestrator_of<S: Store>(
    view: &ModuleStore<'_, S>,
    caller_id: Option<&str>,
) -> Result<Option<Rec>, ActionError> {
    let by = caller(view, caller_id).await?;
    Ok(by.filter(|r| !r.orchestrates.is_empty()))
}

/// The live orchestrator of `project` (RG-ST50-1.4), none for an empty project.
pub(super) fn of_project<'a>(all: &'a [Rec], project: &str) -> Option<&'a Rec> {
    all.iter()
        .find(|r| !project.is_empty() && r.orchestrates == project && !r.released)
}

/// The deposit refusal of RG-ST50-1.5.
pub(super) fn no_merge() -> ActionError {
    refuse(
        ORCHESTRATOR_NO_MERGE,
        "the orchestrator never deposits a merge gesture",
    )
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// RG-ST50-1.1: the project is checked, then the start is a launch of the role.
    pub(super) async fn orchestrator_start<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let project =
            validate_project(&s(input, "project")).map_err(|r| refuse(r.id, r.message))?;
        let repo = s(input, "repo");
        let out = self.launch_orchestrator(&project, &repo, ctx).await?;
        let Value::Object(mut o) = out else {
            unreachable!("a launch answers an object")
        };
        o.insert("project".into(), Value::Str(project));
        Ok(Value::Object(o))
    }

    /// RG-ST50-1.6: under the launch lock, stop a live session, then release the record. The copy
    /// and the thread stay.
    // ponytail: the copy stays on disk until the pilot removes it; reuse ST-39's `Copies::release`
    // if copies pile up.
    pub(super) async fn orchestrator_retire<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let project =
            validate_project(&s(input, "project")).map_err(|r| refuse(r.id, r.message))?;
        let data = self.data()?;
        let _lock = lock(&data)?;
        let all = recs(&ctx.store).await?;
        let rec = of_project(&all, &project).ok_or_else(|| {
            refuse(
                ORCHESTRATOR_UNKNOWN,
                format!("{project} has no orchestrator to retire"),
            )
        })?;
        let live = rec
            .tool_ref
            .as_deref()
            .filter(|_| !matches!(rec.state, Some(State::Stopped | State::NotFound)));
        if let Some(tool_ref) = live {
            self.stop_live(ctx, rec, tool_ref).await?;
        }
        release_session(&data, &ctx.store, &rec.id)
            .await
            .map_err(|()| {
                ActionError::tool_error("release_failed", "the session could not be released")
            })?;
        let text = |v: &str| Value::Str(v.into());
        Ok(object([
            ("result", text("retired")),
            ("project", text(&project)),
            ("session", text(&rec.id)),
            ("stopped", text(if live.is_some() { "yes" } else { "no" })),
            ("copy", text(&rec.copy)),
        ]))
    }

    /// RG-ST50-3.2: only a proven orchestrator, on its own project and record.
    pub(super) async fn orchestrator_say<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let by = orchestrator_of(&ctx.store, ctx.caller.as_deref()).await?;
        say(by, input, ctx).await
    }

    /// RG-ST50-2.1, 2.2.
    pub(super) async fn orchestrator_list<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (data, now) = (self.data()?, ctx.clock.now());
        let mut mine: Vec<(Rec, State)> = recs_now(&ctx.store, &data, now)
            .await?
            .into_iter()
            .filter(|(r, _)| !r.orchestrates.is_empty() && !r.released)
            .collect();
        mine.sort_by(|a, b| (&a.0.orchestrates, &a.0.id).cmp(&(&b.0.orchestrates, &b.0.id)));
        let waiting: Vec<String> = if self.can_push() {
            pushes(&ctx.store)
                .await?
                .into_iter()
                .filter(|p| p.origin == "pilot" && p.state == "pending")
                .map(|p| p.session)
                .collect()
        } else {
            Vec::new()
        };
        let rows = mine.into_iter().map(|(r, state)| {
            let text = |v: &str| Value::Str(v.into());
            let doing = doing_shown(state, &r.doing);
            let pending = waiting.iter().filter(|s| **s == r.id).count();
            let mut row = vec![
                ("project", text(&r.orchestrates)),
                ("session", text(&r.id)),
                ("state", text(state.as_str())),
                ("doing", text(&doing)),
                ("pending_messages", Value::Int(pending as i64)),
                ("alert", text(alert_word(state))),
                ("role_gap", text(if r.gap { "yes" } else { "no" })),
            ];
            if let (false, Some(at)) = (doing.is_empty(), r.doing_at) {
                let age = now.saturating_sub(at) / 1000;
                row.push(("doing_age_secs", Value::Int(age as i64)));
            }
            object(row)
        });
        Ok(object([("orchestrators", Value::List(rows.collect()))]))
    }

    /// RG-ST50-3.3: refused to a proven session; the pilot's pushes and the orchestrator's chat.
    // ponytail: reads every push and chat record, then keeps 200; index by project if the
    // category outgrows a scan (measure in docs/decisions/ST-50-orchestrator.md).
    pub(super) async fn orchestrator_thread<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        if caller(&ctx.store, ctx.caller.as_deref()).await?.is_some() {
            return Err(refuse(
                THREAD_FORBIDDEN,
                "the thread is the pilot's: a session does not read it",
            ));
        }
        let project = s(input, "project");
        let (data, now) = (self.data()?, ctx.clock.now());
        let states: BTreeMap<String, (String, State)> = recs_now(&ctx.store, &data, now)
            .await?
            .into_iter()
            .map(|(r, st)| (r.id, (r.orchestrates, st)))
            .collect();
        let all_pushes = pushes(&ctx.store).await?;
        let pilot: Vec<Msg> = all_pushes
            .iter()
            .filter(|p| p.origin == "pilot")
            .filter_map(|p| {
                let (_, state) = states.get(&p.session).filter(|(o, _)| *o == project)?;
                let waiting = (p.state == "pending").then(|| state.as_str().to_string());
                Some(Msg {
                    at: p.created_at,
                    side: Side::Pilot,
                    text: pilot_text(&p.text, &p.id),
                    id: p.id.clone(),
                    session: p.session.clone(),
                    state: p.state.clone(),
                    attempts: p.attempts,
                    error: p.error.clone(),
                    waiting_on: waiting.unwrap_or_default(),
                })
            })
            .collect();
        let mut chat = Vec::new();
        let mut extras: BTreeMap<String, [String; 3]> = BTreeMap::new();
        for (id, st) in ctx.store.records(CHAT).await.map_err(map_store)? {
            if st.status != Status::Present || st.text("project").as_deref() != Some(&project) {
                continue;
            }
            let t = |k: &str| st.text(k).unwrap_or_default();
            extras.insert(
                id.clone(),
                [t("cites"), t("relay_project"), t("relay_text")],
            );
            chat.push(Msg {
                at: t("at").parse().unwrap_or(0),
                side: Side::Orchestrator,
                id,
                session: t("session"),
                text: t("text"),
                state: String::new(),
                attempts: 0,
                error: String::new(),
                waiting_on: String::new(),
            });
        }
        let rows = thread(pilot, chat).into_iter().map(|m| {
            let text = |v: &str| Value::Str(v.into());
            let from = if m.side == Side::Pilot {
                "pilot"
            } else {
                "orchestrator"
            };
            let [cites, relay_project, relay_text] = extras.get(&m.id).cloned().unwrap_or_default();
            let push = (!relay_project.is_empty())
                .then(|| all_pushes.iter().find(|p| p.id == relay_key(&m.id)))
                .flatten();
            let waiting = push
                .filter(|p| p.state == "pending")
                .and_then(|p| states.get(&p.session))
                .map_or("", |(_, st)| st.as_str());
            object([
                ("from", text(from)),
                ("id", text(&m.id)),
                ("at", Value::Str(m.at.to_string())),
                ("session", text(&m.session)),
                ("text", text(&m.text)),
                ("state", text(&m.state)),
                ("attempts", Value::Int(i64::from(m.attempts))),
                ("error", text(&m.error)),
                ("waiting_on", text(&m.waiting_on)),
                ("cites", Value::List(cites.lines().map(text).collect())),
                ("relay_project", text(&relay_project)),
                ("relay_text", text(&relay_text)),
                ("relay_push", text(push.map_or("", |p| p.id.as_str()))),
                ("relay_state", text(push.map_or("", |p| p.state.as_str()))),
                ("relay_waiting_on", text(waiting)),
            ])
        });
        Ok(object([("messages", Value::List(rows.collect()))]))
    }
}

/// One apply: the chat record with `text`, the caller's own `doing` fields with `doing`.
pub(super) async fn say<S: Store>(
    by: Option<Rec>,
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    // a retired (released) orchestrator no longer speaks for its project
    let by = by.filter(|r| !r.released).ok_or_else(|| {
        let r = not_orchestrator();
        refuse(r.id, r.message)
    })?;
    let (text, doing) = (input_text(input, "text"), input_text(input, "doing"));
    let said = validate_say(text, doing).map_err(|r| refuse(r.id, r.message))?;
    let has_text = said.text.is_some();
    let cites =
        validate_cites(&strings(input, "cites"), has_text).map_err(|r| refuse(r.id, r.message))?;
    let relay = validate_relay(
        input_text(input, "relay_project"),
        input_text(input, "relay_text"),
        has_text,
        by.orchestrates == MY_AGENT,
    )
    .map_err(|r| refuse(r.id, r.message))?;
    let now = ctx.clock.now();
    let mut writes = Vec::new();
    let mut message = String::new();
    if let Some(t) = said.text {
        message = format!("m-{now:013}-{}", random_hex(3)?);
        let fields = vec![
            ("project", by.orchestrates.clone()),
            ("session", by.id.clone()),
            ("text", t),
            ("at", now.to_string()),
        ];
        let mut fields = fields;
        if !cites.is_empty() {
            fields.push(("cites", cites.join("\n")));
        }
        if let Some(r) = relay {
            fields.push(("relay_project", r.project));
            fields.push(("relay_text", r.text));
        }
        writes.extend(record(CHAT, &message, fields));
    }
    if let Some(d) = &said.doing {
        let fields = vec![("doing", d.clone()), ("doing_at", now.to_string())];
        writes.extend(record("session", &by.id, fields));
    }
    ctx.store.apply(&writes).await.map_err(map_apply)?;
    Ok(object([
        ("message", Value::Str(message)),
        ("doing", Value::Str(said.doing.unwrap_or_default())),
    ]))
}

/// The push key of a passed relay: "passed" is the existence of this push (once per message).
fn relay_key(message: &str) -> String {
    format!("push-relay-{message}")
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// RG-ST71-4.2: queues the stored relay of a message as a pilot push, once, under the launch
    /// lock; the text is the stored one, never an input.
    pub(super) async fn orchestrator_pass<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let message = s(input, "message");
        let data = self.data()?;
        let _lock = lock(&data)?;
        let mut proposal = None;
        for (id, st) in ctx.store.records(CHAT).await.map_err(map_store)? {
            let t = |k: &str| st.text(k).unwrap_or_default();
            if id == message && st.status == Status::Present && !t("relay_project").is_empty() {
                proposal = Some((t("relay_project"), t("relay_text")));
            }
        }
        let Some((project, relay_text)) = proposal else {
            return Err(refuse(RELAY_UNKNOWN, format!("{message} holds no relay")));
        };
        let key = relay_key(&message);
        if pushes(&ctx.store).await?.iter().any(|p| p.id == key) {
            return Err(refuse(
                RELAY_DONE,
                format!("already passed as {key}; write it in the box to send it again"),
            ));
        }
        if !self.can_push() {
            return Err(refuse(
                "launcher_cannot_push",
                "this tool cannot be woken with a message",
            ));
        }
        let all = recs(&ctx.store).await?;
        let target = all
            .iter()
            .find(|r| r.orchestrates == project && !r.released)
            .ok_or_else(|| {
                refuse(
                    ORCHESTRATOR_UNKNOWN,
                    format!("{project} has no orchestrator to pass it to"),
                )
            })?;
        let body = push_text(
            &PushKind::Pilot {
                text: &relay_body(&relay_text),
            },
            &key,
        );
        let w = new_push(
            &key,
            &target.id,
            "pilot",
            "pilot",
            &body,
            "pending",
            ctx.clock.now(),
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("result", Value::Str("passed".into())),
            ("push", Value::Str(key)),
            ("project", Value::Str(project)),
            ("session", Value::Str(target.id.clone())),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_orchestrator_tests.rs"]
mod tests;
