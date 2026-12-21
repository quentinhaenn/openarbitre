//! Resume, attach, send, the answer scan and the delivery tick (ST-38b RG-ST38b-2.2 to 2.4, 3.x).
//! The rules live in `anvil_agents::wake`; this file reads, sequences and writes. Specs and
//! decisions: `docs/decisions/ST-38b-resume-push.md`.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use anvil_agents::launcher::{Capability, LaunchError, Resumed};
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
    KEEP_ALERTS, Rec, alerts_text, caller, hex, lock, random_hex, read_at, recs, refuse, settings,
};
use super::*;

pub const RESUME: &str = "agents.session.resume";
pub const UNLINKED: &str = "agents.session.unlinked";
pub const ATTACH: &str = "agents.session.attach";
pub const SEND: &str = "agents.session.send";
pub const PUSH_LIST: &str = "agents.push.list";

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
        word("state", "pending, delivered, failed or skipped.", true),
        prop("attempts", "Failed tries.", true, int.clone()),
        word("created_at", "Time queued (ms).", true),
        word("delivered_at", "Time delivered (ms), else empty.", true),
        word("via", "`same` or `copy` once delivered.", true),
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
    pub(super) state: String,
    pub(super) text: String,
    pub(super) attempts: u32,
    pub(super) error: String,
    pub(super) created_at: u64,
    delivered_at: String,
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
            state: t("state"),
            text: t("text"),
            attempts: t("attempts").parse().unwrap_or(0),
            error: t("error"),
            created_at: t("created_at").parse().unwrap_or(0),
            delivered_at: t("delivered_at"),
            via: t("via"),
            alerted: t("alerted") == "1",
        });
    }
    out.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
    Ok(out)
}

/// How a start of a resume is judged.
enum Plan {
    /// The pilot's or a session's call: the session must be stopped or not found.
    Resume,
    /// A push: the stored state must still be the one the delivery was planned on.
    Push(State),
}

/// Why a delivery attempt did not deliver.
enum Attempt {
    /// A fresh read did not say `inactive` (or failed): nothing was stopped, not a try.
    Skipped,
    Failed(String),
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
    }
}

/// The other sessions of `rec`'s work item in `rec`'s project (ST-134 INV-134-1).
pub(super) fn siblings<'a>(
    all: &'a [Rec],
    rec: &Rec,
    projects: &impl super::scope::ProjectOf,
) -> Vec<&'a Rec> {
    all.iter()
        .filter(|r| r.chantier == rec.chantier && r.id != rec.id)
        .filter(|r| super::scope::same_scope(projects, &r.repo, &rec.repo))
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
    async fn reserve_resume<S: Store>(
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
        let other = |b: &Rec| {
            b.chantier != rec.chantier || !super::scope::same_scope(&reg, &b.repo, &rec.repo)
        };
        if by.is_some_and(other) {
            return Err(refuse(
                "resume_not_allowed",
                "a session resumes only its own chantier's sessions",
            ));
        }
        let live_of = |r: &Rec| state_now(r.state, at, now, cfg.a_session_ms);
        let judged = match plan {
            Plan::Resume => live_of(rec),
            Plan::Push(expected) if live_of(rec) == expected => State::Stopped,
            Plan::Push(_) => {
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
        if let Some(st) =
            super::chantier::load_of(&ctx.store, &reg, &rec.repo, &rec.chantier).await?
        {
            st.rec
                .launch_allowed(&rec.role)
                .map_err(|r| r.to_action_error())?;
        }
        let live = siblings(&all, rec, &reg)
            .into_iter()
            .filter(|r| !r.released)
            .filter(|r| live_of(r).live())
            .count();
        check_cap(live, cfg.n_sessions).map_err(|r| refuse(r.id, r.message))?;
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
        let rec = self
            .reserve_resume(ctx, &id, by.as_ref(), Plan::Resume)
            .await?;
        let reference = rec.tool_ref.clone().unwrap_or_default();
        let answer = self.launcher.resume(&reference, prompt.as_deref());
        let outcome = answer.clone().map_err(drop);
        self.settle_resume(ctx, &rec, &outcome, rec.state, vec![], None)
            .await?;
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
                let state = map_observation(
                    o.status.as_deref(),
                    o.state.as_deref(),
                    o.waiting_for.as_deref(),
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

    /// Pending replies of each session, for `session list`.
    pub(super) async fn pending_replies<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
    ) -> Result<Vec<String>, ActionError> {
        let all = pushes(view).await?;
        Ok(all
            .into_iter()
            .filter(|p| p.state == "pending")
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
            let r = reading(&facts, &CopyCheck::Skipped);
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
        for p in all.iter().filter(|p| p.state == "pending") {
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
            let plan = plan_delivery(state_now(rec.state, at, now, cfg.a_session_ms));
            let expected = match plan {
                Delivery::Wait(_) => continue,
                Delivery::Wake => State::Stopped,
                Delivery::StopThenWake => State::Inactive,
            };
            let held = match self
                .reserve_resume(ctx, &rec.id, None, Plan::Push(expected))
                .await
            {
                Ok(held) => held,
                Err(e) => {
                    if p.error != e.id() {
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
        let attempt: Result<Resumed, Attempt> = (|| {
            if plan == Delivery::StopThenWake {
                let seen = self.launcher.read(Duration::from_secs(T_READ_SECS));
                let idle = seen.ok().and_then(|seen| {
                    let o = seen.into_iter().find(|o| o.tool_ref == reference)?;
                    let st = map_observation(
                        o.status.as_deref(),
                        o.state.as_deref(),
                        o.waiting_for.as_deref(),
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
                .resume(&reference, Some(&p.text))
                .map_err(|e| Attempt::Failed(format!("{e:?}")))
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
        let mut writes = Vec::new();
        for p in &late {
            writes.extend(record(PUSH, &p.id, vec![("alerted", "1".into())]));
            let Some(rec) = sessions.iter().find(|r| r.id == p.session) else {
                continue;
            };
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
