//! Resume, attach, send, the answer scan and the delivery tick (ST-38b RG-ST38b-2.2 to 2.4, 3.x).
//! The rules live in `anvil_agents::wake`; this file reads, sequences and writes. Specs and
//! decisions: `docs/decisions/ST-38b-resume-push.md`.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use anvil_agents::delegation::continue_run;
use anvil_agents::launcher::{Capability, LaunchError, Read, Resumed};
use anvil_agents::pilot::{Extension, Facts};
use anvil_agents::reply::{CopyCheck, State as Answer, reading};
use anvil_agents::resource::same_path;
use anvil_agents::session::{Alert, State, T_READ_SECS, check_cap, map_observation, state_now};
use anvil_agents::setup::check_no_resume;
use anvil_agents::wake::{
    Delivery, PushKind, check_resume, clean_text, failed_now, plan_delivery, push_text, undelivered,
};
use anvil_core::{ActionDescriptor, Status, decode, playable};
use sha2::{Digest, Sha256};

use super::session::{
    KEEP_ALERTS, Rec, alerts_text, caller, hex, lock, random_hex, read_at, recs, refuse,
    refused_provider, settings,
};
use super::*;

pub const RESUME: &str = "agents.session.resume";
pub const UNLINKED: &str = "agents.session.unlinked";
pub const ATTACH: &str = "agents.session.attach";
pub const SEND: &str = "agents.session.send";
pub const PUSH_LIST: &str = "agents.push.list";
pub const PUSH_RESOLVE: &str = "agents.push.resolve";

const SESSION: &str = "session";
const PUSH: &str = "push";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |a: ActionDescriptor| ActionDescriptor {
        pilot_only: true,
        ..a
    };
    let int = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    let push_rows = vec![
        word("id", "Push id.", true),
        word("session", "Session id.", true),
        word("origin", "`gesture:<id>` or `pilot`.", true),
        word(
            "state",
            "pending, delivered, failed, skipped or unconfirmed.",
            true,
        ),
        prop("attempts", "Failed tries.", true, int.clone()),
        word("created_at", "Time queued (ms).", true),
        word("delivered_at", "Time delivered (ms), else empty.", true),
        word(
            "unconfirmed_at",
            "Time the delivery became unconfirmed (ms), else empty.",
            true,
        ),
        word("via", "`same`, `copy` or `pilot` once delivered.", true),
        word("error", "Last error or refusal id.", true),
        word("text", "The pushed text (the pilot only).", false),
    ];
    vec![
        mutating(action(
            RESUME,
            "Starts a stopped session again in the background, optionally with a first message.",
            vec![
                named("id", "Session id."),
                word("prompt", "Message for the resumed conversation.", false),
            ],
            vec![
                word("id", "Session id.", true),
                word("result", "resumed.", true),
                word("tool_ref", "The tool's reference now.", true),
                word("via", "`same` conversation or a `copy`.", true),
            ],
        )),
        action(
            UNLINKED,
            "Lists the tool's sessions in this session's copy that no record claims.",
            vec![named("id", "Session id.")],
            vec![prop(
                "sessions",
                "Candidates.",
                true,
                list(Schema::Object(vec![
                    word("tool_ref", "The tool's reference.", true),
                    word("name", "The tool's name for it.", true),
                    word("state", "State read.", true),
                ])),
            )],
        ),
        pilot(mutating(action(
            ATTACH,
            "Links a session to the tool conversation the pilot picked.",
            vec![
                named("id", "Session id."),
                named("tool_ref", "Tool reference."),
            ],
            vec![
                word("id", "Session id.", true),
                word("tool_ref", "The tool's reference now.", true),
            ],
        ))),
        pilot(mutating(action(
            SEND,
            "Queues a message for a session; it is delivered when the session is idle or stopped.",
            vec![
                named("id", "Session id."),
                named("text", "The message, 1 to 1000 characters."),
            ],
            vec![
                word("push", "Push id.", true),
                word("state", "pending.", true),
            ],
        ))),
        pilot(mutating(action(
            PUSH_RESOLVE,
            "Settles a push whose delivery is unconfirmed, after the pilot checked the session: `delivered`, or `resend` (a new delivery cycle: ordinary tries on a certain failure, an uncertain outcome returns it to unconfirmed).",
            vec![
                named("id", "Push id."),
                word("outcome", "`delivered` or `resend`.", true),
            ],
            vec![
                word("id", "Push id.", true),
                word("state", "delivered or pending.", true),
            ],
        ))),
        action(
            PUSH_LIST,
            "Lists pushes, oldest first; a session sees only its own, without the text.",
            vec![word("session", "Only this session's pushes.", false)],
            vec![prop(
                "pushes",
                "Pushes.",
                true,
                list(Schema::Object(push_rows)),
            )],
        ),
    ]
}

/// The tool reference of a session changed from `from` to `to` (RG-ST38b-2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Link {
    pub from: String,
    pub to: String,
    pub at: i64,
    /// `launcher` or `pilot`.
    pub by: String,
}

pub(super) fn links_of(text: &str) -> Vec<Link> {
    let Some(Value::List(items)) = decode(text) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|v| {
            let Value::Object(o) = v else { return None };
            let s = |k: &str| match o.get(k) {
                Some(Value::Str(s)) => Some(s.clone()),
                _ => None,
            };
            let Some(Value::Int(at)) = o.get("at") else {
                return None;
            };
            Some(Link {
                from: s("from")?,
                to: s("to")?,
                at: *at,
                by: s("by")?,
            })
        })
        .collect()
}

pub(super) fn links_text(links: &[Link]) -> String {
    let rows = links.iter().map(|l| {
        object([
            ("from", Value::Str(l.from.clone())),
            ("to", Value::Str(l.to.clone())),
            ("at", Value::Int(l.at)),
            ("by", Value::Str(l.by.clone())),
        ])
    });
    encode(&Value::List(rows.collect()))
}

pub(super) fn push_key(gesture: &str, state: &str, stamp: &str) -> String {
    let mut h = Sha256::new();
    for part in [gesture, state, stamp] {
        h.update(part.as_bytes());
        h.update([0]);
    }
    format!("push-{}", &hex(&h.finalize())[..16])
}

/// The stored fields of a push, as the delivery reads them.
pub(super) struct Push {
    pub(super) id: String,
    pub(super) session: String,
    pub(super) origin: String,
    pub(super) kind: String,
    pub(super) state: String,
    pub(super) text: String,
    pub(super) attempts: u32,
    pub(super) error: String,
    pub(super) created_at: u64,
    delivered_at: String,
    unconfirmed_at: String,
    via: String,
    alerted: bool,
}

pub(super) async fn pushes<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Push>, ActionError> {
    let mut out = Vec::new();
    for (id, st) in view.records(PUSH).await.map_err(map_store)? {
        if st.status != Status::Present {
            continue;
        }
        let t = |k: &str| st.text(k).unwrap_or_default();
        out.push(Push {
            id,
            session: t("session"),
            origin: t("origin"),
            kind: t("kind"),
            state: t("state"),
            text: t("text"),
            attempts: t("attempts").parse().unwrap_or(0),
            error: t("error"),
            created_at: t("created_at").parse().unwrap_or(0),
            delivered_at: t("delivered_at"),
            unconfirmed_at: t("unconfirmed_at"),
            via: t("via"),
            alerted: t("alerted") == "1",
        });
    }
    out.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
    Ok(out)
}

/// How a start of a resume is judged.
pub(super) enum Plan {
    /// The pilot's or a session's call: the session must be stopped or not found.
    Resume,
    /// A push: the stored state must still be the one the delivery was planned on.
    Push(State),
    /// `Push`, and the named push must still be `pending` under the lock (ST-221).
    Pending(State, String),
}

/// Why a delivery attempt did not deliver.
enum Attempt {
    /// A fresh read did not say `inactive` (or failed): nothing was stopped, not a try.
    Skipped,
    Failed(String),
    /// The tool started but the delivery is uncertain (ST-221): never retried.
    Unconfirmed(String),
}

fn resume_error(e: &LaunchError) -> ActionError {
    match e {
        LaunchError::Untrusted => refuse(
            "repo_not_trusted",
            "the tool does not trust this repository: open it once with the tool and accept the trust prompt",
        ),
        LaunchError::Refused(why) => refuse("resume_refused", why.clone()),
        LaunchError::Other(why) => ActionError::tool_error("resume_failed", why.clone()),
        LaunchError::Unconfirmed(why) => refuse("session_lost", format!("{why}: may be running")),
        LaunchError::DeliveryUnconfirmed(why) => refuse("delivery_unconfirmed", why.clone()),
    }
}

/// The other sessions of `rec`'s work item in `rec`'s project (ST-134 INV-134-1).
pub(super) fn siblings<'a>(
    all: &'a [Rec],
    rec: &Rec,
    projects: &impl super::scope::ProjectOf,
) -> Vec<&'a Rec> {
    all.iter()
        .filter(|r| r.id != rec.id && super::scope::same_item(projects, r, rec))
        .collect()
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) fn can_push(&self) -> bool {
        let caps = self.launcher.capabilities();
        [Capability::SendReply, Capability::Resume, Capability::Stop]
            .iter()
            .all(|c| caps.contains(c))
    }

    /// Checks 1 to 7 of RG-ST38b-2.2 under the launch lock, then the reservation: the stored
    /// state becomes `unknown` (live) and `resuming` is stamped, so the cap holds and a poll
    /// cannot write the old state over it. The tool is called after, outside the lock.
    pub(super) async fn reserve_resume<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        id: &str,
        by: Option<&Rec>,
        plan: Plan,
    ) -> Result<Rec, ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        let (cfg, at, now) = (settings(&ctx.store).await?, read_at(&data), ctx.clock.now());
        let all = recs(&ctx.store).await?;
        let found = all.iter().find(|r| r.id == id && !r.released);
        let rec = found
            .ok_or_else(|| refuse("session_unknown", format!("{id} is not a started session")))?;
        // ST-78: a setup session is started again, never resumed nor woken
        check_no_resume(&rec.role).map_err(|r| refuse(r.id, r.message))?;
        let reg = super::scope::Registry(ctx.projects);
        if by.is_some_and(|b| !super::scope::same_item(&reg, b, rec)) {
            return Err(refuse(
                "resume_not_allowed",
                "a session resumes only its own chantier's sessions",
            ));
        }
        let live_of = |r: &Rec| state_now(r.state, at, now, cfg.a_session_ms);
        let plan = match plan {
            Plan::Pending(expected, push) => {
                let pending = pushes(&ctx.store)
                    .await?
                    .iter()
                    .any(|p| p.id == push && p.state == "pending");
                if !pending {
                    return Err(refuse("push_settled", "the push is no longer pending"));
                }
                Plan::Push(expected)
            }
            plan => plan,
        };
        let judged = match plan {
            Plan::Resume => live_of(rec),
            Plan::Push(expected) if live_of(rec) == expected => State::Stopped,
            Plan::Push(_) | Plan::Pending(..) => {
                return Err(refuse(
                    "session_running",
                    "the session is no longer in the state this delivery was planned on",
                ));
            }
        };
        let caps = self.launcher.capabilities();
        check_resume(judged, rec.tool_ref.is_some(), &caps).map_err(|r| refuse(r.id, r.message))?;
        if !Path::new(&rec.copy).is_dir() {
            return Err(refuse(
                "copy_missing",
                format!("the working copy {} no longer exists", rec.copy),
            ));
        }
        if let Some(st) = super::scope::session_item(&ctx.store, &reg, rec).await? {
            st.rec
                .launch_allowed(&rec.role)
                .map_err(|r| r.to_action_error())?;
            // RG-253-5: no resume while the budget is spent (da amendment 1).
            if super::chantier::budget_spent(st.rec.budget, &st.key, &st.repo, &all, &reg) {
                return Err(refuse("budget_spent", "the work item's budget is spent"));
            }
        }
        // RG-254-21: no resume without room on the machine — a hand resume and the delivery
        // of a pending push alike; the push stays pending and raises no late alert, and
        // machine_full is never stored. A session already live adds no new estimate.
        if let Some(reason) = self.room_verdict(ctx, &all, !live_of(rec).live()).await? {
            return Err(refuse(
                anvil_agents::room::MACHINE_FULL,
                format!("no room on the machine: {}", reason.as_str()),
            ));
        }
        // RG-253-8: a resume towards a provider the project does not allow is refused before
        // the state write; nothing starts. A pending push delivery goes through here too and
        // stays pending until the provider is allowed again.
        if let Some(provider) = refused_provider(&ctx.store, &reg, rec).await? {
            return Err(refuse(
                anvil_agents::refusal::PROVIDER_NOT_ALLOWED,
                format!(
                    "the project allows no resume towards {}: the pilot's provider setting refuses it",
                    provider.as_str()
                ),
            ));
        }
        let live = siblings(&all, rec, &reg)
            .into_iter()
            .filter(|r| r.lifecycle().counts_toward_cap())
            .count();
        check_cap(live, cfg.n_sessions).map_err(|r| refuse(r.id, r.message))?;
        // ST-254 RG-254-1: a resumed session gets the shim too, written before the resuming
        // mark so a failure leaves no trace (write_shim of modules::turn).
        let store = self.shim_store()?;
        crate::modules::turn::write_shim(&data, &store).map_err(|e| {
            refuse(
                "shim_failed",
                format!("the turn shim cannot be written: {e}"),
            )
        })?;
        let w = record(
            SESSION,
            id,
            vec![
                ("state", State::Unknown.as_str().into()),
                ("resuming", now.to_string()),
            ],
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(rec.clone())
    }

    /// The end of a reservation, under the lock: a tool answer records the reference (and a link
    /// when it changed), a failure restores the state `restore`. `extra` and `alert` ride in the
    /// same write.
    async fn settle_resume<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        rec: &Rec,
        outcome: &Result<Resumed, ()>,
        restore: Option<State>,
        extra: Vec<(String, String, Change)>,
        alert: Option<Alert>,
    ) -> Result<(), ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        let now = ctx.clock.now();
        let fresh = recs(&ctx.store).await?;
        let cur = fresh.iter().find(|r| r.id == rec.id).unwrap_or(rec);
        let mut fields = vec![("resuming", String::new())];
        match outcome {
            Ok(r) => {
                fields.push(("tool_session", String::new()));
                if cur.tool_ref.as_deref() != Some(r.tool_ref.as_str()) {
                    let mut links = cur.links.clone();
                    links.push(Link {
                        from: cur.tool_ref.clone().unwrap_or_default(),
                        to: r.tool_ref.clone(),
                        at: now as i64,
                        by: "launcher".into(),
                    });
                    fields.push(("tool_ref", r.tool_ref.clone()));
                    fields.push(("links", links_text(&links)));
                }
            }
            Err(()) => fields.push(("state", restore.map_or("", State::as_str).into())),
        }
        if let Some(a) = alert {
            let mut alerts = cur.alerts.clone();
            alerts.push((a.as_str().to_string(), now as i64));
            let skip = alerts.len().saturating_sub(KEEP_ALERTS);
            fields.push(("alerts", alerts_text(&alerts[skip..])));
        }
        let writes = [record(SESSION, &rec.id, fields), extra].concat();
        ctx.store.apply(&writes).await.map_err(map_apply).map(drop)
    }

    /// `agents.session.resume` (RG-ST38b-2.2, 2.3).
    pub(super) async fn session_resume<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let prompt = match input_text(input, "prompt") {
            Some(p) => {
                Some(clean_text(p, "prompt_invalid", true).map_err(|r| refuse(r.id, r.message))?)
            }
            None => None,
        };
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let key = format!("push-{}", random_hex(8)?);
        let rec = self
            .reserve_resume(ctx, &id, by.as_ref(), Plan::Resume)
            .await?;
        let reference = rec.tool_ref.clone().unwrap_or_default();
        let limits = super::session::run_limits(&ctx.store).await?;
        let answer = self.launcher.resume(&reference, prompt.as_deref(), limits);
        let outcome = answer.clone().map_err(drop);
        let mut extra = vec![];
        let mut kept = None;
        if let (Err(LaunchError::DeliveryUnconfirmed(why)), Some(text)) = (&answer, &prompt) {
            let origin = by
                .as_ref()
                .map_or("pilot".to_string(), |b| format!("session:{}", b.id));
            let now = ctx.clock.now();
            extra = new_push(&key, &id, &origin, "pilot", text, "unconfirmed", now);
            extra.extend(record(
                PUSH,
                &key,
                vec![("unconfirmed_at", now.to_string()), ("error", why.clone())],
            ));
            kept = Some(key.clone());
        }
        self.settle_resume(ctx, &rec, &outcome, rec.state, extra, None)
            .await?;
        if let (Err(LaunchError::DeliveryUnconfirmed(why)), Some(key)) = (&answer, kept) {
            return Err(refuse(
                "delivery_unconfirmed",
                format!("{why}: the message is kept as {key}; check the session, then resolve it"),
            ));
        }
        let r = answer.map_err(|e| resume_error(&e))?;
        Ok(object([
            ("id", Value::Str(id)),
            ("result", Value::Str("resumed".into())),
            ("tool_ref", Value::Str(r.tool_ref)),
            (
                "via",
                Value::Str(if r.copy { "copy" } else { "same" }.into()),
            ),
        ]))
    }

    /// `agents.session.unlinked` (RG-ST38b-2.4): one fresh read, candidates by working directory.
    pub(super) async fn session_unlinked<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let all = recs(&ctx.store).await?;
        let rec = all
            .iter()
            .find(|r| r.id == id && !r.released)
            .ok_or_else(|| refuse("session_unknown", format!("{id} is not a started session")))?;
        let seen = self
            .launcher
            .read(Duration::from_secs(T_READ_SECS))
            .map_err(|e| ActionError::tool_error("session_read_failed", format!("{e:?}")))?;
        let claimed = |tool_ref: &str| all.iter().any(|r| r.tool_ref.as_deref() == Some(tool_ref));
        let rows = seen
            .iter()
            .filter(|o| o.cwd.as_deref().is_some_and(|c| same_path(c, &rec.copy)))
            .filter(|o| !claimed(&o.tool_ref))
            .map(|o| {
                // RG-254-26: an unclaimed session has no stored state to pass.
                let state = map_observation(
                    o.status.as_deref(),
                    o.state.as_deref(),
                    o.waiting_for.as_deref(),
                    None,
                )
                .0;
                object([
                    ("tool_ref", Value::Str(o.tool_ref.clone())),
                    ("name", Value::Str(o.name.clone())),
                    ("state", Value::Str(state.as_str().into())),
                ])
            });
        Ok(object([("sessions", Value::List(rows.collect()))]))
    }

    /// `agents.session.attach` (RG-ST38b-2.4), under the launch lock.
    pub(super) async fn session_attach<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (id, tool_ref) = (s(input, "id"), s(input, "tool_ref"));
        let data = self.data()?;
        let _lock = lock(&data)?;
        let (cfg, at, now) = (settings(&ctx.store).await?, read_at(&data), ctx.clock.now());
        let all = recs(&ctx.store).await?;
        let rec = all
            .iter()
            .find(|r| r.id == id && !r.released)
            .ok_or_else(|| refuse("session_unknown", format!("{id} is not a started session")))?;
        check_no_resume(&rec.role).map_err(|r| refuse(r.id, r.message))?;
        let state = state_now(rec.state, at, now, cfg.a_session_ms);
        if state.live() {
            return Err(refuse(
                "session_running",
                format!(
                    "the session is {}: only a stopped or lost one is attached",
                    state.as_str()
                ),
            ));
        }
        let seen = self
            .launcher
            .read(Duration::from_secs(T_READ_SECS))
            .map_err(|e| ActionError::tool_error("session_read_failed", format!("{e:?}")))?;
        if !seen.iter().any(|o| o.tool_ref == tool_ref) {
            return Err(refuse(
                "tool_ref_unknown",
                format!("the tool lists no session {tool_ref}"),
            ));
        }
        if all
            .iter()
            .any(|r| r.tool_ref.as_deref() == Some(tool_ref.as_str()))
        {
            return Err(refuse(
                "tool_ref_claimed",
                format!("{tool_ref} already belongs to a session"),
            ));
        }
        let mut links = rec.links.clone();
        links.push(Link {
            from: rec.tool_ref.clone().unwrap_or_default(),
            to: tool_ref.clone(),
            at: now as i64,
            by: "pilot".into(),
        });
        let fields = vec![
            ("tool_ref", tool_ref.clone()),
            ("links", links_text(&links)),
            ("tool_session", String::new()),
            ("state", String::new()),
        ];
        ctx.store
            .apply(&record(SESSION, &id, fields))
            .await
            .map_err(map_apply)?;
        Ok(object([
            ("id", Value::Str(id)),
            ("tool_ref", Value::Str(tool_ref)),
        ]))
    }

    /// `agents.session.send` (RG-ST38b-3.3): queues a push of origin `pilot`.
    pub(super) async fn session_send<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let all = recs(&ctx.store).await?;
        let Some(target) = all.iter().find(|r| r.id == id && !r.released) else {
            return Err(refuse(
                "session_unknown",
                format!("{id} is not a started session"),
            ));
        };
        check_no_resume(&target.role).map_err(|r| refuse(r.id, r.message))?;
        if !self.can_push() {
            return Err(refuse(
                "launcher_cannot_push",
                "this tool cannot be woken with a message",
            ));
        }
        let text = clean_text(&s(input, "text"), "text_invalid", false)
            .map_err(|r| refuse(r.id, r.message))?;
        let key = format!("push-{}", random_hex(8)?);
        let body = push_text(&PushKind::Pilot { text: &text }, &key);
        let w = new_push(
            &key,
            &id,
            "pilot",
            "pilot",
            &body,
            "pending",
            ctx.clock.now(),
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("push", Value::Str(key)),
            ("state", Value::Str("pending".into())),
        ]))
    }

    /// `agents.push.resolve` (ST-221 RG-221-5), under the launch lock.
    pub(super) async fn push_resolve<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (id, outcome) = (s(input, "id"), s(input, "outcome"));
        let data = self.data()?;
        let _lock = lock(&data)?;
        let all = pushes(&ctx.store).await?;
        let p = all
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| refuse("push_unknown", format!("{id} is not a push")))?;
        if p.state != "unconfirmed" {
            return Err(refuse(
                "push_not_unconfirmed",
                format!("{id} is {}: only an unconfirmed push is resolved", p.state),
            ));
        }
        let now = ctx.clock.now();
        let (state, fields) = match outcome.as_str() {
            "delivered" => (
                "delivered",
                vec![
                    ("state", "delivered".to_string()),
                    ("delivered_at", now.to_string()),
                    ("via", "pilot".into()),
                    ("error", String::new()),
                ],
            ),
            "resend" => (
                "pending",
                vec![
                    ("state", "pending".to_string()),
                    ("error", String::new()),
                    ("created_at", now.to_string()),
                    ("alerted", String::new()),
                    ("attempts", "0".into()),
                    ("unconfirmed_at", String::new()),
                ],
            ),
            _ => {
                return Err(refuse(
                    "outcome_invalid",
                    "the outcome is `delivered` or `resend`",
                ));
            }
        };
        ctx.store
            .apply(&record(PUSH, &id, fields))
            .await
            .map_err(map_apply)?;
        Ok(object([
            ("id", Value::Str(id)),
            ("state", Value::Str(state.into())),
        ]))
    }

    /// `agents.push.list` (RG-ST38b-3.3): a proven session sees its own rows, without the text.
    pub(super) async fn push_list<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let only = by
            .as_ref()
            .map(|b| b.id.clone())
            .or_else(|| input_text(input, "session").map(String::from));
        let rows = pushes(&ctx.store).await?;
        let rows = rows
            .into_iter()
            .filter(|p| only.as_deref().is_none_or(|o| p.session == o))
            .map(|p| {
                let text = |v: &str| Value::Str(v.into());
                let mut row = vec![
                    ("id", text(&p.id)),
                    ("session", text(&p.session)),
                    ("origin", text(&p.origin)),
                    ("state", text(&p.state)),
                    ("attempts", Value::Int(i64::from(p.attempts))),
                    ("created_at", Value::Str(p.created_at.to_string())),
                    ("delivered_at", text(&p.delivered_at)),
                    ("unconfirmed_at", text(&p.unconfirmed_at)),
                    ("via", text(&p.via)),
                    ("error", text(&p.error)),
                ];
                if by.is_none() {
                    row.push(("text", text(&p.text)));
                }
                object(row)
            });
        Ok(object([("pushes", Value::List(rows.collect()))]))
    }

    /// Session of each push in `state`, for `session list`.
    pub(super) async fn push_sessions<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        state: &str,
    ) -> Result<Vec<String>, ActionError> {
        let all = pushes(view).await?;
        Ok(all
            .into_iter()
            .filter(|p| p.state == state)
            .map(|p| p.session)
            .collect())
    }

    /// RG-ST38b-3.1, 3.2: queues a push for each answer a carrier has not been told, under the
    /// launch lock. The first scan only writes the baseline and marks what exists `skipped`.
    pub(super) async fn push_scan<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<(), ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        let now = ctx.clock.now();
        let all = recs(&ctx.store).await?;
        let carriers: BTreeSet<&str> = all
            .iter()
            .filter(|r| !r.released)
            .map(|r| r.id.as_str())
            .collect();
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let (edges, _) = ctx.store.edges().await.map_err(map_store)?;
        let play = playable(&items, &edges);
        let known: BTreeSet<String> = ctx
            .store
            .records(PUSH)
            .await
            .map_err(map_store)?
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let baseline = ctx
            .store
            .state("push-since", "device")
            .await
            .map_err(map_store)?
            .is_some();
        let first = if baseline { "pending" } else { "skipped" };
        let mut writes = Vec::new();
        let mut queued = BTreeSet::new();
        for (gid, st) in ctx.store.records("gesture").await.map_err(map_store)? {
            let ext = Extension::read(|k| st.text(k));
            if !ext.verified || !carriers.contains(ext.session.as_str()) {
                continue;
            }
            let Some(item) = items.iter().find(|i| i.id == gid) else {
                continue;
            };
            let facts = Facts {
                item,
                ext: &ext,
                playable: play.contains(&gid),
                blockers: super::active_blockers(&items, &edges, &gid),
            };
            // a go that holds no more is not announced, one that cannot be checked waits
            let check = self.origin_check(ctx, &ext).await;
            if matches!(check, CopyCheck::Unreadable(_)) {
                continue;
            }
            let r = reading(&facts, &check);
            let (option, label) = r.answer.clone().unwrap_or_default();
            let note = r.note.clone().unwrap_or_default();
            let sent_at = ext.sent_back.as_ref().map_or(0, |s| s.at);
            let (kind, stamp) = match r.state {
                Answer::Authorized => (
                    PushKind::Authorized {
                        gesture: &gid,
                        next: &r.next,
                    },
                    r.authorized_at.unwrap_or(0).to_string(),
                ),
                Answer::Answered => (
                    PushKind::Answered {
                        gesture: &gid,
                        option: &option,
                        label: &label,
                    },
                    option.clone(),
                ),
                Answer::SentBack => (
                    PushKind::SentBack {
                        gesture: &gid,
                        note: &note,
                    },
                    sent_at.to_string(),
                ),
                _ => continue,
            };
            let key = push_key(&gid, r.state.as_str(), &stamp);
            if known.contains(&key) || !queued.insert(key.clone()) {
                continue;
            }
            let body = push_text(&kind, &key);
            let origin = format!("gesture:{gid}");
            writes.extend(new_push(
                &key,
                &ext.session,
                &origin,
                kind.word(),
                &body,
                first,
                now,
            ));
        }
        if !baseline {
            writes.extend(record(
                "push-since",
                "device",
                vec![("at", now.to_string())],
            ));
        }
        if !writes.is_empty() {
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        Ok(())
    }

    /// RG-ST38b-3.5 to 3.7: the alerts of the late pushes, then one delivery. `true` when the tool
    /// was called, so the tick reads it again.
    pub(super) async fn push_tick<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<bool, ActionError> {
        let now = ctx.clock.now();
        self.push_alerts(ctx, now).await?;
        let data = self.data()?;
        let (cfg, at) = (settings(&ctx.store).await?, read_at(&data));
        let all = pushes(&ctx.store).await?;
        let sessions = recs(&ctx.store).await?;
        // a session with an unconfirmed push gets nothing else until the pilot settles it (order, forks)
        let held_back: BTreeSet<&str> = all
            .iter()
            .filter(|p| p.state == "unconfirmed")
            .map(|p| p.session.as_str())
            .collect();
        for p in all
            .iter()
            .filter(|p| p.state == "pending" && !held_back.contains(p.session.as_str()))
        {
            let Some(rec) = sessions.iter().find(|r| r.id == p.session && !r.released) else {
                let w = record(
                    PUSH,
                    &p.id,
                    vec![
                        ("state", "skipped".into()),
                        ("error", "session released".into()),
                    ],
                );
                ctx.store.apply(&w).await.map_err(map_apply)?;
                continue;
            };
            // RG-252-8: a continue push queued for a run the session has left behind is stale
            if p.kind == "continue" {
                // the run number is confirmed only by a read report; unread, the push waits
                let report = rec.tool_ref.as_deref().map(|t| self.launcher.report(t));
                let Some(Read::Seen(run)) = report else {
                    continue;
                };
                // RG-253-2: the wake's continue check keeps the ended run's figures in the
                // record (amendment 4); a working run writes nothing.
                let keep = super::session::keep_write(&rec.id, &Read::Seen(run.clone()));
                if !keep.is_empty() {
                    ctx.store.apply(&keep).await.map_err(map_apply)?;
                }
                let error = if rec.stopped_by == "pilot" {
                    Some("stopped by the pilot")
                } else if Some(run.runs) != continue_run(&p.id) {
                    Some("run already started")
                } else {
                    None
                };
                if let Some(error) = error {
                    let w = record(
                        PUSH,
                        &p.id,
                        vec![("state", "skipped".into()), ("error", error.into())],
                    );
                    ctx.store.apply(&w).await.map_err(map_apply)?;
                    continue;
                }
            }
            let plan = plan_delivery(state_now(rec.state, at, now, cfg.a_session_ms));
            let expected = match plan {
                Delivery::Wait(_) => continue,
                Delivery::Wake => State::Stopped,
                Delivery::StopThenWake => State::Inactive,
            };
            let held = match self
                .reserve_resume(ctx, &rec.id, None, Plan::Pending(expected, p.id.clone()))
                .await
            {
                Ok(held) => held,
                Err(e) => {
                    if p.error != e.id() && e.id() != "push_settled" {
                        let w = record(PUSH, &p.id, vec![("error", e.id().to_string())]);
                        ctx.store.apply(&w).await.map_err(map_apply)?;
                    }
                    continue;
                }
            };
            self.deliver(ctx, p, &held, plan).await?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Stop (idle only, after a fresh read) then wake with the text; then the push and the
    /// session are settled in one write.
    async fn deliver<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        p: &Push,
        rec: &Rec,
        plan: Delivery,
    ) -> Result<(), ActionError> {
        let reference = rec.tool_ref.clone().unwrap_or_default();
        let mut restore = rec.state;
        let limits = super::session::run_limits(&ctx.store).await?;
        let attempt: Result<Resumed, Attempt> = (|| {
            if plan == Delivery::StopThenWake {
                let seen = self.launcher.read(Duration::from_secs(T_READ_SECS));
                let idle = seen.ok().and_then(|seen| {
                    let o = seen.into_iter().find(|o| o.tool_ref == reference)?;
                    // RG-254-26: the stored state is passed to the shared mapping.
                    let st = map_observation(
                        o.status.as_deref(),
                        o.state.as_deref(),
                        o.waiting_for.as_deref(),
                        rec.state,
                    );
                    Some(st.0)
                });
                if idle != Some(State::Inactive) {
                    return Err(Attempt::Skipped);
                }
                self.launcher.stop(&reference).map_err(Attempt::Failed)?;
                restore = Some(State::Stopped);
            }
            self.launcher
                .resume(&reference, Some(&p.text), limits)
                .map_err(|e| match e {
                    LaunchError::DeliveryUnconfirmed(w) => Attempt::Unconfirmed(w),
                    e => Attempt::Failed(format!("{e:?}")),
                })
        })();
        let now = ctx.clock.now();
        let (outcome, push_fields, alert) = match &attempt {
            Ok(r) => {
                let via = if r.copy { "copy" } else { "same" };
                let fields = vec![
                    ("state", "delivered".to_string()),
                    ("delivered_at", now.to_string()),
                    ("via", via.into()),
                    ("error", String::new()),
                ];
                (Ok(r.clone()), fields, None)
            }
            Err(Attempt::Skipped) => (Err(()), vec![], None),
            Err(Attempt::Unconfirmed(why)) => {
                let fields = vec![
                    ("state", "unconfirmed".to_string()),
                    ("unconfirmed_at", now.to_string()),
                    ("error", why.clone()),
                ];
                (Err(()), fields, None)
            }
            Err(Attempt::Failed(why)) => {
                let attempts = p.attempts + 1;
                let dead = failed_now(attempts);
                let mut fields = vec![("attempts", attempts.to_string()), ("error", why.clone())];
                if dead {
                    fields.push(("state", "failed".into()));
                }
                (Err(()), fields, dead.then_some(Alert::ReplyFailed))
            }
        };
        let extra = record(PUSH, &p.id, push_fields);
        self.settle_resume(ctx, rec, &outcome, restore, extra, alert)
            .await
    }

    /// A pending push older than `D_PUSH` raises `reply not delivered` once on its session.
    async fn push_alerts<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        now: u64,
    ) -> Result<(), ActionError> {
        let late: Vec<Push> = pushes(&ctx.store)
            .await?
            .into_iter()
            .filter(|p| p.state == "pending" && undelivered(p.created_at, now, p.alerted))
            .collect();
        if late.is_empty() {
            return Ok(());
        }
        let data = self.data()?;
        let _lock = lock(&data)?;
        let sessions = recs(&ctx.store).await?;
        let reg = super::scope::Registry(ctx.projects);
        let mut writes = Vec::new();
        for p in &late {
            let Some(rec) = sessions.iter().find(|r| r.id == p.session) else {
                continue;
            };
            // RG-253-8: no late alert towards a provider the project does not allow; the push stays pending.
            if refused_provider(&ctx.store, &reg, rec).await?.is_some() {
                continue;
            }
            // RG-253-5: no late alert while the item's budget is spent; the push stays
            // pending and is delivered once the pilot raises the budget.
            if let Some(st) = super::scope::session_item(&ctx.store, &reg, rec).await?
                && super::chantier::budget_spent(st.rec.budget, &st.key, &st.repo, &sessions, &reg)
            {
                continue;
            }
            // RG-254-21: no late alert while the machine has no room; the push stays pending
            // and is delivered once there is room.
            if self.room_verdict(ctx, &sessions, true).await?.is_some() {
                continue;
            }
            writes.extend(record(PUSH, &p.id, vec![("alerted", "1".into())]));
            let mut alerts = rec.alerts.clone();
            alerts.push((Alert::ReplyUndelivered.as_str().to_string(), now as i64));
            let skip = alerts.len().saturating_sub(KEEP_ALERTS);
            writes.extend(record(
                SESSION,
                &rec.id,
                vec![("alerts", alerts_text(&alerts[skip..]))],
            ));
        }
        ctx.store.apply(&writes).await.map_err(map_apply).map(drop)
    }

    /// The scan and the delivery of a refresh; `true` when the tool was called.
    pub(super) async fn push_round<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<bool, ActionError> {
        // ST-254 RG-254-6: one open store is shared by the review reads of the whole round —
        // the pull request search and deliver_questions read through it, so the integrity
        // check runs once per round, not once per read. Without a selected store (a dev run
        // refuses the default) there is no sharing and each read opens its own, as before.
        let run_reviews = super::exec::store_path()
            .ok()
            .map(crate::modules::review_port::StoreReviews::at);
        // first: a question is routed to the work item that just found its pull request
        // a failed search stops nothing, the next round retries
        if let Err(e) = self.find_reviews(ctx, run_reviews.as_ref()).await {
            eprintln!("anvil: pull request search: {}", e.message());
        }
        // queued whatever the tool can do: the push waits
        self.deliver_questions(ctx, run_reviews.as_ref()).await?;
        if !self.can_push() {
            return Ok(false);
        }
        self.push_scan(ctx).await?;
        self.push_tick(ctx).await
    }
}

pub(super) fn new_push(
    key: &str,
    session: &str,
    origin: &str,
    kind: &str,
    text: &str,
    state: &str,
    now: u64,
) -> Vec<(String, String, Change)> {
    record(
        PUSH,
        key,
        vec![
            ("session", session.into()),
            ("origin", origin.into()),
            ("kind", kind.into()),
            ("text", text.into()),
            ("state", state.into()),
            ("attempts", "0".into()),
            ("created_at", now.to_string()),
        ],
    )
}

#[cfg(test)]
#[path = "agents_wake_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agents_recovery_resume_tests.rs"]
mod recovery_resume_tests;
