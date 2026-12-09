//! Tool list and tool call over the shared `call::call` (ST-07 T-4; RG-ST07-1.1, 2.1 to 2.5, 3.1, 4.1).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use arbitre_agents::{setup, triage};
use arbitre_core::{
    ActionDescriptor, ActionError, Author, ModuleStore, Principal, Value, decode, encode,
};
use arbitre_sqlite::SqliteStore;
use serde_json::{Value as Json, json};

use super::tools;
use crate::cli::Outcome;
use crate::clock::SystemClock;
use crate::dispatch::{self, InputKind, PrepareError};
use crate::modules::{self, Modules};
use crate::store;

fn invalid(message: impl Into<String>) -> ActionError {
    ActionError::usage("invalid_value", message)
}

/// The client's `arguments` as a `Value` object; validation is `dispatch::prepare`'s.
fn decoded(args: Option<&Json>) -> Result<Value, ActionError> {
    let given = match args {
        None => Value::Object(BTreeMap::new()),
        Some(j) => decode(&j.to_string()).ok_or_else(|| {
            invalid("arguments: only objects, strings, integers, booleans, lists")
        })?,
    };
    match given {
        Value::Object(_) => Ok(given),
        _ => Err(invalid("arguments must be an object")),
    }
}

/// Conforming input of `action` as `principal`: unknown key `unknown_option`, absent required
/// `missing_option`, any other mismatch `invalid_value` (INV-ST07-3).
fn prepared(
    modules: &Modules,
    principal: &Principal,
    action: &ActionDescriptor,
    args: Option<&Json>,
) -> Result<Value, ActionError> {
    dispatch::prepare(modules, principal, &action.name, decoded(args)?).map_err(|e| match e {
        PrepareError::Refused(e) => e,
        PrepareError::Input {
            kind: InputKind::UnknownKey,
            field,
            ..
        } => ActionError::usage("unknown_option", format!("unknown argument {field}")),
        PrepareError::Input {
            kind: InputKind::MissingKey,
            field,
            ..
        } => ActionError::usage("missing_option", format!("missing argument {field}")),
        PrepareError::Input { message, .. } | PrepareError::NotObject(message) => invalid(message),
        PrepareError::UnknownAction(n) => invalid(format!("no action {n}")),
    })
}

pub fn to_json(v: &Value) -> Json {
    serde_json::from_str(&encode(v)).expect("canonical JSON is JSON")
}

/// The `tools/list` entries for the current enabled state; never creates the store (P-12).
pub fn list(modules: &Modules, store_flag: Option<&str>) -> Result<Vec<Json>, ActionError> {
    let (_, enabled) = crate::locate(store_flag, modules)?;
    let catalog = modules::catalog(modules, |m| enabled.contains(m))
        .expect("a subset of a valid build is valid");
    Ok(tools::listed(&catalog)
        .into_iter()
        .map(|a| {
            json!({
                "name": tools::tool_name(&a.name),
                "description": a.summary,
                "inputSchema": to_json(&a.input_json_schema()),
                "annotations": {"readOnlyHint": !a.mutating},
            })
        })
        .collect())
}

/// Runs tool `tool` as the assistant; `None` when no build action has that name (protocol
/// error). Order of refusals P-11; a panic is `internal_error` (PROP-ST07-6); signals untouched.
pub fn call(
    modules: &Modules,
    store_flag: Option<&str>,
    tool: &str,
    args: Option<&Json>,
) -> Option<Outcome> {
    let full = modules::catalog(modules, |_| true).expect("valid build");
    let action = tools::action_of(&full, tool)?;
    Some(run(action, modules, store_flag, args))
}

fn run(
    action: &ActionDescriptor,
    modules: &Modules,
    store_flag: Option<&str>,
    args: Option<&Json>,
) -> Outcome {
    let (located, enabled) = crate::locate(store_flag, modules)?;
    let first = action.name.split('.').next();
    if let Some(e) = crate::not_enabled(first, modules, &enabled) {
        return Err(e);
    }
    let principal = Principal::Agent {
        session: crate::call::caller(),
    };
    dispatch::refuse(action, &principal)?;
    let input = prepared(modules, &principal, action, args)?;
    let store = match located.handle {
        Some(s) => s,
        None => store::open(&located.path?)?,
    };
    catch_unwind(AssertUnwindSafe(|| {
        setup_gate(modules, &store, &action.name, &principal)?;
        crate::call::call(action, input, Author::Assistant, modules, &store)
    }))
    .unwrap_or_else(|_| {
        Err(ActionError::tool_error(
            "internal_error",
            "crash; details on standard error",
        ))
    })
}

/// A verified session of role `setup` reaches `setup::ALLOWED` only (ST-78 RG-78-3, deny by default);
/// one of role `inbox-triager` reaches `triage::ALLOWED` only, and no other proposes (ST-94).
fn setup_gate(
    modules: &Modules,
    store: &SqliteStore,
    action: &str,
    principal: &Principal,
) -> Result<(), ActionError> {
    let Some(me) = principal.session().map(String::from) else {
        return Ok(());
    };
    if !modules::ids(modules).contains(&"agents") {
        return Ok(());
    }
    let view = ModuleStore::new(store, "agents", Author::Assistant, &SystemClock);
    if store::block_on(modules::is_setup(&view, Some(&me)))?? {
        return setup::check_allowed(action).map_err(|r| ActionError::refusal(r.id, r.message));
    }
    match store::block_on(modules::role_of(&view, Some(&me)))?? {
        Some(role) => {
            triage::check_confined(&role, action).map_err(|r| ActionError::refusal(r.id, r.message))
        }
        None => Ok(()),
    }
}

#[cfg(all(test, feature = "test-actions"))]
mod tests {
    use super::*;

    fn echo() -> ActionDescriptor {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        tools::action_of(&c, "arbitre_test_echo").unwrap().clone()
    }

    fn prep(args: Option<&Json>) -> Result<Value, ActionError> {
        let p = Principal::Agent { session: None };
        prepared(&modules::all(), &p, &echo(), args)
    }

    fn id(args: Json) -> String {
        prep(Some(&args)).unwrap_err().id().to_string()
    }

    #[test]
    fn absent_bool_and_list_take_the_bare_command_defaults() {
        let v = prep(Some(&json!({"text": "a"}))).unwrap();
        assert_eq!(to_json(&v), json!({"text": "a", "flag": false, "tag": []}));
    }

    #[test]
    fn invalid_arguments_have_exact_ids() {
        assert_eq!(id(json!({"text": "a", "bogus": 1})), "unknown_option");
        assert_eq!(id(json!({})), "missing_option");
        assert_eq!(id(json!({"text": 1})), "invalid_value");
        assert_eq!(id(json!({"text": "a", "count": "3"})), "invalid_value");
        assert_eq!(id(json!({"text": "a", "count": 101})), "invalid_value");
        assert_eq!(id(json!({"text": "a", "count": 1.5})), "invalid_value");
        assert_eq!(id(json!({"text": "a", "note": null})), "invalid_value");
        assert_eq!(id(json!({"text": "a", "level": "x"})), "invalid_value");
        assert_eq!(id(json!([1])), "invalid_value");
        assert_eq!(id(json!("a")), "invalid_value");
    }

    /// Deny by default (ST-78 RG-78-3): a new action is refused to a setup session until the list
    /// names it; the literal list below changes only with `setup::ALLOWED`.
    #[test]
    fn the_catalogue_is_refused_to_a_setup_session_but_for_the_allowed_actions() {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        let passes: Vec<&str> = c
            .actions()
            .iter()
            .map(|a| a.name.as_str())
            .filter(|n| setup::check_allowed(n).is_ok())
            .collect();
        let mut want = vec![
            "agents.setup.show",
            "agents.setup.submit",
            "arbitre.memory.read",
            "arbitre.memory.search",
            "arbitre.memory.vocabulary",
            "arbitre.project.list",
        ];
        want.sort();
        let mut got = passes.clone();
        got.sort();
        assert_eq!(got, want);
        let refused = c.actions().len() - passes.len();
        assert!(refused > 100, "{refused}");
    }

    /// Twin of the setup test (ST-94): a triager reaches `triage::ALLOWED` and nothing else.
    #[test]
    fn the_catalogue_is_refused_to_a_triager_but_for_the_four_allowed_actions() {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        let mut got: Vec<&str> = c
            .actions()
            .iter()
            .map(|a| a.name.as_str())
            .filter(|n| triage::check_confined(triage::ROLE, n).is_ok())
            .collect();
        got.sort();
        assert_eq!(
            got,
            vec![
                "agents.epic.list",
                "agents.progress.list",
                "inbox.list",
                "inbox.propose"
            ]
        );
    }

    #[test]
    fn absent_arguments_are_an_empty_object() {
        let e = prep(None).unwrap_err();
        assert_eq!(e.id(), "missing_option");
    }

    #[test]
    fn full_input_passes_unchanged() {
        let a = json!({"text":"a","count":3,"flag":true,"level":"low","due":"2026-12-05","tag":["x","y"],"note":"n"});
        assert_eq!(to_json(&prep(Some(&a)).unwrap()), a);
    }
}
