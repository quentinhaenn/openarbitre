//! Foundation `arbitre.memory.*`: shared memory for sessions (ST-41 specs RG-ST41-1.1 to 5.1;
//! `docs/decisions/ST-41-memory.md`). Rules and stored formats: `arbitre-memory`; here the
//! surfaces, the identity and evidence of the caller, and the text index of the store.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use arbitre_core::{
    ActionDescriptor, ActionError, Author, ModuleStore, Place, Property, Repo, Schema, Store, Value,
};
use arbitre_memory::fresh::{Freshness, Seen, State, split_key, to_recheck};
use arbitre_memory::key::{Locator, valid_path};
use arbitre_memory::ops::{self, AssertReq, Ctx, Failure, Search, Summary, View};
use arbitre_memory::reach::{Access, allowed, everywhere};
use arbitre_memory::record::{Attest, ENVIRONMENTS, Fingerprints, GLOBAL, Project};
use arbitre_memory::validate;
use arbitre_sources::git::Git;

use super::{Env, action, ids, list, mutating, object, prop, string, text};
use crate::modules::agents::{Proven, proven};
use crate::store::{block_on, map_item, wait};

pub(super) fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

pub(super) fn word(name: &str, description: &str, required: bool) -> Property {
    prop(name, description, required, string(None))
}

/// A list input: never required on the command line, always present in the input (catalogue rule).
pub(super) fn many(name: &str, description: &str) -> Property {
    prop(name, description, true, list(string(None)))
}

pub(super) fn flag(name: &str, description: &str) -> Property {
    prop(name, description, true, Schema::Boolean)
}

pub(super) fn int(name: &str, description: &str) -> Property {
    let schema = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    prop(name, description, true, schema)
}

pub(super) fn project_prop() -> Property {
    word(
        "project",
        "Project of the memory, or `global:employer` / `global:personal`; required, the scopes are listed if absent.",
        false,
    )
}

fn summary_props() -> Vec<Property> {
    vec![
        word("id", "Knowledge id.", true),
        word("statement", "What is known.", true),
        prop("kinds", "Classes.", true, list(string(None))),
        word("author", "Author of the last attestation.", false),
        flag("verified", "The last attestation is verified."),
        flag("untyped", "Outside the base vocabulary."),
        flag("withdrawn", "Withdrawn."),
        word(
            "freshness",
            "`up_to_date`, `to_recheck` or `no_path`.",
            true,
        ),
        word("freshness_reason", "Why it is to recheck.", false),
        word("contradicted", "`yes` or `no`.", true),
        word("question", "The open question it is part of.", false),
        flag("confirmed", "Two distinct trusted authors attested it."),
        word(
            "alert",
            "`user_knowledge_withdrawn`, `user_knowledge_corrected` or `user_edge_retired` when a session undid what the pilot attested.",
            false,
        ),
        prop(
            "alert_seen",
            "With an alert: the pilot marked it seen (it no longer counts).",
            false,
            Schema::Boolean,
        ),
    ]
}

pub(super) fn pending() -> Property {
    word(
        "reconcile",
        "`pending` when the questions could not be written; `memory reconcile` repairs.",
        false,
    )
}

pub(super) fn nested(name: &str, description: &str, props: Vec<Property>) -> Property {
    prop(name, description, true, list(Schema::Object(props)))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let known = |o: &str| {
        vec![
            word("id", "Knowledge id.", true),
            flag(o, "State after the call."),
            pending(),
        ]
    };
    let mut results = summary_props();
    results.retain(|p| p.name != "kinds" || p.required);
    vec![
        mutating(action(
            "arbitre.memory.assert",
            "Records a piece of knowledge, its links and its first attestation.",
            vec![
                project_prop(),
                prop("kinds", "Classes, at least one.", true, list(string(None))),
                word(
                    "statement",
                    "What is known, at most 2,000 characters.",
                    true,
                ),
                many(
                    "concerns",
                    "`<repo>:<path>`, `session:<id>` or `gesture:<id>` it is about.",
                ),
                many("links", "Typed edges `<name>:<knowledge id>`."),
                word("tool", "Declared tool of the author.", false),
            ],
            vec![
                word("id", "Knowledge id.", true),
                flag("untyped", "Outside the current vocabulary."),
                pending(),
                nested(
                    "neighbours",
                    "Closest pieces of knowledge.",
                    summary_props(),
                ),
            ],
        )),
        mutating(action(
            "arbitre.memory.classify",
            "Gives a file, folder, repository or session a class.",
            vec![
                project_prop(),
                word("locator", "`<repo>:<path>` or `session:<id>`.", true),
                word("class", "Class name.", true),
                word("tool", "Declared tool of the author.", false),
            ],
            vec![
                word("id", "Id of the individual.", true),
                flag("changed", "False if it already had the class."),
                pending(),
            ],
        )),
        action(
            "arbitre.memory.search",
            "Searches the knowledge of one project, best match first.",
            vec![
                project_prop(),
                word("words", "Words to find.", false),
                many("kinds", "Only these classes."),
                word(
                    "concerns",
                    "Only knowledge about `<repo>:<path prefix>` or `gesture:<id>`.",
                    false,
                ),
                flag("include_withdrawn", "Withdrawn ones too."),
                many(
                    "states",
                    "Only knowledge in all of these states: `untyped`, `contradicted`, `to_recheck`, `confirmed`, `alerted`.",
                ),
                word("page", "Token of the next page.", false),
            ],
            vec![
                nested("results", "At most 20.", results.clone()),
                word("next", "Token of the next page.", false),
            ],
        ),
        action(
            "arbitre.memory.read",
            "Reads a piece of knowledge with every attestation and edge.",
            vec![project_prop(), word("id", "Knowledge id.", true)],
            read_props(),
        ),
        mutating(action(
            "arbitre.memory.withdraw",
            "Withdraws a piece of knowledge; traced, never erased.",
            vec![word("id", "Knowledge id.", true)],
            known("withdrawn"),
        )),
        mutating(action(
            "arbitre.memory.restore",
            "Brings a withdrawn piece of knowledge back.",
            vec![word("id", "Knowledge id.", true)],
            known("withdrawn"),
        )),
        mutating(action(
            "arbitre.memory.withdraw-edge",
            "Retires a typed edge; its attestation stays.",
            vec![word("id", "Edge id.", true)],
            known("retired"),
        )),
        action(
            "arbitre.memory.project.list",
            "Declared projects.",
            vec![],
            vec![nested(
                "projects",
                "Projects.",
                vec![
                    word("name", "Project name.", true),
                    word("environment", "employer or personal.", true),
                    prop("repos", "Repositories.", true, list(string(None))),
                    flag("readable", "Every repository is an existing directory."),
                ],
            )],
        ),
        pilot(action(
            "arbitre.memory.project.set",
            "Declares a project, its environment and repositories.",
            vec![
                word("name", "Project name.", true),
                prop(
                    "environment",
                    "employer or personal.",
                    true,
                    Schema::Enum(vec!["employer".into(), "personal".into()]),
                ),
                prop(
                    "repos",
                    "Repositories, none in another project.",
                    true,
                    list(string(None)),
                ),
            ],
            vec![word("name", "Project name.", true)],
        )),
        pilot(action(
            "arbitre.memory.project.remove",
            "Removes a project record; notes, epics and files stay.",
            vec![word("name", "Project name.", true)],
            vec![word("name", "Project name.", true)],
        )),
    ]
}

fn read_props() -> Vec<Property> {
    let fp = Schema::Object(vec![
        word("path", "Locator.", true),
        word(
            "fingerprint",
            "Git id; absent if the path was not in the copy.",
            false,
        ),
    ]);
    let attestation = vec![
        word("id", "Attestation id.", true),
        word("author", "Session, `user` or `cli`.", true),
        flag("verified", "Identity checked."),
        int("at", "Time, ms."),
        word("tool", "Declared tool.", false),
        word("revision", "Head of the copy at writing.", false),
        prop(
            "fingerprints",
            "Per cited path; absent outside a copy.",
            false,
            list(fp),
        ),
    ];
    let edge = vec![
        word("id", "Edge id.", true),
        word("name", "Relation.", true),
        word("from", "Source id.", true),
        word("to", "Target id or class.", true),
        flag("retired", "Retired."),
        flag("dangling", "The other end is withdrawn."),
        word("retired_by", "Who retired it.", false),
    ];
    let trace = vec![
        word("action", "withdrawn or restored.", true),
        word("by", "Who.", true),
        int("at", "Time, ms."),
    ];
    let mut out = summary_props();
    out.extend([
        word("project", "Project.", true),
        word("environment", "Environment copied at creation.", true),
        nested("attestations", "Oldest first.", attestation),
        nested("edges", "Active and retired.", edge),
        nested(
            "trace",
            "Withdrawals and restorations, oldest first.",
            trace,
        ),
    ]);
    out
}

pub(super) fn strings(input: &Value, key: &str) -> Vec<String> {
    let Value::Object(o) = input else {
        return Vec::new();
    };
    match o.get(key) {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|v| {
                if let Value::Str(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(super) fn truthy(input: &Value, key: &str) -> bool {
    matches!(input, Value::Object(o) if o.get(key) == Some(&Value::Bool(true)))
}

pub(super) fn s(x: &str) -> Value {
    Value::Str(x.into())
}

pub(super) fn list_of(xs: &[String]) -> Value {
    Value::List(xs.iter().map(|x| s(x)).collect())
}

/// Wraps an `ops` future: store futures are ready, a refusal keeps its own id.
pub(super) fn run<T>(fut: impl Future<Output = Result<T, Failure>>) -> Result<T, ActionError> {
    block_on(fut)?.map_err(map_item)
}

/// The caller's session when OpenArbitre launched it and its token matched (ST-38a). The pilot,
/// an unstarted identity or a build without `agents` give `None`; a wrong token is refused by
/// ST-38a (`identity_mismatch`).
pub(super) fn session(env: &Env<'_>) -> Result<Option<Proven>, ActionError> {
    let Some(c) = env.principal.session().map(String::from) else {
        return Ok(None);
    };
    if !ids(env.modules).contains(&"agents") {
        return Ok(None);
    }
    let view = ModuleStore::new(env.store, "agents", env.author, env.clock);
    block_on(proven(&view, Some(&c)))?
}

/// Author text and `verified` of a call: a proven session is itself, verified (RG-ST42-4.3); any
/// other session is itself, unverified (D-3); the pilot's interface is `user`, verified.
fn identity(caller: Option<String>, proven: bool, author: Author) -> (String, bool) {
    match (caller, author) {
        (Some(c), _) => (c, proven),
        (None, Author::UiUser) => ("user".into(), true),
        (None, Author::Assistant) => ("assistant".into(), false),
        (None, _) => ("cli".into(), false),
    }
}

pub(super) fn who(env: &Env<'_>) -> Result<(String, bool), ActionError> {
    let me = session(env)?;
    Ok(identity(
        env.principal.session().map(String::from),
        me.is_some(),
        env.author,
    ))
}

/// What a write tells beyond its own result: `reconcile: pending` when the questions are late.
pub(super) fn with_pending(mut fields: Vec<(&'static str, Value)>, ctx: &Ctx<'_>) -> Value {
    if ctx.pending.get() {
        fields.push(("reconcile", s("pending")));
    }
    object(fields)
}

/// Seed of the ids of one call: device, time, and random bytes so two calls never share one.
pub(super) fn seed(env: &Env<'_>) -> Result<String, ActionError> {
    let device = wait(env.store.device())?.hex();
    let mut r = [0u8; 6];
    getrandom::fill(&mut r)
        .map_err(|_| ActionError::tool_error("internal_error", "no random source"))?;
    let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{device}-{}-{hex}", env.clock.now()))
}

/// The scope of the call, as a project. A bound session (proven, ST-38a) has the project whose
/// repositories contain its own (RG-ST42-4.1); `global` or `global:<environment>` is the global
/// scope (RG-ST55-1.1). `reach::allowed` decides what a bound session may use (RG-ST55-2.1); anyone
/// else names one scope, and the declared projects are listed when it is absent or unknown.
pub(super) fn project_of(
    input: &Value,
    env: &Env<'_>,
    access: Access,
) -> Result<Project, ActionError> {
    let all = wait(ops::projects(env.store))?;
    let named = text(input, "project");
    let me = session(env)?;
    let reads_all = me.as_ref().is_some_and(|m| m.reads_all);
    let own = match me {
        Some(me) if !reads_all => Some(
            all.iter()
                .find(|p| p.repos.iter().any(|r| same_dir(r, &me.repo)))
                .cloned()
                .ok_or_else(|| {
                    ActionError::refusal(
                        "memory_no_project",
                        "the repository of this session belongs to no declared project",
                    )
                })?,
        ),
        _ => None,
    };
    let target = match (named, &own) {
        (Some(n), _) if n == GLOBAL || n.starts_with("global:") => {
            let environment = match (n.strip_prefix("global:"), &own) {
                (Some(e), _) => e,
                (None, Some(o)) => o.environment.as_str(),
                (None, None) => "",
            };
            if !ENVIRONMENTS.contains(&environment) {
                return Err(ActionError::refusal(
                    "memory_invalid",
                    "name the environment: global:employer or global:personal",
                ));
            }
            let repos = all
                .iter()
                .filter(|p| p.environment == environment)
                .flat_map(|p| p.repos.clone())
                .collect();
            Project::global(environment, repos)
        }
        (None, Some(o)) => o.clone(),
        (Some(n), Some(o)) if n == o.name => o.clone(),
        (Some(n), Some(_)) => Project {
            name: n.into(),
            environment: String::new(),
            repos: Vec::new(),
        },
        (None, None) => {
            return Err(ActionError::refusal(
                "memory_scope_required",
                format!("name the project; declared: [{}]", listed(&all)),
            ));
        }
        (Some(n), None) => all.iter().find(|p| p.name == n).cloned().ok_or_else(|| {
            ActionError::refusal(
                "memory_project_unknown",
                format!("no project {n:?}; declared: [{}]", listed(&all)),
            )
        })?,
    };
    if reads_all {
        everywhere(&target.scope(), access)?;
    } else {
        allowed(
            own.as_ref().map(Project::scope).as_ref(),
            &target.scope(),
            access,
        )?;
    }
    Ok(target)
}

/// Names a caller may give: the declared projects and the two global scopes.
fn listed(all: &[Project]) -> String {
    all.iter()
        .map(|p| p.name.as_str())
        .chain(["global:employer", "global:personal"])
        .collect::<Vec<_>>()
        .join(", ")
}

/// The same directory by canonical path (symlinks, trailing slash); otherwise the same text.
pub(super) fn same_dir(a: &str, b: &str) -> bool {
    match (Path::new(a).canonicalize(), Path::new(b).canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Revision and fingerprints of the caller's copy: a bound session's own copy (absent once the
/// copy is removed), otherwise the working copy of the current directory when it is a repository
/// of the project; never guessed (RG-ST42-4.1, DA F-6).
pub(super) fn evidence(
    project: &Project,
    locators: &[Locator],
    me: Option<&Proven>,
) -> (Option<String>, Option<Fingerprints>) {
    let (top, repo) = match me {
        Some(m) => (
            Path::new(&m.copy).is_dir().then(|| m.copy.clone()),
            project.repos.iter().find(|r| same_dir(r, &m.repo)),
        ),
        None => here(project),
    };
    let (Some(top), Some(repo)) = (top, repo) else {
        return (None, None);
    };
    let revision = block_on(Git.head(&top)).ok().and_then(Result::ok);
    let cited: Vec<(String, String)> = locators
        .iter()
        .filter_map(|l| match l {
            Locator::File { repo: r, path } if r == repo => Some((l.text(), path.clone())),
            _ => None,
        })
        .collect();
    let paths: Vec<String> = cited.iter().map(|(_, p)| p.clone()).collect();
    // ponytail: one id per cited file, so any change in it marks every knowledge citing it "to
    // recheck"; a finer grain (range, symbol) is BL-5, to design once ST-42 shows the noise.
    let got = block_on(Git.fingerprints(&top, &Place::Copy(top.clone()), &paths))
        .ok()
        .and_then(Result::ok);
    let prints = got.map(|m| {
        cited
            .into_iter()
            .map(|(text, path)| (text, m.get(&path).cloned().flatten()))
            .collect()
    });
    (revision, prints)
}

/// The working copy of the current directory and the repository entry of the project it is.
fn here(project: &Project) -> (Option<String>, Option<&String>) {
    let top = std::env::current_dir()
        .ok()
        .and_then(|d| d.to_str().map(String::from))
        .and_then(|cwd| Git::toplevel(&cwd));
    let name = top
        .as_deref()
        .and_then(|t| Path::new(t).file_name())
        .and_then(|n| n.to_str());
    let repo = top.as_deref().and_then(|t| {
        project
            .repos
            .iter()
            .find(|r| same_dir(r, t) || Some(r.as_str()) == name)
    });
    (top, repo)
}

pub(super) fn attestation(
    input: &Value,
    env: &Env<'_>,
    project: &Project,
    locators: &[Locator],
) -> Result<Attest, ActionError> {
    let me = session(env)?;
    let (author, verified) = identity(
        env.principal.session().map(String::from),
        me.is_some(),
        env.author,
    );
    let (revision, fingerprints) = evidence(project, locators, me.as_ref());
    Ok(Attest {
        author,
        verified,
        tool: text(input, "tool").map(String::from),
        revision,
        fingerprints,
    })
}

/// Reads the fingerprints of a batch of results at the reader's place, once per repository
/// (RG-ST42-3.1): a proven session sees the copy of its own repository, anyone else the default
/// branch; a repository that cannot be read leaves its paths unreadable, never up to date.
fn freshness(me: Option<&Proven>, batch: &[&Summary]) -> Vec<Freshness> {
    let mut wanted: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for s in batch {
        for (repo, path) in s.paths.iter().filter_map(|p| split_key(p)) {
            wanted.entry(repo).or_default().insert(path);
        }
    }
    let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
    for (repo, paths) in wanted {
        let list: Vec<String> = paths.iter().map(|p| (*p).into()).collect();
        let place = match me {
            Some(m) if same_dir(&m.repo, repo) => Place::Copy(m.copy.clone()),
            _ => Place::Default,
        };
        let got = Path::new(repo)
            .is_dir()
            .then(|| block_on(Git.fingerprints(repo, &place, &list)).ok())
            .flatten()
            .and_then(Result::ok);
        for p in list {
            let at = match &got {
                None => Seen::Unreadable,
                Some(m) => m
                    .get(&p)
                    .cloned()
                    .flatten()
                    .map_or(Seen::Absent, Seen::Print),
            };
            seen.insert(format!("{repo}:{p}"), at);
        }
    }
    batch
        .iter()
        .map(|s| {
            let was = s.last.as_ref().and_then(|a| a.fingerprints.as_ref());
            to_recheck(&s.paths, was, &seen)
        })
        .collect()
}

fn summary_row(x: &Summary) -> Value {
    let mut r = vec![
        ("id", s(&x.id)),
        ("statement", s(&x.statement)),
        ("kinds", list_of(&x.kinds)),
        (
            "verified",
            Value::Bool(x.last.as_ref().is_some_and(|a| a.verified)),
        ),
        ("untyped", Value::Bool(x.untyped)),
        ("withdrawn", Value::Bool(x.withdrawn)),
        (
            "freshness",
            s(x.freshness.map_or("to_recheck", |f| f.as_str())),
        ),
        ("contradicted", s(if x.contradicted { "yes" } else { "no" })),
        ("confirmed", Value::Bool(x.confirmed)),
    ];
    if let Some(a) = &x.last {
        r.push(("author", s(&a.author)));
    }
    if let Some(Freshness::ToRecheck(why)) = x.freshness {
        r.push(("freshness_reason", s(why.as_str())));
    }
    if let Some(q) = &x.question {
        r.push(("question", s(q)));
    }
    if let Some(a) = x.alert {
        r.push(("alert", s(a.as_str())));
        r.push(("alert_seen", Value::Bool(x.alert_seen)));
    }
    object(r)
}

/// A locator of the scope; a session belongs to a project, so the global scope cites none (RG-ST55-1.3).
fn locator(text: &str, project: &Project) -> Result<Locator, ActionError> {
    match Locator::parse(text, &project.repos)? {
        Locator::Session(_) if project.name == GLOBAL => Err(ActionError::refusal(
            "memory_locator_invalid",
            "a global note cites no session",
        )),
        l => Ok(l),
    }
}

fn assert_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Write)?;
    let kinds = validate::kinds(&strings(input, "kinds"))?;
    let statement = validate::statement(text(input, "statement").unwrap_or_default())?;
    let concerns = strings(input, "concerns")
        .iter()
        .map(|t| locator(t, &project))
        .collect::<Result<Vec<_>, _>>()?;
    let links = strings(input, "links")
        .iter()
        .map(|l| {
            l.split_once(':')
                .map(|(n, t)| (n.to_string(), t.to_string()))
                .ok_or_else(|| ActionError::refusal("memory_invalid", "a link is `<name>:<id>`"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let req = AssertReq {
        kinds,
        statement: statement.clone(),
        concerns: concerns.clone(),
        links,
        attest: attestation(input, env, &project, &concerns)?,
    };
    let seed = seed(env)?;
    let ctx = Ctx::new(env.clock, env.author, &seed);
    let id = run(ops::assert(env.store, &ctx, &project, &req))?;
    let scope = project.scope();
    let near = block_on(ops::neighbours(env.store, &scope, &statement, &id))?;
    let view = run(ops::read(env.store, &scope, &id))?;
    Ok(with_pending(
        vec![
            ("id", s(&id)),
            ("untyped", Value::Bool(view.summary.untyped)),
            (
                "neighbours",
                Value::List(near.iter().map(summary_row).collect()),
            ),
        ],
        &ctx,
    ))
}

fn classify_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Write)?;
    let loc = locator(text(input, "locator").unwrap_or_default(), &project)?;
    let attest = attestation(input, env, &project, std::slice::from_ref(&loc))?;
    let seed = seed(env)?;
    let ctx = Ctx::new(env.clock, env.author, &seed);
    let class = text(input, "class").unwrap_or_default();
    let (id, changed) = run(ops::classify(
        env.store, &ctx, &project, &loc, class, &attest,
    ))?;
    Ok(with_pending(
        vec![("id", s(&id)), ("changed", Value::Bool(changed))],
        &ctx,
    ))
}

fn search_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Read)?;
    let states = strings(input, "states")
        .iter()
        .map(|n| {
            State::parse(n).ok_or_else(|| {
                ActionError::refusal(
                    "memory_state_unavailable",
                    format!("{n:?} is not a state: untyped, contradicted, to_recheck, confirmed, alerted"),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let concerns = match text(input, "concerns") {
        None => None,
        Some(c) => {
            let (repo, prefix) = c.split_once(':').unwrap_or((c, ""));
            // `gesture:<id>`: the id has no `/`, so the component-wise prefix match is equality
            if repo == "gesture" {
                Locator::parse(c, &[])?;
            } else {
                if !project.repos.iter().any(|r| r == repo) {
                    return Err(ActionError::refusal(
                        "memory_repo_outside_project",
                        format!("{repo:?} is not a repository of the project"),
                    ));
                }
                if !valid_path(prefix) {
                    return Err(ActionError::refusal(
                        "memory_locator_invalid",
                        "the path prefix is not a clean relative path",
                    ));
                }
            }
            Some((repo.to_string(), prefix.to_string()))
        }
    };
    let q = Search {
        words: text(input, "words").unwrap_or_default().into(),
        kinds: strings(input, "kinds"),
        concerns,
        include_withdrawn: truthy(input, "include_withdrawn"),
        states,
        page: text(input, "page").map(String::from),
    };
    let me = session(env)?;
    let fresh = |b: &[&Summary]| freshness(me.as_ref(), b);
    let found = run(ops::search_with(env.store, &project.scope(), &q, &fresh))?;
    let mut out = vec![(
        "results",
        Value::List(found.results.iter().map(summary_row).collect()),
    )];
    if let Some(n) = &found.next {
        out.push(("next", s(n)));
    }
    Ok(object(out))
}

fn view_value(v: &View) -> Value {
    let rows = |xs: Vec<Value>| Value::List(xs);
    let attestations = v.attestations.iter().map(|a| {
        let mut r = vec![
            ("id", s(&a.id)),
            ("author", s(&a.attest.author)),
            ("verified", Value::Bool(a.attest.verified)),
            ("at", Value::Int(i64::try_from(a.at).unwrap_or(i64::MAX))),
        ];
        for (k, x) in [("tool", &a.attest.tool), ("revision", &a.attest.revision)] {
            if let Some(x) = x {
                r.push((k, s(x)));
            }
        }
        if let Some(f) = &a.attest.fingerprints {
            let one = |(p, fp): (&String, &Option<String>)| {
                let mut o = vec![("path", s(p))];
                if let Some(fp) = fp {
                    o.push(("fingerprint", s(fp)));
                }
                object(o)
            };
            r.push(("fingerprints", Value::List(f.iter().map(one).collect())));
        }
        object(r)
    });
    let edges = v.edges.iter().map(|e| {
        let mut r = vec![
            ("id", s(&e.edge.id)),
            ("name", s(&e.edge.name)),
            ("from", s(&e.edge.from)),
            ("to", s(&e.edge.to)),
            ("retired", Value::Bool(e.edge.retired)),
            ("dangling", Value::Bool(e.dangling)),
        ];
        if let Some(by) = &e.edge.retired_by {
            r.push(("retired_by", s(by)));
        }
        object(r)
    });
    let trace = v.trace.iter().map(|t| {
        object([
            (
                "action",
                s(if t.withdrawn { "withdrawn" } else { "restored" }),
            ),
            ("by", s(&t.by)),
            ("at", Value::Int(i64::try_from(t.at).unwrap_or(i64::MAX))),
        ])
    });
    let Value::Object(mut o) = summary_row(&v.summary) else {
        unreachable!("a summary row is an object")
    };
    o.insert("project".into(), s(&v.scope.project));
    o.insert("environment".into(), s(&v.scope.environment));
    o.insert("attestations".into(), rows(attestations.collect()));
    o.insert("edges".into(), rows(edges.collect()));
    o.insert("trace".into(), rows(trace.collect()));
    Value::Object(o)
}

fn read_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Read)?;
    let id = text(input, "id").unwrap_or_default();
    let me = session(env)?;
    let fresh = |b: &[&Summary]| freshness(me.as_ref(), b);
    let view = run(ops::read_with(env.store, &project.scope(), id, &fresh))?;
    Ok(view_value(&view))
}

/// `withdraw`, `restore` and `withdraw-edge`: one write each, by the caller's identity; a bound
/// session acts on its project's records only (ST-42b).
fn trace_action(name: &str, input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let id = text(input, "id").unwrap_or_default();
    if session(env)?.is_some() {
        let scope = project_of(input, env, Access::Write)?.scope();
        let edge = name == "arbitre.memory.withdraw-edge";
        run(ops::in_scope(env.store, &scope, id, edge))?;
    }
    let (by, _) = who(env)?;
    let ctx = Ctx::new(env.clock, env.author, "");
    let (key, state) = match name {
        "arbitre.memory.withdraw" => (
            "withdrawn",
            run(ops::withdraw(env.store, &ctx, id, &by, true)).map(|()| true),
        ),
        "arbitre.memory.restore" => (
            "withdrawn",
            run(ops::withdraw(env.store, &ctx, id, &by, false)).map(|()| false),
        ),
        _ => (
            "retired",
            run(ops::withdraw_edge(env.store, &ctx, id, &by)).map(|()| true),
        ),
    };
    Ok(with_pending(
        vec![("id", s(id)), (key, Value::Bool(state?))],
        &ctx,
    ))
}

fn project_list(env: &Env<'_>) -> Result<Value, ActionError> {
    let mut all = wait(ops::projects(env.store))?;
    if let Some(me) = session(env)?.filter(|m| !m.reads_all) {
        all.retain(|p| p.repos.iter().any(|r| same_dir(r, &me.repo)));
    }
    let rows = all.iter().map(|p| {
        object([
            ("name", s(&p.name)),
            ("environment", s(&p.environment)),
            ("repos", list_of(&p.repos)),
            (
                "readable",
                Value::Bool(p.repos.iter().all(|r| Path::new(r).is_dir())),
            ),
        ])
    });
    Ok(object([("projects", Value::List(rows.collect()))]))
}

fn project_set(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let name = text(input, "name").unwrap_or_default();
    let environment = text(input, "environment").unwrap_or_default();
    let ctx = Ctx::new(env.clock, env.author, "");
    run(ops::set_project(
        env.store,
        &ctx,
        name,
        environment,
        &strings(input, "repos"),
    ))?;
    Ok(object([("name", s(name))]))
}

fn project_remove(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let name = text(input, "name").unwrap_or_default();
    let ctx = Ctx::new(env.clock, env.author, "");
    run(ops::remove_project(env.store, &ctx, name))?;
    Ok(object([("name", s(name))]))
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.memory.assert" => assert_action(&input, env),
        "arbitre.memory.classify" => classify_action(&input, env),
        "arbitre.memory.search" => search_action(&input, env),
        "arbitre.memory.read" => read_action(&input, env),
        "arbitre.memory.project.list" => project_list(env),
        "arbitre.memory.project.set" => project_set(&input, env),
        "arbitre.memory.project.remove" => project_remove(&input, env),
        _ => trace_action(name, &input, env),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_verified_only_when_proven_the_pilot_interface_is_user_and_verified() {
        // D-3 and RG-ST42-4.3: `verified` is true for the pilot and for a proven session.
        let s = |c: &str, proven, a| identity(Some(c.into()), proven, a);
        let unproven = ("sess-1".to_string(), false);
        assert_eq!(s("sess-1", false, Author::Assistant), unproven);
        assert_eq!(s("sess-1", false, Author::UiUser), unproven);
        assert_eq!(
            s("sess-1", true, Author::Assistant),
            ("sess-1".to_string(), true)
        );
        assert_eq!(
            identity(None, false, Author::UiUser),
            ("user".to_string(), true)
        );
        assert_eq!(
            identity(None, false, Author::Assistant),
            ("assistant".to_string(), false)
        );
        assert_eq!(
            identity(None, false, Author::CliUser),
            ("cli".to_string(), false)
        );
    }

    #[test]
    fn the_project_actions_are_the_only_pilot_only_memory_actions() {
        let all = descriptors();
        let names = |keep: &dyn Fn(&ActionDescriptor) -> bool| -> Vec<String> {
            all.iter()
                .filter(|a| keep(a))
                .map(|a| a.name.clone())
                .collect()
        };
        assert_eq!(
            names(&|a| a.pilot_only),
            [
                "arbitre.memory.project.set",
                "arbitre.memory.project.remove"
            ]
        );
        assert_eq!(
            names(&|a| a.mutating),
            [
                "arbitre.memory.assert",
                "arbitre.memory.classify",
                "arbitre.memory.withdraw",
                "arbitre.memory.restore",
                "arbitre.memory.withdraw-edge",
                "arbitre.memory.project.set",
                "arbitre.memory.project.remove"
            ]
        );
    }

    fn sh(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .expect("git");
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    /// A clone with one committed file.
    fn clone(tag: &str, file: &str, content: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("arbitre-fresh-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        sh(&dir, &["init", "-q", "-b", "main"]);
        for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
            sh(&dir, &["config", k, v]);
        }
        std::fs::write(dir.join(file), content).unwrap();
        sh(&dir, &["add", "."]);
        sh(&dir, &["commit", "-q", "-m", "one"]);
        dir
    }

    fn knowledge_about(paths: &[(&str, &str)]) -> Summary {
        Summary {
            id: "k".into(),
            statement: "s".into(),
            kinds: vec![],
            last: Some(Attest {
                author: "s".into(),
                verified: false,
                tool: None,
                revision: None,
                fingerprints: Some(
                    paths
                        .iter()
                        .map(|(p, f)| ((*p).to_string(), Some((*f).to_string())))
                        .collect(),
                ),
            }),
            untyped: false,
            withdrawn: false,
            paths: paths.iter().map(|(p, _)| (*p).to_string()).collect(),
            freshness: None,
            contradicted: false,
            question: None,
            confirmed: false,
            alert: None,
            alert_seen: false,
        }
    }

    #[test]
    fn a_proven_session_reads_its_own_copy_and_the_other_repositories_at_the_default_branch() {
        // rows 31, 36 (K-9)
        let a = clone("a", "a.txt", "one");
        let b = clone("b", "b.txt", "bee");
        let copy = a.with_extension("copy");
        sh(
            &a,
            &["worktree", "add", "-q", "-b", "wip", copy.to_str().unwrap()],
        );
        std::fs::write(copy.join("a.txt"), "edited").unwrap();
        sh(&copy, &["add", "a.txt"]);
        let in_copy = sh(&copy, &["rev-parse", ":a.txt"]);
        let b_blob = sh(&b, &["rev-parse", "HEAD:b.txt"]);
        let (ka, kb) = (
            format!("{}:a.txt", a.display()),
            format!("{}:b.txt", b.display()),
        );
        let k = knowledge_about(&[(&ka, &in_copy), (&kb, &b_blob)]);
        let me = Proven {
            repo: a.display().to_string(),
            copy: copy.display().to_string(),
            reads_all: false,
        };
        let seen = |m: Option<&Proven>| freshness(m, &[&k])[0];
        assert_eq!(
            seen(Some(&me)),
            Freshness::UpToDate,
            "its copy, and B by default"
        );
        assert_eq!(
            seen(None),
            Freshness::ToRecheck(arbitre_memory::fresh::Reason::Different),
            "a sibling reads A at the default branch"
        );
    }
}
