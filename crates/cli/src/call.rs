//! The one dispatch of a catalogue action: foundation or module, output checked (ST-35 T-1).
//! Used by the CLI (`main.rs`) and by `anvil serve`.

use anvil_core::{
    ActionDescriptor, ActionError, Ai, Author, Category, Clock, Context, ModuleStore, Principal,
    ProjectRef, Value, conforms,
};
use anvil_sqlite::SqliteStore;

use crate::cli::Outcome;
use crate::clock::SystemClock;
use crate::dispatch::{DispatchError, Dispatcher};
use crate::modules::foundation::{self, Env};
use crate::modules::{self, Modules};
use crate::store;

/// `ANVIL_SESSION` when set, non-empty and UTF-8 (RG-STA1-8.1).
pub(crate) fn caller() -> Option<String> {
    std::env::var("ANVIL_SESSION")
        .ok()
        .filter(|v| !v.is_empty())
}

/// The principal a surface builds from its author and `ANVIL_SESSION` (RG-105-1.2).
// ponytail: no session means `LocalCli`, which reads the whole environment; an agent that unsets
// `ANVIL_SESSION` gets it. Ceiling and why: `.ctdd/stories/ST-141/04_plan.md`.
pub(crate) fn principal_of(author: Author, session: Option<String>) -> Principal {
    let session = session.filter(|s| !s.is_empty());
    match author {
        Author::UiUser => Principal::Pilot,
        Author::CliUser => match session {
            Some(s) => Principal::Agent { session: Some(s) },
            None => Principal::LocalCli,
        },
        Author::Assistant => Principal::Agent { session },
        Author::System => Principal::Agent { session: None },
    }
}

/// Runs `action` on a conforming `input` against `store`, as `author`; the result is
/// checked against the action's schema.
pub fn call(
    action: &ActionDescriptor,
    input: Value,
    author: Author,
    modules: &Modules,
    store: &SqliteStore,
) -> Outcome {
    let dispatcher = Dispatcher {
        modules,
        store,
        clock: &SystemClock,
        author,
    };
    dispatcher
        .call(&principal_of(author, caller()), &action.name, input)
        .map_err(DispatchError::into_action_error)
}

/// `call` as a ready `principal` (the HTTP surface); the author follows it, `ANVIL_SESSION` is not read (ST-140).
pub fn call_as(
    action: &ActionDescriptor,
    input: Value,
    principal: Principal,
    modules: &Modules,
    store: &SqliteStore,
) -> Outcome {
    let dispatcher = Dispatcher {
        modules,
        store,
        clock: &SystemClock,
        author: principal.author(),
    };
    dispatcher
        .call(&principal, &action.name, input)
        .map_err(DispatchError::into_action_error)
}

/// The only module actions that receive an `Ai` (ST-207 I2).
pub(crate) const AI_ACTIONS: [&str; 1] = ["diff.interpret"];

/// The model port for `name`, built only when `list` names it.
pub(crate) fn ai_for_in(name: &str, list: &[&str]) -> Option<modules::interpret_ai::ClaudeAi> {
    list.contains(&name).then(|| {
        let vars: Vec<(String, String)> = std::env::vars().collect();
        modules::interpret_ai::ClaudeAi::new(modules::interpret_ai::resolve_binary(&vars))
    })
}

/// Runs `action` on a filled, conforming `input` as `principal`; the Dispatcher's last step.
pub(crate) fn execute(
    action: &ActionDescriptor,
    input: Value,
    author: Author,
    principal: Principal,
    modules: &Modules,
    store: &SqliteStore,
    clock: &dyn Clock,
) -> Outcome {
    // the one door: a copy only reads (`.ctdd/stories/ST-243/step-0.md` R-2)
    if action.mutating && action.name != foundation::ADOPT {
        store::at_place(store)?;
    }
    // Sandbox cut: every action that reaches GitHub or Google or the real keychain (ST-167).
    if matches!(
        action.name.as_str(),
        "anvil.calendar.connect"
            | "anvil.calendar.disconnect"
            | "calendar.refresh"
            | "plan.calendar.refresh"
            | "plan.blocks.apply"
            | "prs.account.connect"
            | "prs.merge"
            | "prs.refresh"
            | "diff.interpret"
            | foundation::ADOPT
    ) && crate::sandbox::is_sandbox(store.path())
    {
        return Err(ActionError::refusal(
            "sandbox_no_write",
            "a sandbox store cannot reach the outside",
        ));
    }
    let input = modules::repo::declared(&action.name, input, store, &principal, clock)?;
    let input = modules::merge_verdict::guard(&action.name, input, store, clock)?;
    let first = action.name.split('.').next().unwrap_or_default();
    let r = match modules::get(modules, first) {
        None => {
            let env = Env {
                store,
                clock,
                author,
                modules,
                principal,
            };
            foundation::execute(&action.name, input, &env)
        }
        Some(m) => {
            let input = modules::with_declared(&action.name, input, store);
            let input = modules::calendar_snapshot::with_max_age(&action.name, input, store);
            let input = modules::with_forge(&action.name, input, store);
            let projects = projects_of(m.id(), store)?;
            let ai = ai_for_in(&action.name, &AI_ACTIONS);
            let ctx = Context {
                projects: &projects,
                author,
                clock,
                store: ModuleStore::new(store, m.id(), author, clock),
                ai: ai.as_ref().map(|a| a as &dyn Ai),
                principal,
            };
            store::block_on(m.execute(&action.name, input, &ctx)).and_then(|r| r)
        }
    };
    let r = if action.name == "prs.merge" {
        // merged already: nothing may hide the result
        let projects = projects_of("agents", store).unwrap_or_default();
        let forge = modules::envforge::EnvForge::new(5_000);
        modules::with_close(&action.name, r, store, author, clock, &projects, &forge)
    } else {
        r
    };
    let r = modules::prs_triage::with_triage(&action.name, r, store, author, clock);
    let r = modules::prs_triage::with_merge(&action.name, r, store, author, clock);
    settle(action, r)
}

/// The registry's projects for module `agents`, which keys its records by project (ST-134). A
/// registry that does not read is an error, never "no project".
pub(crate) fn projects_of(
    module: &str,
    store: &SqliteStore,
) -> Result<Vec<ProjectRef>, ActionError> {
    if module != "agents" {
        return Ok(Vec::new());
    }
    let all = store::block_on(anvil_memory::ops::projects(store))?
        .map_err(|e| ActionError::tool_error("store_error", format!("{e:?}")))?;
    Ok(all
        .into_iter()
        .map(|p| ProjectRef {
            name: p.name,
            repos: p.repos,
        })
        .collect())
}

/// Output checked against its schema; `Usage` from an action is a contract breach (RG-ST03-3.4, 4.5).
fn settle(action: &ActionDescriptor, r: Outcome) -> Outcome {
    match r {
        Ok(v) => conforms(&action.output, &v)
            .map(|()| v)
            .map_err(|m| ActionError::tool_error("output_mismatch", m)),
        Err(e) if e.category() == Category::Usage => Err(ActionError::tool_error(
            "internal_error",
            format!("action returned a usage error: {}", e.message()),
        )),
        r => r,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use anvil_core::{LoggedAs, Schema};

    use super::*;

    fn descriptor() -> ActionDescriptor {
        ActionDescriptor {
            name: "x.y".into(),
            summary: "s".into(),
            input: Schema::Object(vec![]),
            output: Schema::Object(vec![]),
            mutating: false,
            logged_as: LoggedAs::None,
            requires_network: BTreeSet::new(),
            pilot_only: false,
        }
    }

    #[test]
    fn settle_checks_output_and_usage() {
        let ok = Ok(Value::Object([].into()));
        assert_eq!(settle(&descriptor(), ok.clone()), ok);
        let bad = settle(&descriptor(), Ok(Value::Int(1))).unwrap_err();
        assert_eq!(bad.id(), "output_mismatch");
        let usage = settle(&descriptor(), Err(ActionError::usage("u", "m"))).unwrap_err();
        assert_eq!(
            (usage.category(), usage.id()),
            (Category::ToolError, "internal_error")
        );
        let refusal = ActionError::refusal("r", "m");
        assert_eq!(settle(&descriptor(), Err(refusal.clone())), Err(refusal));
    }
}

#[cfg(test)]
#[path = "call_tests.rs"]
mod principal_tests;
