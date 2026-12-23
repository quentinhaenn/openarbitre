//! Foundation `anvil`: a dispatcher holding the whole store, not a `Module` impl
//! (ST-04 specs RG-ST04-1.1 to 1.7, 7.2; plan P-9, P-10).

use std::collections::BTreeSet;

use anvil_core::{
    ActionDescriptor, ActionError, Author, Clock, LocalChange, LoggedAs, ModuleStore, Position,
    Property, RecordId, RecordState, Schema, Status, Store, Value, enabled_from, encode,
    state_change, state_record,
};
use anvil_sqlite::SqliteStore;

use super::{Modules, get, ids};
use crate::store::{block_on, map_apply, wait};

#[path = "anvil_backup.rs"]
mod backup;
#[path = "anvil_dirs.rs"]
mod dirs;
#[path = "anvil_environment.rs"]
mod environment;
#[path = "anvil_forecast.rs"]
mod forecast;
#[path = "anvil_item.rs"]
mod item;
pub use item::item_environments;
#[path = "item_project.rs"]
pub(crate) mod item_project;
#[path = "kg.rs"]
pub(crate) mod kg;
#[path = "anvil_memory.rs"]
pub(crate) mod memory;
#[path = "anvil_pilot.rs"]
mod pilot;
#[path = "anvil_project.rs"]
mod project;
#[path = "sources.rs"]
pub mod sources;
#[cfg(feature = "test-actions")]
#[path = "anvil_test.rs"]
mod test;

/// Takes the open store over (`.ctdd/stories/ST-243/step-0.md` R-4).
pub const ADOPT: &str = "anvil.store.adopt";

/// What a foundation action runs with.
pub struct Env<'a> {
    pub store: &'a SqliteStore,
    pub clock: &'a dyn Clock,
    pub author: Author,
    pub modules: &'a Modules,
    /// Who is acting (ST-105).
    pub principal: anvil_core::Principal,
}

impl Env<'_> {
    /// The dispatcher for an inner call: same store, clock and author; the caller passes `self.principal`.
    pub fn dispatcher(&self) -> crate::dispatch::Dispatcher<'_> {
        crate::dispatch::Dispatcher {
            modules: self.modules,
            store: self.store,
            clock: self.clock,
            author: self.author,
        }
    }
}

pub fn prop(name: &str, description: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: description.into(),
        required,
        schema,
    }
}

pub fn string(max_length: Option<u64>) -> Schema {
    Schema::String {
        min_length: None,
        max_length,
    }
}

pub fn list(item: Schema) -> Schema {
    Schema::List(Box::new(item))
}

/// A non-mutating, offline action.
pub fn action(
    name: &str,
    summary: &str,
    input: Vec<Property>,
    output: Vec<Property>,
) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: summary.into(),
        input: Schema::Object(input),
        output: Schema::Object(output),
        mutating: false,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
        pilot_only: false,
    }
}

pub fn mutating(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        mutating: true,
        ..a
    }
}

/// Required non-empty `key`.
#[cfg(feature = "test-actions")]
pub fn key() -> Property {
    prop(
        "key",
        "Record key.",
        true,
        Schema::String {
            min_length: Some(1),
            max_length: None,
        },
    )
}

pub fn object<'k>(kv: impl IntoIterator<Item = (&'k str, Value)>) -> Value {
    Value::Object(kv.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

/// Integer property `key` of a conforming input; `None` if absent.
pub fn int(input: &Value, key: &str) -> Option<i64> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    match o.get(key) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

/// Text property `key` of a conforming input; `None` if absent.
pub fn text<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    match o.get(key) {
        Some(Value::Str(s)) => Some(s),
        _ => None,
    }
}

/// `anvil.module.*` (`enable`/`disable` only with a toggleable module, DA F-7), plus the
/// test actions with `test-actions`. Descriptor schemas are given as canonical JSON text.
pub fn descriptors(toggleable: &[&str]) -> Vec<ActionDescriptor> {
    let module = || {
        vec![prop(
            "module",
            "Module id.",
            true,
            Schema::Enum(toggleable.iter().map(|m| m.to_string()).collect()),
        )]
    };
    let flag = |n: &str, d: &str| prop(n, d, true, Schema::Boolean);
    let text = |n: &str, d: &str| prop(n, d, true, string(None));
    let problem = Schema::Object(vec![
        text("category", "Record category."),
        text("id", "Record id."),
        text("problem", "Problem id."),
        text("message", "What is wrong."),
    ]);
    let descriptor = Schema::Object(vec![
        text("name", "Action name."),
        text("summary", "One-line summary."),
        text("input", "Input JSON Schema, canonical JSON."),
        text("output", "Output JSON Schema, canonical JSON."),
        flag("mutating", "Changes data."),
        text("logged_as", "none, delete or move."),
        prop(
            "requires_network",
            "calendar, relay, ai.",
            true,
            list(string(None)),
        ),
    ]);
    let entry = Schema::Object(vec![
        text("id", "Module id."),
        flag("enabled", "Enabled on this device."),
        prop(
            "actions",
            "Its actions, empty when disabled.",
            true,
            list(descriptor),
        ),
    ]);
    let mut all = vec![action(
        "anvil.module.list",
        "Lists the modules of this build and their state.",
        vec![],
        vec![prop("modules", "Modules.", true, list(entry))],
    )];
    if !toggleable.is_empty() {
        all.push(mutating(action(
            "anvil.module.enable",
            "Enables a module on this device.",
            module(),
            vec![
                text("module", "Module id."),
                flag("enabled", "Always true."),
                flag("changed", "False if it was already enabled."),
                prop(
                    "problems",
                    "Problems found by revalidation.",
                    true,
                    list(problem.clone()),
                ),
            ],
        )));
        // GUI-only twin of enable/disable, behind the presence window (ST-65).
        all.push(ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                "anvil.module.switch",
                "Turns a module on or off on this device; its data is kept.",
                {
                    let mut i = module();
                    i.push(flag("enabled", "True to turn on, false to turn off."));
                    i
                },
                vec![
                    text("module", "Module id."),
                    flag("enabled", "State after the call."),
                    flag("changed", "False if it already was so."),
                    prop(
                        "problems",
                        "Problems found by revalidation, on a turn-on.",
                        false,
                        list(problem),
                    ),
                ],
            ))
        });
        all.push(mutating(action(
            "anvil.module.disable",
            "Disables a module on this device; its data is kept.",
            module(),
            vec![
                text("module", "Module id."),
                flag("enabled", "Always false."),
                flag("changed", "False if it was already disabled."),
            ],
        )));
    }
    all.push(ActionDescriptor {
        pilot_only: true,
        ..mutating(action(
            ADOPT,
            "Takes this store over: it acts from this place again.",
            vec![],
            vec![
                text("path", "Store file."),
                prop(
                    "released",
                    "Sessions released.",
                    true,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: None,
                    },
                ),
                prop(
                    "cancelled",
                    "Approvals cancelled.",
                    true,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: None,
                    },
                ),
            ],
        ))
    });
    all.extend(backup::descriptors());
    all.extend(dirs::descriptors());
    all.extend(environment::descriptors());
    all.extend(forecast::descriptors());
    all.extend(item::descriptors());
    all.extend(kg::descriptors());
    all.extend(memory::descriptors());
    all.extend(pilot::descriptors());
    all.extend(project::descriptors());
    all.extend(sources::descriptors());
    #[cfg(feature = "test-actions")]
    all.extend(test::descriptors());
    all
}

/// Runs a foundation action on a conforming input.
pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "anvil.module.enable" => switch(&input, true, env),
        "anvil.module.disable" => switch(&input, false, env),
        "anvil.module.switch" => {
            let Value::Object(o) = &input else {
                unreachable!("input conforms to an object schema")
            };
            switch(&input, o.get("enabled") == Some(&Value::Bool(true)), env)
        }
        "anvil.module.list" => list_modules(env),
        n if pilot::NAMES.contains(&n) => pilot::execute(n, input, env),
        ADOPT => Err(ActionError::tool_error(
            "not_implemented",
            "taking a store over is not built yet (ST-243)",
        )),
        backup::NAME => backup::execute(input, env),
        dirs::NAME | dirs::SUGGEST => dirs::execute(name, &input, env),
        n if environment::NAMES.contains(&n) => environment::execute(n, input, env),
        project::NAME => project::execute(name, input, env),
        forecast::NAME => forecast::execute(name, input, env),
        n if sources::NAMES.contains(&n) => sources::execute(n, input, env),
        n if kg::NAMES.contains(&n) => kg::execute(n, input, env),
        n if n.starts_with("anvil.item.") => item::execute(n, input, env),
        n if n.starts_with("anvil.memory.") => memory::execute(n, input, env),
        #[cfg(feature = "test-actions")]
        _ => test::execute(name, input, env),
        #[cfg(not(feature = "test-actions"))]
        _ => unreachable!("{name} is not a foundation action"),
    }
}

/// This device's enabled-state record and its projected state (RG-ST04-1.5).
fn state(store: &SqliteStore) -> Result<(RecordId, Option<RecordState>), ActionError> {
    let record = state_record(wait(store.device())?);
    let st = wait(store.state(&record))?;
    Ok((record, st))
}

/// Toggleable modules enabled on this device (RG-ST04-1.6).
pub fn enabled(
    store: &SqliteStore,
    modules: &Modules,
) -> Result<BTreeSet<&'static str>, ActionError> {
    let (_, st) = state(store)?;
    Ok(enabled_from(st.as_ref(), &ids(modules)))
}

/// `enable` revalidates the whole module before writing the state (P-10); idempotent:
/// the state is written only when it changes (RG-ST04-1.2).
fn switch(input: &Value, on: bool, env: &Env<'_>) -> Result<Value, ActionError> {
    let module = text(input, "module").expect("module is required");
    let (record, st) = state(env.store)?;
    let changed = enabled_from(st.as_ref(), &ids(env.modules)).contains(module) != on;
    let problems = if on && changed {
        revalidate(module, env)?
    } else {
        Vec::new()
    };
    if changed {
        let change = LocalChange {
            record,
            change: state_change(module, on),
            author: env.author,
        };
        block_on(env.store.apply_local(env.clock.now(), &[change]))?.map_err(map_apply)?;
    }
    let mut out = vec![
        ("module", Value::Str(module.into())),
        ("enabled", Value::Bool(on)),
        ("changed", Value::Bool(changed)),
    ];
    if on {
        out.push(("problems", Value::List(problems)));
    }
    Ok(object(out))
}

/// Revalidates every present record of `module` (P-10): `{category, id, problem, message}`.
fn revalidate(module: &str, env: &Env<'_>) -> Result<Vec<Value>, ActionError> {
    let m = get(env.modules, module).expect("module is in the build enum");
    let keys: BTreeSet<_> = wait(env.store.writes_since(Position::START))?
        .into_iter()
        .filter(|(_, w)| w.record.module == module)
        .map(|(_, w)| w.record)
        .collect();
    let mut records = Vec::new();
    for r in keys {
        let st = wait(env.store.state(&r))?;
        if st.is_some_and(|s| s.status == Status::Present) {
            records.push((r.category, r.id));
        }
    }
    let view = ModuleStore::new(env.store, m.id(), env.author, env.clock);
    let problems = wait(m.revalidate(&records, &view))?;
    Ok(problems
        .into_iter()
        .map(|p| {
            object([
                ("category", Value::Str(p.record.category)),
                ("id", Value::Str(p.record.id)),
                ("problem", Value::Str(p.id)),
                ("message", Value::Str(p.message)),
            ])
        })
        .collect())
}

/// Every module of the build with its state; actions only when enabled (RG-ST04-2.1).
fn list_modules(env: &Env<'_>) -> Result<Value, ActionError> {
    let on = enabled(env.store, env.modules)?;
    let modules = env
        .modules
        .iter()
        .map(|m| {
            let enabled = on.contains(m.id());
            let actions = if enabled {
                // Pilot-only actions are not listed (RG-STA1-9.2).
                let shown = m.actions().into_iter().filter(|a| !a.pilot_only);
                shown.map(|a| describe(&a)).collect()
            } else {
                Vec::new()
            };
            object([
                ("id", Value::Str(m.id().into())),
                ("enabled", Value::Bool(enabled)),
                ("actions", Value::List(actions)),
            ])
        })
        .collect();
    Ok(object([("modules", Value::List(modules))]))
}

/// A descriptor as `module list` gives it: schemas as canonical JSON text (skeleton decision 1).
fn describe(a: &ActionDescriptor) -> Value {
    let s = |x: &str| Value::Str(x.into());
    object([
        ("name", Value::Str(a.name.clone())),
        ("summary", Value::Str(a.summary.clone())),
        ("input", Value::Str(encode(&a.input_json_schema()))),
        ("output", Value::Str(encode(&a.output_json_schema()))),
        ("mutating", Value::Bool(a.mutating)),
        ("logged_as", s(a.logged_as.as_str())),
        (
            "requires_network",
            Value::List(a.requires_network.iter().map(|n| s(n.as_str())).collect()),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use anvil_core::{Context, LocalBoxFuture, Output, Problem, StoreError};

    use super::*;

    struct NoAction;

    impl anvil_core::Module<SqliteStore> for NoAction {
        fn id(&self) -> &'static str {
            "empty"
        }

        fn actions(&self) -> Vec<ActionDescriptor> {
            Vec::new()
        }

        fn execute<'a>(
            &'a self,
            _: &'a str,
            _: Value,
            _: &'a Context<'a, SqliteStore>,
        ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
            unreachable!("no action")
        }

        fn revalidate<'a>(
            &'a self,
            _: &'a [(String, String)],
            _: &'a ModuleStore<'a, SqliteStore>,
        ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
            Box::pin(async { Ok(Vec::new()) })
        }
    }

    #[test]
    fn a_module_with_no_action_enables_lists_and_disables() {
        // Matrix US-5 row 4.
        let modules: Modules = vec![Box::new(NoAction)];
        super::super::catalog(&modules, |_| true).expect("valid with no action");
        let dir = std::env::temp_dir().join(format!("anvil-no-action-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = crate::store::open(&dir.join("s.db")).expect("store");
        let env = Env {
            store: &store,
            clock: &crate::clock::SystemClock,
            author: Author::CliUser,
            modules: &modules,
            principal: anvil_core::Principal::LocalCli,
        };
        let id = || Value::Str("empty".into());
        let input = object([("module", id())]);
        let on = execute("anvil.module.enable", input.clone(), &env).expect("enable");
        assert_eq!(
            on,
            object([
                ("module", id()),
                ("enabled", Value::Bool(true)),
                ("changed", Value::Bool(true)),
                ("problems", Value::List(vec![])),
            ])
        );
        let entry = object([
            ("id", id()),
            ("enabled", Value::Bool(true)),
            ("actions", Value::List(vec![])),
        ]);
        assert_eq!(
            execute("anvil.module.list", object([]), &env).expect("list"),
            object([("modules", Value::List(vec![entry]))])
        );
        let off = execute("anvil.module.disable", input, &env).expect("disable");
        assert_eq!(text(&off, "module"), Some("empty"));
        assert_eq!(enabled(&store, &modules).expect("state"), BTreeSet::new());
    }

    fn switch_input(on: bool) -> Value {
        object([
            ("module", Value::Str("empty".into())),
            ("enabled", Value::Bool(on)),
        ])
    }

    #[test]
    fn switch_is_pilot_only_and_refused_to_every_other_author() {
        // ST-65 cases 3, 4
        let d = descriptors(&["empty"]);
        let a = d
            .iter()
            .find(|a| a.name == "anvil.module.switch")
            .expect("declared");
        assert!(a.pilot_only && a.mutating);
        for author in [Author::CliUser, Author::Assistant] {
            let e = anvil_core::check_pilot(a, author).unwrap_err();
            assert_eq!(e.id(), "pilot_only", "{author:?}");
        }
        assert!(anvil_core::check_pilot(a, Author::UiUser).is_ok());
        assert!(anvil_core::conforms(&a.input, &switch_input(true)).is_ok());
        let unknown = object([
            ("module", Value::Str("nope".into())),
            ("enabled", Value::Bool(true)),
        ]);
        assert!(anvil_core::conforms(&a.input, &unknown).is_err());
        // enable and disable stay on the CLI and MCP
        assert!(
            d.iter()
                .filter(|a| a.name != "anvil.module.switch" && a.name.starts_with("anvil.module."))
                .all(|a| !a.pilot_only)
        );
        assert!(
            descriptors(&[])
                .iter()
                .all(|a| a.name != "anvil.module.switch")
        );
    }

    #[test]
    fn switch_turns_on_and_off_and_writes_only_a_change() {
        // ST-65 cases 1, 2
        let modules: Modules = vec![Box::new(NoAction)];
        let dir = std::env::temp_dir().join(format!("anvil-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = crate::store::open(&dir.join("s.db")).expect("store");
        let env = Env {
            store: &store,
            clock: &crate::clock::SystemClock,
            author: Author::UiUser,
            modules: &modules,
            principal: anvil_core::Principal::Pilot,
        };
        let run =
            |on: bool| execute("anvil.module.switch", switch_input(on), &env).expect("switch");
        let writes = || {
            wait(store.writes_since(Position::START))
                .expect("log")
                .len()
        };
        let out = |on: bool, changed: bool| {
            let mut v = vec![
                ("module", Value::Str("empty".into())),
                ("enabled", Value::Bool(on)),
                ("changed", Value::Bool(changed)),
            ];
            if on {
                v.push(("problems", Value::List(vec![])));
            }
            object(v)
        };
        assert_eq!(run(false), out(false, false), "off is the default here");
        assert_eq!(writes(), 0, "no change, no write");
        assert_eq!(run(true), out(true, true));
        assert_eq!(
            enabled(&store, &modules).expect("state"),
            BTreeSet::from(["empty"])
        );
        let n = writes();
        assert_eq!(run(true), out(true, false));
        assert_eq!(writes(), n, "same state again writes nothing");
        assert_eq!(run(false), out(false, true));
        assert_eq!(enabled(&store, &modules).expect("state"), BTreeSet::new());
    }

    #[test]
    fn only_enable_and_disable_mutate() {
        let d = descriptors(&["m"]);
        let mutating = |n: &str| d.iter().find(|a| a.name == n).expect(n).mutating;
        assert!(mutating("anvil.module.enable") && mutating("anvil.module.disable"));
        assert!(!mutating("anvil.module.list"));
    }
}
