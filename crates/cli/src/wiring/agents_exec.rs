//! Executor of authorized gestures (ST-37): the `run`, `interrupt` and `recover` actions and the
//! short-lived envelope process. Rules are in `anvil_agents::exec`, the lease and the process
//! group in `anvil_agents::lease`; this file reads, sequences and writes.
//! Why and ceilings: `docs/decisions/ST-37-executor.md`.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use anvil_agents::exec::*;
use anvil_agents::gesture::{Origin, WorkItem};
use anvil_agents::key::{self, rel_dir};
use anvil_agents::lease::{
    self, Launch, Run, Running, TakeError, Taken, log_path, probe, stop_group,
};
use anvil_agents::pilot::{Authorized, CopyState, Extension, Stale, Unreadable};
use anvil_agents::refusal::*;
use anvil_agents::reply::CopyCheck;
use anvil_core::{ActionDescriptor, ActionError, Author, Clock, Context, ItemOp, Output, Repo};
use anvil_core::{ForgeKind, ForgeObject, ForgeState, PortError};
use anvil_core::{ModuleStore, Store, StoredStatus, Value, decode, encode};
use anvil_diff::checkout;
use anvil_sources::forge::ACCOUNT_VARS;

use super::chantier::{self, tied};
use super::exec_ticket::{self, Ticket, for_call, issue};
use super::pilot::{Loaded, fields, pilot_load, refused, unknown, write};
use super::*;

pub const RUN: &str = "agents.gesture.run";
pub const INTERRUPT: &str = "agents.gesture.interrupt";
pub const RECOVER: &str = "agents.exec.recover";

/// How long a requester waits for the envelope's first line.
const FIRST_LINE: Duration = Duration::from_secs(10);
/// The envelope's argument that opens a take (never in a catalogue).
pub const ENVELOPE: &str = "exec-envelope";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let id_result = || {
        vec![
            word("id", "Item id.", true),
            word("result", "What happened.", true),
        ]
    };
    let mut run_out = id_result();
    run_out.push(word("next", "What to do next.", false));
    vec![
        mutating(action(
            RUN,
            "Runs an authorized gesture once, in its working copy, with no new go.",
            vec![
                named("gesture", "Gesture item id."),
                word("chantier", "Your declared chantier.", false),
                super::scope::project_input(),
            ],
            run_out,
        )),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                INTERRUPT,
                "Stops the running command of a gesture.",
                vec![named("id", "Gesture item id.")],
                id_result(),
            ))
        },
        mutating(action(
            RECOVER,
            "Closes the runs whose process is gone with an unknown outcome.",
            vec![],
            vec![prop(
                "recovered",
                "Gesture ids whose run was closed.",
                true,
                list(string(None)),
            )],
        )),
    ]
}

/// Store file of this process (`--store`, `ANVIL_STORE`, default): the executor keeps its
/// files beside it.
pub(crate) fn store_path() -> Result<PathBuf, ActionError> {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let scan = anvil_core::pre_scan(&words);
    crate::store::selected(scan.store.map(OsStr::new))
}

pub(crate) fn data_dir(store: &Path) -> PathBuf {
    store
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn log_of(store: &Path, id: &str) -> Result<PathBuf, ActionError> {
    log_path(&data_dir(store), id).ok_or_else(unknown)
}

/// The run's process is gone but its outcome is not written (live, read-only).
pub(super) fn is_lost(id: &str, ext: &anvil_agents::pilot::Extension) -> bool {
    ext.executing
        && store_path()
            .and_then(|p| log_of(&p, id))
            .is_ok_and(|log| recovery(probe(&log), ext) == Recovery::Lost)
}

/// A gesture as the run needs it: facts of ST-44 plus what to run.
struct Gest {
    id: String,
    l: Loaded,
    command: String,
    rel_dir: String,
    target: String,
    repo: String,
    /// The first object, as stored.
    object: String,
    pending: String,
}

async fn read<S: Store>(ctx: &Context<'_, S>, id: &str) -> Result<Gest, ActionError> {
    let l = pilot_load(&ctx.store, id).await?;
    let st = ctx.store.state("gesture", id).await.map_err(map_store)?;
    let t = |k: &str| st.as_ref().and_then(|s| s.text(k)).unwrap_or_default();
    Ok(Gest {
        id: id.into(),
        command: t("command"),
        rel_dir: t("rel_dir"),
        target: t("target"),
        repo: t("repo"),
        object: match decode(&t("objects")) {
            Some(Value::List(l)) => match l.into_iter().next() {
                Some(Value::Str(o)) => o,
                _ => String::new(),
            },
            _ => String::new(),
        },
        pending: t("pending_source_read"),
        l,
    })
}

/// What a finished run writes.
struct Ending {
    res: Res,
    cause: Cause,
    code: Option<i32>,
    copy_changed: bool,
}

/// A launched run: the process and what the envelope needs to close it.
pub(super) struct Taking {
    running: Running,
    gest: Gest,
    limit: Duration,
    /// The go a merge was started on.
    merge_go: Option<Authorized>,
}

/// ST-208 T-e, N-a: the pull request is no longer what the go was given for. The go is cleared
/// and the gesture is stale; the refusal to return.
async fn retargeted<S: Store>(
    ctx: &Context<'_, S>,
    id: &str,
    m: &chantier::MergeRead,
    go: Option<&Authorized>,
) -> Result<Option<ActionError>, ActionError> {
    let (reason, seen_head, field, why) = if go.is_none_or(|a| a.target_branch != m.branch) {
        let why = format!(
            "the go was not given for {}, where the pull request merges now",
            m.branch
        );
        ("target_moved", String::new(), "target_branch", why)
    } else if go.is_none_or(|a| a.head != m.head) {
        let why = format!(
            "the go was not given for {}, the head of the pull request now",
            m.head
        );
        ("pr_head_moved", m.head.clone(), "head", why)
    } else {
        return Ok(None);
    };
    let stale = Stale {
        reason: reason.into(),
        seen_head,
        at: ctx.clock.now() as i64,
    };
    let w = fields(
        id,
        vec![("stale", stale.encode()), ("authorized", String::new())],
    );
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(Some(refused(Refusal::new(REVISION_STALE, field, why))))
}

/// A merge whose call did not succeed: GitHub may have merged and lost its answer, so the pull
/// request read afterwards (`None`: unreadable) decides.
fn merge_result(res: Res, head: &str, now: Option<&ForgeObject>) -> Res {
    match now {
        None => Res::Unknown,
        Some(p) if p.state == ForgeState::Merged && p.head.as_deref() == Some(head) => Res::Success,
        Some(_) => res,
    }
}

/// The alert of a finished run, deposited by the envelope (a module cannot write signals).
pub(super) struct Alert(pub String);

impl<R: Repo> Agents<R> {
    /// RG-ST37-1.1, run by the envelope: the lease, the checks in order, `executing`, launch.
    #[cfg(test)]
    pub(super) async fn take<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        id: &str,
        who: &Ticket,
        store: &Path,
    ) -> Result<Taking, ActionError> {
        self.take_with(ctx, id, who, store, &|| Ok(())).await
    }

    /// `take` with the merge verdict (ST-223 RG-20), asked once ST-208's checks hold.
    pub(super) async fn take_with<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        id: &str,
        who: &Ticket,
        store: &Path,
        verdict: &dyn Fn() -> Result<(), ActionError>,
    ) -> Result<Taking, ActionError> {
        let log = log_of(store, id)?;
        let g = read(ctx, id).await?;
        let lease = match lease::take(&log) {
            Ok(t) => t,
            Err(TakeError::Busy) => {
                return Err(refused(Refusal::new(RUNNING, "gesture", "running")));
            }
            Err(TakeError::Unavailable(m)) => {
                return Err(refused(Refusal::new(EXEC_UNAVAILABLE, "gesture", m)));
            }
        };
        if recovery(Probe::Free, &g.l.ext) == Recovery::Lost {
            self.close_lost(ctx, &g).await?;
            let why = "the previous run's outcome was lost and is now unknown; do not run it again until the pilot has checked the live state or given a new go";
            return Err(refused(Refusal::new(OUTCOME_RECOVERED, "gesture", why)));
        }
        self.checks(ctx, &g, who).await?;
        verdict()?;
        #[cfg(any(test, feature = "test-actions"))]
        test_hook::between_check_and_write();
        let now = ctx.clock.now() as i64;
        let w = fields(
            id,
            vec![
                (
                    "executing",
                    Executing {
                        started: now,
                        pgid: None,
                    }
                    .encode(),
                ),
                ("taken_at", now.to_string()),
            ],
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        let launched = self.recheck_and_launch(ctx, &g, lease, now).await;
        if launched.is_err() {
            let clear = fields(id, vec![("executing", String::new())]);
            ctx.store.apply(&clear).await.map_err(map_apply)?;
        }
        launched
    }

    /// Where a gesture comes from, as the store and its checkout say it now (RG-ST37-1.2). What
    /// does not read is `Unreadable`, never "no project".
    pub(super) async fn origin_of<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ext: &Extension,
    ) -> Result<Origin, Unreadable> {
        let no = |e: ActionError| Unreadable(e.message().to_string());
        let reg = scope::Registry(ctx.projects);
        let owned = |r: &Path| {
            let root = r.to_string_lossy().into_owned();
            scope::ProjectOf::of_repo(&reg, &root).map(|p| (root, p))
        };
        let copy = Path::new(&ext.copy);
        let owner = match owned(copy) {
            None if copy.is_dir() => owned(&checkout::main_tree(copy).map_err(Unreadable)?),
            o => o,
        };
        let (root, project) = owner.unwrap_or_default();
        let sessions = session::recs(&ctx.store).await.map_err(no)?;
        let mut ties = tied(&self.data().map_err(no)?, ext, &sessions, &reg).into_iter();
        let item = if let Some(key) = ties.find_map(|t| t.key) {
            // a key without a project is only a name
            match key::unscope(&key).0 {
                Some(_) => WorkItem::Key(key),
                None => WorkItem::Unresolved,
            }
        } else if ext.chantier.is_empty() && !ext.verified {
            WorkItem::None
        } else if !project.is_empty()
            && chantier::load_of(&ctx.store, &reg, &root, &ext.chantier)
                .await
                .map_err(no)?
                .is_some()
        {
            WorkItem::Key(key::scoped(&project, &ext.chantier))
        } else {
            WorkItem::Unresolved
        };
        Ok(Origin { item, project })
    }

    /// The copy of a gesture against its stored revision, then its origin against the sealed one.
    pub(super) async fn go_state<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ext: &Extension,
    ) -> Result<CopyState, Unreadable> {
        let state = self.copy_state(ext).await?;
        let conforms = state == CopyState::Conforming;
        if conforms && !self.origin_of(ctx, ext).await?.holds(&ext.fingerprint) {
            return Ok(CopyState::OriginChanged);
        }
        Ok(state)
    }

    /// For a reader that does not read the copy: the go, if any, against its origin only.
    pub(super) async fn origin_check<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ext: &Extension,
    ) -> CopyCheck {
        if ext.authorized.is_none() || ext.form != "authorize" {
            return CopyCheck::Skipped;
        }
        match self.origin_of(ctx, ext).await {
            Ok(o) if o.holds(&ext.fingerprint) => CopyCheck::Skipped,
            Ok(_) => CopyCheck::Read(CopyState::OriginChanged),
            Err(Unreadable(why)) => CopyCheck::Unreadable(why),
        }
    }

    /// Step 3: `who` may ask for the gesture (RG-ST37-1.2).
    pub(super) async fn may_ask<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        ext: &Extension,
        who: &Ticket,
    ) -> Result<(), Refusal> {
        let caller = Caller {
            pilot: who.pilot,
            session: &who.session,
            item: &who.item,
        };
        match self.origin_of(ctx, ext).await {
            Ok(from) => allowed(&caller, &ext.session, &from.item),
            Err(Unreadable(why)) => allowed(&caller, &ext.session, &WorkItem::Unresolved)
                .map_err(|_| Refusal::new(COPY_UNREADABLE, "copy", why)),
        }
    }

    /// Steps 3 to 6 of RG-ST37-1.1.
    async fn checks<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
        who: &Ticket,
    ) -> Result<(), ActionError> {
        self.clear_dead_go(ctx, g).await?;
        let who = self.may_ask(ctx, &g.l.ext, who).await;
        take_checks(&g.l.facts(), who).map_err(refused)?;
        let ext = &g.l.ext;
        if let Some(m) = self.merge_read(&ctx.store, ctx.projects, ext).await? {
            if let Some(e) = retargeted(ctx, &g.id, &m, ext.authorized.as_ref()).await? {
                return Err(e);
            }
            self.merge_holds(&ctx.store, ext, &m).await?;
        }
        let order = Order {
            command: &g.command,
            scope: &g.l.ext.scope,
            target: &g.target,
            repo: &g.repo,
            copy: &g.l.ext.copy,
            revision: &g.l.ext.revision,
            rel_dir: &g.rel_dir,
            object: &g.object,
        };
        bound(&g.l.ext.fingerprint, &order)
            .then_some(())
            .and_then(|()| rel_dir(&g.rel_dir))
            .ok_or_else(|| {
                refused(Refusal::new(
                    NOT_AUTHORIZED,
                    "authorization",
                    "the gesture differs from the go",
                ))
            })?;
        let state = self.go_state(ctx, &g.l.ext).await;
        self.refuse_changed(ctx, g, &state).await
    }

    /// A go whose origin changed is dead whoever asks: marked, cleared, refused before any check.
    async fn clear_dead_go<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
    ) -> Result<(), ActionError> {
        match self.origin_check(ctx, &g.l.ext).await {
            CopyCheck::Read(gone) => self.refuse_changed(ctx, g, &Ok(gone)).await,
            _ => Ok(()),
        }
    }

    /// Step 6: refuses a copy or an origin that changed, writes the marker and clears the go.
    async fn refuse_changed<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
        state: &Result<CopyState, Unreadable>,
    ) -> Result<(), ActionError> {
        let now = ctx.clock.now() as i64;
        if let Err(d) = copy_check(&g.l.ext.revision, state, now) {
            if let Some(stale) = &d.stale {
                let w = fields(
                    &g.id,
                    vec![("stale", stale.encode()), ("authorized", String::new())],
                );
                ctx.store.apply(&w).await.map_err(map_apply)?;
            }
            return Err(refused(d.refusal));
        }
        Ok(())
    }

    /// Step 7: after `executing` is written, the go must still hold; then launch.
    async fn recheck_and_launch<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
        lease: Taken,
        started: i64,
    ) -> Result<Taking, ActionError> {
        let fresh = read(ctx, &g.id).await?;
        // ponytail: a revoke racing this recheck is ST-44's field-level last-writer-wins (ST-37-executor.md)
        taker_rule(&fresh.l.facts()).map_err(refused)?;
        if fresh.l.ext.fingerprint != g.l.ext.fingerprint {
            let why = "deposited again since the checks";
            return Err(refused(Refusal::new(NOT_AUTHORIZED, "authorization", why)));
        }
        if fresh.l.ext.authorized != g.l.ext.authorized {
            let why = "another go since the checks";
            return Err(refused(Refusal::new(NOT_AUTHORIZED, "authorization", why)));
        }
        // another take may have ended unknown since `take` read: the state read there is stale
        outcome_guard(&fresh.l.ext).map_err(refused)?;
        let settings = ctx
            .store
            .state("settings", "pilot")
            .await
            .map_err(map_store)?;
        let limit = d_exec_secs(settings.and_then(|s| s.text("d_exec_secs")).as_deref());
        let copy = std::path::Path::new(&g.l.ext.copy).join(&g.rel_dir);
        let cannot = |why: String| {
            let why = format!("cannot start: {why}");
            refused(Refusal::new(EXEC_UNAVAILABLE, "gesture", why))
        };
        // ST-208 N-a: a merge never runs in the copy its agent writes
        let merging = g.l.ext.scope == "merge";
        let cwd = if merging { Path::new("/") } else { &copy };
        let merge_go = fresh.l.ext.authorized.clone().filter(|_| merging);
        let (call, env);
        let run = if merging {
            let head = merge_go.as_ref().map_or("", |a| a.head.as_str());
            let made = self.forge.merge_call(&g.l.ext.repo, &g.l.ext.review, head);
            call = made.map_err(|e| {
                cannot(match e {
                    PortError::Failed(m) => m,
                    other => format!("{other:?}"),
                })
            })?;
            env = ACCOUNT_VARS.map(|v| (v, (v == "GH_TOKEN").then_some(call.token.as_str())));
            Run::Fixed {
                program: &call.program,
                args: &call.args,
                env: &env,
            }
        } else {
            Run::Shell(&g.command)
        };
        let launch = Launch { run, cwd, started };
        let running = lease.launch(&launch).map_err(|e| cannot(e.to_string()))?;
        let run = Executing {
            started,
            pgid: Some(running.pgid),
        };
        let w = fields(&g.id, vec![("executing", run.encode())]);
        let _ = ctx.store.apply(&w).await; // without a pgid only `interrupt` is unavailable
        Ok(Taking {
            running,
            gest: read(ctx, &g.id).await?,
            limit: Duration::from_secs(limit),
            merge_go,
        })
    }

    /// Waits for the run and writes its one outcome (RG-ST37-3.1 to 3.3); the alert, if any.
    pub(super) async fn finish<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        t: Taking,
    ) -> Result<Option<Alert>, ActionError> {
        let ended = t.running.wait(t.limit);
        let fresh = read(ctx, &t.gest.id).await?;
        let cause = ended_cause(&fresh.l.ext, ended.timed_out);
        let mut res = result_of(cause, ended.code);
        // what to say of the branch the merge landed in (ST-208 N-a)
        let mut landing = None;
        if let Some(go) = &t.merge_go {
            let ext = &t.gest.l.ext;
            let now = self.forge.read(&ext.repo, ForgeKind::Review, &ext.review);
            let now = now.await.ok();
            if res != Res::Success {
                res = merge_result(res, &go.head, now.as_ref());
            }
            let branch = &go.target_branch;
            let landed = now
                .filter(|p| p.state == ForgeState::Merged && p.head.as_ref() == Some(&go.head))
                .and_then(|p| p.base);
            landing = match landed {
                Some(b) if b == *branch => None,
                Some(b) => Some(format!("merged into {b}, the go was for {branch}")),
                None => (res == Res::Success).then(|| {
                    format!("merged, but its branch could not be checked; the go was for {branch}")
                }),
            };
        }
        let end = Ending {
            res,
            cause,
            code: ended.code,
            copy_changed: self.copy_changed(&fresh).await,
        };
        let mut alert = self.write_outcome(ctx, &fresh, &end).await?;
        if let Some(words) = landing {
            alert = Some(Alert(format!("{}: {words}", fresh.l.item.title)));
        }
        drop(ended.guard);
        Ok(alert)
    }

    async fn copy_changed(&self, g: &Gest) -> bool {
        !matches!(
            self.copy_state(&g.l.ext).await,
            Ok(CopyState::Conforming) | Err(_)
        )
    }

    /// One apply: outcome, `executing` cleared, authorization and status per `settle`.
    async fn write_outcome<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
        e: &Ending,
    ) -> Result<Option<Alert>, ActionError> {
        let critical = critical_of(ctx, g).await;
        let s = settle(e.res, critical);
        let at = ctx.clock.now() as i64;
        let mut own = vec![
            (
                "last_outcome",
                encode_outcome(e.res, at, e.copy_changed, e.cause, e.code),
            ),
            ("executing", String::new()),
        ];
        if s.consume {
            own.push(("authorized", String::new()));
        }
        let mut done = s.done && g.l.item.stored == StoredStatus::Active;
        if !g.pending.is_empty() {
            own.push(("pending_source_read", String::new()));
            done |= g.pending == "closed" && g.l.item.stored == StoredStatus::Active;
        }
        let ops: Vec<ItemOp> = done
            .then(|| ItemOp::SetStatus {
                id: g.id.clone(),
                to: StoredStatus::Done,
            })
            .into_iter()
            .collect();
        write(ctx, &fields(&g.id, own), &ops).await?;
        Ok(s.alert.then(|| {
            let how = e.cause.as_str();
            Alert(format!(
                "{}: run {} ({how})",
                g.l.item.title,
                e.res.as_str()
            ))
        }))
    }

    /// RG-ST37-3.4: the lease is free and held by the caller; close the run as lost.
    async fn close_lost<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
    ) -> Result<(), ActionError> {
        let end = Ending {
            res: Res::Unknown,
            cause: lost_cause(&g.l.ext),
            code: None,
            copy_changed: self.copy_changed(g).await,
        };
        self.write_outcome(ctx, g, &end).await.map(drop)
    }

    /// `agents.exec.recover`: every gesture with `executing` and a free lease (try, never wait).
    pub(super) async fn recover<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let store = store_path()?;
        let mut done = Vec::new();
        for (id, st) in ctx.store.records("gesture").await.map_err(map_store)? {
            if st.text("executing").is_none_or(|t| t.is_empty()) {
                continue;
            }
            let Ok(log) = log_of(&store, &id) else {
                continue;
            };
            let Ok(guard) = lease::take(&log) else {
                continue;
            };
            let g = read(ctx, &id).await?;
            if recovery(Probe::Free, &g.l.ext) == Recovery::Lost {
                self.close_lost(ctx, &g).await?;
                done.push(Value::Str(id));
            }
            drop(guard);
        }
        Ok(object([("recovered", Value::List(done))]))
    }

    /// RG-ST37-5.1, pilot only: records the interrupt, stops the group from the recorded id,
    /// then makes sure an outcome is written even if the envelope is dead.
    pub(super) async fn interrupt<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let g = read(ctx, &id).await?;
        let log = log_of(&store_path()?, &id)?;
        self.interrupt_at(ctx, &g, &log).await?;
        Ok(object([
            ("id", Value::Str(id)),
            ("result", Value::Str("interrupted".into())),
        ]))
    }

    async fn interrupt_at<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gest,
        log: &Path,
    ) -> Result<(), ActionError> {
        let no = |id, why| refused(Refusal::new(id, "gesture", why));
        if !g.l.ext.executing || probe(log) == Probe::Free {
            return Err(no(NOT_RUNNING, "nothing is running"));
        }
        let Some(pgid) = g.l.ext.pgid else {
            return Err(no(STARTING, "the command is starting, retry"));
        };
        let at = ctx.clock.now() as i64;
        let w = fields(&g.id, vec![("interrupt", Interrupt { at }.encode())]);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        stop_group(pgid, log);
        self.settle_after_stop(ctx, &g.id, log).await
    }

    /// After the stop: if the envelope is alive it writes the outcome; else write it here.
    async fn settle_after_stop<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        id: &str,
        log: &Path,
    ) -> Result<(), ActionError> {
        for _ in 0..(STOP_GRACE_SECS + 1) * 10 {
            let g = read(ctx, id).await?;
            if !g.l.ext.executing {
                return Ok(());
            }
            if let Ok(guard) = lease::take(log) {
                let fresh = read(ctx, id).await?;
                if recovery(Probe::Free, &fresh.l.ext) == Recovery::Lost {
                    self.close_lost(ctx, &fresh).await?;
                }
                drop(guard);
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    /// The ticket of a run of gesture `id`, with the caller's work item: that of the session
    /// `by` it proves (declaring another one is refused), else the one its `chantier` names.
    pub(super) async fn ticket<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        id: &str,
        by: Option<&session::Rec>,
        input: &Value,
    ) -> Result<Ticket, ActionError> {
        let g = pilot_load(&ctx.store, id).await?;
        let chantier = s(input, "chantier");
        let mut t = for_call(&ctx.principal, id, ctx.clock.now());
        let project = s(input, "project");
        let depositor = !t.session.is_empty() && t.session == g.ext.session;
        let reg = scope::Registry(ctx.projects);
        if let Some(rec) = by {
            t.item = scope::session_item_key(&reg, rec);
            let no = |field| {
                let why = "another work item than the one of this session";
                Err(refused(Refusal::new(IDENTITY_CONTRADICTED, field, why)))
            };
            if !chantier.is_empty() && chantier != rec.chantier {
                return no("chantier");
            }
            if !project.is_empty() && key::scoped(&project, &rec.chantier) != t.item {
                return no("project");
            }
        } else if !t.pilot && !depositor && !chantier.is_empty() {
            t.item = match scope::read(ctx, chantier::CAT, &chantier, &project).await? {
                Some((key, _)) if key != chantier => key,
                // a legacy record: the key its project gives it
                Some((_, st)) => {
                    chantier::key_of(&reg, &st.text("repo").unwrap_or_default(), &chantier)
                }
                None if project.is_empty() => String::new(),
                None => key::scoped(&project, &chantier),
            };
        }
        Ok(t)
    }

    /// The `run` action: checks the id, spawns the envelope, reads its first line.
    pub(super) async fn run_action<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "gesture");
        if !id_is_file_name(&id) {
            return Err(unknown());
        }
        let by = session::caller(&ctx.store, ctx.principal.session()).await?;
        let ticket = match self.ticket(ctx, &id, by.as_ref(), input).await {
            Ok(t) => t,
            Err(e) => {
                let g = read(ctx, &id).await?;
                if !g.l.ext.executing {
                    self.clear_dead_go(ctx, &g).await?;
                }
                return Err(e);
            }
        };
        let tid = issue(&ctx.store, &ticket).await?;
        spawn_envelope(&id, &tid, &store_path()?)
    }
}

/// Whether the gesture is critical; an unreadable setting or a failed read counts as critical.
async fn critical_of<S: Store>(ctx: &Context<'_, S>, g: &Gest) -> bool {
    critical_targets(&ctx.store)
        .await
        .map_or(true, |c| c.is(&g.target, &g.command))
}

/// The first line the envelope prints: `taken`, or `refused\t<id>\t<message>`.
fn spawn_envelope(id: &str, ticket_id: &str, store: &Path) -> Result<Output, ActionError> {
    let gone = |m: String| ActionError::tool_error("exec_unavailable", m);
    let mut c = Command::new(std::env::current_exe().map_err(|e| gone(e.to_string()))?);
    c.args([ENVELOPE, id, "--store"]).arg(store);
    c.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    let mut child = c.spawn().map_err(|e| gone(e.to_string()))?;
    if let Some(mut pipe) = child.stdin.take() {
        let _ = writeln!(pipe, "{ticket_id}");
    }
    let out = child.stdout.take().expect("piped");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(out).read_line(&mut line);
        let _ = tx.send(line);
        let _ = child.wait();
    });
    let result = |r: &str, next: Option<&str>| {
        let mut o = vec![
            ("id", Value::Str(id.into())),
            ("result", Value::Str(r.into())),
        ];
        o.extend(next.map(|n| ("next", Value::Str(n.into()))));
        Ok(object(o))
    };
    match rx.recv_timeout(FIRST_LINE) {
        Err(_) => result("taking", Some("read the outcome with agents reply")),
        Ok(line) => answer(line.trim_end(), id)
            .unwrap_or_else(|| Err(gone("the executor stopped before answering".into()))),
    }
}

/// The envelope's first line: `taken`, or `refused|error <TAB> id <TAB> message [<TAB> data]`.
fn answer(line: &str, id: &str) -> Option<Result<Output, ActionError>> {
    let parts: Vec<&str> = line.split('\t').collect();
    let with_data = |e: ActionError| match parts.get(3).and_then(|d| decode(d)) {
        Some(d) => e.with_data(d),
        None => e,
    };
    match parts[..] {
        ["taken"] => Some(Ok(object([
            ("id", Value::Str(id.into())),
            ("result", Value::Str("taken".into())),
            (
                "next",
                Value::Str("read the outcome with agents reply".into()),
            ),
        ]))),
        ["refused", eid, msg, ..] => Some(Err(with_data(ActionError::refusal(eid, msg)))),
        ["error", eid, msg, ..] => Some(Err(with_data(ActionError::tool_error(eid, msg)))),
        _ => None,
    }
}

/// `anvil exec-envelope <gesture> --store <path>` (ticket id on stdin): the take,
/// the run and its outcome. Prints one line, then works on; exit 0 unless it refused.
pub fn envelope(args: &[&str]) -> u8 {
    let mut it = args.iter().copied();
    let id = it.next().unwrap_or_default().to_string();
    let mut store = None;
    while let Some(a) = it.next() {
        if a == "--store" {
            store = it.next().map(PathBuf::from);
        }
    }
    let line = |s: String| {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{s}").and_then(|()| out.flush());
    };
    let Some(store) = store else {
        line("error\texec_unavailable\tno store".into());
        return 1;
    };
    match envelope_run(&id, &store, &line) {
        Ok(()) => 0,
        Err(e) => {
            let kind = if e.category() == anvil_core::Category::Refusal {
                "refused"
            } else {
                "error"
            };
            let data = e.data().map(encode).unwrap_or_default();
            let msg = e.message().replace(['\n', '\t'], " ");
            line(format!("{kind}\t{}\t{msg}\t{data}", e.id()));
            1
        }
    }
}

fn envelope_run(id: &str, store: &Path, line: &dyn Fn(String)) -> Result<(), ActionError> {
    let sqlite = crate::store::open(store)?;
    let clock = crate::clock::SystemClock;
    let author = Author::System;
    let projects = crate::call::projects_of("agents", &sqlite)?;
    let ctx = Context {
        projects: &projects,
        author,
        clock: &clock,
        store: ModuleStore::new(&sqlite, "agents", author, &clock),
        ai: None,
        principal: anvil_core::Principal::Agent { session: None },
    };
    let agents = Agents::new(
        anvil_sources::git::Git,
        crate::modules::envforge::EnvForge::new(5_000),
    );
    let mut tid = String::new();
    let _ = std::io::stdin().lock().read_line(&mut tid);
    let t = crate::store::block_on(exec_ticket::redeem(&ctx.store, tid.trim(), id, clock.now()))??;
    // ST-223 RG-20: a run goes through the merge verdict, which `call::execute` never sees here
    let lifted = std::cell::RefCell::new(Vec::new());
    let stopped = std::cell::RefCell::new(None);
    let verdict = || {
        crate::modules::merge_verdict::gesture(id, &sqlite, &clock)
            .map(|used| *lifted.borrow_mut() = used)
            .inspect_err(|e| *stopped.borrow_mut() = Some(e.clone()))
    };
    let taken = crate::store::block_on(agents.take_with(&ctx, id, &t, store, &verdict))?;
    if let Some(e) = stopped.take() {
        let _ = crate::store::block_on(record_refusal(&ctx, id, &e));
    }
    let taking = taken?;
    // kept before the requester is told, and again once `finish` has written the outcome of the run
    let lifted = lifted.take();
    let keep = || crate::store::block_on(record_overrides(&ctx, id, &lifted));
    if !lifted.is_empty() {
        keep()??;
    }
    line("taken".into());
    let alert = crate::store::block_on(agents.finish(&ctx, taking))??;
    if !lifted.is_empty() {
        keep()??;
    }
    if let Some(Alert(m)) = alert {
        let _ = crate::signals::deposit(&sqlite, clock.now(), "agents", &m);
    }
    Ok(())
}

/// `outcome` with the `extra` keys added; unchanged when it does not decode.
fn outcome_with(outcome: &str, extra: Vec<(&str, Value)>) -> String {
    let Some(Value::Object(mut m)) = decode(outcome) else {
        return outcome.into();
    };
    m.extend(extra.into_iter().map(|(k, v)| (k.to_string(), v)));
    encode(&Value::Object(m))
}

/// A run the merge verdict stopped: its outcome says why, since the requester stops waiting (ST-223 RG-20).
async fn record_refusal<S: Store>(
    ctx: &Context<'_, S>,
    id: &str,
    e: &ActionError,
) -> Result<(), ActionError> {
    let at = ctx.clock.now() as i64;
    let failed = encode_outcome(Res::Failure, at, false, Cause::Exited, None);
    let mut extra = vec![
        ("refused", Value::Str(e.id().into())),
        ("message", Value::Str(e.message().into())),
    ];
    extra.extend(e.data().map(|d| ("data", d.clone())));
    let outcome = outcome_with(&failed, extra);
    write(ctx, &fields(id, vec![("last_outcome", outcome)]), &[]).await
}

/// The overrides a run merged under, kept in its outcome (ST-223 RG-21).
async fn record_overrides<S: Store>(
    ctx: &Context<'_, S>,
    id: &str,
    used: &[anvil_diff::merge::Override],
) -> Result<(), ActionError> {
    let st = ctx.store.state("gesture", id).await.map_err(map_store)?;
    let now = st.and_then(|s| s.text("last_outcome")).unwrap_or_default();
    let one = |o: &anvil_diff::merge::Override| {
        let codes = o.codes.iter().map(|c| Value::Str(c.clone())).collect();
        object([
            ("reason", Value::Str(o.reason.clone())),
            ("codes", Value::List(codes)),
        ])
    };
    let kept = Value::List(used.iter().map(one).collect());
    let outcome = outcome_with(&now, vec![("override", kept)]);
    write(ctx, &fields(id, vec![("last_outcome", outcome)]), &[]).await
}

/// A pause for tests between the check and the `executing` write (PROP-ST37-9).
#[cfg(any(test, feature = "test-actions"))]
mod test_hook {
    pub fn between_check_and_write() {
        if let Ok(p) = std::env::var("ANVIL_TEST_PAUSE_FILE") {
            while std::path::Path::new(&p).exists() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use anvil_core::{LocalBoxFuture, Module, SimClock, SimForge, SimRepo};

    use std::time::Instant;

    use super::*;
    use crate::store::block_on;

    /// A real store in a temporary directory, the pilot's context (`UiUser`), a simulated repo.
    struct Fx {
        dir: PathBuf,
        store: anvil_sqlite::SqliteStore,
        clock: anvil_core::SimClock,
    }

    fn fx(tag: &str) -> Fx {
        let dir = std::env::temp_dir().join(format!("anvil-exec-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Fx {
            store: crate::store::open(&dir.join("s.db")).expect("store"),
            dir,
            clock: SimClock::new(1_000),
        }
    }

    /// The lease is free within 5 s: a parallel test's fork can hold the lock fd for an instant (#149).
    fn assert_free(log: &Path, what: &str) {
        let t0 = Instant::now();
        while probe(log) != Probe::Free {
            assert!(t0.elapsed() < Duration::from_secs(5), "{what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    struct Kill(&'static str);
    impl Drop for Kill {
        fn drop(&mut self) {
            let _ = Command::new("pkill").args(["-KILL", "-f", self.0]).output();
        }
    }

    impl Fx {
        fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
            let author = Author::UiUser;
            Context {
                projects: &[],
                author,
                clock: &self.clock,
                store: ModuleStore::new(&self.store, "agents", author, &self.clock),
                ai: None,
                principal: anvil_core::Principal::Pilot,
            }
        }

        fn agents(&self) -> Agents<SimRepo> {
            let repo = SimRepo::default();
            repo.add("/w", "main", "h1");
            repo.set_clean("/w", true);
            Agents::new(repo, SimForge::default()).with_data(self.dir.clone())
        }

        fn deposit(&self, target: &str) -> String {
            let s = |v: &str| Value::Str(v.into());
            let none = Value::List(vec![]);
            let args = object([
                ("title", s("Deploy it")),
                ("tool", s("t")),
                ("repo", s("r")),
                ("copy", s("/w")),
                ("command", s("sleep 1")),
                (
                    "scope",
                    s(if target == "prod" {
                        "production"
                    } else {
                        "draft"
                    }),
                ),
                ("target", s(target)),
                ("unblocks", none.clone()),
                ("object", Value::List(vec![s("other:x")])),
            ]);
            let ctx = self.ctx();
            let agents = self.agents();
            let run: LocalBoxFuture<'_, _> = agents.execute("agents.gesture.authorize", args, &ctx);
            let out = block_on(run).expect("ready").expect("deposited");
            input_text(&out, "id").expect("id").to_string()
        }

        fn put(&self, category: &str, id: &str, k: &str, v: &str) {
            let w = record(category, id, vec![(k, v.into())]);
            block_on(self.ctx().store.apply(&w)).unwrap().unwrap();
        }

        fn field(&self, id: &str, k: &str) -> String {
            let st = block_on(self.ctx().store.state("gesture", id))
                .unwrap()
                .unwrap();
            st.and_then(|s| s.text(k)).unwrap_or_default()
        }

        /// A real command in its own group, holding the lease, recorded as running.
        fn running(&self, id: &str, cmd: &str, pgid_known: bool) -> (PathBuf, Running) {
            let log = log_path(&self.dir, id).expect("log path");
            let lease = lease::take(&log).expect("take");
            let l = Launch {
                run: Run::Shell(cmd),
                cwd: &self.dir,
                started: 500,
            };
            let run = lease.launch(&l).expect("launch");
            let pgid = pgid_known.then_some(run.pgid);
            let at = Executing { started: 500, pgid }.encode();
            self.put("gesture", id, "executing", &at);
            (log, run)
        }

        fn interrupt(&self, id: &str, log: &Path) -> Result<(), ActionError> {
            let ctx = self.ctx();
            let run = async {
                let g = read(&ctx, id).await?;
                self.agents().interrupt_at(&ctx, &g, log).await
            };
            block_on(run).expect("ready")
        }
    }

    #[test]
    fn the_catalogue_offers_run_and_recover_but_interrupt_only_to_the_pilot() {
        let all = Module::<anvil_sqlite::SqliteStore>::actions(&Agents::new(
            SimRepo::default(),
            SimForge::default(),
        ));
        let flags = |n: &str| {
            let a = all.iter().find(|a| a.name == n).expect(n);
            (a.pilot_only, a.mutating)
        };
        assert_eq!(flags(RUN), (false, true));
        assert_eq!(flags(RECOVER), (false, true));
        assert_eq!(flags(INTERRUPT), (true, true));
    }

    #[test]
    fn interrupt_stops_the_group_and_closes_the_run_as_unknown() {
        // rows 27, 31 (the envelope is not there): critical, so the go is consumed
        let _k = Kill("sleep 3003");
        let f = fx("interrupt");
        f.put("settings", "pilot", "critical_targets", r#"["prod"]"#);
        let id = f.deposit("prod");
        f.put("gesture", &id, "authorized", &auth(&f, &id));
        let (log, _run) = f.running(&id, "sleep 3003 & sleep 3003", true);
        assert_eq!(probe(&log), Probe::Held);
        f.interrupt(&id, &log).expect("interrupted");
        assert_free(&log, "the whole group is gone");
        let o = f.field(&id, "last_outcome");
        assert!(
            o.contains(r#""result":"unknown""#) && o.contains(r#""cause":"interrupted""#),
            "{o}"
        );
        assert_eq!(f.field(&id, "executing"), "");
        assert_eq!(f.field(&id, "authorized"), "", "critical: consumed");
        assert_eq!(f.field(&id, "interrupt"), r#"{"at":1000}"#);
    }

    fn auth(f: &Fx, id: &str) -> String {
        let fp = f.field(id, "fingerprint");
        anvil_agents::pilot::Authorized {
            fingerprint: fp,
            at: 1,
            target_branch: String::new(),
            head: String::new(),
        }
        .encode()
    }

    #[test]
    fn a_non_critical_interrupt_keeps_the_go() {
        let _k = Kill("sleep 3004");
        let f = fx("calm");
        let id = f.deposit("app");
        f.put("gesture", &id, "authorized", &auth(&f, &id));
        let (log, _run) = f.running(&id, "sleep 3004", true);
        f.interrupt(&id, &log).expect("interrupted");
        assert!(
            f.field(&id, "last_outcome")
                .contains(r#""cause":"interrupted""#)
        );
        assert_ne!(f.field(&id, "authorized"), "");
    }

    #[test]
    fn a_real_revoke_and_grant_lift_the_lock_on_the_same_clock() {
        // ST-72: presence blocks the page route in a binary test, so the pilot's actions run
        // in-process; the go's `at` and the outcome's `at` come from the same clock
        let _k = Kill("sleep 3007");
        let f = fx("regrant");
        let id = f.deposit("app");
        let fp = f.field(&id, "fingerprint");
        let s = |v: &str| Value::Str(v.into());
        let pilot = |name: &str, input: Value| {
            let ctx = f.ctx();
            let agents = f.agents();
            let run: LocalBoxFuture<'_, _> = agents.execute(name, input, &ctx);
            block_on(run).expect("ready").expect(name);
        };
        let locked = || {
            let ctx = f.ctx();
            let g = block_on(read(&ctx, &id)).expect("ready").expect("read");
            outcome_unknown_since_go(&g.l.ext)
        };
        let grant = || {
            pilot(
                "agents.gesture.grant",
                object([("id", s(&id)), ("fingerprint", s(&fp))]),
            )
        };
        f.clock.set(2_000);
        grant();
        let (log, _run) = f.running(&id, "sleep 3007", true);
        f.interrupt(&id, &log).expect("interrupted");
        assert!(f.field(&id, "last_outcome").contains(r#""at":2000"#));
        assert!(locked(), "unknown outcome at the go's own time");
        f.clock.set(3_000);
        pilot("agents.gesture.revoke", object([("id", s(&id))]));
        assert_eq!(f.field(&id, "authorized"), "");
        grant();
        assert!(f.field(&id, "authorized").contains(r#""at":3000"#));
        assert!(!locked(), "a go given after the outcome unlocks");
    }

    #[test]
    fn a_command_ignoring_sigterm_is_killed_by_the_interrupt() {
        // row 30
        let _k = Kill("sleep 3005");
        let f = fx("stubborn");
        let id = f.deposit("app");
        let (log, _run) = f.running(&id, "trap '' TERM; while :; do sleep 3005; done", true);
        let t0 = Instant::now();
        f.interrupt(&id, &log).expect("interrupted");
        assert!(t0.elapsed() >= Duration::from_secs(STOP_GRACE_SECS));
        assert_free(&log, "the stubborn group is gone");
    }

    #[test]
    fn nothing_running_or_not_yet_started_is_refused_with_its_reason() {
        // row 28
        let _k = Kill("sleep 3006");
        let f = fx("refuse");
        let id = f.deposit("app");
        let log = log_path(&f.dir, &id).unwrap();
        let id_of = |e: ActionError| e.id().to_string();
        assert_eq!(id_of(f.interrupt(&id, &log).unwrap_err()), NOT_RUNNING);
        // `executing` set but no process holds the lease
        f.put(
            "gesture",
            &id,
            "executing",
            r#"{"pgid":99999,"started":500}"#,
        );
        assert_eq!(id_of(f.interrupt(&id, &log).unwrap_err()), NOT_RUNNING);
        // running, but the group id is not written yet
        let (log, _run) = f.running(&id, "sleep 3006", false);
        assert_eq!(id_of(f.interrupt(&id, &log).unwrap_err()), STARTING);
        assert_eq!(
            f.field(&id, "interrupt"),
            "",
            "nothing recorded on a refusal"
        );
        assert_eq!(probe(&log), Probe::Held, "nothing was signalled");
    }

    #[test]
    fn an_unknown_gesture_is_refused() {
        let f = fx("unknown");
        let r = f.interrupt("g-0123456789abcdef", &f.dir.join("x.log"));
        assert_eq!(r.unwrap_err().id(), "gesture_unknown");
    }
}
