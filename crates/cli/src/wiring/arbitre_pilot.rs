//! Foundation pilot-only actions: `arbitre.item.{done,reopen,choose}`, `arbitre.settings.set`
//! (ST-A1 specs RG-STA1-6.1, 9.5; decisions D-6, Q1 (a), AMB-STA1-1). No surface offers them
//! yet: the GUI (ST-21) does.

use arbitre_core::{
    ActionDescriptor, ActionError, Actor, Change, ItemOp, LocalChange, RecordId, StoredStatus,
    Value, apply_items, decode, encode, is_segment, is_snake, read_items,
};
use arbitre_plan::{is_plan_question, option_day, planned_change, today};

use super::{Env, action, ids, mutating, object, prop, string, text};
use crate::store::{block_on, map_apply, map_item, wait};

/// Names of the actions of this file.
pub const NAMES: [&str; 5] = [
    "arbitre.item.done",
    "arbitre.item.reopen",
    "arbitre.item.choose",
    "arbitre.item.answer",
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
            "arbitre.item.answer",
            "Answers a question of the day: plans its item for the option's day and closes it.",
            vec![
                id(),
                prop("option", "Option key `plan:<date>`.", true, string(None)),
            ],
            vec![
                prop("id", "Question id.", true, string(None)),
                prop("chosen", "The option chosen.", true, string(None)),
                prop("item", "The item planned.", true, string(None)),
                prop("planned", "The day it is planned for.", true, string(None)),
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
    if wait(read_items(env.store))?
        .0
        .iter()
        .any(|i| i.id == id && is_plan_question(i))
    {
        return Err(ActionError::refusal(
            "use_item_answer",
            "a question of the day is answered with `arbitre.item.answer`",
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
    if name == "arbitre.item.answer" {
        return answer(&get("id"), &get("option"), env);
    }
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

/// The day's option of a question of the day: the planned day and `Choose`, in one apply as the
/// pilot (ST-13 RG-ST13-8).
fn answer(id: &str, option: &str, env: &Env<'_>) -> Result<Value, ActionError> {
    let refuse = |code: &str, why: String| Err(ActionError::refusal(code, why));
    let (items, _) = wait(read_items(env.store))?;
    let Some(q) = items.iter().find(|i| i.id == id) else {
        return refuse("item_not_found", format!("no item {id}"));
    };
    if !is_plan_question(q) {
        return refuse(
            "not_a_question",
            format!("{id} is not a question of the day"),
        );
    }
    if q.stored != StoredStatus::Active || q.chosen.is_some() {
        return refuse("question_closed", format!("{id} is already closed"));
    }
    let day = (q.options.iter().find(|(k, _)| k == option)).and_then(|(k, _)| option_day(k));
    let Some(day) = day else {
        return refuse(
            "option_invalid",
            format!("{option:?} is not an option of {id}"),
        );
    };
    let item = q.origin_object.clone().unwrap_or_default();
    let live = items
        .iter()
        .any(|i| i.id == item && i.stored == StoredStatus::Active);
    if day < today(env.clock).as_str() || !live {
        return refuse(
            "question_stale",
            format!("{id} is out of date: read the day again"),
        );
    }
    let planned = LocalChange {
        record: RecordId {
            module: "plan".into(),
            category: "item".into(),
            id: item.clone(),
        },
        change: planned_change(Some(day)),
        author: env.author,
    };
    let ops = [ItemOp::Choose {
        id: id.into(),
        option: option.into(),
    }];
    let run = apply_items(
        env.store,
        env.clock,
        env.author,
        Actor::Pilot,
        vec![planned],
        &ops,
        &[],
    );
    block_on(run)?.map_err(map_item)?;
    Ok(object([
        ("id", Value::Str(id.into())),
        ("chosen", Value::Str(option.into())),
        ("item", Value::Str(item)),
        ("planned", Value::Str(day.into())),
    ]))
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
    if !is_segment(name) && !is_snake(name) {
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
                principal: arbitre_core::Principal::Pilot,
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
    fn settings_set_takes_the_snake_name_the_ui_sends_for_the_window_minutes() {
        // ST-90: gate and presence read `arbitre.presence_minutes`; the name grammar refused it.
        let f = fx("settings-snake");
        f.run(
            "arbitre.settings.set",
            &[("key", "arbitre.presence_minutes"), ("value", "30")],
        )
        .expect("set");
        assert_eq!(
            setting(&f, "arbitre.presence_minutes").as_deref(),
            Some("30")
        );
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
            ("arbitre.x__y", "1"),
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

    const FUTURE: &str = "2099-01-01";
    const PAST: &str = "2000-01-01";

    /// An open question of module `plan` about item `x`, with a `plan:` option per day.
    fn question(f: &Fx, id: &str, x: &str, days: &[&str]) {
        let options = days
            .iter()
            .map(|d| (format!("plan:{d}"), format!("day {d}")))
            .collect();
        let ops = [ItemOp::Create {
            id: Some(id.into()),
            kind: ItemType::PendingDecision,
            title: "q".into(),
            recipient: Recipient::Pilot,
            origin_object: Some(x.into()),
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options,
        }];
        f.apply("plan", &ops);
    }

    fn planned(f: &Fx, x: &str) -> Option<String> {
        let rec = RecordId {
            module: "plan".into(),
            category: "item".into(),
            id: x.into(),
        };
        ready(f.store.state(&rec))
            .expect("state")?
            .text("planned_day")
    }

    fn answer(f: &Fx, id: &str, option: &str) -> Result<Value, ActionError> {
        f.run("arbitre.item.answer", &[("id", id), ("option", option)])
    }

    fn day(d: &str) -> String {
        format!("plan:{d}")
    }

    #[test]
    fn answer_plans_the_item_and_closes_the_question() {
        // ST-13 case 46
        let f = fx("answer");
        f.item("ghost", "x", &[]);
        question(&f, "plan-q-urgent-d-x", "x", &[PAST, FUTURE]);
        let out = answer(&f, "plan-q-urgent-d-x", &day(FUTURE)).expect("answered");
        assert_eq!(text(&out, "item"), Some("x"));
        assert_eq!(text(&out, "planned"), Some(FUTURE));
        assert_eq!(planned(&f, "x").as_deref(), Some("\"2099-01-01\""));
        let (items, _) = ready(arbitre_core::read_items(&f.store)).expect("items");
        let q = items
            .iter()
            .find(|i| i.id == "plan-q-urgent-d-x")
            .expect("q");
        assert_eq!(q.stored, StoredStatus::Done);
        assert_eq!(q.chosen.as_deref(), Some("plan:2099-01-01"));
    }

    #[test]
    fn answer_refuses_and_writes_nothing() {
        // ST-13 cases 47, 48
        let f = fx("answer-bad");
        f.item("ghost", "x", &[]);
        f.item("ghost", "plain", &[("plan:2099-01-01", "d")]);
        question(&f, "plan-q-a", "x", &[PAST, FUTURE]);
        question(&f, "plan-q-gone", "nobody", &[FUTURE]);
        question(&f, "plan-q-done", "x", &[FUTURE]);
        answer(&f, "plan-q-done", &day(FUTURE)).expect("first answer");
        let n = f.writes();
        let id = |r: Result<Value, ActionError>| r.unwrap_err().id().to_string();
        let closed = answer(&f, "plan-q-done", &day(FUTURE));
        assert_eq!(id(closed), "question_closed");
        let other = answer(&f, "plan-q-a", "plan:2099-01-02");
        assert_eq!(id(other), "option_invalid");
        assert_eq!(id(answer(&f, "plan-q-a", "soon")), "option_invalid");
        let past = answer(&f, "plan-q-a", &day(PAST));
        assert_eq!(id(past), "question_stale");
        let gone = answer(&f, "plan-q-gone", &day(FUTURE));
        assert_eq!(id(gone), "question_stale");
        assert_eq!(id(answer(&f, "plain", &day(FUTURE))), "not_a_question");
        assert_eq!(id(answer(&f, "nope", &day(FUTURE))), "item_not_found");
        assert_eq!(f.writes(), n, "a refusal writes nothing");
        assert_eq!(planned(&f, "nobody"), None);
    }

    #[test]
    fn a_reopened_question_is_closed_and_cannot_be_answered_again() {
        let f = fx("answer-reopened");
        f.item("ghost", "x", &[]);
        question(&f, "plan-q-a", "x", &[FUTURE]);
        answer(&f, "plan-q-a", &day(FUTURE)).expect("first answer");
        let reopen = ItemOp::SetStatus {
            id: "plan-q-a".into(),
            to: StoredStatus::Active,
        };
        pilot_apply(&f.env(), reopen).expect("reopened");
        let n = f.writes();
        let e = answer(&f, "plan-q-a", &day(FUTURE)).unwrap_err();
        assert_eq!(e.id(), "question_closed");
        assert_eq!(f.writes(), n);
    }

    #[test]
    fn a_question_of_the_day_is_answered_by_answer_only() {
        // ST-13 case 49: the predicate, not the prefix
        let f = fx("answer-guard");
        f.item("ghost", "x", &[]);
        question(&f, "plan-q-a", "x", &[FUTURE]);
        f.item("ghost", "plan-q-look", &[("a", "Yes")]);
        let n = f.writes();
        for (name, kv) in [
            ("arbitre.item.done", vec![("id", "plan-q-a")]),
            ("arbitre.item.reopen", vec![("id", "plan-q-a")]),
            (
                "arbitre.item.choose",
                vec![("id", "plan-q-a"), ("option", "plan:2099-01-01")],
            ),
        ] {
            let e = f.run(name, &kv).unwrap_err();
            assert_eq!(e.id(), "use_item_answer", "{name}");
        }
        assert_eq!(f.writes(), n);
        f.run("arbitre.item.done", &[("id", "plan-q-look")])
            .expect("an id that only looks alike, from another creator, is free");
    }

    #[test]
    fn answer_is_pilot_only() {
        // ST-13 case 47: the author check is the dispatcher's (`execute` alone never runs it)
        let a = descriptors()
            .into_iter()
            .find(|a| a.name == "arbitre.item.answer")
            .expect("declared");
        assert!(a.pilot_only && a.mutating);
        for author in [Author::CliUser, Author::Assistant] {
            let e = arbitre_core::check_pilot(&a, author).unwrap_err();
            assert_eq!(e.id(), "pilot_only", "{author:?}");
        }
        assert!(arbitre_core::check_pilot(&a, Author::UiUser).is_ok());
    }
}
