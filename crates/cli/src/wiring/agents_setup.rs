//! Project setup: trust, start, submit, show, mark (ST-78 RG-78-1, 2, 4, 5). The rules live in
//! `anvil_agents::setup`; this file reads, sequences and writes. Specs: `.ctdd/stories/ST-78/`.

use std::path::{Component, Path};

use anvil_agents::orchestrator::validate_project;
use anvil_agents::refusal::{
    REPO_NOT_TRUSTED, SETUP_FINAL, SETUP_FULL, SETUP_INVALID, SETUP_UNKNOWN, TRUST_INVALID,
};
use anvil_agents::setup as rules;
use anvil_core::{ActionDescriptor, RecordState, Status, decode};

use super::end::release_session;
use super::epic::{CAT as EPIC, Epic};
use super::session::{Rec, caller, lock, recs, recs_now, refuse};
use super::*;

pub const TRUST_SET: &str = "agents.trust.set";
pub const START: &str = "agents.setup.start";
pub const SUBMIT: &str = "agents.setup.submit";
pub const SHOW: &str = "agents.setup.show";
pub const MARK: &str = "agents.setup.mark";
pub const PLAN: &str = "agents.setup.plan";
pub const HISTORY: &str = "agents.setup.history";
pub const UNREAD: &str = "agents.setup.unread";
pub const STALE: &str = "agents.setup.stale";
pub const NAMES: [&str; 9] = [
    TRUST_SET, START, SUBMIT, SHOW, MARK, PLAN, HISTORY, UNREAD, STALE,
];
/// The actions whose input gets the project's `declared` repositories and registry `names`
/// joined in by the dispatch (`with_declared`).
const JOINED: [&str; 6] = [SHOW, START, PLAN, HISTORY, UNREAD, STALE];

const TRUST: &str = "trust";
/// Dropped rows kept on a record (`ponytail:` ceiling on rows that are not knowledge).
const DROPPED_KEEP: usize = 200;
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
    let int = || Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    // Row fields are text, except the typed ones named here.
    let rows = |fields: &[&str]| {
        let props = fields.iter().map(|&k| match k {
            "files" | "stories" | "symbols" | "unread" => {
                prop(k, "Row field.", false, list(string(None)))
            }
            "exists" | "unverified" => prop(k, "Row field.", false, Schema::Boolean),
            "index" | "commits" | "last" | "bytes" | "unread_bytes" | "files_n" => {
                prop(k, "Row field.", false, int())
            }
            "evidence" => {
                let one = Schema::Object(vec![
                    word("kind", "Evidence kind.", true),
                    word("ref", "Evidence reference.", true),
                ]);
                prop(k, "Row field.", false, list(one))
            }
            "shas" => {
                let one = Schema::Object(vec![
                    word("sha", "Commit id.", true),
                    word("subject", "Subject.", true),
                ]);
                prop(k, "Row field.", false, list(one))
            }
            _ => word(k, "Row field.", false),
        });
        list(Schema::Object(props.collect()))
    };
    let tokens = || {
        Schema::Object(vec![
            prop("input", "Input tokens, cache reads included.", true, int()),
            prop("output", "Output tokens.", true, int()),
        ])
    };
    let limits = || {
        let l = |k: &str| prop(k, "Entries.", true, list(string(None)));
        Schema::Object(vec![l("judge"), l("context"), l("should_have")])
    };
    let counts = vec![
        prop("knowledge", "Knowledge items kept.", true, int()),
        prop("epics", "Epics kept.", true, int()),
        prop("remaining_knowledge", "Slots left this round.", true, int()),
        prop("remaining_epics", "Slots left this round.", true, int()),
        prop("final", "The record is final.", true, Schema::Boolean),
        prop("ids", "Ids of the kept items.", true, list(string(None))),
        prop(
            "dropped",
            "Candidates left out.",
            true,
            rows(&["what", "index", "reason"]),
        ),
    ];
    let repo_row = vec![
        word("repo", "Repository path.", true),
        word("name", "Project registry name of the repository.", true),
        word("key", "Setup key.", true),
        prop("trusted", "A trust record exists.", true, Schema::Boolean),
        word("state", "none, running or ended.", true),
        word("session", "Session of the last start.", true),
        prop("final", "The last submit came.", true, Schema::Boolean),
        word("summary", "Summary of the session.", true),
        prop("pending", "Items to decide.", true, int()),
        prop("applied", "Items applied.", true, int()),
        prop(
            "knowledge",
            "Knowledge items.",
            true,
            rows(&[
                "id",
                "kind",
                "class",
                "text",
                "files",
                "state",
                "symbols",
                "evidence",
                "unverified",
                "node",
            ]),
        ),
        prop(
            "epics",
            "Epic items.",
            true,
            rows(&[
                "id",
                "name",
                "title",
                "milestone",
                "stories",
                "state",
                "exists",
            ]),
        ),
        prop(
            "dropped",
            "Candidates left out.",
            true,
            rows(&["what", "index", "reason"]),
        ),
        word(
            "scope",
            "Unit prefix of a batch record, empty for the unscoped one.",
            false,
        ),
        word(
            "ftype",
            "File type of a batch record, empty for the unscoped one.",
            false,
        ),
        word(
            "repo_key",
            "Setup key of the repository (trust is read with it).",
            false,
        ),
        word("head", "Commit the batch started from.", false),
        word("reason", "Why a batch ended cut.", false),
        prop("usage", "Tokens the run used.", false, tokens()),
        prop("limits", "Reading limits of the batch.", false, limits()),
    ];
    let estimate = || {
        Schema::Object(vec![
            prop("low", "Tokens.", true, int()),
            prop("high", "Tokens.", true, int()),
        ])
    };
    let plan_out = vec![
        prop(
            "units",
            "Units with their batches.",
            true,
            list(Schema::Object(vec![
                word("scope", "Unit prefix.", true),
                word("kind", "code, docs or ctdd.", true),
                prop("off", "Started on demand only.", true, Schema::Boolean),
                prop(
                    "oversize",
                    "Over the unit cap with nothing to split.",
                    true,
                    Schema::Boolean,
                ),
                prop(
                    "batches",
                    "One per file type.",
                    true,
                    list(Schema::Object(vec![
                        word("ftype", "File type.", true),
                        word("state", "never, running, done or cut.", true),
                        prop("files", "Files.", true, int()),
                        prop("bytes", "Bytes.", true, int()),
                        prop("unread_bytes", "Bytes still to read.", true, int()),
                        prop("estimate", "Tokens of one run.", true, estimate()),
                    ])),
                ),
            ])),
        ),
        prop(
            "total_estimate",
            "Tokens of the startable batches.",
            true,
            estimate(),
        ),
        prop(
            "truncated",
            "More batches than one run takes.",
            true,
            Schema::Boolean,
        ),
    ];
    let repo_input = |extra: Vec<Property>| {
        let mut v = vec![
            named("project", "Project name, 1 to 64 characters."),
            named("repo", "Absolute path of the repository."),
        ];
        v.extend(extra);
        v
    };
    vec![
        action(
            PLAN,
            "Units, file types, batch states and token estimates of a repository; no model.",
            repo_input(vec![]),
            plan_out,
        ),
        action(
            HISTORY,
            "Hot files of a scope from git (commits and shas), last 12 months.",
            repo_input(vec![named(
                "scope",
                "Unit prefix, or . for the root files.",
            )]),
            vec![prop(
                "rows",
                "Hot files, most commits first.",
                true,
                rows(&["file", "commits", "last", "shas"]),
            )],
        ),
        action(
            UNREAD,
            "Unread files per unit, largest first; no ratio.",
            repo_input(vec![]),
            vec![prop(
                "units",
                "Units with unread files.",
                true,
                rows(&["scope", "unread_bytes", "unread"]),
            )],
        ),
        action(
            STALE,
            "Accepted decisions whose cited document changed or is gone.",
            repo_input(vec![]),
            vec![prop(
                "items",
                "Decisions to re-read.",
                true,
                rows(&["item", "doc", "reason", "text"]),
            )],
        ),
        mutating(action(
            SUBMIT,
            "Appends a proposal (knowledge, epics) to the setup record; writes nothing else.",
            vec![
                named(
                    "proposal",
                    "JSON {summary?, knowledge [{kind, text, files}], epics [{title, milestone, stories}]}.",
                ),
                prop(
                    "final",
                    "yes on the last call.",
                    false,
                    Schema::Enum(vec!["yes".to_string()]),
                ),
            ],
            counts,
        )),
        action(
            SHOW,
            "Lists the repositories of a project: trust, setup state, proposal items.",
            vec![named("project", "Project name, 1 to 64 characters.")],
            vec![prop(
                "repos",
                "One row per repository.",
                true,
                list(Schema::Object(repo_row)),
            )],
        ),
        pilot(action(
            MARK,
            "Marks proposal items applied or rejected (what the pilot decided).",
            vec![
                named("project", "Project name, 1 to 64 characters."),
                named("repo", "Absolute path of the repository."),
                word(
                    "key",
                    "Setup record key; absent means the unscoped record.",
                    false,
                ),
                lines("applied", "Item ids (k1, e2) to apply."),
                lines("rejected", "Item ids to reject."),
                lines("nodes", "<item id>=<kg node id> of the items just applied."),
            ],
            vec![
                prop("marked", "Ids newly marked.", true, list(string(None))),
                prop("pending", "Items still to decide.", true, int()),
            ],
        )),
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
            "Starts the confined setup session of a trusted repository, or, with a scope and a file \
             type, one reader batch.",
            vec![
                named("project", "Project name, 1 to 64 characters."),
                named("repo", "Absolute path of the repository."),
                word(
                    "scope",
                    "Unit prefix of a batch (agents.setup.plan).",
                    false,
                ),
                word("ftype", "File type of the batch.", false),
            ],
            started
                .map(|k| {
                    let must = k == "key" || k == "project";
                    word(k, "As agents.session.launch, plus the setup key.", must)
                })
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

/// A setup session still works: live and not idle (an idle one has delivered its proposal).
pub(super) fn running(s: anvil_agents::session::State) -> bool {
    s.live() && s != anvil_agents::session::State::Inactive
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
    before: Option<&anvil_core::RecordState>,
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

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn setup_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            TRUST_SET => self.trust_set(input, ctx).await,
            SUBMIT | SHOW => {
                let me = caller(&ctx.store, ctx.principal.session()).await?;
                match name {
                    SUBMIT => self.setup_submit(me, input, ctx).await,
                    _ => self.setup_show(me, input, ctx).await,
                }
            }
            MARK => self.setup_mark(input, ctx).await,
            PLAN => self.setup_plan(input, ctx).await,
            HISTORY => self.setup_history(input, ctx).await,
            UNREAD => self.setup_unread(input, ctx).await,
            STALE => self.setup_stale(input, ctx).await,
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
        // fresh states: a session that ended since the last read must not block (best effort)
        let _ = self.poll_once(ctx).await;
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
        // an idle session is still open in the tool: stop it with its copy
        if let Some(t) = &rec.tool_ref {
            let _ = self.launcher.stop(t);
        }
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

/// A string field of an item (`""` when absent).
fn field<'a>(item: &'a Value, k: &str) -> &'a str {
    match item {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(s)) => s,
            _ => "",
        },
        _ => "",
    }
}

fn text(v: &str) -> Value {
    Value::Str(v.into())
}

fn strs(v: &[String]) -> Value {
    Value::List(v.iter().map(|x| text(x)).collect())
}

fn list_of(st: &RecordState, k: &str) -> Vec<Value> {
    match st.text(k).as_deref().and_then(decode) {
        Some(Value::List(l)) => l,
        _ => Vec::new(),
    }
}

fn count(st: &RecordState, k: &str) -> usize {
    st.text(k).and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn pending(items: &[Value]) -> usize {
    let p = |i: &&Value| field(i, "state") == "pending";
    items.iter().filter(p).count()
}

fn dropped_row(d: &rules::Dropped) -> Value {
    let index = Value::Int(d.index as i64);
    object([
        ("what", text(d.what)),
        ("index", index),
        ("reason", text(d.reason)),
    ])
}

fn full(what: &str, asked: usize, left: usize) -> ActionError {
    let why =
        format!("{what}: {asked} sent, {left} slots left this round; send fewer or final yes");
    refuse(SETUP_FULL, why)
}

impl<R: anvil_core::Repo> Agents<R> {
    /// RG-78-4: the caller's proof, the round limits, then one append under the lock.
    async fn setup_submit<S: Store>(
        &self,
        me: Option<Rec>,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let mine = me.as_ref().filter(|r| r.role == rules::ROLE);
        let key = mine.and_then(|r| r.chantier.strip_prefix(rules::RESERVED));
        let (Some(me), Some(key)) = (mine, key) else {
            let why = "only a setup session submits a proposal";
            return Err(refuse(SETUP_UNKNOWN, why));
        };
        let _lock = lock(&self.data()?)?;
        let st = ctx.store.state(SETUP, key).await.map_err(map_store)?;
        let live = |s: &RecordState| {
            s.status == Status::Present && s.text("session").as_deref() == Some(&me.id)
        };
        let Some(st) = st.filter(live) else {
            return Err(refuse(
                SETUP_UNKNOWN,
                "this is not the session of its record",
            ));
        };
        if !trusted(&ctx.store, key).await? {
            return Err(refuse(
                REPO_NOT_TRUSTED,
                "the repository is no longer trusted",
            ));
        }
        if st.text("final").as_deref() == Some("yes") {
            return Err(refuse(SETUP_FINAL, "this round is final"));
        }
        let mut parsed =
            rules::parse(&s(input, "proposal")).map_err(|r| refuse(r.id, r.message))?;
        let repo = st.text("repo").unwrap_or_default();
        let mut epics = Vec::new();
        for (index, c) in std::mem::take(&mut parsed.epics) {
            match Epic::declare(&c.title, &c.milestone, &repo, &c.stories, ctx.clock.now()) {
                Ok(e) => epics.push(e),
                Err(_) => parsed.dropped.push(rules::Dropped {
                    what: "epic",
                    index,
                    reason: "epic_invalid",
                }),
            }
        }
        let (rk, re) = (count(&st, "round_knowledge"), count(&st, "round_epics"));
        let (nk, ne) = (parsed.knowledge.len(), epics.len());
        if rk + nk > rules::ROUND_KNOWLEDGE {
            return Err(full("knowledge", nk, rules::ROUND_KNOWLEDGE - rk));
        }
        if re + ne > rules::ROUND_EPICS {
            return Err(full("epics", ne, rules::ROUND_EPICS - re));
        }
        let mut items = list_of(&st, "items");
        let mut names: Vec<String> = items.iter().map(|i| field(i, "name").into()).collect();
        let n_of =
            |p: &str, v: &[Value]| v.iter().filter(|i| field(i, "id").starts_with(p)).count();
        let (mut k, mut e) = (n_of("k", &items), n_of("e", &items));
        let mut ids = Vec::new();
        for c in parsed.knowledge {
            k += 1;
            ids.push(format!("k{k}"));
            items.push(object([
                ("id", text(&format!("k{k}"))),
                ("kind", text(&c.kind)),
                ("class", text(c.class)),
                ("text", Value::Str(c.text)),
                ("files", strs(&c.files)),
                ("state", text("pending")),
            ]));
        }
        for c in epics {
            e += 1;
            ids.push(format!("e{e}"));
            let name = rules::slug(&c.title, &names);
            names.push(name.clone());
            let lines: Vec<String> = c
                .stories
                .iter()
                .map(|x| format!("{}={}", x.id, x.title))
                .collect();
            items.push(object([
                ("id", text(&format!("e{e}"))),
                ("name", Value::Str(name)),
                ("title", Value::Str(c.title)),
                ("milestone", Value::Str(c.milestone)),
                ("stories", strs(&lines)),
                ("state", text("pending")),
            ]));
        }
        let mut dropped = list_of(&st, "dropped");
        dropped.extend(parsed.dropped.iter().map(dropped_row));
        dropped.drain(..dropped.len().saturating_sub(DROPPED_KEEP));
        let last = s(input, "final") == "yes";
        let mut fields = vec![
            ("items", encode(&Value::List(items))),
            ("dropped", encode(&Value::List(dropped))),
            ("round_knowledge", (rk + nk).to_string()),
            ("round_epics", (re + ne).to_string()),
        ];
        fields.extend(parsed.summary.map(|sum| ("summary", sum)));
        if last {
            fields.push(("final", "yes".into()));
        }
        let w = record(SETUP, key, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        let left = |max: usize, used: usize| Value::Int((max - used) as i64);
        Ok(object([
            ("knowledge", Value::Int(nk as i64)),
            ("epics", Value::Int(ne as i64)),
            ("remaining_knowledge", left(rules::ROUND_KNOWLEDGE, rk + nk)),
            ("remaining_epics", left(rules::ROUND_EPICS, re + ne)),
            ("final", Value::Bool(last)),
            ("ids", strs(&ids)),
            (
                "dropped",
                Value::List(parsed.dropped.iter().map(dropped_row).collect()),
            ),
        ]))
    }

    /// RG-78-5: one row per repository of the project (a setup session sees its own); an ended
    /// session with nothing pending loses its copy (F-7).
    async fn setup_show<S: Store>(
        &self,
        me: Option<Rec>,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let project =
            validate_project(&s(input, "project")).map_err(|r| refuse(r.id, r.message))?;
        let own = me.filter(|r| r.role == rules::ROLE).map(|r| {
            r.chantier
                .strip_prefix(rules::RESERVED)
                .unwrap_or_default()
                .to_string()
        });
        let declared = strings(input, "declared");
        let registry: Vec<(String, String)> = declared
            .iter()
            .cloned()
            .zip(strings(input, "names"))
            .collect();
        let mut keys = project_keys(ctx, &project, &declared).await?;
        keys.retain(|k| own.as_ref().is_none_or(|o| *o == k.0));
        keys.sort_by(|a, b| a.1.cmp(&b.1));
        let data = self.data()?;
        let all = recs_now(&ctx.store, &data, ctx.clock.now()).await?;
        let mut rows = Vec::new();
        for (key, repo, st, trust) in keys {
            let get = |k: &str| st.as_ref().and_then(|s| s.text(k)).unwrap_or_default();
            let items = st.as_ref().map(|s| list_of(s, "items")).unwrap_or_default();
            let session = get("session");
            let live = all
                .iter()
                .any(|(r, now)| r.id == session && !r.released && running(*now));
            let state = match (&st, live) {
                (None, _) => "none",
                (_, true) => "running",
                _ => "ended",
            };
            if state == "ended" && pending(&items) == 0 {
                self.drop_old(ctx, &data, Some(&session)).await?;
            }
            let (mut knowledge, mut epics) = (Vec::new(), Vec::new());
            for i in &items {
                let Value::Object(o) = i else { continue };
                let mut o = o.clone();
                if field(i, "id").starts_with('e') {
                    let key = match scope::ProjectOf::of_repo(&scope::Registry(ctx.projects), &repo)
                    {
                        Some(p) => anvil_agents::key::scoped(&p, field(i, "name")),
                        None => field(i, "name").to_string(),
                    };
                    let there = ctx.store.state(EPIC, &key).await.map_err(map_store)?;
                    let there = there.is_some_and(|s| s.status == Status::Present);
                    o.insert("exists".into(), Value::Bool(there));
                    epics.push(Value::Object(o));
                } else {
                    knowledge.push(Value::Object(o));
                }
            }
            let name = registry
                .iter()
                .find(|(d, _)| canonical(d).unwrap_or_else(|_| d.clone()) == repo)
                .map(|(_, n)| n.clone())
                .unwrap_or_default();
            let n = pending(&items);
            rows.push(object([
                ("repo", Value::Str(repo)),
                ("name", Value::Str(name)),
                ("key", Value::Str(key)),
                ("trusted", Value::Bool(trust)),
                ("state", text(state)),
                ("session", Value::Str(session)),
                ("final", Value::Bool(get("final") == "yes")),
                ("summary", Value::Str(get("summary"))),
                ("pending", Value::Int(n as i64)),
                ("applied", Value::Int((items.len() - n) as i64)),
                ("knowledge", Value::List(knowledge)),
                ("epics", Value::List(epics)),
                (
                    "dropped",
                    Value::List(
                        st.as_ref()
                            .map(|s| list_of(s, "dropped"))
                            .unwrap_or_default(),
                    ),
                ),
            ]));
        }
        Ok(object([("repos", Value::List(rows))]))
    }

    /// RG-78-5: the listed ids become `applied`; an unknown id changes nothing. The copy goes
    /// when this closes the last pending item of an ended session.
    async fn setup_mark<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (_, _, key) = target(input)?;
        let ids = strings(input, "applied");
        let data = self.data()?;
        let (marked, left, session) = {
            let _lock = lock(&data)?;
            let st = ctx.store.state(SETUP, &key).await.map_err(map_store)?;
            let Some(st) = st.filter(|s| s.status == Status::Present) else {
                return Err(refuse(SETUP_UNKNOWN, "no setup record for this repository"));
            };
            let mut items = list_of(&st, "items");
            let known = |id: &String| items.iter().any(|i| field(i, "id") == id);
            if ids.is_empty() || !ids.iter().all(known) {
                return Err(refuse(SETUP_INVALID, "applied: known item ids, 1 or more"));
            }
            let mut marked = Vec::new();
            for i in items.iter_mut() {
                let id = field(i, "id").to_string();
                if let Value::Object(o) = i
                    && ids.contains(&id)
                    && matches!(o.get("state"), Some(Value::Str(s)) if s == "pending")
                {
                    o.insert("state".into(), text("applied"));
                    marked.push(id);
                }
            }
            let left = pending(&items);
            let w = record(SETUP, &key, vec![("items", encode(&Value::List(items)))]);
            ctx.store.apply(&w).await.map_err(map_apply)?;
            (marked, left, st.text("session").unwrap_or_default())
        };
        if left == 0 {
            let all = recs_now(&ctx.store, &data, ctx.clock.now()).await?;
            if all.iter().any(|(r, now)| r.id == session && !now.live()) {
                self.drop_old(ctx, &data, Some(&session)).await?;
            }
        }
        let n = Value::Int(left as i64);
        Ok(object([("marked", strs(&marked)), ("pending", n)]))
    }
}

impl<R: anvil_core::Repo> Agents<R> {
    /// RG-196-3, 16: units and batches of the repository at its registry path (never the working
    /// directory), states from the records, `unread_bytes` with the files changed since each
    /// done batch's head, no model.
    async fn setup_plan<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("RG-196-3, 16")
    }

    /// RG-196-14: hot files of `scope` from `Git::log_files` and `setup_units::history_rows`.
    async fn setup_history<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("RG-196-14")
    }

    /// RG-196-15, 16: `setup_units::unread` over the records, `changed_between` and
    /// `anvil_memory::kg::context::anchored_files`.
    async fn setup_unread<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("RG-196-15, 16")
    }

    /// RG-196-24: accepted `decision` items (state `applied`, a stored `node`) whose node is
    /// active and whose cited document's blob, stored at submit, differs from `HEAD:<path>`.
    async fn setup_stale<S: Store>(
        &self,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("RG-196-24")
    }

    /// RG-196-4, 6 to 12, 17: the checks and the append of one proposal to the record `key`
    /// under the lock: `rules::parse_for` (mode by key), files against the tracked listing of the
    /// record's repository (`file_unknown`, `files_missing`), symbols against its codegraph
    /// (`symbol_unknown`), evidence (`evidence_unknown`), duplicates over every record of the
    /// repository and the active kg statements on the same files, `REPO_PENDING_MAX`
    /// (`setup_full`), blob ids of cited documents at the record's `head`; trust is read with
    /// the record's `repo_key`. Shared by `setup_submit` (unscoped session) and the reader run.
    #[allow(dead_code)] // ponytail: called by setup_submit once wired (T-4) and by PR 2's runner
    pub(super) async fn setup_ingest<S: Store>(
        &self,
        _key: &str,
        _proposal: &str,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("RG-196-4, 6 to 12, 17, 25")
    }
}

#[cfg(test)]
#[path = "agents_setup_tests.rs"]
mod tests;

/// `agents.setup.show` with the repositories the project declares joined in as `declared`: the
/// agents module cannot read projects, so the dispatch reads them (RG-78-5).
pub(crate) fn with_declared(
    name: &str,
    mut input: Value,
    store: &anvil_sqlite::SqliteStore,
) -> Value {
    if !JOINED.contains(&name) {
        return input;
    }
    let project = s(&input, "project");
    let all = crate::store::block_on(anvil_memory::ops::projects(store))
        .and_then(|r| r.map_err(|_| ActionError::tool_error("internal_error", "projects")))
        .unwrap_or_default();
    // `names` is parallel to `repos` (`Project::path_of`).
    let mine: Vec<_> = all.into_iter().filter(|p| p.name == project).collect();
    let repos: Vec<Value> = mine
        .iter()
        .flat_map(|p| p.repos.iter().map(|r| Value::Str(r.clone())))
        .collect();
    let names: Vec<Value> = mine
        .iter()
        .flat_map(|p| p.names.iter().map(|n| Value::Str(n.clone())))
        .collect();
    if let Value::Object(o) = &mut input {
        o.insert("declared".into(), Value::List(repos));
        o.insert("names".into(), Value::List(names));
    }
    input
}

/// Setup and trust records of a project plus its `declared` repositories, merged per repository
/// key: (key, repo, setup, trusted). A record of a repository no longer declared stays listed.
async fn project_keys<S: Store>(
    ctx: &Context<'_, S>,
    project: &str,
    declared: &[String],
) -> Result<Vec<(String, String, Option<RecordState>, bool)>, ActionError> {
    let mine = |st: &RecordState| {
        st.status == Status::Present && st.text("project").as_deref() == Some(project)
    };
    let mut keys: Vec<(String, String, Option<RecordState>, bool)> = Vec::new();
    for (key, st) in ctx.store.records(SETUP).await.map_err(map_store)? {
        if mine(&st) {
            keys.push((key, st.text("repo").unwrap_or_default(), Some(st), false));
        }
    }
    for (key, st) in ctx.store.records(TRUST).await.map_err(map_store)? {
        if !mine(&st) {
            continue;
        }
        match keys.iter_mut().find(|k| k.0 == key) {
            Some(k) => k.3 = true,
            None => keys.push((key, st.text("repo").unwrap_or_default(), None, true)),
        }
    }
    for repo in declared {
        let repo = canonical(repo).unwrap_or_else(|_| repo.clone());
        let key = rules::key(project, &repo);
        if !keys.iter().any(|k| k.0 == key) {
            keys.push((key, repo, None, false));
        }
    }
    Ok(keys)
}
