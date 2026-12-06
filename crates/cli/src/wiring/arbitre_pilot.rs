//! Foundation pilot-only actions: `arbitre.item.{done,reopen,choose}`, `arbitre.settings.set`
//! (ST-A1 specs RG-STA1-6.1, 9.5; decisions D-6, Q1 (a), AMB-STA1-1). No surface offers them
//! yet: the GUI (ST-21) does.

use arbitre_core::{
    ActionDescriptor, ActionError, Actor, Change, ItemOp, LocalChange, RecordId, StoredStatus,
    Value, apply_items, decode, encode, is_segment,
};

use super::{Env, action, ids, mutating, object, prop, string, text};
use crate::store::{block_on, map_apply, map_item, wait};

/// Names of the actions of this file.
pub const NAMES: [&str; 4] = [
    "arbitre.item.done",
    "arbitre.item.reopen",
    "arbitre.item.choose",
    "arbitre.settings.set",
];

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let id = || prop("id", "Item id.", true, string(None));
    let status = || {
        vec![
            prop("id", "Item id.", true, string(None)),
            prop(
                "status",
                "Stored status after the call.",
                true,
                string(None),
            ),
            prop(
                "changed",
                "False if it already was so.",
                true,
                arbitre_core::Schema::Boolean,
            ),
        ]
    };
    vec![
        pilot(action(
            "arbitre.item.done",
            "Declares an item done.",
            vec![id()],
            status(),
        )),
        pilot(action(
            "arbitre.item.reopen",
            "Makes a done item active again.",
            vec![id()],
            status(),
        )),
        pilot(action(
            "arbitre.item.choose",
            "Chooses an option of a decision and marks it done.",
            vec![id(), prop("option", "Option key.", true, string(None))],
            vec![
                prop("id", "Item id.", true, string(None)),
                prop("chosen", "The option chosen.", true, string(None)),
            ],
        )),
        pilot(action(
            "arbitre.settings.set",
            "Sets a setting `<owner>.<name>` to a JSON value.",
            vec![
                prop("key", "Setting key, `<owner>.<name>`.", true, string(None)),
                prop("value", "Canonical JSON value.", true, string(None)),
            ],
            vec![prop("key", "Setting key.", true, string(None))],
        )),
    ]
}

/// The grouped item of the memory is closed by the memory only (ST-42 RG-ST42-2.6).
fn guard(id: &str, env: &Env<'_>) -> Result<(), ActionError> {
    if id.starts_with("ph-") || id.starts_with("cl-") {
        return Err(ActionError::refusal(
            "use_chantier_decide",
            "the work item's module closes this item itself: use `agents chantier decide` or `settle`",
        ));
    }
    if wait(arbitre_memory::answer::is_group_item(env.store, id))? {
        return Err(ActionError::refusal(
            "use_memory_answer",
            "the memory closes this item itself: answer its questions with `arbitre memory answer`",
        ));
    }
    Ok(())
}

/// Runs one of `NAMES` (a conforming input); the actor is always the pilot.
pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let get = |k: &str| text(&input, k).expect("required").to_string();
    if name != "arbitre.settings.set" {
        guard(&get("id"), env)?;
    }
    match name {
        "arbitre.item.done" => set_status(get("id"), StoredStatus::Done, env),
        "arbitre.item.reopen" => set_status(get("id"), StoredStatus::Active, env),
        "arbitre.item.choose" => {
            let (id, option) = (get("id"), get("option"));
            let op = ItemOp::Choose {
                id: id.clone(),
                option: option.clone(),
            };
            pilot_apply(env, op)?;
            Ok(object([
                ("id", Value::Str(id)),
                ("chosen", Value::Str(option)),
            ]))
        }
        _ => set_setting(&get("key"), &get("value"), env),
    }
}

fn pilot_apply(env: &Env<'_>, op: ItemOp) -> Result<usize, ActionError> {
    let ops = [op];
    let run = apply_items(
        env.store,
        env.clock,
        env.author,
        Actor::Pilot,
        vec![],
        &ops,
        &[],
    );
    Ok(block_on(run)?.map_err(map_item)?.len())
}

fn set_status(id: String, to: StoredStatus, env: &Env<'_>) -> Result<Value, ActionError> {
    let op = ItemOp::SetStatus { id: id.clone(), to };
    let written = pilot_apply(env, op)?;
    Ok(object([
        ("id", Value::Str(id)),
        ("status", Value::Str(to.as_str().into())),
        ("changed", Value::Bool(written > 0)),
    ]))
}

/// `<owner>.<name>`, owner a module of the build or `arbitre` (RG-STA1-9.5).
fn set_setting(key: &str, value: &str, env: &Env<'_>) -> Result<Value, ActionError> {
    let bad = |why: &str| ActionError::refusal("setting_invalid", format!("{key:?}: {why}"));
    let (owner, name) = key
        .split_once('.')
        .ok_or_else(|| bad("no `<owner>.<name>`"))?;
    if owner != "arbitre" && !ids(env.modules).contains(&owner) {
        return Err(bad("unknown owner"));
    }
    if !is_segment(name) {
        return Err(bad("ill-formed name"));
    }
    let value = decode(value).ok_or_else(|| bad("the value is not canonical JSON"))?;
    let change = LocalChange {
        record: RecordId {
            module: "arbitre".into(),
            category: "settings".into(),
            id: "pilot".into(),
        },
        change: Change::field(key, encode(&value).as_bytes()),
        author: env.author,
    };
    block_on(arbitre_core::Store::apply_local(
        env.store,
        env.clock.now(),
        &[change],
    ))?
    .map_err(map_apply)?;
    Ok(object([("key", Value::Str(key.into()))]))
}

#[cfg(test)]
mod tests {
    use arbitre_core::{
        Actor, Author, ItemOp, ItemType, Recipient, RecordId, Store, StoredStatus, Write,
        apply_items, ready,
    };

    use super::super::{Modules, object, text};
    use super::*;
    use crate::clock::SystemClock;

    struct Fx {
        store: arbitre_sqlite::SqliteStore,
        modules: Modules,
    }

    fn fx(tag: &str) -> Fx {
        let dir = std::env::temp_dir().join(format!("arbitre-pilot-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        Fx {
            store: crate::store::open(&dir.join("s.db")).expect("store"),
            modules: crate::modules::all(),
        }
    }

    impl Fx {
        fn env(&self) -> Env<'_> {
            Env {
                store: &self.store,
                clock: &SystemClock,
                author: Author::UiUser,
                modules: &self.modules,
                #[cfg(feature = "test-actions")]
                caller: None,
            }
        }

        fn run(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
            let input = object(kv.iter().map(|(k, v)| (*k, Value::Str((*v).into()))));
            execute(name, input, &self.env())
        }

        /// A gesture of module `creator` (not necessarily in the build) with `options`.
        fn item(&self, creator: &'static str, id: &str, options: &[(&str, &str)]) {
            let ops = [ItemOp::Create {
                id: Some(id.into()),
                kind: ItemType::Gesture,
                title: "t".into(),
                recipient: Recipient::Pilot,
                origin_object: None,
                parent: None,
                due: None,
                on_behalf_of_user: false,
                options: options
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            }];
            self.apply(creator, &ops);
        }

        fn apply(&self, creator: &'static str, ops: &[ItemOp]) -> Vec<Write> {
            let build = [creator];
            let f = apply_items(
                &self.store,
                &SystemClock,
                Author::CliUser,
                Actor::Module(creator),
                vec![],
                ops,
                &build,
            );
            ready(f).expect("applied")
        }

        fn delete(&self, creator: &'static str, id: &str) {
            let op = ItemOp::SetStatus {
                id: id.into(),
                to: StoredStatus::Deleted,
            };
            self.apply(creator, &[op]);
        }

        fn writes(&self) -> usize {
            let all = ready(self.store.writes_since(arbitre_core::Position::START));
            all.expect("writes").len()
        }
    }

    fn status(v: &Value) -> (&str, bool) {
        let Value::Object(o) = v else { panic!("{v:?}") };
        let changed = o.get("changed") == Some(&Value::Bool(true));
        (text(v, "status").expect("status"), changed)
    }

    #[test]
    fn done_twice_writes_once() {
        // Matrix US-9 row 5; US-6 row 6 (the creator is not in the build).
        let f = fx("done");
        f.item("ghost", "a", &[]);
        let first = f.run("arbitre.item.done", &[("id", "a")]).expect("done");
        assert_eq!(status(&first), ("done", true));
        let n = f.writes();
        let again = f.run("arbitre.item.done", &[("id", "a")]).expect("again");
        assert_eq!(status(&again), ("done", false));
        assert_eq!(f.writes(), n);
    }

    #[test]
    fn done_refuses_unknown_and_deleted() {
        let f = fx("done-bad");
        let e = f.run("arbitre.item.done", &[("id", "nope")]).unwrap_err();
        assert_eq!(e.id(), "item_not_found");
        f.item("ghost", "a", &[]);
        f.delete("ghost", "a");
        let e = f.run("arbitre.item.done", &[("id", "a")]).unwrap_err();
        assert_eq!(e.id(), "status_final");
    }

    #[test]
    fn reopen_makes_done_active_and_deleted_stays_deleted() {
        // D-6.
        let f = fx("reopen");
        f.item("ghost", "a", &[]);
        f.run("arbitre.item.done", &[("id", "a")]).expect("done");
        let r = f
            .run("arbitre.item.reopen", &[("id", "a")])
            .expect("reopen");
        assert_eq!(status(&r), ("active", true));
        f.delete("ghost", "a");
        let e = f.run("arbitre.item.reopen", &[("id", "a")]).unwrap_err();
        assert_eq!(e.id(), "status_final");
    }

    #[test]
    fn choose_records_the_option_and_closes() {
        // Q1 (a).
        let f = fx("choose");
        f.item("ghost", "d", &[("a", "Yes"), ("b", "No")]);
        let bad = [("id", "d"), ("option", "c")];
        let e = f.run("arbitre.item.choose", &bad).unwrap_err();
        assert_eq!(e.id(), "option_invalid");
        let ok = f.run("arbitre.item.choose", &[("id", "d"), ("option", "b")]);
        assert_eq!(text(&ok.expect("chosen"), "chosen"), Some("b"));
        let list = f
            .run("arbitre.item.reopen", &[("id", "d")])
            .expect("reopen");
        assert_eq!(status(&list), ("active", true));
    }

    fn setting(f: &Fx, key: &str) -> Option<String> {
        let rec = RecordId {
            module: "arbitre".into(),
            category: "settings".into(),
            id: "pilot".into(),
        };
        let st = ready(f.store.state(&rec)).expect("state")?;
        st.text(key)
    }

    #[test]
    fn settings_set_writes_the_canonical_json() {
        let f = fx("settings");
        let set = |k: &str, v: &str| f.run("arbitre.settings.set", &[("key", k), ("value", v)]);
        assert_eq!(
            text(&set("arbitre.max-age", "5").expect("set"), "key"),
            Some("arbitre.max-age")
        );
        assert_eq!(setting(&f, "arbitre.max-age").as_deref(), Some("5"));
        set("arbitre.theme", "{\"b\": 1, \"a\": 2}").expect("object");
        assert_eq!(
            setting(&f, "arbitre.theme").as_deref(),
            Some("{\"a\":2,\"b\":1}")
        );
        if cfg!(feature = "test-actions") {
            set("fake-a.limit", "\"x\"").expect("module owner");
        }
    }

    #[test]
    fn settings_set_refuses_bad_keys_and_values() {
        // Matrix US-9 row 6.
        let f = fx("settings-bad");
        let n = f.writes();
        for (k, v) in [
            ("x", "1"),
            ("nobody.x", "1"),
            ("arbitre.", "1"),
            ("arbitre.Bad", "1"),
            ("arbitre.x.y", "1"),
            ("arbitre.x", "not json"),
        ] {
            let e = f
                .run("arbitre.settings.set", &[("key", k), ("value", v)])
                .unwrap_err();
            assert_eq!(e.id(), "setting_invalid", "{k} {v}");
        }
        assert_eq!(f.writes(), n);
    }

    #[test]
    fn the_grouped_item_of_the_memory_is_closed_by_the_memory_only() {
        // ST-42 rows 27, 61: `mg-` items are the memory's once it has its group record
        let f = fx("group-guard");
        f.item("ghost", "mg-1", &[("a", "Yes")]);
        for name in ["arbitre.item.done", "arbitre.item.reopen"] {
            f.run(name, &[("id", "mg-1")])
                .expect("no group record yet: an ordinary item");
        }
        let g = arbitre_memory::record::Group {
            generation: 1,
            item: "mg-1".into(),
        };
        let mut out = arbitre_memory::record::Out::new(Author::System);
        out.group(&g);
        ready(f.store.apply_local(1, &out.changes)).expect("group record");
        let n = f.writes();
        for (name, kv) in [
            ("arbitre.item.done", vec![("id", "mg-1")]),
            ("arbitre.item.reopen", vec![("id", "mg-1")]),
            ("arbitre.item.choose", vec![("id", "mg-1"), ("option", "a")]),
        ] {
            let e = f.run(name, &kv).unwrap_err();
            assert_eq!(e.id(), "use_memory_answer", "{name}");
        }
        assert_eq!(f.writes(), n, "a refusal writes nothing");
        f.item("ghost", "other", &[]);
        f.run("arbitre.item.done", &[("id", "other")])
            .expect("other items are free");
    }

    #[test]
    fn the_phase_and_end_question_items_are_closed_by_the_chantier_module_only() {
        // ST-39 row 23, INV-ST39-15
        let f = fx("chantier-guard");
        f.item("ghost", "ph-0123", &[("validate", "Validate")]);
        f.item("ghost", "cl-c-1", &[("release", "Release")]);
        let n = f.writes();
        for id in ["ph-0123", "cl-c-1"] {
            for (name, kv) in [
                ("arbitre.item.done", vec![("id", id)]),
                ("arbitre.item.reopen", vec![("id", id)]),
                (
                    "arbitre.item.choose",
                    vec![("id", id), ("option", "validate")],
                ),
            ] {
                let e = f.run(name, &kv).unwrap_err();
                assert_eq!(e.id(), "use_chantier_decide", "{name} {id}");
            }
        }
        assert_eq!(f.writes(), n, "a refusal writes nothing");
        f.item("ghost", "pho", &[]);
        f.run("arbitre.item.done", &[("id", "pho")])
            .expect("an id that only looks alike is free");
    }
}
