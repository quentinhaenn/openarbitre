//! Foundation `arbitre.memory.project.*`: the project registry, and the helpers shared by the wiring.

use std::path::Path;

use arbitre_core::{ActionDescriptor, ActionError, ModuleStore, Property, Schema, Store, Value};
use arbitre_memory::ops::{self, Ctx, Failure};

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

pub(super) fn nested(name: &str, description: &str, props: Vec<Property>) -> Property {
    prop(name, description, true, list(Schema::Object(props)))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![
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
                    prop(
                        "names",
                        "Stable name of each repository, same order as `repos`.",
                        true,
                        list(string(None)),
                    ),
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
                many(
                    "names",
                    "Stable name of each repository (`sym:<name>:..`), same order as `repos`; empty for the folder name.",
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

/// Seed of the ids of one call: device, time, and random bytes so two calls never share one.
pub(super) fn seed(env: &Env<'_>) -> Result<String, ActionError> {
    let device = wait(env.store.device())?.hex();
    let mut r = [0u8; 6];
    getrandom::fill(&mut r)
        .map_err(|_| ActionError::tool_error("internal_error", "no random source"))?;
    let hex: String = r.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{device}-{}-{hex}", env.clock.now()))
}

/// The same directory by canonical path (symlinks, trailing slash); otherwise the same text.
pub(crate) fn same_dir(a: &str, b: &str) -> bool {
    match (Path::new(a).canonicalize(), Path::new(b).canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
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
            ("names", list_of(&p.names)),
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
    run(ops::set_project_named(
        env.store,
        &ctx,
        name,
        environment,
        &strings(input, "repos"),
        &strings(input, "names"),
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
        "arbitre.memory.project.list" => project_list(env),
        "arbitre.memory.project.set" => project_set(&input, env),
        "arbitre.memory.project.remove" => project_remove(&input, env),
        _ => unreachable!("{name} is not a memory action"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                "arbitre.memory.project.set",
                "arbitre.memory.project.remove"
            ]
        );
    }
}
