//! Project setup: trust and start (ST-78 RG-78-1, RG-78-2). The rules live in
//! `arbitre_agents::setup`; this file reads, sequences and writes. Specs: `.ctdd/stories/ST-78/`.

use std::path::{Component, Path};

use arbitre_agents::orchestrator::validate_project;
use arbitre_agents::refusal::{REPO_NOT_TRUSTED, TRUST_INVALID};
use arbitre_agents::setup as rules;
use arbitre_core::{ActionDescriptor, Status};

use super::end::release_session;
use super::session::{lock, recs, recs_now, refuse};
use super::*;

pub const TRUST_SET: &str = "agents.trust.set";
pub const START: &str = "agents.setup.start";
pub const NAMES: [&str; 2] = [TRUST_SET, START];

const TRUST: &str = "trust";
/// The setup record `agents/setup/<key>`.
pub(super) const SETUP: &str = "setup";
/// What a start writes and a failed start restores.
const START_FIELDS: [&str; 7] = [
    "project",
    "repo",
    "session",
    "started_at",
    "final",
    "round_knowledge",
    "round_epics",
];

pub fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |a: ActionDescriptor| ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    };
    let yes_no = Schema::Enum(["yes", "no"].map(String::from).into());
    let started = [
        "result", "session", "project", "key", "chantier", "copy", "branch", "tool_ref", "sandbox",
        "model", "memory", "old_copy",
    ];
    vec![
        pilot(action(
            TRUST_SET,
            "Trusts, or stops trusting, a repository for the setup of a project.",
            vec![
                named("project", "Project name, 1 to 64 characters."),
                named("repo", "Absolute path of the repository."),
                prop(
                    "trusted",
                    "yes writes the trust, no deletes it.",
                    true,
                    yes_no,
                ),
            ],
            ["project", "repo", "key", "trusted"]
                .map(|k| word(k, "Trust fact.", true))
                .to_vec(),
        )),
        pilot(action(
            START,
            "Starts the confined, read-only setup session of a trusted repository.",
            vec![
                named("project", "Project name, 1 to 64 characters."),
                named("repo", "Absolute path of the repository."),
            ],
            started
                .map(|k| word(k, "As agents.session.launch, plus the setup key.", true))
                .to_vec(),
        )),
    ]
}

/// The canonical path of a repository: absolute, no `..`, an existing directory (F-13).
fn canonical(repo: &str) -> Result<String, ActionError> {
    let bad = |why: &str| refuse(TRUST_INVALID, format!("repo: {why}"));
    let p = Path::new(repo);
    if !p.is_absolute() || p.components().any(|c| c == Component::ParentDir) {
        return Err(bad("an absolute path with no `..`"));
    }
    let c = std::fs::canonicalize(p).map_err(|_| bad("no such directory"))?;
    if !c.is_dir() {
        return Err(bad("not a directory"));
    }
    c.to_str().map(String::from).ok_or_else(|| bad("not UTF-8"))
}

/// `(project, canonical repo, key)` of the input.
fn target(input: &Value) -> Result<(String, String, String), ActionError> {
    let project = validate_project(&s(input, "project")).map_err(|r| refuse(r.id, r.message))?;
    let repo = canonical(&s(input, "repo"))?;
    let key = rules::key(&project, &repo);
    Ok((project, repo, key))
}

/// The writes of a start: the record names the session of this round and resets its counters.
pub(super) fn start_writes(
    key: &str,
    project: &str,
    repo: &str,
    session: &str,
    now: u64,
) -> Vec<(String, String, Change)> {
    let fields = vec![
        ("project", project.to_string()),
        ("repo", repo.to_string()),
        ("session", session.to_string()),
        ("started_at", now.to_string()),
        ("final", String::new()),
        ("round_knowledge", "0".into()),
        ("round_epics", "0".into()),
    ];
    record(SETUP, key, fields)
}

async fn trusted<S: Store>(view: &ModuleStore<'_, S>, key: &str) -> Result<bool, ActionError> {
    let st = view.state(TRUST, key).await.map_err(map_store)?;
    Ok(st.is_some_and(|s| s.status == Status::Present))
}

/// After a failed launch, under the lock: put `before` back, unless the record now names an
/// existing session (a concurrent start won: its record stays).
// ponytail: `before` is read outside the lock (reserve takes the lock itself, not re-entrant);
// this rule protects a racing start, one lock around the whole start would close the rest.
async fn restore_start<S: Store>(
    ctx: &Context<'_, S>,
    data: &Path,
    key: &str,
    before: Option<&arbitre_core::RecordState>,
) -> Result<(), ActionError> {
    let _lock = lock(data)?;
    let now = ctx.store.state(SETUP, key).await.map_err(map_store)?;
    let named = now
        .filter(|s| s.status == Status::Present)
        .and_then(|s| s.text("session"))
        .unwrap_or_default();
    if recs(&ctx.store).await?.iter().any(|r| r.id == named) {
        return Ok(());
    }
    let back = match before {
        Some(st) => record(
            SETUP,
            key,
            START_FIELDS
                .map(|k| (k, st.text(k).unwrap_or_default()))
                .to_vec(),
        ),
        None => vec![(SETUP.to_string(), key.to_string(), Change::Delete)],
    };
    ctx.store.apply(&back).await.map_err(map_apply)?;
    Ok(())
}

impl<R: arbitre_core::Repo> Agents<R> {
    pub(super) async fn setup_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            TRUST_SET => self.trust_set(input, ctx).await,
            _ => self.setup_start(input, ctx).await,
        }
    }

    /// RG-78-1: `yes` writes the record, `no` deletes it and stops the live setup session.
    async fn trust_set<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (project, repo, key) = target(input)?;
        let yes = s(input, "trusted") == "yes";
        let data = self.data()?;
        let _lock = lock(&data)?;
        if yes {
            let fields = vec![
                ("project", project.clone()),
                ("repo", repo.clone()),
                ("at", ctx.clock.now().to_string()),
            ];
            ctx.store
                .apply(&record(TRUST, &key, fields))
                .await
                .map_err(map_apply)?;
        } else {
            if trusted(&ctx.store, &key).await? {
                let gone = vec![(TRUST.to_string(), key.clone(), Change::Delete)];
                ctx.store.apply(&gone).await.map_err(map_apply)?;
            }
            // F-6: the session the revoke concerns stops, trust or no trust record
            let st = ctx.store.state(SETUP, &key).await.map_err(map_store)?;
            let session = st.and_then(|s| s.text("session")).unwrap_or_default();
            let all = recs_now(&ctx.store, &data, ctx.clock.now()).await?;
            let live = all.iter().find(|(r, st)| r.id == session && st.live());
            if let Some((rec, _)) = live
                && let Some(tool_ref) = rec.tool_ref.as_deref()
            {
                self.stop_live(ctx, rec, tool_ref).await?;
            }
        }
        let text = |v: &str| Value::Str(v.into());
        Ok(object([
            ("project", text(&project)),
            ("repo", text(&repo)),
            ("key", text(&key)),
            ("trusted", text(if yes { "yes" } else { "no" })),
        ]))
    }

    /// RG-78-2: the trust is checked, then one confined launch; a failed launch leaves the setup
    /// record as it was, and a started one releases the previous session and its copy (F-7).
    async fn setup_start<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (project, repo, key) = target(input)?;
        if !trusted(&ctx.store, &key).await? {
            return Err(refuse(
                REPO_NOT_TRUSTED,
                "trust this repository for the project first (agents.trust.set)",
            ));
        }
        let before = ctx.store.state(SETUP, &key).await.map_err(map_store)?;
        let before = before.filter(|s| s.status == Status::Present);
        let old = before.as_ref().and_then(|s| s.text("session"));
        let data = self.data()?;
        let out = match self.launch_setup(&key, &project, &repo, ctx).await {
            Ok(out) => out,
            Err(e) => {
                restore_start(ctx, &data, &key, before.as_ref()).await?;
                return Err(e);
            }
        };
        let old_copy = self.drop_old(ctx, &data, old.as_deref()).await?;
        let Value::Object(mut o) = out else {
            unreachable!("a launch answers an object")
        };
        let text = |v: &str| Value::Str(v.into());
        o.insert("project".into(), text(&project));
        o.insert("key".into(), text(&key));
        o.insert("old_copy".into(), text(old_copy));
        Ok(Value::Object(o))
    }

    /// F-7: the ended session of the previous round is released and its copy removed; a copy that
    /// cannot be removed (dirty: a tripwire) is kept and reported. `""`: there was none.
    async fn drop_old<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        old: Option<&str>,
    ) -> Result<&'static str, ActionError> {
        let all = recs(&ctx.store).await?;
        let Some(rec) = old.and_then(|o| all.iter().find(|r| r.id == o && !r.released)) else {
            return Ok("");
        };
        let _lock = lock(data)?;
        release_session(data, &ctx.store, &rec.id)
            .await
            .map_err(|()| {
                ActionError::tool_error("release_failed", "the session could not be released")
            })?;
        Ok(
            match self.repo.worktree_remove(&rec.repo, &rec.copy).await {
                Ok(()) => "removed",
                Err(_) => "kept",
            },
        )
    }
}

#[cfg(test)]
#[path = "agents_setup_tests.rs"]
mod tests;
