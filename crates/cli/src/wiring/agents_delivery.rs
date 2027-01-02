//! ST-244: the pilot's questions reach the session of the change; the session's answer.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anvil_agents::chantier::{Cite, CiteTarget};
use anvil_agents::delivery::{self, Branches, Holder, Owner, Route, Sent, Step};
use anvil_agents::refusal::{CITE_INVALID, INPUT_INVALID};
use anvil_agents::session::{Lifecycle, State};
use anvil_agents::view::{Facts, Rejections, Since};
use anvil_core::{
    ActionDescriptor, ActionError, Author, Context, ForgeKind, ForgeState, LoggedAs, ModuleStore,
    Output, Schema, Store, Value,
};
use anvil_diff::checkout::origin_repo;
use anvil_sqlite::SqliteStore;

use super::chantier::{CAT, Stored, as_locator};
use super::session::{Rec, caller, lock, recs};
use super::wake::{new_push, pushes};
use super::{Agents, input_text, object, record, scope};
use crate::clock::SystemClock;
use crate::modules::foundation::{prop, string, text};
use crate::modules::review_port::{Answering, Body, OfPr, Reviews, StoreReviews};
use crate::modules::{envforge, list_of, prs, snapshot};
use crate::store::{map_apply, map_store, open_existing, wait};

/// Delivery records, one per question.
const DELIVERY: &str = "delivery";
const UNREAD: &str =
    "\nThe pilot's open questions could not be read; do not assume there is none.\n";

pub const ANSWER: &str = "agents.request.answer";

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let word = |name: &str, about: &str, required| prop(name, about, required, string(None));
    vec![ActionDescriptor {
        name: ANSWER.into(),
        summary: "Answers a question of the pilot, as the session of the current attempt.".into(),
        input: Schema::Object(vec![
            word("request", "Request id.", true),
            word(
                "event",
                "Id of this answer; a repeated one does nothing.",
                true,
            ),
            word("text", "The answer; or head.", false),
            word("head", "Commit that answers; or text.", false),
        ]),
        output: Schema::Object(vec![
            word("request", "Request id.", true),
            word("result", "recorded or already.", true),
            prop(
                "applicable",
                "Whether the question still applied.",
                true,
                Schema::Boolean,
            ),
        ]),
        mutating: true,
        logged_as: LoggedAs::None,
        requires_network: Default::default(),
        pilot_only: false,
    }]
}

fn no(id: &str, why: &str) -> ActionError {
    ActionError::refusal(id, why)
}

/// A live work item that claims a pull request.
struct Claim {
    locator: String,
    project: String,
    name: String,
    holder: Option<Holder>,
}

fn route(claims: &[Claim], pr: &str) -> Route {
    let mut mine = claims.iter().filter(|c| c.locator.eq_ignore_ascii_case(pr));
    match (mine.next(), mine.next()) {
        (Some(c), None) => Route::Item {
            project: c.project.clone(),
            name: c.name.clone(),
            holder: c.holder.clone(),
        },
        _ => Route::Unrouted,
    }
}

/// The session of the current attempt of `st`; a stopped one is woken by the push.
fn holder(all: &[Rec], reg: &scope::Registry<'_>, st: &Stored) -> Option<Holder> {
    let attempt = st.rec.attempt();
    let holds = |r: &&Rec| {
        !matches!(r.lifecycle(), Lifecycle::Released | Lifecycle::Lost)
            && r.state != Some(State::NotFound)
            && r.attempt == Some(attempt)
            && scope::works_for(reg, r, &st.key, &st.repo)
    };
    all.iter().find(holds).map(|r| Holder {
        session: r.id.clone(),
        attempt,
    })
}

/// The live work items of `items` with the branches of their sessions that count (ST-245 rule 1).
pub(super) fn branches(reg: &scope::Registry<'_>, all: &[Rec], items: &[Stored]) -> Vec<Branches> {
    let of = |st: &Stored| {
        let attempt = st.rec.attempt();
        let last = st.rec.last_submitter();
        let counts = |r: &&Rec| {
            !matches!(r.lifecycle(), Lifecycle::Released | Lifecycle::Lost)
                && !r.branch.is_empty()
                && (r.attempt == Some(attempt) || last == Some(r.id.as_str()))
                && scope::works_for(reg, r, &st.key, &st.repo)
        };
        let branches: BTreeSet<_> = all
            .iter()
            .filter(counts)
            .map(|r| r.branch.clone())
            .collect();
        let origin = (!branches.is_empty()).then(|| origin_repo(Path::new(&st.repo)));
        Branches {
            key: st.key.clone(),
            origin: origin.flatten().map(|(o, n)| format!("{o}/{n}")),
            branches,
        }
    };
    let live = items.iter().filter(|st| st.rec.live().is_ok());
    live.map(of).collect()
}

/// The pull requests `prs.refresh` last stored for `env`; `None` unless the whole list of the
/// bound account.
fn listed(store: &SqliteStore, env: &str) -> Option<Vec<Value>> {
    let view = ModuleStore::new(store, "prs", Author::System, &SystemClock);
    let login = wait(prs::login_of(&view, env)).ok()??;
    let snap = snapshot::read(&view, env, &login).ok()??;
    let (rows, truncated) = list_of(&snap.body)?;
    (snap.status == "ok" && !truncated).then_some(rows)
}

/// A pull request that is certainly the one of the work item `key`, of repository `repo`.
#[derive(PartialEq)]
struct Found {
    key: String,
    repo: String,
    locator: String,
}

/// The claims of the live work items of `items` that have a pull request.
fn claims<'a>(
    reg: &scope::Registry<'_>,
    all: &[Rec],
    items: impl IntoIterator<Item = &'a Stored>,
) -> Vec<Claim> {
    let live = |st: &&Stored| !st.rec.review.is_empty() && st.rec.live().is_ok();
    let claim = |st: &Stored| Claim {
        locator: as_locator(&st.rec.review).into_owned(),
        project: st.project.clone(),
        name: anvil_agents::key::unscope(&st.key).1.to_string(),
        holder: holder(all, reg, st),
    };
    items.into_iter().filter(live).map(claim).collect()
}

/// The claims of every work item of the store.
async fn all_claims<S: Store>(ctx: &Context<'_, S>) -> Result<Vec<Claim>, ActionError> {
    let mut items = Vec::new();
    for (key, _) in ctx.store.records("chantier").await.map_err(map_store)? {
        // a work item that does not decode claims nothing: its questions stay unrouted
        items.extend(super::chantier::load(&ctx.store, &key).await.ok().flatten());
    }
    let sessions = recs(&ctx.store).await?;
    Ok(claims(&scope::Registry(ctx.projects), &sessions, &items))
}

/// The pushes about questions.
async fn sent<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Sent>, ActionError> {
    let all = pushes(view).await?.into_iter();
    let about = all.filter(|p| p.origin.starts_with("request:"));
    Ok(about
        .map(|p| Sent {
            key: p.id,
            origin: p.origin,
            kind: p.kind,
            session: p.session,
            state: p.state,
        })
        .collect())
}

/// Who was given which question.
async fn told<S: Store>(
    view: &ModuleStore<'_, S>,
    sent: &[Sent],
) -> Result<BTreeSet<(String, String, String)>, ActionError> {
    // a withdrawn push told nobody
    let skipped = |key: &str| sent.iter().any(|s| s.key == key && s.state == "skipped");
    let row = |key: &str, session: &str| {
        let (pr, request) = key.rsplit_once('/')?;
        Some((pr.to_string(), request.to_string(), session.to_string()))
    };
    let mut out: BTreeSet<_> = sent
        .iter()
        .filter(|s| s.kind == "request" && s.state != "skipped")
        .filter_map(|s| row(s.origin.strip_prefix("request:")?, &s.session))
        .collect();
    for (key, st) in view.records(DELIVERY).await.map_err(map_store)? {
        if st.text("push").is_some_and(|p| skipped(&p)) {
            continue;
        }
        out.extend(st.text("delivered_to").and_then(|s| row(&key, &s)));
    }
    Ok(out)
}

fn delivery_record(
    (pr, request): (&str, &str),
    (session, work_item, project): (&str, &str, &str),
    push: &str,
    attempt: u32,
    now: u64,
) -> Vec<(String, String, anvil_core::Change)> {
    record(
        DELIVERY,
        &format!("{pr}/{request}"),
        vec![
            ("delivered_to", session.into()),
            ("work_item", work_item.into()),
            ("project", project.into()),
            ("push", push.into()),
            ("attempt", attempt.to_string()),
            ("at", now.to_string()),
        ],
    )
}

impl<R: anvil_core::Repo> Agents<R> {
    fn reading<T>(
        &self,
        run: Option<&StoreReviews>,
        f: impl FnOnce(&dyn Reviews) -> Result<T, String>,
    ) -> Result<T, String> {
        match &self.reviews {
            Some(r) => f(r.as_ref()),
            None => match run {
                // ST-254 RG-254-6: the run's shared store, opened once for the whole run.
                Some(r) => f(r),
                None => {
                    let path = super::store_path().map_err(|e| e.message().to_string())?;
                    f(&StoreReviews::at(path))
                }
            },
        }
    }

    fn review_of(&self, pr: &str) -> Result<OfPr, String> {
        self.reading(None, |r| r.of(pr))
    }

    /// `review_of` on the run's shared store (ST-254 RG-254-6): a read of the same run
    /// opens no second store.
    fn review_of_run(&self, run: &StoreReviews, pr: &str) -> Result<OfPr, String> {
        self.reading(Some(run), |r| r.of(pr))
    }

    /// Every pull request Review knows, with what it holds; `None` when it cannot be listed.
    fn all_reviews(&self) -> Option<Vec<(String, Result<OfPr, String>)>> {
        self.all_reviews_with(None)
    }

    /// `all_reviews` with the run's shared store when the caller has one (ST-254 RG-254-6:
    /// one `StoreReviews` is shared by the whole run, so the store is opened once, not once
    /// per pull request or per read); without one, each call opens its own.
    fn all_reviews_with(
        &self,
        run: Option<&StoreReviews>,
    ) -> Option<Vec<(String, Result<OfPr, String>)>> {
        match &self.reviews {
            Some(r) => {
                let prs = r.prs().ok()?;
                Some(
                    prs.into_iter()
                        .map(|p| {
                            let of = r.of(&p);
                            (p, of)
                        })
                        .collect(),
                )
            }
            None => {
                let owned;
                let reviews = match run {
                    Some(r) => r,
                    None => {
                        owned = StoreReviews::at(super::store_path().ok()?);
                        &owned
                    }
                };
                let prs = reviews.prs().ok()?;
                Some(
                    prs.into_iter()
                        .map(|p| {
                            let of = reviews.of(&p);
                            (p, of)
                        })
                        .collect(),
                )
            }
        }
    }

    /// The listed pull request of each work item without a review, when there is one alone
    /// (ST-245 rules 1, 2). `run` is the run's shared review store (ST-254 RG-254-6): the
    /// projects and the listed pull requests are read on the store the run already opened,
    /// not on a second one; without one, this read opens its own, as before.
    async fn candidates<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        run: Option<&StoreReviews>,
    ) -> Result<Vec<Found>, ActionError> {
        let mut items = Vec::new();
        for (key, _) in ctx.store.records("chantier").await.map_err(map_store)? {
            // an item that cannot be read could hold the pull request
            let Ok(st) = super::chantier::load(&ctx.store, &key).await else {
                return Ok(vec![]);
            };
            items.extend(st);
        }
        let reg = scope::Registry(ctx.projects);
        let all = branches(&reg, &recs(&ctx.store).await?, &items);
        let mut wanted = Vec::new();
        for b in &all {
            let unnamed = |st: &&Stored| st.key == b.key && st.rec.review.is_empty();
            if let (Some(origin), Some(st)) = (&b.origin, items.iter().find(unnamed)) {
                wanted.push((b, st, origin));
            }
        }
        if wanted.is_empty() {
            return Ok(vec![]);
        }
        // the reads on one store, sync so the run's handle can be lent (a borrow of it
        // cannot cross an await)
        let read = |store: &SqliteStore| -> Option<Vec<Found>> {
            let projects = wait(anvil_memory::ops::projects(store)).ok()?;
            let held = |locator: &str| {
                let holds = |st: &Stored| as_locator(&st.rec.review).eq_ignore_ascii_case(locator);
                items.iter().any(|st| st.rec.live().is_ok() && holds(st))
            };
            let mut out = Vec::new();
            for (b, st, origin) in &wanted {
                let env = envforge::environment_of(&st.repo, &projects);
                let Some(rows) = env.and_then(|env| listed(store, env)) else {
                    continue;
                };
                let mine = |r: &Value| {
                    let locator = text(r, "locator")?;
                    let head = text(r, "head_ref")?;
                    let repo = locator.rsplit_once('#')?.0;
                    let own = matches!(r, Value::Object(o) if o.get("cross_repo") == Some(&Value::Bool(false)));
                    let taken = own
                        && text(r, "state") == Some("open")
                        && repo.eq_ignore_ascii_case(origin)
                        && b.branches.contains(head);
                    taken.then(|| (locator.to_string(), head.to_string()))
                };
                let found: Vec<_> = rows.iter().filter_map(mine).collect();
                let [(locator, head)] = found.as_slice() else {
                    continue;
                };
                if delivery::owner(&all, origin, head) == Owner::Item(b.key.clone())
                    && !held(locator)
                {
                    out.push(Found {
                        key: b.key.clone(),
                        repo: st.repo.clone(),
                        locator: locator.clone(),
                    });
                }
            }
            Some(out)
        };
        match run {
            Some(r) => Ok(r.lend(read)?.flatten().unwrap_or_default()),
            None => {
                let Some(store) = open_existing(&super::store_path()?)? else {
                    return Ok(vec![]);
                };
                Ok(read(&store).unwrap_or_default())
            }
        }
    }

    /// Writes `review` on the work items whose pull request is certain and still open; no `rev`,
    /// no history (ST-245 rules 1 to 4). `run` is the run's shared review store (ST-254
    /// RG-254-6), `None` outside a run that has one.
    pub(super) async fn find_reviews<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        run: Option<&StoreReviews>,
    ) -> Result<(), ActionError> {
        // the forge is read outside the lock, then the match is made again under it
        let mut open = Vec::new();
        for f in self.candidates(ctx, run).await? {
            let read = self
                .forge
                .read(&f.repo, ForgeKind::Review, &f.locator)
                .await;
            if read.is_ok_and(|o| o.state == ForgeState::Open) {
                open.push(f);
            }
        }
        if open.is_empty() {
            return Ok(());
        }
        let _lock = lock(&self.data()?)?;
        let still = self.candidates(ctx, run).await?;
        let writes: Vec<_> = open
            .into_iter()
            .filter(|f| still.contains(f))
            .flat_map(|f| record(CAT, &f.key, vec![("review", f.locator)]))
            .collect();
        if !writes.is_empty() {
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        Ok(())
    }

    /// Queues the pushes of the questions and answers, withdraws the stale ones. What cannot be
    /// read is neither sent nor withdrawn. `run` is the run's shared review store (ST-254
    /// RG-254-6), `None` outside a reconciliation run.
    pub(super) async fn deliver_questions<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        run: Option<&StoreReviews>,
    ) -> Result<(), ActionError> {
        let _lock = lock(&self.data()?)?;
        let Some(all) = self.all_reviews_with(run) else {
            return Ok(());
        };
        let (mut open, mut replies, mut unread) = (Vec::new(), Vec::new(), Vec::new());
        for (pr, of) in all {
            match of {
                Ok(of) => {
                    if of.rejections.is_err() {
                        unread.push(pr);
                    }
                    open.extend(of.asked);
                    replies.extend(of.replies);
                }
                Err(_) => unread.push(pr),
            }
        }
        let claims = all_claims(ctx).await?;
        let mut sent = sent(&ctx.store).await?;
        let told = told(&ctx.store, &sent).await?;
        let silent = |s: &Sent| {
            let at = |pr: &String| s.origin.starts_with(&delivery::origin(pr, ""));
            unread.iter().any(at)
        };
        sent.retain(|s| !silent(s));
        let now = ctx.clock.now();
        let steps = delivery::plan(&open, &replies, &|pr| route(&claims, pr), &sent, &told);
        let mut writes = Vec::new();
        for step in steps {
            match step {
                Step::Push(p) => {
                    let origin = delivery::origin(&p.pr, &p.request);
                    writes.extend(new_push(
                        &p.key, &p.session, &origin, p.kind, &p.text, "pending", now,
                    ));
                    if p.kind == "request" {
                        writes.extend(delivery_record(
                            (&p.pr, &p.request),
                            (&p.session, &p.name, &p.project),
                            &p.key,
                            p.attempt,
                            now,
                        ));
                    }
                }
                Step::Skip(key) => {
                    writes.extend(record("push", &key, vec![("state", "skipped".into())]));
                }
            }
        }
        if !writes.is_empty() {
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        Ok(())
    }

    /// The conditions Review and the deliveries raise on one work item.
    pub(super) async fn review_facts<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        st: &Stored,
        facts: &mut Facts<'_>,
    ) -> Result<(), ActionError> {
        if st.rec.review.is_empty() || st.rec.live().is_err() {
            return Ok(());
        }
        // ponytail: one read per work item with a review; cache per call if `list` gets slow
        let of = match self.review_of(&as_locator(&st.rec.review)) {
            Ok(of) => of,
            Err(_) => {
                facts.rejections = Rejections::Unknown { since: None };
                return Ok(());
            }
        };
        facts.rejections = match of.rejections {
            Err(_) => Rejections::Unknown { since: None },
            Ok((ids, _)) if ids.is_empty() => Rejections::Absent,
            Ok((ids, since)) => Rejections::Known { ids, since },
        };
        facts.request_open = of
            .asked
            .iter()
            .map(|q| q.at)
            .min()
            .map(|at| Since { since: Some(at) });
        let sent = sent(&ctx.store).await?;
        facts.delivery_failed = delivery::failed(&of.asked, &sent).then_some(Since { since: None });
        Ok(())
    }

    /// The open questions no work item takes, without their text; `None` when unread.
    pub(super) fn unrouted(
        &self,
        reg: &scope::Registry<'_>,
        sessions: &[Rec],
        items: &[Stored],
    ) -> Option<Value> {
        let all = self.all_reviews()?;
        let claims = claims(reg, sessions, items);
        let mut out = Vec::new();
        for (_, of) in all {
            let of = of.ok()?;
            let lost = of
                .asked
                .into_iter()
                .filter(|q| route(&claims, &q.pr) == Route::Unrouted);
            out.extend(
                lost.map(|q| object([("pr", Value::Str(q.pr)), ("request", Value::Str(q.id))])),
            );
        }
        Some(Value::List(out))
    }

    /// What a launch message says of the work item's review: the citations of the attempt, then
    /// the open questions. Records who was given them. `run` is the run's shared review store
    /// (ST-254 RG-254-6), `None` outside a reconciliation run.
    pub(super) async fn launch_review<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        repo: &str,
        name: &str,
        session: &str,
        run: Option<&StoreReviews>,
    ) -> Result<String, ActionError> {
        let reg = scope::Registry(ctx.projects);
        let Some(st) = super::chantier::load_of(&ctx.store, &reg, repo, name).await? else {
            return Ok(String::new());
        };
        if st.rec.review.is_empty() {
            return Ok(String::new());
        }
        // a pull request two work items claim gives its questions to nobody
        let pr = as_locator(&st.rec.review);
        if matches!(route(&all_claims(ctx).await?, &pr), Route::Unrouted) {
            return Ok(cited(&st, &BTreeMap::new()));
        }
        let of = match run {
            Some(r) => self.review_of_run(r, &pr),
            None => self.review_of(&pr),
        };
        let summaries = of.as_ref().map(|o| o.summaries.clone()).unwrap_or_default();
        let mut out = cited(&st, &summaries);
        let Ok(of) = of else {
            return Ok(out + UNREAD);
        };
        let note = delivery::launch_note(&of.asked);
        if !note.is_empty() {
            out += "\n";
            out += &note;
            let now = ctx.clock.now();
            let attempt = st.rec.attempt();
            let writes: Vec<_> = of
                .asked
                .iter()
                .flat_map(|q| {
                    let to = (session, name, st.project.as_str());
                    delivery_record((&q.pr, &q.id), to, "", attempt, now)
                })
                .collect();
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        Ok(out)
    }

    /// A cited decision is one Review knows, at its current revision (RA-T8).
    pub(super) async fn check_cited<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        project: &str,
        rev: u64,
        cites: &[Cite],
    ) -> Result<(), ActionError> {
        let decisions = |c: &Cite| matches!(c.target, CiteTarget::Decision { .. });
        if !cites.iter().any(decisions) {
            return Ok(());
        }
        let Some(st) = super::chantier::read_stored(ctx, name, project).await? else {
            return Ok(());
        };
        // another `rev` is refused or replayed by the write itself
        if st.rec.rev() != rev {
            return Ok(());
        }
        for (i, c) in cites.iter().enumerate() {
            let CiteTarget::Decision {
                decision,
                review_revision,
            } = &c.target
            else {
                continue;
            };
            // a cite of another review is refused by the work item's own check
            if c.pr != st.rec.review {
                continue;
            }
            let of = self
                .review_of(&as_locator(&c.pr))
                .map_err(|why| ActionError::refusal("review_unreadable", why))?;
            let at = format!("cites[{i}]");
            match of.revisions.get(decision) {
                None => return Err(no(CITE_INVALID, &format!("{at}: no such decision"))),
                Some(now) if now != review_revision => {
                    let data = object([
                        ("head", Value::Str(of.head.clone())),
                        ("review_revision", Value::Str(now.clone())),
                    ]);
                    let why = format!("{at}: the decision changed since you saw it");
                    return Err(no("cite_stale", &why).with_data(data));
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// `agents.request.answer`: the responder is the verified session, for its own current
    /// attempt, work item and pull request.
    pub(super) async fn request_answer<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let Some(by) = caller(&ctx.store, ctx.principal.session()).await? else {
            return Err(no(
                "identity_mismatch",
                "only a session proven by its token answers",
            ));
        };
        let given = |k| input_text(input, k).filter(|v| !v.is_empty());
        let (request, event) = (
            given("request").unwrap_or_default(),
            given("event").unwrap_or_default(),
        );
        let body = match (given("text"), given("head")) {
            (Some(t), None) => Body::Text(t.into()),
            (None, Some(h))
                if h.len() == 40 && h.bytes().all(|b| b"0123456789abcdef".contains(&b)) =>
            {
                Body::Head(h.into())
            }
            _ => {
                return Err(no(
                    INPUT_INVALID,
                    "a text, or a head of 40 hex, and only one",
                ));
            }
        };
        let reg = scope::Registry(ctx.projects);
        let by = self.adopt_if_lost(ctx, &by).await?;
        let unmapped = || no("review_unmapped", "your work item has no pull request");
        let st = scope::session_item(&ctx.store, &reg, &by)
            .await?
            .ok_or_else(unmapped)?;
        let _lock = lock(&self.data()?)?;
        let by = super::chantier::fence_under_lock(ctx, &st, &by).await?;
        let st = super::chantier::load(&ctx.store, &st.key)
            .await?
            .ok_or_else(unmapped)?;
        if st.rec.review.is_empty() {
            return Err(unmapped());
        }
        let pr = as_locator(&st.rec.review).into_owned();
        if matches!(route(&all_claims(ctx).await?, &pr), Route::Unrouted) {
            let why = "your pull request is not held by one live work item alone";
            return Err(no("review_unmapped", why));
        }
        let unreadable = |why| ActionError::refusal("review_unreadable", why);
        let knows = |of: &OfPr| of.known.iter().any(|k| k == request);
        if !knows(&self.review_of(&pr).map_err(unreadable)?) {
            let all = self.all_reviews().unwrap_or_default();
            let other = all.iter().any(|(_, of)| of.as_ref().is_ok_and(knows));
            return Err(if other {
                no("request_other_story", "the question is on another story")
            } else {
                no("request_not_found", "no such request")
            });
        }
        let responder = format!("session:{}", by.id);
        let answering = Answering {
            pr: &pr,
            request,
            event,
            responder: &responder,
            body,
        };
        let done = match &self.reviews {
            Some(r) => r.answer(&answering),
            None => StoreReviews::at(super::store_path()?).answer(&answering),
        }?;
        let result = if done.already { "already" } else { "recorded" };
        Ok(object([
            ("request", Value::Str(request.into())),
            ("result", Value::Str(result.into())),
            ("applicable", Value::Bool(done.applicable)),
        ]))
    }
}

/// The decisions and lines cited by the entry that opened the current attempt.
fn cited(st: &Stored, summaries: &BTreeMap<String, String>) -> String {
    let opened = (st.rec.attempt() as usize).checked_sub(1);
    let entry = opened.and_then(|n| st.rec.history.get(n));
    let line = |c: &Cite| match &c.target {
        CiteTarget::Decision {
            decision,
            review_revision,
        } => {
            let said = summaries.get(decision).map_or("", String::as_str);
            let said = delivery::cut(said, 500);
            format!("- decision {decision} at {review_revision}: \"{said}\"\n")
        }
        CiteTarget::Lines {
            path, start, end, ..
        } => format!("- {}:{start}-{end}\n", delivery::cut(path, 400)),
    };
    let lines: String = entry.into_iter().flat_map(|e| &e.cites).map(line).collect();
    if lines.is_empty() {
        return String::new();
    }
    format!("\nCited by the pilot on {}:\n{lines}", st.rec.review)
}

#[cfg(test)]
#[path = "agents_delivery_tests.rs"]
mod tests;
