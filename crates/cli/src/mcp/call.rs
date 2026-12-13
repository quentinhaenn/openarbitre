//! Tool list and tool call over the shared `call::call` (ST-07 T-4; RG-ST07-1.1, 2.1 to 2.5, 3.1, 4.1).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use anvil_agents::card::RoleCard;
#[cfg(all(test, feature = "test-actions"))]
use anvil_agents::card::{CARDS, card_of, check_action};
use anvil_core::{ActionDescriptor, ActionError, Author, Principal, Value, decode, encode};
use serde_json::{Value as Json, json};

use super::tools;
use crate::cli::Outcome;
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

/// The role card a `tools/list` caller is held to: `None` for the pilot and an unproven caller;
/// `Some(None)` for a proven session without a card. Opens an existing store only (P-12).
fn card_of_caller(
    modules: &Modules,
    store: Option<&anvil_sqlite::SqliteStore>,
) -> Result<Option<Option<&'static RoleCard>>, ActionError> {
    let (Some(me), Some(store)) = (crate::call::caller(), store) else {
        return Ok(None);
    };
    if !modules::ids(modules).contains(&"agents") {
        return Ok(None);
    }
    let view = anvil_core::ModuleStore::new(
        store,
        "agents",
        Author::Assistant,
        &crate::clock::SystemClock,
    );
    Ok(match store::block_on(modules::who(&view, Some(&me)))?? {
        modules::Who::Unproven => None,
        modules::Who::Card(c) | modules::Who::Mismatch(Some(c), _) => Some(Some(c)),
        modules::Who::Stale(_) | modules::Who::NoCard(_) | modules::Who::Mismatch(None, _) => {
            Some(None)
        }
    })
}

/// The `tools/list` entries for the current enabled state; never creates the store (P-12). A
/// proven session sees its card's actions, in card order (RG-192-6).
pub fn list(modules: &Modules, store_flag: Option<&str>) -> Result<Vec<Json>, ActionError> {
    let (located, enabled) = crate::locate(store_flag, modules)?;
    let catalog = modules::catalog(modules, |m| enabled.contains(m))
        .expect("a subset of a valid build is valid");
    let all = tools::listed(&catalog);
    let shown: Vec<&ActionDescriptor> = match card_of_caller(modules, located.handle.as_ref())? {
        None => all,
        Some(None) => Vec::new(),
        Some(Some(card)) => {
            let mut v: Vec<&ActionDescriptor> = all
                .iter()
                .copied()
                .filter(|a| anvil_agents::card::listed_for(card, &a.name))
                .collect();
            v.sort_by_key(|a| {
                card.actions
                    .iter()
                    .position(|n| *n == a.name)
                    .unwrap_or(usize::MAX)
            });
            v
        }
    };
    Ok(shown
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
        crate::call::call(action, input, Author::Assistant, modules, &store)
    }))
    .unwrap_or_else(|_| {
        Err(ActionError::tool_error(
            "internal_error",
            "crash; details on standard error",
        ))
    })
}

#[cfg(all(test, feature = "test-actions"))]
mod tests {
    use super::*;

    fn echo() -> ActionDescriptor {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        tools::action_of(&c, "anvil_test_echo").unwrap().clone()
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
    /// names it; the literal list below changes only with the setup card.
    #[test]
    fn the_catalogue_is_refused_to_a_setup_session_but_for_the_allowed_actions() {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        let passes: Vec<&str> = c
            .actions()
            .iter()
            .map(|a| a.name.as_str())
            .filter(|n| check_action(card_of("setup", "").unwrap(), n).is_ok())
            .collect();
        let mut want = vec![
            "agents.setup.show",
            "agents.setup.submit",
            "anvil.kg.read",
            "anvil.kg.search",
            "anvil.project.list",
        ];
        want.sort();
        let mut got = passes.clone();
        got.sort();
        assert_eq!(got, want);
        let refused = c.actions().len() - passes.len();
        assert!(refused > 100, "{refused}");
    }

    /// Twin of the setup test (ST-94): a triager reaches its card and nothing else.
    #[test]
    fn the_catalogue_is_refused_to_a_triager_but_for_the_four_allowed_actions() {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        let mut got: Vec<&str> = c
            .actions()
            .iter()
            .map(|a| a.name.as_str())
            .filter(|n| check_action(card_of("inbox-triager", "").unwrap(), n).is_ok())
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

    /// RG-192-13: every action a card lists exists in the catalogue, is not pilot-only, and is
    /// all the card lets through.
    #[test]
    fn every_card_action_exists_and_is_not_pilot_only() {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        for card in CARDS.iter() {
            let mut got: Vec<&str> = c
                .actions()
                .iter()
                .filter(|a| check_action(card, &a.name).is_ok())
                .map(|a| a.name.as_str())
                .collect();
            let mut want: Vec<&str> = card.actions.to_vec();
            got.sort();
            want.sort();
            assert_eq!(got, want, "{}", card.role);
            for a in c
                .actions()
                .iter()
                .filter(|a| want.contains(&a.name.as_str()))
            {
                assert!(
                    !a.pilot_only,
                    "{} lists the pilot-only {}",
                    card.role, a.name
                );
            }
        }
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
