//! Test actions `anvil.test.*` (feature `test-actions`, never shipped): one per ST-03 rule,
//! plus `test.signal` (ST-04 DA F-1, F-2). Schemas are what `crates/cli/tests/` expect.

use std::collections::BTreeSet;

use anvil_core::{
    ActionDescriptor, ActionError, AiError, Change, LocalChange, Network, Position, RecordId,
    Schema, Store, Value, decode, encode,
};

use super::{Env, action, key, list, mutating, object, prop, string, text};
use crate::store::{block_on, map_apply, wait};

/// Inputs of `test.echo`: every subset type (mirror in `crates/core/tests/catalog.rs`).
fn echo_input() -> Vec<anvil_core::Property> {
    vec![
        prop("text", "Text to echo.", true, string(Some(200))),
        prop(
            "count",
            "A count.",
            false,
            Schema::Integer {
                minimum: Some(0),
                maximum: Some(100),
            },
        ),
        prop("flag", "A flag.", true, Schema::Boolean),
        prop(
            "level",
            "A level.",
            false,
            Schema::Enum(vec!["low".into(), "medium".into(), "high".into()]),
        ),
        prop("due", "A due date.", false, Schema::Date),
        prop(
            "tag",
            "A tag, repeatable.",
            true,
            Schema::List(Box::new(string(None))),
        ),
        prop("note", "An optional note.", false, string(None)),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let mut echo_output = echo_input();
    echo_output.push(prop("remark", "A remark.", true, string(None)));
    vec![
        action(
            "anvil.test.echo",
            "Echoes its input with a remark.",
            echo_input(),
            echo_output,
        ),
        action("anvil.test.noop", "Does nothing.", vec![], vec![]),
        action(
            "anvil.test.refuse",
            "Refuses, with details.",
            vec![],
            vec![],
        ),
        action("anvil.test.fail", "Fails as a tool error.", vec![], vec![]),
        action("anvil.test.panic", "Panics.", vec![], vec![]),
        action(
            "anvil.test.bad-output",
            "Returns an output that breaks its schema.",
            vec![],
            vec![prop("key", "A key.", true, string(None))],
        ),
        action(
            "anvil.test.noisy",
            "Writes diagnostics to standard error.",
            vec![],
            vec![],
        ),
        mutating(action(
            "anvil.test.write",
            "Writes one record, or fails before writing.",
            vec![
                key(),
                prop(
                    "fail",
                    "Fail this way before writing.",
                    false,
                    Schema::Enum(vec!["refusal".into(), "tool-error".into(), "panic".into()]),
                ),
            ],
            vec![prop("key", "Record key.", true, string(None))],
        )),
        action(
            "anvil.test.read",
            "Lists the keys written by test.write.",
            vec![],
            vec![prop(
                "keys",
                "Written keys, in write order.",
                true,
                Schema::List(Box::new(string(None))),
            )],
        ),
        action(
            "anvil.test.group",
            "An action that is also a group.",
            vec![],
            vec![],
        ),
        action(
            "anvil.test.group.child",
            "An action inside a group.",
            vec![],
            vec![],
        ),
        mutating(action(
            "anvil.test.signal",
            "Leaves a signal, as a background task would.",
            vec![
                prop("source", "Signal source id.", true, string(None)),
                prop("message", "Signal text.", true, string(None)),
            ],
            vec![],
        )),
        action(
            "anvil.test.caller",
            "Returns the caller of this call.",
            vec![],
            vec![prop(
                "caller",
                "ANVIL_SESSION, when set.",
                false,
                string(None),
            )],
        ),
        action(
            "anvil.test.relay",
            "Calls another action through the dispatcher (ST-107).",
            vec![
                prop("name", "Action to call.", true, string(None)),
                prop("key", "Sent to it as `key`.", false, string(None)),
                prop("bad", "Add an undeclared key.", true, Schema::Boolean),
            ],
            vec![
                prop("caller", "Its `caller`, if any.", false, string(None)),
                prop("key", "Its `key`, if any.", false, string(None)),
            ],
        ),
        action(
            "anvil.test.pilot-actions",
            "Lists the pilot-only actions of the catalogue.",
            vec![],
            vec![prop("names", "Action names.", true, list(string(None)))],
        ),
        ActionDescriptor {
            requires_network: BTreeSet::from([Network::Ai]),
            ..mutating(action(
                "anvil.test.ai-probe",
                "Calls the confined AI adapter once with a fixed synthetic request (ST-207).",
                vec![prop(
                    "pad",
                    "Pad the request to this many bytes (at least its own size).",
                    false,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: Some(1_000_000),
                    },
                )],
                vec![
                    prop("outcome", "`ok` or the failure id.", true, string(None)),
                    prop(
                        "attempts",
                        "Attempts spawned.",
                        true,
                        Schema::Integer {
                            minimum: Some(0),
                            maximum: Some(2),
                        },
                    ),
                ],
            ))
        },
        action(
            "anvil.test-foundation",
            "A foundation action.",
            vec![],
            vec![],
        ),
    ]
}

/// Runs one test action. `test.refuse` attaches `{"item":"x"}`; `test.write --fail` acts
/// before `apply_local`; `test.echo` returns its input plus `remark`.
pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "anvil.test.echo" => {
            let Value::Object(mut o) = input else {
                unreachable!("input conforms to an object schema")
            };
            o.insert("remark".into(), Value::Str("echoed".into()));
            Ok(Value::Object(o))
        }
        "anvil.test.noisy" => {
            eprintln!("diagnostic on standard error");
            Ok(object([]))
        }
        "anvil.test.refuse" => Err(ActionError::refusal("refused", "refused on purpose")
            .with_data(object([("item", Value::Str("x".into()))]))),
        "anvil.test.fail" => Err(ActionError::tool_error("failed", "failed on purpose")),
        "anvil.test.panic" => panic!("test.panic"),
        "anvil.test.write" => write(&input, env),
        "anvil.test.read" => read(env),
        "anvil.test.signal" => signal(&input, env),
        "anvil.test.caller" => Ok(object(
            env.principal
                .session()
                .iter()
                .map(|c| ("caller", Value::Str((*c).into()))),
        )),
        "anvil.test.relay" => relay(&input, env),
        "anvil.test.pilot-actions" => pilot_actions(env),
        "anvil.test.ai-probe" => ai_probe(&input, env),
        // noop, bad-output (misses its required key), group, group.child, test-foundation
        _ => Ok(object([])),
    }
}

/// An inner call as the forecast makes one: the outer principal, the Dispatcher.
fn relay(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let name = text(input, "name").expect("name is required");
    let mut pairs: Vec<(&str, Value)> = vec![];
    if let Some(k) = text(input, "key") {
        pairs.push(("key", Value::Str(k.into())));
    }
    if matches!(input, Value::Object(o) if o.get("bad") == Some(&Value::Bool(true))) {
        pairs.push(("bogus", Value::Int(1)));
    }
    let inner = env
        .dispatcher()
        .call(&env.principal, name, object(pairs))
        .map_err(crate::dispatch::DispatchError::into_action_error)?;
    let keep = ["caller", "key"]
        .into_iter()
        .filter_map(|k| text(&inner, k).map(|v| (k, Value::Str(v.into()))));
    Ok(object(keep))
}

fn write(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let key = text(input, "key").expect("key is required");
    match text(input, "fail") {
        Some("refusal") => return Err(ActionError::refusal("refused", "refused before writing")),
        Some("tool-error") => {
            return Err(ActionError::tool_error("failed", "failed before writing"));
        }
        Some("panic") => panic!("test.write --fail panic"),
        _ => {}
    }
    let change = LocalChange {
        record: RecordId {
            module: "anvil".into(),
            category: "probe".into(),
            id: key.into(),
        },
        change: Change::field("v", key.as_bytes()),
        author: env.author,
    };
    block_on(env.store.apply_local(env.clock.now(), &[change]))?.map_err(map_apply)?;
    Ok(object([("key", Value::Str(key.into()))]))
}

fn read(env: &Env<'_>) -> Result<Value, ActionError> {
    let writes = wait(env.store.writes_since(Position::START))?;
    let keys = writes
        .into_iter()
        .filter(|(_, w)| w.record.module == "anvil" && w.record.category == "probe")
        .map(|(_, w)| Value::Str(w.record.id))
        .collect();
    Ok(object([("keys", Value::List(keys))]))
}

/// Deposits through `signals::deposit`, from this process (RG-ST04-6.3 simulator).
fn signal(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let text = |k: &str| text(input, k).expect("required");
    crate::signals::deposit(env.store, env.clock.now(), text("source"), text("message"))?;
    Ok(object([]))
}

/// Names of the pilot-only actions of the whole build (what a surface must not offer).
fn pilot_actions(env: &Env<'_>) -> Result<Value, ActionError> {
    let catalog = crate::modules::catalog(env.modules, |_| true)
        .map_err(|e| ActionError::tool_error("catalog_invalid", e.message))?;
    let names = catalog
        .actions()
        .iter()
        .filter(|a| a.pilot_only)
        .map(|a| Value::Str(a.name.clone()))
        .collect();
    Ok(object([("names", Value::List(names))]))
}

/// T-8: refuses unless `ANVIL_CLAUDE` is set and on a sandbox store (RG-ST207-30, 31), runs `ClaudeAi` once on
/// `fixtures/interpret/live-request.json` (padded to `pad` bytes), returns `{outcome, attempts}`.
fn ai_probe(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    use crate::modules::interpret_ai::{ClaudeAi, resolve_binary};
    use anvil_diff::interpret::{Outcome, failure_error, outcome};
    if crate::sandbox::is_sandbox(env.store.path()) {
        return Err(ActionError::refusal(
            "sandbox_no_write",
            "a sandbox store cannot reach the outside",
        ));
    }
    let parent: Vec<(String, String)> = std::env::vars().collect();
    if !parent
        .iter()
        .any(|(k, v)| k == "ANVIL_CLAUDE" && !v.is_empty())
    {
        return Err(AiError::NotConfigured.into());
    }
    let mut request = decode(include_str!("fixtures/interpret/live-request.json").trim_end())
        .expect("live-request.json is canonical");
    if let (Some(Value::Int(n)), Value::Object(r)) = (input_get(input, "pad"), &mut request) {
        let base = encode(&Value::Object(r.clone())).len() as i64;
        if let Some(Value::List(items)) = r.get_mut("items")
            && let Some(Value::Object(first)) = items.first_mut()
            && let Some(Value::Str(t)) = first.get_mut("text")
        {
            t.push_str(&"a".repeat((n - base).max(0) as usize));
        }
    }
    let run = ClaudeAi::new(resolve_binary(&parent)).run(&request, 120_000);
    let attempts = Value::Int(run.attempts.len() as i64);
    match outcome(&run.result, &request) {
        Outcome::Ok(_) => Ok(object([
            ("outcome", Value::Str("ok".into())),
            ("attempts", attempts),
        ])),
        Outcome::Failed {
            id, offline: true, ..
        } => Ok(object([
            ("outcome", Value::Str(id)),
            ("attempts", attempts),
        ])),
        // The two no-spawn failures keep their own id (RG-ST207-34); the rest is `output_invalid`.
        Outcome::Failed { id, detail, .. } => match detail.as_deref() {
            Some(d @ ("request_too_large" | "confinement_unsafe")) => Err(failure_error(d, None)),
            _ => Err(failure_error(&id, detail.as_deref())),
        },
    }
}

fn input_get<'a>(input: &'a Value, key: &str) -> Option<&'a Value> {
    match input {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}
