//! Results the pilot asked for: `agents.result.*` (ST-224 RG-224-3, 4, 7, 9). The rules are in
//! `anvil_agents::result`; this file reads the caller and the project, and stores.

use anvil_agents::key::scoped;
use anvil_agents::refusal::{
    PROJECT_INVALID, PROJECT_REQUIRED, RESULT_INVALID, RESULT_LIMIT, Refusal,
};
use anvil_agents::result::{Content, Event, OPEN_MAX, Row, State, check_key, listed, step};
use anvil_core::{RecordState, Repo, Status};

use super::super::foundation::int as input_int;
use super::pilot::refused;
use super::scope::{Found, ProjectOf, Registry, Scope, project_of_repo, resolve, rows};
use super::session::{Rec, caller, lock_named};
use super::*;

pub const AWAIT: &str = "agents.result.await";
pub const DELIVER: &str = "agents.result.deliver";
pub const CLOSE: &str = "agents.result.close";
pub const LIST: &str = "agents.result.list";
pub const NAMES: [&str; 4] = [AWAIT, DELIVER, CLOSE, LIST];

const CAT: &str = "result";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let key = || {
        named(
            "key",
            "Name of the result in its project: [a-z0-9-], 64 characters at most.",
        )
    };
    let project = || {
        word(
            "project",
            "Project of the result; a started session may leave it out.",
            false,
        )
    };
    let state = || {
        prop(
            "state",
            "awaited, ready or closed.",
            true,
            Schema::Enum(["awaited", "ready", "closed"].map(String::from).into()),
        )
    };
    let rev = |d: &str| prop("rev", d, true, int());
    let out = || {
        vec![
            word("project", "Project.", true),
            word("key", "Result.", true),
            state(),
            rev("Grows with each result delivered."),
            prop(
                "changed",
                "False when this call changed nothing.",
                true,
                Schema::Boolean,
            ),
        ]
    };
    let row = vec![
        word("project", "Project.", true),
        word("key", "Result.", true),
        word("what", "What was asked for.", true),
        word("chantier", "Work item, may be empty.", true),
        state(),
        rev("Grows with each result delivered."),
        word("asked_by", "pilot or session:<id>.", true),
        prop("asked_at", "When it was asked for, ms.", true, int()),
        word("result", "The result, empty until ready.", true),
        word(
            "where",
            "<kind>:<locator>, kind review, chantier or file; empty until ready.",
            true,
        ),
        word("decision", "Decision expected, may be empty.", true),
        prop("ready_at", "When it was last delivered, ms.", false, int()),
        word("ready_by", "Who delivered it, empty until ready.", true),
    ];
    vec![
        mutating(action(
            AWAIT,
            "Records a result the pilot asked for, so that he is told when it is ready.",
            vec![
                key(),
                named(
                    "what",
                    "What he asked for, one line, 200 characters at most.",
                ),
                word("chantier", "Work item it belongs to.", false),
                project(),
            ],
            out(),
        )),
        mutating(action(
            DELIVER,
            "Says that an awaited result is ready, or corrects it.",
            vec![
                key(),
                named(
                    "result",
                    "The result itself, three lines and 600 characters at most.",
                ),
                named(
                    "where",
                    "Where it is: review:<owner/repo#n>, chantier:<name> or file:</absolute/path>.",
                ),
                word(
                    "decision",
                    "The decision expected from the pilot, one line.",
                    false,
                ),
                project(),
            ],
            out(),
        )),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                CLOSE,
                "The pilot has read a result, or no longer awaits it.",
                vec![key(), rev("The revision read."), project()],
                out(),
            ))
        },
        action(
            LIST,
            "Results ready, newest first, then those still awaited, oldest first.",
            vec![project()],
            vec![
                prop(
                    "results",
                    "Results not closed.",
                    true,
                    list(Schema::Object(row)),
                ),
                prop(
                    "unreadable",
                    "Records that do not decode.",
                    true,
                    list(Schema::Object(vec![
                        word("project", "Project, empty when it does not read.", true),
                        word("record", "Result.", true),
                        word("reason", "What does not decode.", true),
                    ])),
                ),
            ],
        ),
    ]
}

impl<R: Repo> Agents<R> {
    pub(super) async fn result_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let who = caller(&ctx.store, ctx.principal.session()).await?;
        self.result_as(who.as_ref(), name, input, ctx).await
    }

    /// `who`: the started session proven by its token, else `None`.
    async fn result_as<S: Store>(
        &self,
        who: Option<&Rec>,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let asked = s(input, "project");
        let registry = Registry(ctx.projects);
        let no = |id, why: &str| refused(Refusal::new(id, "project", why));
        // RG-224-4
        let mine = match who {
            Some(rec) => {
                let p = project_of_repo(&registry, &rec.repo)?;
                if !asked.is_empty() && asked != p {
                    return Err(no(RESULT_INVALID, "a session works in its own project"));
                }
                Some(p)
            }
            None => None,
        };
        if name == LIST {
            let only = mine.or((!asked.is_empty()).then_some(asked));
            return result_list(only.as_deref(), ctx).await;
        }
        // RG-224-3
        let by = match who {
            Some(rec) => format!("session:{}", rec.id),
            None if ctx.principal.is_pilot() => "pilot".to_string(),
            None => {
                let why = "only the pilot, with the presence window open, or a session proven by its token records or delivers a result";
                return Err(refused(Refusal::new("identity_mismatch", "session", why)));
            }
        };
        let key = s(input, "key");
        check_key(&key).map_err(refused)?;
        let event = match name {
            AWAIT => Event::Await {
                what: s(input, "what"),
                chantier: s(input, "chantier"),
            },
            DELIVER => Event::Deliver(Content {
                result: s(input, "result"),
                place: s(input, "where"),
                decision: s(input, "decision"),
            }),
            _ => Event::Close {
                rev: input_int(input, "rev").map_or(u64::MAX, |n| n as u64),
            },
        };
        let proven = mine.is_some();
        let project = match mine {
            Some(p) => p,
            None if name == AWAIT => {
                if asked.is_empty() {
                    return Err(no(PROJECT_REQUIRED, "give the project of this result"));
                }
                if !registry.names().contains(&asked) {
                    return Err(no(PROJECT_INVALID, "not a registered project"));
                }
                asked
            }
            None => asked,
        };
        let data = self.data()?;
        // its own lock: `end` holds the sessions lock while containers stop (RG-224-2)
        let _lock = lock_named(&data, "results.lock")?;
        let current = if proven || name == AWAIT {
            let id = scoped(&project, &key);
            let st = ctx.store.state(CAT, &id).await.map_err(map_store)?;
            st.filter(|st| st.status == Status::Present)
                .map(|st| stored(&id, &st))
                .transpose()?
        } else {
            match resolve(ctx, CAT, &key, &project).await? {
                Found::One { key: id, state, .. } => Some(stored(&id, &state)?),
                _ => None,
            }
        };
        let before = current.as_ref().map(|c| &c.row);
        let next = step(before, &event, &by, ctx.clock.now()).map_err(refused)?;
        let project = current.as_ref().map_or(project, |c| c.project.clone());
        if let Some(row) = &next {
            // RG-224-7: a new request, or a correction that reopens a closed result
            if before.is_none_or(|b| b.state == State::Closed) {
                let (open, unread) = all(ctx, Some(&project)).await?;
                if open.len() + unread.len() >= OPEN_MAX {
                    return Err(no(
                        RESULT_LIMIT,
                        &format!("{OPEN_MAX} results are not closed in this project"),
                    ));
                }
            }
            let id = scoped(&project, &key);
            let writes = record(CAT, &id, fields(&project, &key, row));
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        let changed = next.is_some();
        let row = next
            .as_ref()
            .or(before)
            .expect("an unchanged event has a row");
        Ok(object([
            ("project", Value::Str(project)),
            ("key", Value::Str(key)),
            ("state", Value::Str(row.state.as_str().into())),
            ("rev", Value::Int(row.rev as i64)),
            ("changed", Value::Bool(changed)),
        ]))
    }
}

/// One stored record (RG-224-1).
struct Stored {
    project: String,
    key: String,
    row: Row,
}

fn stored(id: &str, st: &RecordState) -> Result<Stored, ActionError> {
    let bad = || {
        let why = format!("result {id}: a stored field does not decode");
        ActionError::tool_error("result_record_invalid", why)
    };
    let t = |k: &str| st.text(k).ok_or_else(bad);
    let n = |k: &str| t(k)?.parse::<u64>().map_err(|_| bad());
    Ok(Stored {
        project: t("project")?,
        key: t("key")?,
        row: Row {
            what: t("what")?,
            chantier: t("chantier")?,
            asked_by: t("asked_by")?,
            asked_at: n("asked_at")?,
            state: State::parse(&t("state")?).ok_or_else(bad)?,
            rev: n("rev")?,
            content: Content {
                result: t("result")?,
                place: t("where")?,
                decision: t("decision")?,
            },
            ready_by: t("ready_by")?,
            ready_at: n("ready_at")?,
            closed_at: n("closed_at")?,
        },
    })
}

/// The results not closed of `only`, else of every project, then the records that do not decode.
async fn all<S: Store>(
    ctx: &Context<'_, S>,
    only: Option<&str>,
) -> Result<(Vec<Stored>, Vec<Value>), ActionError> {
    let scope = only.map_or(Scope::Pilot, Scope::Session);
    let (mut good, mut unreadable) = (Vec::new(), Vec::new());
    for r in rows(&ctx.store, &Registry(ctx.projects), scope, CAT).await? {
        if r.state.text("state").as_deref() == Some(State::Closed.as_str()) {
            continue; // never listed nor counted: whether it decodes does not matter
        }
        match stored(&r.key, &r.state) {
            Ok(x) => good.push(x),
            Err(e) => unreadable.push(object([
                ("project", Value::Str(r.project)),
                ("record", Value::Str(r.name)),
                ("reason", Value::Str(e.message().into())),
            ])),
        }
    }
    Ok((good, unreadable))
}

async fn result_list<S: Store>(
    only: Option<&str>,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let (good, unreadable) = all(ctx, only).await?;
    let good = good.into_iter().map(|x| ((x.key, x.project), x.row));
    let good = listed(good.collect()).into_iter();
    let good = good.map(|((key, project), row)| shown(project, key, row));
    Ok(object([
        ("results", Value::List(good.collect())),
        ("unreadable", Value::List(unreadable)),
    ]))
}

fn fields(project: &str, key: &str, r: &Row) -> Vec<(&'static str, String)> {
    vec![
        ("project", project.into()),
        ("key", key.into()),
        ("what", r.what.clone()),
        ("chantier", r.chantier.clone()),
        ("asked_by", r.asked_by.clone()),
        ("asked_at", r.asked_at.to_string()),
        ("state", r.state.as_str().into()),
        ("rev", r.rev.to_string()),
        ("result", r.content.result.clone()),
        ("where", r.content.place.clone()),
        ("decision", r.content.decision.clone()),
        ("ready_at", r.ready_at.to_string()),
        ("ready_by", r.ready_by.clone()),
        ("closed_at", r.closed_at.to_string()),
    ]
}

/// A row of `agents.result.list`.
fn shown(project: String, key: String, r: Row) -> Value {
    let mut o = vec![
        ("project", Value::Str(project)),
        ("key", Value::Str(key)),
        ("what", Value::Str(r.what)),
        ("chantier", Value::Str(r.chantier)),
        ("state", Value::Str(r.state.as_str().into())),
        ("rev", Value::Int(r.rev as i64)),
        ("asked_by", Value::Str(r.asked_by)),
        ("asked_at", Value::Int(r.asked_at as i64)),
        ("result", Value::Str(r.content.result)),
        ("where", Value::Str(r.content.place)),
        ("decision", Value::Str(r.content.decision)),
        ("ready_by", Value::Str(r.ready_by)),
    ];
    if r.ready_at > 0 {
        o.push(("ready_at", Value::Int(r.ready_at as i64)));
    }
    object(o)
}

#[cfg(test)]
#[path = "agents_result_tests.rs"]
mod tests;
