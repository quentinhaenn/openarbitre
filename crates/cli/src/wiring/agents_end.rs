//! The end of a work item and its cleanup (ST-39 RG-ST39-2.3, 2.4, 3.x, 4.x). The verdicts and
//! the return planning live in `anvil_agents::resource`; this file reads the facts (git, forge,
//! Docker, sessions, gestures), sequences the return and writes. Specs: `.ctdd/stories/ST-39/`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anvil_agents::adapters::docker::DockerError;
use anvil_agents::change::{patch_differs, validated_change};
use anvil_agents::chantier::{Actor, Applied, Call, End, PilotEvent, Step};
use anvil_agents::refusal::{
    CHANTIER_NOT_ENDED, NOT_PILOT_ACTION, PATCH_UNREADABLE, PHASE_CHANGED, PHASE_NOT_VALIDATED,
    PHASE_TRANSITION_REFUSED, PR_PATCH_CHANGED, REV_STALE, Refusal,
};
use anvil_agents::resource::{
    CopyFacts, Go, Head, Kind, Merge, Reason, Resource, Unavailable, Verdict, copy_verdict,
    release_pass, same_path, scoped_chantier_of_path, session_verdict, space,
};
use anvil_core::{Author, Clock, ForgeKind, ForgeObject, ForgeState, PortError, ProjectRef, Repo};
use anvil_diff::checkout;
use anvil_sqlite::SqliteStore;

use super::chantier::{
    CAT, Stored, as_locator, change_root, close_item, load, pilot_apply, pr_in, read_stored,
    rev_input, rev_of, stale_error, write_stored,
};
use super::session::{Rec, lock, recs};
use super::*;
use crate::modules::envforge::RepoForge;

pub const RESOURCES: &str = "agents.chantier.resources";
pub const END: &str = "agents.chantier.end";
pub const SETTLE: &str = "agents.chantier.settle";
pub const ABANDON: &str = "agents.chantier.abandon";
pub const NAMES: [&str; 4] = [RESOURCES, END, SETTLE, ABANDON];

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

fn ended_out() -> Vec<Property> {
    vec![
        word("chantier", "Work item.", true),
        word("end", "ended, outside_cycle or abandoned.", true),
        prop("released", "Resources returned by this call.", true, int()),
        prop(
            "kept",
            "Resources kept: `kind id: reason`.",
            true,
            list(string(None)),
        ),
        prop(
            "unavailable",
            "Kinds whose inventory could not be read.",
            true,
            list(string(None)),
        ),
        prop("freed", "Bytes returned by this call.", true, int()),
        word("question", "The end question item, if one is open.", true),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let name = || named("chantier", "Work item name, [a-z0-9-]+.");
    let row = vec![
        word("kind", "copy, session or compose.", true),
        word("id", "Resource id (a copy: its path).", true),
        word("size", "Bytes, or `unknown`.", true),
        word(
            "verdict",
            "`recoverable` or `kept: <reason>`, if the work item ended now.",
            true,
        ),
    ];
    let outside = vec![
        word("kind", "Kind.", true),
        word("id", "Resource id.", true),
    ];
    vec![
        action(
            RESOURCES,
            "Lists what a work item created, with space and the verdict it would get now.",
            vec![name(), super::scope::project_input()],
            vec![
                prop(
                    "resources",
                    "Resources of the work item.",
                    true,
                    list(Schema::Object(row)),
                ),
                prop(
                    "unavailable",
                    "Kinds whose inventory could not be read.",
                    true,
                    list(string(None)),
                ),
                prop("space", "Bytes of the known sizes.", true, int()),
                prop(
                    "outside",
                    "Resources of no work item, never returned.",
                    true,
                    list(Schema::Object(outside)),
                ),
            ],
        ),
        pilot(action(
            END,
            "Returns what a finished work item created, and asks about the rest (idempotent).",
            vec![name(), super::scope::project_input(), rev_input()],
            ended_out(),
        )),
        pilot(action(
            SETTLE,
            "Answers the end question: release the covered resources or keep everything.",
            vec![
                name(),
                prop(
                    "answer",
                    "release or keep.",
                    true,
                    Schema::Enum(["release", "keep"].map(String::from).into()),
                ),
                super::scope::project_input(),
            ],
            ended_out(),
        )),
        pilot(action(
            ABANDON,
            "Declares a work item abandoned and starts its cleanup.",
            vec![name(), super::scope::project_input(), rev_input()],
            ended_out(),
        )),
    ]
}

fn to_error(r: Refusal) -> ActionError {
    r.to_action_error()
}

/// Bytes of the files under `dir`, symbolic links not followed.
// ponytail: walked on demand, not cached; seconds for a copy with a `target/` directory.
fn dir_size(dir: &Path) -> Option<u64> {
    let mut total = 0;
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for entry in std::fs::read_dir(&d).ok()?.flatten() {
            let meta = entry.path().symlink_metadata().ok()?;
            if meta.is_dir() {
                todo.push(entry.path());
            } else {
                total += meta.len();
            }
        }
    }
    Some(total)
}

/// What the kinds read through: one work item, one set of ports.
struct Env<'e, 'c, S, R> {
    agents: &'e Agents<R>,
    ctx: &'e Context<'c, S>,
    data: PathBuf,
    name: String,
    /// The record's key (`p-<hex>/<name>`, or bare when legacy).
    key: String,
    repo: String,
    review: String,
    /// Why a pass on an ended work item may free no container and no session (RG-240-3).
    unproven: Option<Reason>,
}

impl<S: Store, R: Repo> Env<'_, '_, S, R> {
    async fn sessions(&self) -> Result<Vec<Rec>, Unavailable> {
        recs(&self.ctx.store).await.map_err(|_| Unavailable)
    }

    /// `s` worked for this work item, in its project.
    fn owns(&self, s: &Rec) -> bool {
        scope::works_for(
            &scope::Registry(self.ctx.projects),
            s,
            &self.key,
            &self.repo,
        )
    }

    /// Paths of the copies of the work item: the worktrees listed under its directory (the
    /// marker, RG-ST39-3.1).
    async fn copies(&self) -> Result<BTreeSet<String>, Unavailable> {
        if self.repo.is_empty() {
            return Err(Unavailable);
        }
        let listed = self.agents.repo.worktree_list(&self.repo).await;
        let listed = listed.map_err(|_| Unavailable)?;
        let data = self.data.to_string_lossy();
        let want = anvil_agents::key::unscope(&self.key).0.map(str::to_string);
        let marked = |p: &String| {
            scoped_chantier_of_path(&data, p) == Some((want.clone(), self.name.clone()))
        };
        Ok(listed.into_iter().filter(marked).collect())
    }

    /// `(go, a live session is attached)` for the copy at `path`, read now.
    async fn use_of(&self, path: &str) -> Result<(Go, bool), Unavailable> {
        let (items, _) = self.ctx.store.items().await.map_err(|_| Unavailable)?;
        let gestures = self
            .ctx
            .store
            .records("gesture")
            .await
            .map_err(|_| Unavailable)?;
        let mut go = Go::None;
        for (gid, st) in gestures {
            let active = items
                .iter()
                .any(|i| i.id == gid && i.stored == StoredStatus::Active);
            let has = |k: &str| st.text(k).is_some_and(|v| !v.is_empty());
            if !(active && st.text("copy").is_some_and(|c| same_path(&c, path))) {
                continue;
            }
            if has("executing") {
                go = Go::Executing;
            } else if has("authorized") && go == Go::None {
                go = Go::Authorized;
            }
        }
        let live = self.sessions().await?.iter().any(|s| {
            same_path(&s.copy, path) && session_verdict(s.lifecycle()) != Verdict::Recoverable
        });
        Ok((go, live))
    }

    /// The state of the main review and where the copy's head stands against its head.
    async fn review_of(&self, path: &str) -> (Merge, Head) {
        if self.review.is_empty() {
            return (Merge::NoReview, Head::Other);
        }
        let Ok(o) = self
            .agents
            .forge
            .read(&self.repo, ForgeKind::Review, &self.review)
            .await
        else {
            return (Merge::Unreadable, Head::Other);
        };
        if o.state != ForgeState::Merged {
            return (Merge::NotMerged, Head::Other);
        }
        let (head, theirs) = (self.agents.repo.head(path).await, o.head);
        let head = match (head, theirs) {
            (Ok(h), Some(t)) if h == t => Head::Equal,
            (Ok(h), Some(t)) => match self.agents.repo.is_ancestor(path, &h, &t).await {
                Ok(true) => Head::Ancestor,
                Ok(false) => Head::Other,
                Err(_) => Head::Unreadable,
            },
            _ => Head::Unreadable,
        };
        (Merge::Merged, head)
    }
}

struct Copies<'a, 'e, 'c, S, R>(&'a Env<'e, 'c, S, R>);
struct Sessions<'a, 'e, 'c, S, R>(&'a Env<'e, 'c, S, R>);
struct Compose<'a, 'e, 'c, S, R>(&'a Env<'e, 'c, S, R>);

fn resource(kind: &'static str, id: String, c: &str, size: Option<u64>) -> Resource {
    Resource {
        kind,
        id,
        chantiers: vec![c.to_string()],
        size,
    }
}

impl<S: Store, R: Repo> Kind for Copies<'_, '_, '_, S, R> {
    fn name(&self) -> &'static str {
        "copy"
    }

    fn inventory<'a>(
        &'a self,
        c: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
        Box::pin(async move {
            let copies = self.0.copies().await?;
            Ok(copies
                .into_iter()
                .map(|p| {
                    let size = dir_size(Path::new(&p));
                    resource("copy", p, c, size)
                })
                .collect())
        })
    }

    fn verdict<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
        Box::pin(async move {
            let env = self.0;
            let clean = env.agents.repo.tracked_clean(&r.id).await.ok();
            let Ok((go, session_live)) = env.use_of(&r.id).await else {
                return Verdict::Kept(Reason::Unreadable);
            };
            let (merge, head) = env.review_of(&r.id).await;
            copy_verdict(&CopyFacts {
                clean,
                merge,
                head,
                go,
                session_live,
            })
        })
    }

    /// No force: git refuses a copy with changes (or untracked files), which keeps it.
    fn release<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
        Box::pin(async move {
            match self
                .0
                .agents
                .repo
                .worktree_remove(&self.0.repo, &r.id)
                .await
            {
                Ok(()) | Err(PortError::NotFound) => Ok(()),
                Err(PortError::Unreachable) => Err(Reason::Unreadable),
                Err(PortError::Failed(_)) => Err(Reason::Changes),
            }
        })
    }
}

impl<S: Store, R: Repo> Kind for Sessions<'_, '_, '_, S, R> {
    fn name(&self) -> &'static str {
        "session"
    }

    fn inventory<'a>(
        &'a self,
        c: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
        Box::pin(async move {
            let all = self.0.sessions().await?;
            let mine = all.into_iter().filter(|s| self.0.owns(s) && !s.released);
            Ok(mine
                .map(|s| resource("session", s.id, c, Some(0)))
                .collect())
        })
    }

    fn verdict<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
        Box::pin(async move {
            let Ok(all) = self.0.sessions().await else {
                return Verdict::Kept(Reason::Unreadable);
            };
            let rec = all.iter().find(|s| s.id == r.id);
            let own = rec.map_or(Verdict::Recoverable, |s| session_verdict(s.lifecycle()));
            // the session's own reason comes first (RG-240-3)
            match (own, self.0.unproven) {
                (Verdict::Recoverable, Some(why)) => Verdict::Kept(why),
                (own, _) => own,
            }
        })
    }

    /// The private files go and the record is marked; the conversation is the tool's (A-1).
    fn release<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
        Box::pin(async move {
            let store = &self.0.ctx.store;
            release_session(&self.0.data, store, &r.id)
                .await
                .map_err(|()| Reason::Unreadable)
        })
    }
}

impl<S: Store, R: Repo> Compose<'_, '_, '_, S, R> {
    /// Projects named after a copy of the work item, then the others (RG-ST39-3.1).
    async fn split(&self, c: &str) -> Result<(Vec<Resource>, Vec<String>), Unavailable> {
        let projects = self.0.agents.docker.projects().map_err(|_| Unavailable)?;
        let mut ids: BTreeSet<String> = BTreeSet::new();
        for p in self.0.copies().await.unwrap_or_default() {
            ids.extend(
                Path::new(&p)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned()),
            );
        }
        for s in self.0.sessions().await? {
            if self.0.owns(&s) {
                ids.insert(s.id);
            }
        }
        let (mine, other): (Vec<String>, Vec<String>) =
            projects.into_iter().partition(|p| ids.contains(p));
        Ok((
            mine.into_iter()
                .map(|p| resource("compose", p, c, None))
                .collect(),
            other,
        ))
    }
}

/// A session's private files go and its record is marked `released` (shared with ST-50 `retire`).
pub(super) async fn release_session<S: Store>(
    data: &Path,
    view: &ModuleStore<'_, S>,
    id: &str,
) -> Result<(), ()> {
    let dir = data.join("sessions").join(id);
    match std::fs::remove_dir_all(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(()),
    }
    if let Some(l) = anvil_agents::lease::session_lease_path(data, id) {
        let _ = std::fs::remove_file(l);
    }
    let w = record("session", id, vec![("released", "1".into())]);
    view.apply(&w).await.map_err(|_| ())?;
    Ok(())
}

impl<S: Store, R: Repo> Kind for Compose<'_, '_, '_, S, R> {
    fn name(&self) -> &'static str {
        "compose"
    }

    fn inventory<'a>(
        &'a self,
        c: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>> {
        Box::pin(async move { Ok(self.split(c).await?.0) })
    }

    fn verdict<'a>(&'a self, _: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
        Box::pin(async move { self.0.unproven.map_or(Verdict::Recoverable, Verdict::Kept) })
    }

    /// `docker compose -p <name> down`: never volumes, never images.
    fn release<'a>(&'a self, r: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
        Box::pin(async move {
            match self.0.agents.docker.down(&r.id) {
                Ok(()) => Ok(()),
                Err(DockerError::Unavailable | DockerError::Failed(_)) => Err(Reason::Unreadable),
            }
        })
    }
}

/// What a pass over every kind returned and kept.
#[derive(Default)]
struct Outcome {
    released: Vec<Resource>,
    kept: Vec<(Resource, Reason)>,
    unavailable: Vec<&'static str>,
}

impl Outcome {
    fn freed(&self) -> u64 {
        space(&self.released)
    }

    fn kept_lines(&self) -> Vec<String> {
        let line = |(r, why): &(Resource, Reason)| format!("{} {}: {}", r.kind, r.id, why.as_str());
        self.kept.iter().map(line).collect()
    }
}

fn names(v: &[String]) -> Value {
    Value::List(v.iter().map(|s| Value::Str(s.clone())).collect())
}

impl<R: Repo> Agents<R> {
    pub(super) async fn end_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (c, p) = (s(input, "chantier"), s(input, "project"));
        match name {
            RESOURCES => self.resources(&c, &p, ctx).await,
            END => self.end_run(&c, &p, rev_of(ctx, input), ctx, false).await,
            ABANDON => self.end_run(&c, &p, rev_of(ctx, input), ctx, true).await,
            _ => self.settle(&c, &p, &s(input, "answer"), ctx).await,
        }
    }

    async fn env<'e, 'c, S: Store>(
        &'e self,
        ctx: &'e Context<'c, S>,
        name: &str,
        st: &Stored,
        unproven: Option<Reason>,
    ) -> Result<Env<'e, 'c, S, R>, ActionError> {
        Ok(Env {
            agents: self,
            ctx,
            data: self.data()?,
            name: name.into(),
            key: st.key.clone(),
            repo: st.repo.clone(),
            review: st.rec.review.clone(),
            unproven,
        })
    }

    /// RG-240-2, 3: the merge of an ended work item, read again; `None` when merged or not ended.
    async fn end_unproven(&self, st: &Stored) -> Option<Reason> {
        if !matches!(st.rec.end, End::Ended | End::OutsideCycle) {
            return None;
        }
        if st.rec.review.is_empty() {
            return Some(Reason::NotProven);
        }
        let read = self.forge.read(&st.repo, ForgeKind::Review, &st.rec.review);
        match read.await {
            Ok(o) if o.state == ForgeState::Merged => None,
            Ok(_) | Err(PortError::NotFound) => Some(Reason::NotProven),
            Err(_) => Some(Reason::Unreadable),
        }
    }

    /// `end_unproven` read before the launch lock is taken, with the rev it was read at.
    async fn early_unproven<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        project: &str,
    ) -> Result<Option<(u64, Option<Reason>)>, ActionError> {
        let Some(st) = read_stored(ctx, name, project).await? else {
            return Ok(None);
        };
        Ok(Some((st.rec.rev(), self.end_unproven(&st).await)))
    }

    /// The names of the work items of the same project that ended (the one being closed included).
    async fn ended_set<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        key: &str,
    ) -> Result<BTreeSet<String>, ActionError> {
        let (prefix, name) = anvil_agents::key::unscope(key);
        let mut out = BTreeSet::from([name.to_string()]);
        for (id, _) in ctx.store.records(CAT).await.map_err(map_store)? {
            let (p, n) = anvil_agents::key::unscope(&id);
            if p == prefix
                && load(&ctx.store, &id)
                    .await?
                    .is_some_and(|s| s.rec.end != End::None)
            {
                out.insert(n.to_string());
            }
        }
        Ok(out)
    }

    /// RG-ST39-4.5, under the launch lock (RG-ST39-1.11): settle the end, then return what can be
    /// and ask about the rest. The pilot only, with `rev` (RG-208-25, 26); `abandon` is
    /// `abandon == true`; `end` reads the forge. The reconciler's end is `close_merged`.
    async fn end_run<S: Store>(
        &self,
        name: &str,
        project: &str,
        rev: Result<u64, ActionError>,
        ctx: &Context<'_, S>,
        abandon: bool,
    ) -> Result<Output, ActionError> {
        let data = self.data()?;
        // the forge and git are read before the lock; the `rev` they were read at is checked under it
        let seen = match read_stored(ctx, name, project).await? {
            Some(st) if !abandon && ctx.principal.session().is_none() => {
                (st.rec.end == End::None).then_some(st)
            }
            _ => None,
        };
        let seen = match seen {
            Some(st) => Some((st.rec.rev(), self.ended_state(&ctx.store, &st).await)),
            None => None,
        };
        let mut again = false;
        let (_lock, st, early) = loop {
            let early = self.early_unproven(ctx, name, project).await?;
            let held = lock(&data)?;
            let st = write_stored(ctx, name, project)
                .await?
                .ok_or_else(unknown)?;
            let moved = early.as_ref().is_some_and(|(at, _)| *at != st.rec.rev());
            // another `end` finished while this one waited: read again, once, outside the lock (PROP-5)
            if again || !moved || st.rec.end == End::None {
                break (held, st, early);
            }
            again = true;
        };
        if ctx.principal.session().is_some() {
            let why = "only the pilot takes this action";
            return Err(to_error(Refusal::new(NOT_PILOT_ACTION, "caller", why)));
        }
        // read after the item and the session check: every surface answers those first
        let rev = rev?;
        let mut bypassed = None;
        let ev = if abandon {
            Some(PilotEvent::Abandon)
        } else if st.rec.end == End::None {
            let Some((_, read)) = seen.filter(|(at, _)| *at == st.rec.rev()) else {
                return Err(to_error(moved_since()));
            };
            let (end, why) = read.map_err(to_error)?;
            bypassed = why;
            Some(PilotEvent::End { end })
        } else {
            // already ended: the recorded end's replay or the current rev; else no effect (RG-208-7)
            let end = PilotEvent::End { end: st.rec.end };
            let replay = matches!(
                pilot_apply(name, &st, &end, rev, "", ctx.clock.now()),
                Ok(Applied::Replay { .. })
            );
            if !replay && rev != st.rec.rev() {
                let why = format!("the work item is at rev {} (you sent {rev})", st.rec.rev());
                return Err(stale_error(name, &st, Refusal::new(REV_STALE, "rev", why)));
            }
            None
        };
        // read before the end is settled: the first `end` has already read it (RG-240-5)
        let unproven = settled_unproven(early, &st)?;
        let st = match ev {
            Some(ev) => match pilot_apply(name, &st, &ev, rev, "", ctx.clock.now())? {
                Applied::Step(step) => settle_end(ctx, st, because(step, bypassed)).await?,
                Applied::Replay { .. } => st,
            },
            None => st,
        };
        let env = self.env(ctx, name, &st, unproven).await?;
        let out = self.pass(&env, false).await?;
        self.record_pass(ctx, name, &st, &out).await?;
        let st = load(&ctx.store, &st.key).await?.ok_or_else(unknown)?;
        Ok(report(name, &st, &out))
    }

    /// RG-ST39-2.3, RG-208-27: the end `st` is in, read from the forge and git, and why it is
    /// outside the cycle (its only reader; see `end_unproven`).
    async fn ended_state<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        st: &Stored,
    ) -> Result<(End, Option<&'static str>), Refusal> {
        let not = |why: String| Refusal::new(CHANTIER_NOT_ENDED, "chantier", why);
        let (merged, bypassed) = match st.rec.review.as_str() {
            "" => (None, None),
            loc => match self.forge.read(&st.repo, ForgeKind::Review, loc).await {
                Ok(o) if o.state == ForgeState::Merged => {
                    let unread = |_| not("the sessions cannot be read".into());
                    let all = recs(view).await.map_err(unread)?;
                    (Some(true), bypass(st, change_root(&all, st), loc, &o))
                }
                Ok(_) => (Some(false), None),
                Err(e) => {
                    return Err(not(format!(
                        "the review cannot be read ({e:?}): unreadable"
                    )));
                }
            },
        };
        let end = st.rec.end_with(merged, bypassed.is_none());
        end.map(|end| (end, bypassed)).ok_or_else(|| {
            let why = match st.rec.current() {
                Some(i) => format!(
                    "phase {} is {}",
                    st.rec.phases[i].name,
                    st.rec.phases[i].state.as_str()
                ),
                None => "the review is not merged".to_string(),
            };
            not(why)
        })
    }

    /// One release pass over the kinds in the order compose, copy, session.
    async fn pass<S: Store>(
        &self,
        env: &Env<'_, '_, S, R>,
        accord: bool,
    ) -> Result<Outcome, ActionError> {
        let ended = self.ended_set(env.ctx, &env.key).await?;
        let is_ended = |c: &str| ended.contains(c);
        let kinds: [&dyn Kind; 3] = [&Compose(env), &Copies(env), &Sessions(env)];
        let mut out = Outcome::default();
        for kind in kinds {
            match kind.inventory(&env.name).await {
                Ok(rs) => {
                    let p = release_pass(kind, &rs, &is_ended, accord).await;
                    out.released.extend(p.released);
                    out.kept.extend(p.kept);
                }
                Err(Unavailable) => out.unavailable.push(kind.name()),
            }
        }
        Ok(out)
    }

    /// `freed` and, when something is kept and no question is open, the end question.
    async fn record_pass<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        st: &Stored,
        out: &Outcome,
    ) -> Result<(), ActionError> {
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let open = |id: &str| {
            !id.is_empty()
                && items
                    .iter()
                    .any(|i| i.id == id && i.stored == StoredStatus::Active)
        };
        let mut fields = vec![("freed", (st.freed + out.freed()).to_string())];
        let mut ops = Vec::new();
        if !out.kept.is_empty() && !open(&st.question) {
            let n = items
                .iter()
                .filter(|i| i.id.starts_with(&format!("cl-{name}-")))
                .count()
                + 1;
            let id = format!("cl-{name}-{n}");
            ops.push(ItemOp::Create {
                id: Some(id.clone()),
                kind: ItemType::PendingDecision,
                title: format!("Cleanup of {name}: {} things kept", out.kept.len()),
                recipient: Recipient::Pilot,
                origin_object: None,
                parent: None,
                due: None,
                on_behalf_of_user: false,
                options: vec![
                    ("release".into(), "Release".into()),
                    ("keep".into(), "Keep".into()),
                ],
            });
            fields.push(("question", id));
        }
        pilot::write(ctx, &record(CAT, &st.key, fields), &ops).await
    }

    /// RG-ST39-4.6: `keep` closes the question; `release` returns what the accord covers.
    async fn settle<S: Store>(
        &self,
        name: &str,
        project: &str,
        answer: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let data = self.data()?;
        let early = self.early_unproven(ctx, name, project).await?;
        let _lock = lock(&data)?;
        let st = write_stored(ctx, name, project)
            .await?
            .ok_or_else(unknown)?;
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let open = items
            .iter()
            .any(|i| i.id == st.question && i.stored == StoredStatus::Active);
        if st.question.is_empty() || !open {
            let why = "no end question is open";
            return Err(to_error(Refusal::new(
                PHASE_TRANSITION_REFUSED,
                "question",
                why,
            )));
        }
        let mut out = Outcome::default();
        if answer == "release" {
            let unproven = settled_unproven(early, &st)?;
            let env = self.env(ctx, name, &st, unproven).await?;
            out = self.pass(&env, true).await?;
        }
        let ops = close_item(&items, &st.question);
        let fields = vec![
            ("question", String::new()),
            ("freed", (st.freed + out.freed()).to_string()),
        ];
        pilot::write(ctx, &record(CAT, &st.key, fields), &ops).await?;
        let st = load(&ctx.store, &st.key).await?.ok_or_else(unknown)?;
        Ok(report(name, &st, &out))
    }

    /// RG-ST39-3.2: what the work item created, the space, and what lies outside any work item.
    async fn resources<S: Store>(
        &self,
        name: &str,
        project: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let st = read_stored(ctx, name, project).await?.ok_or_else(unknown)?;
        let unproven = self.end_unproven(&st).await;
        let env = self.env(ctx, name, &st, unproven).await?;
        let compose = Compose(&env);
        let kinds: [&dyn Kind; 3] = [&compose, &Copies(&env), &Sessions(&env)];
        let (mut rows, mut unavailable, mut all) = (Vec::new(), Vec::new(), Vec::new());
        for kind in kinds {
            let Ok(rs) = kind.inventory(name).await else {
                unavailable.push(Value::Str(kind.name().into()));
                continue;
            };
            for r in &rs {
                let verdict = match kind.verdict(r).await {
                    Verdict::Recoverable => "recoverable".to_string(),
                    Verdict::Kept(why) => format!("kept: {}", why.as_str()),
                };
                let size = r.size.map_or("unknown".to_string(), |b| b.to_string());
                let text = |v: &str| Value::Str(v.into());
                rows.push(object([
                    ("kind", text(r.kind)),
                    ("id", text(&r.id)),
                    ("size", text(&size)),
                    ("verdict", text(&verdict)),
                ]));
            }
            all.extend(rs);
        }
        let outside = compose.split(name).await.map(|x| x.1).unwrap_or_default();
        let outside = outside.iter().map(|p| {
            object([
                ("kind", Value::Str("compose".into())),
                ("id", Value::Str(p.clone())),
            ])
        });
        Ok(object([
            ("resources", Value::List(rows)),
            ("unavailable", Value::List(unavailable)),
            ("space", Value::Int(space(&all) as i64)),
            ("outside", Value::List(outside.collect())),
        ]))
    }
}

/// Writes the final state and closes the open decision item in one batch.
/// Why the merge of `o` is not one the cycle validated, `None` when it is (RG-208-27).
fn bypass(st: &Stored, root: Option<&str>, locator: &str, o: &ForgeObject) -> Option<&'static str> {
    if st.rec.current().is_some() {
        return Some(PHASE_NOT_VALIDATED);
    }
    let old = validated_change(&st.rec);
    let pr = pr_in(root, locator, o, old);
    patch_differs(&st.rec, pr.as_ref().ok()).map(|what| match what {
        "unreadable" => PATCH_UNREADABLE,
        _ => PR_PATCH_CHANGED,
    })
}

/// `step` with `why` on its `cycle_bypassed` entry.
fn because(mut step: Step, why: Option<&str>) -> Step {
    let entries = step.next.history.iter_mut();
    let entry = entries.rev().find(|e| e.kind == "cycle_bypassed");
    if let (Some(e), Some(why)) = (entry, why) {
        e.warnings = vec![why.into()];
    }
    step
}

/// The `early_unproven` read, kept when the item is still at the rev it was read at.
fn settled_unproven(
    early: Option<(u64, Option<Reason>)>,
    st: &Stored,
) -> Result<Option<Reason>, ActionError> {
    match early {
        Some((at, read)) if at == st.rec.rev() => Ok(read),
        _ => Err(to_error(moved_since())),
    }
}

fn moved_since() -> Refusal {
    let why = "the work item moved while its pull request was read: try again";
    Refusal::new(PHASE_CHANGED, "rev", why)
}

async fn settle_end<S: Store>(
    ctx: &Context<'_, S>,
    st: Stored,
    step: Step,
) -> Result<Stored, ActionError> {
    let next = step.next;
    let (items, _) = ctx.store.items().await.map_err(map_store)?;
    let ops = close_item(&items, &st.decision);
    let mut fields = next.fields();
    fields.push(("decision", String::new()));
    fields.push(("ended_at", ctx.clock.now().to_string()));
    pilot::write(ctx, &record(CAT, &st.key, fields), &ops).await?;
    Ok(Stored {
        rec: next,
        decision: String::new(),
        ..st
    })
}

/// What a merge did to the work item of its head branch (ST-197 RG-197-13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Closed {
    /// No work item matched, or it was already ended.
    Nothing,
    /// The work item (its name) is now `ended`.
    Ended(String),
    /// What was merged is not the validated change: now `outside_cycle`, with its alert.
    Outside(String),
    /// Matched, but a phase is not validated or the review is not proven its own: unchanged.
    NotReady(String),
    /// Matched and ready, but the write failed: unchanged.
    Failed(String),
}

impl Closed {
    /// `close_not_ready` or `close_failed`, the warning the merge output carries.
    pub(crate) fn warning(&self) -> Option<&'static str> {
        match self {
            Closed::NotReady(_) => Some("close_not_ready"),
            Closed::Outside(_) => Some("outside_cycle"),
            Closed::Failed(_) => Some("close_failed"),
            Closed::Nothing | Closed::Ended(_) => None,
        }
    }
}

/// The merged review: `target` is where it merged (`<owner>/<repo>#<n>`), its source the branch
/// `head_ref` of that same repository, or of another one (`fork`).
pub(crate) struct Merged<'a> {
    pub target: &'a str,
    pub head_ref: &'a str,
    pub fork: bool,
}

/// Ends the work item the merged review belongs to, when `Chantier::gate` passes: its last
/// `submitted` entry was made by a session not released, on the source branch, in the target
/// repository (`docs/decisions/session-resource-lifecycle.md`, Q-1). `ended` when the review merged
/// the validated change, else `outside_cycle` (RG-208-28). The final state only, no cleanup pass
/// (that stays `agents.chantier.end`). The forge and git are read outside the lock of `end_run`.
pub(crate) async fn close_merged<S: Store>(
    ctx: &Context<'_, S>,
    data: &Path,
    merged: &Merged<'_>,
    forge: &dyn RepoForge,
) -> Closed {
    let head_ref = merged.head_ref;
    if head_ref.is_empty() {
        return Closed::Nothing;
    }
    let Ok(mut held) = recs(&ctx.store).await else {
        return Closed::Failed(String::new());
    };
    held.retain(|r| r.branch == head_ref);
    let Some(first) = held.first().map(|r| r.chantier.clone()) else {
        return Closed::Nothing;
    };
    let picked = {
        let Ok(_lock) = lock(data) else {
            return Closed::Failed(first);
        };
        merged_items(ctx, merged, held).await
    };
    let (mut found, elsewhere) = match picked {
        Ok(found) => found,
        Err(name) => return Closed::Failed(name),
    };
    let Some((name, st, proven)) = found.pop() else {
        return elsewhere.map_or(Closed::Nothing, Closed::NotReady);
    };
    if !proven || !found.is_empty() || st.rec.gate(&name).is_err() {
        return Closed::NotReady(name);
    }
    let read = forge.read(&st.repo, ForgeKind::Review, merged.target).await;
    let Some(o) = read.ok().filter(|o| o.state == ForgeState::Merged) else {
        return Closed::Failed(name);
    };
    let Ok(all) = recs(&ctx.store).await else {
        return Closed::Failed(name);
    };
    let bypassed = bypass(&st, change_root(&all, &st), merged.target, &o);
    let Ok(_lock) = lock(data) else {
        return Closed::Failed(name);
    };
    let now = load(&ctx.store, &st.key).await;
    let same = |n: &Stored| n.rec.rev() == st.rec.rev() && n.rec.end == End::None;
    let Some(st) = now.ok().flatten().filter(same) else {
        return Closed::Failed(name);
    };
    let end = match bypassed {
        None => End::Ended,
        Some(_) => End::OutsideCycle,
    };
    // the system's end: no `rev`, no event key (RG-208-25)
    let call = Call {
        actor: Actor::System,
        rev: 0,
        payload: "",
        lazy_digest: "",
        now: ctx.clock.now(),
    };
    let settled = match st.rec.apply(&PilotEvent::End { end }, &call) {
        Ok(Applied::Step(step)) => settle_end(ctx, st, because(step, bypassed)).await.is_ok(),
        _ => false,
    };
    match (settled, end) {
        (false, _) => Closed::Failed(name),
        (true, End::Ended) => Closed::Ended(name),
        (true, _) => Closed::Outside(name),
    }
}

/// The work items not ended whose last submitter is one of `held`, each read in the project that
/// session was started for, with their name and whether
/// the merged review is proven to be theirs; then the name of one whose session is of another
/// repository than the target and that does not name this review: a namesake, or the target was
/// renamed. `Err` names a work item that does not load.
async fn merged_items<S: Store>(
    ctx: &Context<'_, S>,
    merged: &Merged<'_>,
    held: Vec<Rec>,
) -> Result<(Vec<(String, Stored, bool)>, Option<String>), String> {
    let reg = scope::Registry(ctx.projects);
    let target = merged.target.rsplit_once('#').map_or("", |(r, _)| r);
    let (mut found, mut elsewhere) = (Vec::new(), None);
    for r in held {
        let origin = checkout::origin_repo(Path::new(&r.repo)).map(|(o, n)| format!("{o}/{n}"));
        let here = origin.map(|o| o.eq_ignore_ascii_case(target));
        let Ok(Some(st)) = scope::session_item(&ctx.store, &reg, &r).await else {
            return Err(r.chantier);
        };
        if st.rec.end != End::None || st.rec.last_submitter() != Some(r.id.as_str()) {
            continue;
        }
        let review = &st.rec.review;
        let named = as_locator(review).eq_ignore_ascii_case(merged.target);
        if here == Some(false) && !named {
            elsewhere = Some(r.chantier);
            continue;
        }
        let own = here == Some(true) && (named || review.is_empty());
        found.push((r.chantier, st, own && !merged.fork && !r.released));
    }
    Ok((found, elsewhere))
}

/// After `prs.merge` (the `with_triage` pattern in `call::execute`): reads `head_ref` of the
/// output and `locator`, runs `close_merged`, adds `warnings` when there is one. Any other action, a failed
/// merge or an output without them passes through.
pub(crate) fn with_close(
    name: &str,
    mut r: crate::cli::Outcome,
    store: &SqliteStore,
    author: Author,
    clock: &dyn Clock,
    projects: &[ProjectRef],
    forge: &dyn RepoForge,
) -> crate::cli::Outcome {
    if name != "prs.merge" {
        return r;
    }
    let Ok(Value::Object(out)) = &r else {
        return r;
    };
    let (Some(Value::Str(target)), Some(Value::Str(head_ref))) =
        (out.get("locator"), out.get("head_ref"))
    else {
        return r;
    };
    let (target, head_ref) = (target.clone(), head_ref.clone());
    let merged = Merged {
        target: &target,
        head_ref: &head_ref,
        // unknown: not proven
        fork: out.get("cross_repo") != Some(&Value::Bool(false)),
    };
    let ctx = Context {
        author,
        clock,
        store: ModuleStore::new(store, "agents", author, clock),
        ai: None,
        principal: anvil_core::Principal::Pilot,
        projects,
    };
    let data = exec::data_dir(store.path());
    let closed = crate::store::block_on(close_merged(&ctx, &data, &merged, forge))
        .unwrap_or(Closed::Failed(String::new()));
    if let (Some(w), Ok(Value::Object(o))) = (closed.warning(), &mut r) {
        o.insert("warnings".into(), Value::List(vec![Value::Str(w.into())]));
    }
    r
}

fn unknown() -> ActionError {
    to_error(Refusal::new(
        anvil_agents::refusal::CHANTIER_UNKNOWN,
        "chantier",
        "no such work item",
    ))
}

fn report(name: &str, st: &Stored, out: &Outcome) -> Output {
    let unavailable: Vec<String> = out.unavailable.iter().map(|k| (*k).to_string()).collect();
    object([
        ("chantier", Value::Str(name.into())),
        ("end", Value::Str(st.rec.end.as_str().into())),
        ("released", Value::Int(out.released.len() as i64)),
        ("kept", names(&out.kept_lines())),
        ("unavailable", names(&unavailable)),
        ("freed", Value::Int(out.freed() as i64)),
        ("question", Value::Str(st.question.clone())),
    ])
}

#[cfg(test)]
#[path = "agents_end_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agents_end_close_tests.rs"]
mod close_tests;

#[cfg(test)]
#[path = "agents_end_real_tests.rs"]
mod real_tests;
