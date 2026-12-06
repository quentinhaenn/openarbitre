//! Foundation `arbitre.project.list`: requests and sessions grouped by project, derived at
//! reading (ST-49 RG-ST49-1.1 to 4.1; `docs/decisions/ST-49-project.md`). The rule lives in
//! `arbitre_memory::membership`; this file reads the facts and renders.

use std::cell::RefCell;
use std::collections::BTreeMap;

use arbitre_core::{ActionDescriptor, ActionError, ModuleStore, Schema, Value};
use arbitre_memory::membership::{self, Basis, Bucket, Request, Session};
use arbitre_memory::ops;
use arbitre_memory::record::Project;

use super::memory::{same_dir, session};
use super::{Env, action, enabled, ids, list, object, prop, string};
use crate::modules::agents::{session_facts, waiting};
use crate::store::{block_on, wait};

pub const NAME: &str = "arbitre.project.list";

fn flag(n: &str, d: &str) -> arbitre_core::Property {
    prop(n, d, true, Schema::Boolean)
}

fn count(n: &str, d: &str) -> arbitre_core::Property {
    let schema = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    prop(n, d, true, schema)
}

fn bucket_props() -> Vec<arbitre_core::Property> {
    let id = || prop("id", "Id.", true, string(None));
    let requests = Schema::Object(vec![
        id(),
        prop("basis", "proven or declared.", true, string(None)),
        flag("critical", "Matches critical_targets."),
    ]);
    vec![
        count("waiting", "Requests waiting for the pilot."),
        count("critical", "Of them, the critical ones."),
        count("sessions_live", "Live sessions."),
        prop("requests", "Waiting requests.", true, list(requests)),
        prop(
            "sessions",
            "Started sessions.",
            true,
            list(Schema::Object(vec![id()])),
        ),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let mut project = vec![
        prop("name", "Project name.", true, string(None)),
        prop("environment", "employer or personal.", true, string(None)),
        prop("repos", "Repositories.", true, list(string(None))),
    ];
    project.extend(bucket_props());
    vec![action(
        NAME,
        "Projects with their waiting requests and sessions; what has no project is `unassigned`.",
        vec![],
        vec![
            prop("projects", "Projects.", true, list(Schema::Object(project))),
            prop(
                "unassigned",
                "Requests and sessions of no project, when there are any.",
                false,
                Schema::Object(bucket_props()),
            ),
            prop("reason", "Why `projects` is empty.", false, string(None)),
        ],
    )]
}

/// Facts the grouping is made of, with the critical flag by request id.
struct Facts {
    requests: Vec<Request>,
    critical: BTreeMap<String, bool>,
    sessions: Vec<Session>,
    live: BTreeMap<String, bool>,
}

fn facts(env: &Env<'_>) -> Result<Facts, ActionError> {
    let mut f = Facts {
        requests: Vec::new(),
        critical: BTreeMap::new(),
        sessions: Vec::new(),
        live: BTreeMap::new(),
    };
    if !ids(env.modules).contains(&"agents") || !enabled(env.store, env.modules)?.contains("agents")
    {
        return Ok(f);
    }
    let view = ModuleStore::new(env.store, "agents", env.author, env.clock);
    let sessions = block_on(session_facts(&view, env.clock.now()))??;
    for r in block_on(waiting(&view))?? {
        let named = sessions.iter().find(|s| s.id == r.session);
        f.critical.insert(r.id.clone(), r.critical);
        f.requests.push(Request {
            id: r.id,
            verified: r.verified,
            session_repo: named.map(|s| s.repo.clone()),
            declared_repo: r.repo,
        });
    }
    for s in sessions {
        f.live.insert(s.id.clone(), s.live);
        f.sessions.push(Session {
            id: s.id,
            repo: s.repo,
        });
    }
    Ok(f)
}

fn render(b: &Bucket, f: &Facts) -> Vec<(&'static str, Value)> {
    let critical = |id: &str| f.critical.get(id).copied().unwrap_or(false);
    let rows = b.requests.iter().map(|(id, basis)| {
        let basis = match basis {
            Basis::Proven => "proven",
            Basis::Declared => "declared",
        };
        object([
            ("id", Value::Str(id.clone())),
            ("basis", Value::Str(basis.into())),
            ("critical", Value::Bool(critical(id))),
        ])
    });
    let live = b
        .sessions
        .iter()
        .filter(|s| f.live.get(*s).copied().unwrap_or(false))
        .count();
    let sessions = b
        .sessions
        .iter()
        .map(|id| object([("id", Value::Str(id.clone()))]));
    vec![
        ("waiting", Value::Int(b.requests.len() as i64)),
        (
            "critical",
            Value::Int(b.requests.iter().filter(|r| critical(&r.0)).count() as i64),
        ),
        ("sessions_live", Value::Int(live as i64)),
        ("requests", Value::List(rows.collect())),
        ("sessions", Value::List(sessions.collect())),
    ]
}

pub fn execute(_name: &str, _input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let mut all: Vec<Project> = wait(ops::projects(env.store))?;
    all.sort_by(|a, b| a.name.cmp(&b.name));
    let bound = session(env)?;
    // One canonical-path check per distinct pair of texts, not per request.
    let seen = RefCell::new(BTreeMap::new());
    let same = |a: &str, b: &str| {
        *seen
            .borrow_mut()
            .entry((a.to_string(), b.to_string()))
            .or_insert_with(|| same_dir(a, b))
    };
    if let Some(me) = &bound {
        let own = membership::owner(&all, &me.repo, &same).cloned();
        all = own.into_iter().collect();
    }
    let f = facts(env)?;
    let buckets = membership::partition(&all, &f.requests, &f.sessions, &same);
    let rows = all.iter().map(|p| {
        let mut row = vec![
            ("name", Value::Str(p.name.clone())),
            ("environment", Value::Str(p.environment.clone())),
            (
                "repos",
                Value::List(p.repos.iter().cloned().map(Value::Str).collect()),
            ),
        ];
        row.extend(render(&buckets.by_project[&p.name], &f));
        object(row)
    });
    let mut out = vec![("projects", Value::List(rows.collect()))];
    let alone = buckets.unassigned == Bucket::default();
    if bound.is_none() && !alone {
        out.push(("unassigned", object(render(&buckets.unassigned, &f))));
    }
    if all.is_empty() {
        let why = if bound.is_some() {
            "no_project_for_this_repository"
        } else {
            "no_project_declared"
        };
        out.push(("reason", Value::Str(why.into())));
    }
    Ok(object(out))
}
