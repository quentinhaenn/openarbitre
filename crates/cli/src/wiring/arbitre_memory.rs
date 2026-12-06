//! Foundation `arbitre.memory.*`: shared memory for sessions (ST-41 specs RG-ST41-1.1 to 5.1;
//! `docs/decisions/ST-41-memory.md`). Rules and stored formats: `arbitre-memory`; here the
//! surfaces, the identity and evidence of the caller, and the text index of the store.

use std::path::Path;

use arbitre_core::{
    ActionDescriptor, ActionError, Author, Place, Property, Repo, Schema, Store, Value,
};
use arbitre_memory::key::{Locator, valid_path};
use arbitre_memory::ops::{self, AssertReq, Ctx, Failure, Search, Summary, View};
use arbitre_memory::record::{Attest, Fingerprints, Project};
use arbitre_memory::{validate, vocab};
use arbitre_sources::git::Git;

use super::{Env, action, list, mutating, object, prop, string, text};
use crate::store::{block_on, map_item, wait};

const NOT_EVALUATED: &str = "not_evaluated";

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

fn word(name: &str, description: &str, required: bool) -> Property {
    prop(name, description, required, string(None))
}

/// A list input: never required on the command line, always present in the input (catalogue rule).
fn many(name: &str, description: &str) -> Property {
    prop(name, description, true, list(string(None)))
}

fn flag(name: &str, description: &str) -> Property {
    prop(name, description, true, Schema::Boolean)
}

fn int(name: &str, description: &str) -> Property {
    let schema = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    prop(name, description, true, schema)
}

fn project_prop() -> Property {
    word(
        "project",
        "Project of the memory; required, the projects are listed if absent.",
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
        word("freshness", "`not_evaluated` until ST-42.", true),
        word("contradicted", "`not_evaluated` until ST-42.", true),
    ]
}

fn nested(name: &str, description: &str, props: Vec<Property>) -> Property {
    prop(name, description, true, list(Schema::Object(props)))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let known = |o: &str| {
        vec![
            word("id", "Knowledge id.", true),
            flag(o, "State after the call."),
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
                many("concerns", "`<repo>:<path>` or `session:<id>` it is about."),
                many("links", "Typed edges `<name>:<knowledge id>`."),
                word("tool", "Declared tool of the author.", false),
            ],
            vec![
                word("id", "Knowledge id.", true),
                flag("untyped", "Outside the base vocabulary."),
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
                    "Only knowledge about `<repo>:<path prefix>`.",
                    false,
                ),
                flag("include_withdrawn", "Withdrawn ones too."),
                word(
                    "state",
                    "Reserved: `to_recheck`, `contradicted`, `confirmed` need ST-42.",
                    false,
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
        action(
            "arbitre.memory.vocabulary",
            "The base vocabulary: classes and relations, frozen.",
            vec![],
            vec![
                int("vocabulary_version", "Vocabulary version."),
                prop("kinds", "Classes.", true, list(string(None))),
                nested(
                    "relations",
                    "Relations.",
                    vec![
                        word("name", "Relation name.", true),
                        word("domain", "Classes of the source.", true),
                        word("codomain", "Classes of the target.", true),
                        flag("single_valued", "At most one value."),
                    ],
                ),
                flag("frozen", "Entries cannot change in this version."),
                prop("refused", "Refused names.", true, list(string(None))),
            ],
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
        word(
            "alert",
            "`user_knowledge_withdrawn` when a session withdrew what a user attested.",
            false,
        ),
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

fn strings(input: &Value, key: &str) -> Vec<String> {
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

fn truthy(input: &Value, key: &str) -> bool {
    matches!(input, Value::Object(o) if o.get(key) == Some(&Value::Bool(true)))
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn list_of(xs: &[String]) -> Value {
    Value::List(xs.iter().map(|x| s(x)).collect())
}

/// Wraps an `ops` future: store futures are ready, a refusal keeps its own id.
fn run<T>(fut: impl Future<Output = Result<T, Failure>>) -> Result<T, ActionError> {
    block_on(fut)?.map_err(map_item)
}

/// Author text and `verified` of a call: a session is itself, unverified until ST-38a (D-3);
/// the pilot's interface is `user`, verified.
fn identity(caller: Option<String>, author: Author) -> (String, bool) {
    match (caller, author) {
        (Some(c), _) => (c, false),
        (None, Author::UiUser) => ("user".into(), true),
        (None, Author::Assistant) => ("assistant".into(), false),
        (None, _) => ("cli".into(), false),
    }
}

/// Seed of the ids of one call: device, time, and random bytes so two calls never share one.
fn seed(env: &Env<'_>) -> Result<String, ActionError> {
    let device = wait(env.store.device())?.hex();
    let mut r = [0u8; 6];
    getrandom::fill(&mut r)
        .map_err(|_| ActionError::tool_error("internal_error", "no random source"))?;
    let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{device}-{}-{hex}", env.clock.now()))
}

/// The project named by the input; absent or unknown refuses and lists the projects.
fn project_of(input: &Value, env: &Env<'_>) -> Result<Project, ActionError> {
    let all = wait(ops::projects(env.store))?;
    let names = all
        .iter()
        .map(|p| p.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match text(input, "project") {
        None => Err(ActionError::refusal(
            "memory_scope_required",
            format!("name the project; declared: [{names}]"),
        )),
        Some(n) => all.into_iter().find(|p| p.name == n).ok_or_else(|| {
            ActionError::refusal(
                "memory_project_unknown",
                format!("no project {n:?}; declared: [{names}]"),
            )
        }),
    }
}

/// Revision and fingerprints of the caller's copy: the working copy of the current directory
/// when it is a repository of the project; otherwise absent, never guessed (DA F-6).
fn evidence(project: &Project, locators: &[Locator]) -> (Option<String>, Option<Fingerprints>) {
    let Some(cwd) = std::env::current_dir()
        .ok()
        .and_then(|d| d.to_str().map(String::from))
    else {
        return (None, None);
    };
    let Some(top) = Git::toplevel(&cwd) else {
        return (None, None);
    };
    let name = Path::new(&top).file_name().and_then(|n| n.to_str());
    let Some(repo) = project
        .repos
        .iter()
        .find(|r| **r == top || Some(r.as_str()) == name)
    else {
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

fn attestation(input: &Value, env: &Env<'_>, project: &Project, locators: &[Locator]) -> Attest {
    let (author, verified) = identity(crate::call::caller(), env.author);
    let (revision, fingerprints) = evidence(project, locators);
    Attest {
        author,
        verified,
        tool: text(input, "tool").map(String::from),
        revision,
        fingerprints,
    }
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
        ("freshness", s(NOT_EVALUATED)),
        ("contradicted", s(NOT_EVALUATED)),
    ];
    if let Some(a) = &x.last {
        r.push(("author", s(&a.author)));
    }
    object(r)
}

fn assert_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env)?;
    let kinds = validate::kinds(&strings(input, "kinds"))?;
    let statement = validate::statement(text(input, "statement").unwrap_or_default())?;
    let concerns = strings(input, "concerns")
        .iter()
        .map(|t| Locator::parse(t, &project.repos))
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
        attest: attestation(input, env, &project, &concerns),
    };
    let seed = seed(env)?;
    let ctx = Ctx {
        clock: env.clock,
        author: env.author,
        seed: &seed,
    };
    let id = run(ops::assert(env.store, &ctx, &project, &req))?;
    let scope = project.scope();
    let near = block_on(ops::neighbours(env.store, &scope, &statement, &id))?;
    let view = run(ops::read(env.store, &scope, &id))?;
    Ok(object([
        ("id", s(&id)),
        ("untyped", Value::Bool(view.summary.untyped)),
        (
            "neighbours",
            Value::List(near.iter().map(summary_row).collect()),
        ),
    ]))
}

fn classify_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env)?;
    let loc = Locator::parse(text(input, "locator").unwrap_or_default(), &project.repos)?;
    let attest = attestation(input, env, &project, std::slice::from_ref(&loc));
    let seed = seed(env)?;
    let ctx = Ctx {
        clock: env.clock,
        author: env.author,
        seed: &seed,
    };
    let class = text(input, "class").unwrap_or_default();
    let (id, changed) = run(ops::classify(
        env.store, &ctx, &project, &loc, class, &attest,
    ))?;
    Ok(object([("id", s(&id)), ("changed", Value::Bool(changed))]))
}

fn search_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env)?;
    if text(input, "state").is_some() {
        return Err(ActionError::refusal(
            "memory_state_unavailable",
            "freshness, contradiction and confirmation are not evaluated yet (ST-42)",
        ));
    }
    let concerns = match text(input, "concerns") {
        None => None,
        Some(c) => {
            let (repo, prefix) = c.split_once(':').unwrap_or((c, ""));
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
            Some((repo.to_string(), prefix.to_string()))
        }
    };
    let q = Search {
        words: text(input, "words").unwrap_or_default().into(),
        kinds: strings(input, "kinds"),
        concerns,
        include_withdrawn: truthy(input, "include_withdrawn"),
        page: text(input, "page").map(String::from),
    };
    let found = run(ops::search(env.store, &project.scope(), &q))?;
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
    if v.alert {
        o.insert("alert".into(), s("user_knowledge_withdrawn"));
    }
    Value::Object(o)
}

fn read_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env)?;
    let id = text(input, "id").unwrap_or_default();
    let view = run(ops::read(env.store, &project.scope(), id))?;
    Ok(view_value(&view))
}

fn vocabulary_action() -> Value {
    let relations = vocab::RELATIONS.iter().map(|r| {
        object([
            ("name", s(r.name)),
            ("domain", s(&r.domain.text())),
            ("codomain", s(&r.codomain.text())),
            ("single_valued", Value::Bool(r.single_valued)),
        ])
    });
    object([
        ("vocabulary_version", Value::Int(i64::from(vocab::VERSION))),
        (
            "kinds",
            Value::List(vocab::KINDS.iter().map(|k| s(k)).collect()),
        ),
        ("relations", Value::List(relations.collect())),
        ("frozen", Value::Bool(true)),
        ("refused", Value::List(vec![])),
    ])
}

/// `withdraw`, `restore` and `withdraw-edge`: one write each, by the caller's identity.
fn trace_action(name: &str, input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let id = text(input, "id").unwrap_or_default();
    let (by, _) = identity(crate::call::caller(), env.author);
    let ctx = Ctx {
        clock: env.clock,
        author: env.author,
        seed: "",
    };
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
    Ok(object([("id", s(id)), (key, Value::Bool(state?))]))
}

fn project_list(env: &Env<'_>) -> Result<Value, ActionError> {
    let all = wait(ops::projects(env.store))?;
    let rows = all.iter().map(|p| {
        object([
            ("name", s(&p.name)),
            ("environment", s(&p.environment)),
            ("repos", list_of(&p.repos)),
        ])
    });
    Ok(object([("projects", Value::List(rows.collect()))]))
}

fn project_set(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let name = text(input, "name").unwrap_or_default();
    let environment = text(input, "environment").unwrap_or_default();
    let ctx = Ctx {
        clock: env.clock,
        author: env.author,
        seed: "",
    };
    run(ops::set_project(
        env.store,
        &ctx,
        name,
        environment,
        &strings(input, "repos"),
    ))?;
    Ok(object([("name", s(name))]))
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.memory.assert" => assert_action(&input, env),
        "arbitre.memory.classify" => classify_action(&input, env),
        "arbitre.memory.search" => search_action(&input, env),
        "arbitre.memory.read" => read_action(&input, env),
        "arbitre.memory.vocabulary" => Ok(vocabulary_action()),
        "arbitre.memory.project.list" => project_list(env),
        "arbitre.memory.project.set" => project_set(&input, env),
        _ => trace_action(name, &input, env),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_itself_and_unverified_the_pilot_interface_is_user_and_verified() {
        // D-3: `verified` is true for the pilot only, until ST-38a.
        let s = |c: &str, a| identity(Some(c.into()), a);
        assert_eq!(
            s("sess-1", Author::Assistant),
            ("sess-1".to_string(), false)
        );
        assert_eq!(s("sess-1", Author::UiUser), ("sess-1".to_string(), false));
        assert_eq!(identity(None, Author::UiUser), ("user".to_string(), true));
        assert_eq!(
            identity(None, Author::Assistant),
            ("assistant".to_string(), false)
        );
        assert_eq!(identity(None, Author::CliUser), ("cli".to_string(), false));
    }

    #[test]
    fn project_set_is_the_only_pilot_only_memory_action() {
        let all = descriptors();
        let names = |keep: &dyn Fn(&ActionDescriptor) -> bool| -> Vec<String> {
            all.iter()
                .filter(|a| keep(a))
                .map(|a| a.name.clone())
                .collect()
        };
        assert_eq!(names(&|a| a.pilot_only), ["arbitre.memory.project.set"]);
        assert_eq!(
            names(&|a| a.mutating),
            [
                "arbitre.memory.assert",
                "arbitre.memory.classify",
                "arbitre.memory.withdraw",
                "arbitre.memory.restore",
                "arbitre.memory.withdraw-edge",
                "arbitre.memory.project.set"
            ]
        );
    }
}
