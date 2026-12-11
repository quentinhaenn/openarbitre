//! Foundation `arbitre.source.*`: the reconciliation run and the pilot's answers (ST-34 specs
//! RG-ST34-1.5, 3.1, 3.2, 5.1, 6.1; archi D-1 to D-6). Pure rules: `arbitre_core::source`;
//! bounded reads: `arbitre_sources::refresh`.

use std::collections::BTreeMap;

use arbitre_core::{
    ActionDescriptor, ActionError, Actor, Author, Change, Citation, Cited, Facts, Forge, Item,
    ItemOp, LocalChange, RecordId, Schema, Settings, Status, Store, StoredStatus, Value, answer,
    apply_items, candidates, decode, flagged, freshness, question_ops, read_items,
    reconcile_source,
};
use arbitre_sources::refresh::{refresh, select};

use super::{Env, action, list, mutating, object, prop, string, text};
use crate::store::{block_on, map_item, wait};

pub const NAMES: [&str; 4] = [
    "arbitre.source.refresh",
    "arbitre.source.status",
    "arbitre.source.suspect",
    "arbitre.source.answer",
];

fn count(name: &str, description: &str, required: bool) -> arbitre_core::Property {
    let schema = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    prop(name, description, required, schema)
}

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let id = || prop("id", "Gesture id.", true, string(None));
    vec![
        mutating(action(
            "arbitre.source.refresh",
            "Reads the forge for the cited objects and reconciles the gestures.",
            vec![],
            vec![
                count("read", "Forge calls made.", true),
                count("closed", "Gestures closed at the forge.", true),
                count("reopened", "Gestures reopened at the forge.", true),
                count(
                    "withdrawn",
                    "Pilot gestures withdrawn by their agent.",
                    true,
                ),
                count("flagged", "Gestures citing a closed object.", true),
                count("unknown", "Gestures that cannot be verified now.", true),
                count("failed", "Readings that failed.", true),
                count(
                    "unread",
                    "Objects due but not read: no environment or no account.",
                    true,
                ),
                prop("errors", "Why readings failed.", true, list(string(None))),
                prop(
                    "invalid",
                    "Gestures with a malformed object, skipped.",
                    true,
                    list(string(None)),
                ),
            ],
        )),
        action(
            "arbitre.source.status",
            "Reading state of the gestures; reads nothing from the forge.",
            vec![],
            vec![
                count(
                    "verifiable",
                    "Active gestures with a readable main object.",
                    true,
                ),
                count("unknown", "Of those, not verifiable now.", true),
                prop(
                    "due",
                    "A reading is older than the max age.",
                    true,
                    Schema::Boolean,
                ),
                count("candidates", "Gestures the pilot suspects done.", true),
                count(
                    "age",
                    "Age in ms of the oldest reading; absent if never read.",
                    false,
                ),
            ],
        ),
        pilot(action(
            "arbitre.source.suspect",
            "Flags a by-hand gesture as maybe already done; it joins the grouped question.",
            vec![id()],
            vec![
                prop("id", "Gesture id.", true, string(None)),
                prop(
                    "changed",
                    "False if already flagged.",
                    true,
                    Schema::Boolean,
                ),
            ],
        )),
        pilot(action(
            "arbitre.source.answer",
            "Answers the grouped question: all_done or none.",
            vec![prop("option", "all_done or none.", true, string(None))],
            vec![count("closed", "Gestures declared done.", true)],
        )),
    ]
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.source.refresh" => {
            let settings = pilot_settings(env)?;
            run(env, &|e| {
                crate::modules::envforge::forge_for(env.store, e, settings.timeout)
                    .map(|f| Box::new(f) as Box<dyn Forge>)
            })
        }
        "arbitre.source.status" => status(env),
        "arbitre.source.suspect" => suspect(text(&input, "id").expect("required"), env),
        _ => answer_question(text(&input, "option").expect("required"), env),
    }
}

/// What a run reads from the store.
struct Pile {
    items: Vec<Item>,
    cites: Vec<Citation>,
    /// Form of each gesture (`authorize`, `by_hand`, `decision`).
    forms: BTreeMap<String, String>,
    /// Repository path of each gesture (its environment is derived from it, ST-148).
    repos: BTreeMap<String, String>,
    facts: Facts,
    settings: Settings,
}

fn pilot_settings(env: &Env<'_>) -> Result<Settings, ActionError> {
    let rec = RecordId {
        module: "arbitre".into(),
        category: "settings".into(),
        id: "pilot".into(),
    };
    let st = wait(env.store.state(&rec))?;
    let settings = Settings::from_pilot(|k| st.as_ref().and_then(|s| s.text(k)));
    Ok(settings)
}

fn load(env: &Env<'_>) -> Result<Pile, ActionError> {
    let (items, _) = wait(read_items(env.store))?;
    let settings = pilot_settings(env)?;
    let facts = Facts::decode(&wait(env.store.records("arbitre", "source"))?);
    let (mut cites, mut forms, mut repos) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    for (r, st) in wait(env.store.records("agents", "gesture"))? {
        let Some(item) = items.iter().find(|i| i.id == r.id) else {
            continue;
        };
        if st.status != Status::Present {
            continue;
        }
        let objects = match st.text("objects").as_deref().and_then(decode) {
            Some(Value::List(l)) => l
                .into_iter()
                .filter_map(|v| match v {
                    Value::Str(s) => Some(s),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let form = st.text("form").unwrap_or_default();
        cites.push(Citation {
            item: r.id.clone(),
            main: item.origin_object.clone(),
            others: objects.into_iter().skip(1).collect(),
            authorize: form == "authorize",
            // Absent until ST-37 (execution).
            taken: st.text("taken_at").is_some_and(|t| !t.is_empty()),
        });
        repos.insert(r.id.clone(), st.text("repo").unwrap_or_default());
        forms.insert(r.id, form);
    }
    Ok(Pile {
        items,
        cites,
        forms,
        repos,
        facts,
        settings,
    })
}

fn changes(id: String, fields: Vec<(&'static str, String)>, author: Author) -> Vec<LocalChange> {
    let record = RecordId {
        module: "arbitre".into(),
        category: "source".into(),
        id,
    };
    fields
        .into_iter()
        .map(|(k, v)| LocalChange {
            record: record.clone(),
            change: Change::field(k, v.as_bytes()),
            author,
        })
        .collect()
}

fn int(n: usize) -> Value {
    Value::Int(n as i64)
}

fn apply(
    env: &Env<'_>,
    actor: Actor<'_>,
    author: Author,
    own: Vec<LocalChange>,
    ops: &[ItemOp],
) -> Result<(), ActionError> {
    if own.is_empty() && ops.is_empty() {
        return Ok(());
    }
    let run = apply_items(env.store, env.clock, author, actor, own, ops, &["agents"]);
    block_on(run)?.map_err(map_item)?;
    Ok(())
}

fn set_count(ops: &[ItemOp], to: StoredStatus) -> usize {
    ops.iter()
        .filter(|o| matches!(o, ItemOp::SetStatus { to: t, .. } if *t == to))
        .count()
}

/// One run with a forge per environment (`forge_for(environment)`, `None` without an account):
/// select once within the budget, read each environment's objects with its forge, count the
/// rest as `unread` (ST-148 RG-148-4). Statuses are closed as `Module("agents")`, the source
/// named in the fact and the alert (D-3).
pub fn run(
    env: &Env<'_>,
    forge_for: &dyn Fn(&str) -> Option<Box<dyn Forge>>,
) -> Result<Value, ActionError> {
    let p = load(env)?;
    let now = env.clock.now();
    let projects = wait(arbitre_memory::ops::projects(env.store))?;
    let live = |c: &&Citation| {
        p.items
            .iter()
            .any(|i| i.id == c.item && i.stored != StoredStatus::Deleted)
    };
    let mut objects: Vec<String> = Vec::new();
    // Environment of an object: the one of its first citing gesture.
    let mut owner: BTreeMap<String, Option<&'static str>> = BTreeMap::new();
    for c in p.cites.iter().filter(live) {
        let repo = p.repos.get(&c.item).map_or("", String::as_str);
        let environment = crate::modules::envforge::environment_of(repo, &projects);
        for o in c.main.iter().chain(&c.others) {
            objects.push(o.clone());
            if let Ok(Some(cited)) = Cited::parse(o) {
                owner.entry(cited.key()).or_insert(environment);
            }
        }
    }
    let wanted = select(&objects, &p.facts, now, &p.settings);
    let mut by_env: BTreeMap<&str, Vec<Cited>> = BTreeMap::new();
    let mut unread = 0;
    for c in wanted {
        match owner.get(&c.key()).copied().flatten() {
            Some(e) => by_env.entry(e).or_default().push(c),
            None => unread += 1,
        }
    }
    let mut read = Vec::new();
    for (e, cited) in by_env {
        match forge_for(e) {
            Some(forge) => read.extend(block_on(refresh(&*forge, cited, || env.clock.now()))?),
            None => unread += cited.len(),
        }
    }
    let calls = read.len();
    let mut facts = p.facts.clone();
    let mut own = Vec::new();
    let mut errors = Vec::new();
    for (key, r) in read {
        if let Err(e) = &r.result {
            errors.push(Value::Str(format!("{key}: {e:?}")));
        }
        // `select` rereads only a reading older than the max age: each one is worth a write.
        own.extend(changes(format!("o:{key}"), r.fields(), Author::System));
        facts.readings.insert(key, r);
    }
    let plan = reconcile_source(true, &p.items, &p.cites, &facts, &p.settings);
    for (id, g) in &plan.facts {
        own.extend(changes(format!("g:{id}"), g.fields(), Author::System));
        facts.gestures.insert(id.clone(), g.clone());
    }
    apply(env, Actor::Module("agents"), Author::System, own, &plan.ops)?;
    let (items, _) = wait(read_items(env.store))?;
    apply(
        env,
        Actor::Foundation,
        Author::System,
        Vec::new(),
        &question_ops(&items, &facts),
    )?;
    for (i, line) in plan.alerts.iter().enumerate() {
        // One signal id per millisecond: spread the run's alerts.
        crate::signals::deposit(env.store, now + i as u64, "sources", line)?;
    }
    let fresh = freshness(&items, &p.cites, &facts, env.clock.now(), &p.settings);
    let failed = errors.len();
    Ok(object([
        ("read", int(calls)),
        ("closed", int(set_count(&plan.ops, StoredStatus::Done))),
        ("reopened", int(set_count(&plan.ops, StoredStatus::Active))),
        (
            "withdrawn",
            int(set_count(&plan.ops, StoredStatus::Deleted)),
        ),
        (
            "flagged",
            int(p.cites.iter().filter(|c| flagged(&facts, &c.item)).count()),
        ),
        ("unknown", int(fresh.unknown)),
        ("failed", int(failed)),
        ("unread", int(unread)),
        ("errors", Value::List(errors)),
        (
            "invalid",
            Value::List(plan.invalid.into_iter().map(Value::Str).collect()),
        ),
    ]))
}

fn status(env: &Env<'_>) -> Result<Value, ActionError> {
    let p = load(env)?;
    let f = freshness(&p.items, &p.cites, &p.facts, env.clock.now(), &p.settings);
    let mut out = vec![
        ("verifiable", int(f.verifiable)),
        ("unknown", int(f.unknown)),
        ("due", Value::Bool(f.due)),
        ("candidates", int(candidates(&p.items, &p.facts).len())),
    ];
    if let Some(age) = f.age {
        out.push(("age", Value::Int(age as i64)));
    }
    Ok(object(out))
}

/// The pilot flags a by-hand gesture; fact and question in one apply (RG-ST34-3.1, Q3 (c)).
fn suspect(id: &str, env: &Env<'_>) -> Result<Value, ActionError> {
    let p = load(env)?;
    let item = p
        .items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| ActionError::refusal("item_not_found", format!("no item {id}")))?;
    let by_hand = p.forms.get(id).is_some_and(|f| f == "by_hand");
    if !by_hand || item.stored != StoredStatus::Active {
        return Err(ActionError::refusal(
            "not_suspectable",
            format!("{id} is not an active by-hand gesture"),
        ));
    }
    let mut facts = p.facts.clone();
    let g = facts.gestures.entry(id.into()).or_default();
    let changed = !g.suspected;
    g.suspected = true;
    let own = if changed {
        changes(format!("g:{id}"), g.fields(), env.author)
    } else {
        Vec::new()
    };
    apply(
        env,
        Actor::Pilot,
        env.author,
        own,
        &question_ops(&p.items, &facts),
    )?;
    Ok(object([
        ("id", Value::Str(id.into())),
        ("changed", Value::Bool(changed)),
    ]))
}

/// The pilot's answer, one atomic apply as the pilot (RG-ST34-3.2, DA F-1).
fn answer_question(option: &str, env: &Env<'_>) -> Result<Value, ActionError> {
    let p = load(env)?;
    let (ops, cleared) = answer(option, &p.items, &p.facts)?;
    let own = cleared
        .into_iter()
        .flat_map(|(id, g)| changes(format!("g:{id}"), g.fields(), env.author))
        .collect();
    apply(env, Actor::Pilot, env.author, own, &ops)?;
    let closed = if option == "all_done" {
        candidates(&p.items, &p.facts).len()
    } else {
        0
    };
    Ok(object([("closed", int(closed))]))
}

#[cfg(test)]
mod tests {
    use arbitre_core::{
        Creator, ForgeKind, ForgeObject, ForgeState, ItemType, PortError, Position, Recipient,
        SimClock, SimForge, encode, ready,
    };
    use arbitre_memory::ops::{self, Ctx as MemCtx};
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::super::Modules;
    use super::*;

    const NOW: u64 = 1_768_485_900_000;
    const PR: &str = "code_review:acme/app#36";
    /// Repositories of the declared projects `e` (employer) and `p` (personal).
    const EMPLOYER: &str = "/repos/e";
    const PERSONAL: &str = "/repos/p";

    type Reads = Rc<RefCell<Vec<(String, String)>>>;

    /// A `SimForge` that records `(environment, locator)` of each read.
    struct Tagged {
        tag: &'static str,
        sim: Rc<SimForge>,
        reads: Reads,
    }

    impl Forge for Tagged {
        fn read<'a>(
            &'a self,
            kind: ForgeKind,
            locator: &'a str,
        ) -> arbitre_core::LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
            self.reads
                .borrow_mut()
                .push((self.tag.into(), locator.into()));
            self.sim.read(kind, locator)
        }
    }

    struct Fx {
        store: arbitre_sqlite::SqliteStore,
        modules: Modules,
        clock: SimClock,
        /// Forge of the `employer` account.
        forge: Rc<SimForge>,
        personal: Rc<SimForge>,
        reads: Reads,
        /// Environments with an account bound.
        bound: RefCell<Vec<&'static str>>,
    }

    fn fx(tag: &str) -> Fx {
        let dir = std::env::temp_dir().join(format!("arbitre-src-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = crate::store::open(&dir.join("s.db")).expect("store");
        let clock = SimClock::new(NOW);
        let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
        for (name, env, repo) in [("e", "employer", EMPLOYER), ("p", "personal", PERSONAL)] {
            ready(ops::set_project(
                &store,
                &ctx,
                name,
                env,
                &[repo.to_string()],
            ))
            .expect("project");
        }
        Fx {
            store,
            modules: crate::modules::all(),
            clock,
            forge: Rc::default(),
            personal: Rc::default(),
            reads: Rc::default(),
            bound: RefCell::new(vec!["employer", "personal"]),
        }
    }

    fn object_of(state: ForgeState, passed: bool) -> ForgeObject {
        ForgeObject {
            state,
            version: 1,
            head: None,
            passed,
        }
    }

    impl Fx {
        fn env(&self, author: Author) -> Env<'_> {
            Env {
                store: &self.store,
                clock: &self.clock,
                author,
                modules: &self.modules,
                principal: match author {
                    Author::UiUser => arbitre_core::Principal::Pilot,
                    Author::CliUser => arbitre_core::Principal::LocalCli,
                    _ => arbitre_core::Principal::Agent { session: None },
                },
            }
        }

        /// A gesture as the agents module writes it: item plus extension record.
        fn gesture(&self, id: &str, recipient: Recipient, form: &str, objects: &[&str]) {
            self.gesture_in(id, EMPLOYER, recipient, form, objects);
        }

        fn gesture_in(
            &self,
            id: &str,
            repo: &str,
            recipient: Recipient,
            form: &str,
            objects: &[&str],
        ) {
            let op = ItemOp::Create {
                id: Some(id.into()),
                kind: ItemType::Gesture,
                title: format!("title {id}"),
                recipient,
                origin_object: objects.first().map(|o| o.to_string()),
                parent: None,
                due: None,
                on_behalf_of_user: false,
                options: vec![],
            };
            let list = Value::List(objects.iter().map(|o| Value::Str(o.to_string())).collect());
            let own = [
                ("form", form.to_string()),
                ("objects", encode(&list)),
                ("repo", repo.to_string()),
            ]
            .into_iter()
            .map(|(k, v)| LocalChange {
                record: RecordId {
                    module: "agents".into(),
                    category: "gesture".into(),
                    id: id.into(),
                },
                change: Change::field(k, v.as_bytes()),
                author: Author::CliUser,
            })
            .collect();
            let ops = [op];
            let f = apply_items(
                &self.store,
                &self.clock,
                Author::CliUser,
                Actor::Module("agents"),
                own,
                &ops,
                &["agents"],
            );
            ready(f).expect("created");
        }

        fn lookup(&self, env: &str) -> Option<Box<dyn Forge>> {
            let (tag, sim) = match env {
                "employer" => ("employer", &self.forge),
                "personal" => ("personal", &self.personal),
                _ => return None,
            };
            self.bound.borrow().contains(&tag).then(|| {
                Box::new(Tagged {
                    tag,
                    sim: sim.clone(),
                    reads: self.reads.clone(),
                }) as Box<dyn Forge>
            })
        }

        fn refresh(&self) -> Value {
            run(&self.env(Author::System), &|e| self.lookup(e)).expect("run")
        }

        fn reads(&self) -> Vec<(String, String)> {
            let mut r = self.reads.borrow().clone();
            r.sort();
            r
        }

        fn n(out: &Value, key: &str) -> i64 {
            let Value::Object(o) = out else { panic!() };
            match o.get(key) {
                Some(Value::Int(n)) => *n,
                other => panic!("{key}: {other:?}"),
            }
        }

        fn stored(&self, id: &str) -> StoredStatus {
            let (items, _) = ready(read_items(&self.store)).expect("items");
            items.iter().find(|i| i.id == id).expect(id).stored
        }

        fn writes(&self) -> usize {
            ready(self.store.writes_since(Position::START))
                .expect("writes")
                .len()
        }

        fn signals(&self) -> Vec<String> {
            ready(self.store.records("arbitre", "signal"))
                .expect("signals")
                .iter()
                .filter_map(|(_, s)| s.text("message"))
                .collect()
        }
    }

    #[test]
    fn a_merged_main_object_closes_the_gesture_and_alerts() {
        // Matrix rows 1, 18 (closed outside the executor), PROP-ST34-1.
        let f = fx("merged");
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        f.forge.put(
            ForgeKind::Review,
            "acme/app#36",
            object_of(ForgeState::Merged, false),
        );
        let out = f.refresh();
        assert_eq!(Fx::n(&out, "closed"), 1);
        assert_eq!(f.stored("g1"), StoredStatus::Done);
        let fact = ready(f.store.records("arbitre", "source")).expect("facts");
        let g = Facts::decode(&fact).gestures["g1"].clone();
        assert_eq!(g.closed_by, Some(1));
        assert_eq!(f.signals(), ["title g1: done outside the executor"]);
        // Done and settled: a second run adds no write and no call.
        let n = f.writes();
        f.clock.advance(1);
        assert_eq!(Fx::n(&f.refresh(), "read"), 0);
        assert_eq!(f.writes(), n);
    }

    #[test]
    fn an_open_main_object_changes_nothing_but_the_reading() {
        let f = fx("open");
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        f.forge.put(
            ForgeKind::Review,
            "acme/app#36",
            object_of(ForgeState::Open, false),
        );
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "read"), Fx::n(&out, "closed")), (1, 0));
        assert_eq!(f.stored("g1"), StoredStatus::Active);
        assert!(f.signals().is_empty());
    }

    #[test]
    fn a_failed_ci_run_leaves_the_gesture_active() {
        // Matrix row 26, Q2 (b).
        let f = fx("ci");
        let run = "ci_run:acme/app/runs/9";
        f.gesture("g1", Recipient::Pilot, "authorize", &[run]);
        f.forge.put(
            ForgeKind::CiRun,
            "acme/app/runs/9",
            object_of(ForgeState::Closed, false),
        );
        assert_eq!(Fx::n(&f.refresh(), "closed"), 0);
        assert_eq!(f.stored("g1"), StoredStatus::Active);
    }

    #[test]
    fn a_down_forge_keeps_everything_and_shows_unknown() {
        // Matrix row 5, PROP-ST34-4.
        let f = fx("down");
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        f.forge.fail_next(PortError::Unreachable);
        let out = f.refresh();
        assert_eq!(
            (
                Fx::n(&out, "closed"),
                Fx::n(&out, "failed"),
                Fx::n(&out, "unknown")
            ),
            (0, 1, 1)
        );
        assert_eq!(f.stored("g1"), StoredStatus::Active);
        let st = status(&f.env(Author::CliUser)).expect("status");
        assert_eq!((Fx::n(&st, "unknown"), Fx::n(&st, "age")), (1, 0));
    }

    #[test]
    fn a_closed_secondary_object_flags_without_closing() {
        // Matrix row 3, PROP-ST34-3.
        let f = fx("flag");
        f.gesture(
            "g1",
            Recipient::Pilot,
            "authorize",
            &[PR, "code_review:acme/app#40"],
        );
        f.forge.put(
            ForgeKind::Review,
            "acme/app#36",
            object_of(ForgeState::Open, false),
        );
        f.forge.put(
            ForgeKind::Review,
            "acme/app#40",
            object_of(ForgeState::Merged, false),
        );
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "flagged"), Fx::n(&out, "closed")), (1, 0));
        assert_eq!(f.stored("g1"), StoredStatus::Active);
    }

    #[test]
    fn a_malformed_object_is_listed_and_the_others_still_run() {
        // Matrix row 10.
        let f = fx("bad");
        f.gesture("bad", Recipient::Pilot, "authorize", &["code_review:nope"]);
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        f.forge.put(
            ForgeKind::Review,
            "acme/app#36",
            object_of(ForgeState::Merged, false),
        );
        let out = f.refresh();
        assert_eq!(out, {
            let Value::Object(o) = &out else { panic!() };
            let mut o = o.clone();
            o.insert(
                "invalid".into(),
                Value::List(vec![Value::Str("bad".into())]),
            );
            Value::Object(o)
        });
        assert_eq!(f.stored("g1"), StoredStatus::Done);
        assert_eq!(f.stored("bad"), StoredStatus::Active);
    }

    #[test]
    fn a_second_run_after_the_max_age_refreshes_the_stored_reading() {
        // Matrix row 6; RG-ST34-5.2 (an aged reading is read again and stored).
        let f = fx("aged");
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        f.forge.put(
            ForgeKind::Review,
            "acme/app#36",
            object_of(ForgeState::Open, false),
        );
        f.refresh();
        f.clock.advance(130_000);
        assert_eq!(Fx::n(&f.refresh(), "read"), 1);
        let st = status(&f.env(Author::CliUser)).expect("status");
        let Value::Object(o) = &st else { panic!() };
        assert_eq!(
            (o.get("due"), Fx::n(&st, "age")),
            (Some(&Value::Bool(false)), 0)
        );
    }

    #[test]
    fn status_reads_without_writing_and_says_due() {
        // Matrix row 25, PROP-ST34-6.
        let f = fx("status");
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        let n = f.writes();
        let st = status(&f.env(Author::CliUser)).expect("status");
        let Value::Object(o) = &st else { panic!() };
        assert_eq!(o.get("due"), Some(&Value::Bool(true)));
        assert_eq!(o.get("age"), None);
        assert_eq!(f.writes(), n);
    }

    #[test]
    fn suspect_then_answer_all_done_closes_by_the_pilot() {
        // Matrix rows 19, 21, 23; INV-ST34-5.
        let f = fx("answer");
        f.gesture("h1", Recipient::Pilot, "by_hand", &[]);
        f.gesture("h2", Recipient::Pilot, "by_hand", &[]);
        f.gesture("d1", Recipient::Pilot, "decision", &[]);
        let pilot = f.env(Author::UiUser);
        assert_eq!(suspect("d1", &pilot).unwrap_err().id(), "not_suspectable");
        suspect("h1", &pilot).expect("h1");
        assert_eq!(
            text(&suspect("h1", &pilot).expect("again"), "id"),
            Some("h1")
        );
        suspect("h2", &pilot).expect("h2");
        let (items, _) = ready(read_items(&f.store)).expect("items");
        let q: Vec<_> = items
            .iter()
            .filter(|i| i.id.starts_with("source-already-done"))
            .collect();
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].creator, Creator::Foundation);
        assert!(q[0].title.starts_with("Already done? 2"));
        let out = answer_question("all_done", &pilot).expect("answer");
        assert_eq!(Fx::n(&out, "closed"), 2);
        assert_eq!(f.stored("h1"), StoredStatus::Done);
        assert_eq!(f.stored("d1"), StoredStatus::Active);
        assert_eq!(f.stored("source-already-done-0"), StoredStatus::Done);
        assert_eq!(
            answer_question("maybe", &pilot).unwrap_err().id(),
            "option_invalid"
        );
    }

    #[test]
    fn answer_none_keeps_the_gestures_and_the_question_is_gone() {
        let f = fx("none");
        f.gesture("h1", Recipient::Pilot, "by_hand", &[]);
        let pilot = f.env(Author::UiUser);
        suspect("h1", &pilot).expect("h1");
        assert_eq!(
            Fx::n(&answer_question("none", &pilot).unwrap(), "closed"),
            0
        );
        assert_eq!(f.stored("h1"), StoredStatus::Active);
        assert_eq!(f.stored("source-already-done-0"), StoredStatus::Done);
        // No longer a candidate: a run creates no new question.
        f.refresh();
        let (items, _) = ready(read_items(&f.store)).expect("items");
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn a_question_over_gestures_closed_elsewhere_is_retired_by_a_run() {
        // RG-ST34-3.1: N becomes empty.
        let f = fx("retire");
        f.gesture("h1", Recipient::Pilot, "by_hand", &[]);
        suspect("h1", &f.env(Author::UiUser)).expect("h1");
        let done = [ItemOp::SetStatus {
            id: "h1".into(),
            to: StoredStatus::Done,
        }];
        let r = apply_items(
            &f.store,
            &f.clock,
            Author::UiUser,
            Actor::Pilot,
            vec![],
            &done,
            &[],
        );
        ready(r).expect("done");
        f.refresh();
        assert_eq!(f.stored("source-already-done-0"), StoredStatus::Deleted);
    }

    #[test]
    fn pilot_actions_are_pilot_only_and_the_others_are_not() {
        let d = descriptors();
        let only = |n: &str| d.iter().find(|a| a.name == n).expect(n).pilot_only;
        assert!(only("arbitre.source.suspect") && only("arbitre.source.answer"));
        assert!(!only("arbitre.source.refresh") && !only("arbitre.source.status"));
    }
    fn open(f: &Fx, sim: &SimForge, locator: &str) {
        let _ = f;
        sim.put(
            ForgeKind::Review,
            locator,
            object_of(ForgeState::Open, false),
        );
    }

    #[test]
    fn each_environment_reads_with_its_own_forge() {
        // ST-148 CASE-148-1.
        let f = fx("per-env");
        f.gesture_in("g1", EMPLOYER, Recipient::Pilot, "authorize", &[PR]);
        f.gesture_in(
            "g2",
            PERSONAL,
            Recipient::Pilot,
            "authorize",
            &["code_review:me/blog#2"],
        );
        open(&f, &f.forge, "acme/app#36");
        open(&f, &f.personal, "me/blog#2");
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "read"), Fx::n(&out, "unread")), (2, 0));
        assert_eq!(
            f.reads(),
            [
                ("employer".to_string(), "acme/app#36".to_string()),
                ("personal".to_string(), "me/blog#2".to_string())
            ]
        );
    }

    #[test]
    fn unassigned_gesture_is_not_read() {
        // ST-148 CASE-148-2.
        let f = fx("unassigned");
        f.gesture_in("g1", "/repos/x", Recipient::Pilot, "authorize", &[PR]);
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "read"), Fx::n(&out, "unread")), (0, 1));
        assert!(f.reads().is_empty());
        assert_eq!(f.stored("g1"), StoredStatus::Active);
    }

    #[test]
    fn missing_account_is_unread_not_ambient() {
        let f = fx("no-account");
        *f.bound.borrow_mut() = vec!["employer"];
        f.gesture_in(
            "g2",
            PERSONAL,
            Recipient::Pilot,
            "authorize",
            &["code_review:me/blog#2"],
        );
        f.gesture("g1", Recipient::Pilot, "authorize", &[PR]);
        open(&f, &f.forge, "acme/app#36");
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "read"), Fx::n(&out, "unread")), (1, 1));
        assert_eq!(
            f.reads(),
            [("employer".to_string(), "acme/app#36".to_string())]
        );
    }

    #[test]
    fn a_shared_budget_applies() {
        // The `sources.budget` cap is the total across environments, not per environment.
        let f = fx("budget");
        let rec = RecordId {
            module: "arbitre".into(),
            category: "settings".into(),
            id: "pilot".into(),
        };
        let cap = LocalChange {
            record: rec,
            change: Change::field("sources.budget", encode(&Value::Int(3)).as_bytes()),
            author: Author::System,
        };
        ready(f.store.apply_local(NOW, &[cap])).expect("cap");
        for (i, (repo, sim)) in [(EMPLOYER, &f.forge), (PERSONAL, &f.personal)]
            .into_iter()
            .enumerate()
        {
            let (a, b) = (format!("o/r#{}", 10 * i + 1), format!("o/r#{}", 10 * i + 2));
            open(&f, sim, &a);
            open(&f, sim, &b);
            let objects = [format!("code_review:{a}"), format!("code_review:{b}")];
            let objects: Vec<&str> = objects.iter().map(String::as_str).collect();
            f.gesture_in(
                &format!("g{i}"),
                repo,
                Recipient::Pilot,
                "authorize",
                &objects,
            );
        }
        let out = f.refresh();
        assert_eq!((Fx::n(&out, "read"), Fx::n(&out, "unread")), (3, 0));
        assert_eq!(f.reads().len(), 3);
    }
}
