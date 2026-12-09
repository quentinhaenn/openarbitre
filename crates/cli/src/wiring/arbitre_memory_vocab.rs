//! Foundation `arbitre.memory.*` of ST-42 (specs RG-ST42-1.3, 1.4, 2.3, 3.2, 3.3, D-4, D-7): the
//! vocabulary and its edits, the questions and their answers, `confirm`, `correct`, `reconcile`.
//! The pilot-only actions are never offered by the CLI or the tool server.

use arbitre_core::{ActionDescriptor, ActionError, Property, Schema, Value};
use arbitre_memory::answer::{self, Adjust};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, Ctx};
use arbitre_memory::reach::Access;
use arbitre_memory::record::{QKind, Question};
use arbitre_memory::tbox::{Entry, Sort, is_frozen};

use super::memory::{
    attestation, flag, list_of, many, nested, pending, pilot, project_of, run, s, seed, strings,
    truthy, who, with_pending, word,
};
use super::{Env, action, mutating, object, prop, text};
use crate::store::wait;

/// Names of the actions of this file.
pub const NAMES: [&str; 10] = [
    "arbitre.memory.vocabulary",
    "arbitre.memory.vocabulary.set",
    "arbitre.memory.vocabulary.remove",
    "arbitre.memory.answer",
    "arbitre.memory.question.list",
    "arbitre.memory.question.show",
    "arbitre.memory.seen",
    "arbitre.memory.confirm",
    "arbitre.memory.correct",
    "arbitre.memory.reconcile",
];

fn opt_flag(name: &str, description: &str) -> Property {
    prop(name, description, false, Schema::Boolean)
}

fn question_props() -> Vec<Property> {
    vec![
        word("id", "Question id, `mq-...`.", true),
        word("kind", "`promotion` or `contradiction`.", true),
        word("key", "The name, or the motif and the pair.", true),
        word("state", "`open`, `answered`, `lifted` or `moot`.", true),
        prop(
            "generation",
            "1, then one more each time it reopens.",
            true,
            Schema::Integer {
                minimum: Some(1),
                maximum: None,
            },
        ),
        word("by", "Who opened it, then who closed it.", true),
        word("answer", "The option the pilot chose.", false),
        word("sort", "Proposed sort of a promotion.", false),
        many("domain", "Proposed classes of the source."),
        many("codomain", "Proposed classes of the target."),
        opt_flag("single_valued", "Proposed constraint."),
        word(
            "motif",
            "`explicit`, `single_valued:<relation>` or `disjoint`.",
            false,
        ),
        word("first", "First id of the pair.", false),
        word("second", "Second id of the pair.", false),
    ]
}

fn entry_props() -> Vec<Property> {
    vec![
        word("name", "Class or relation name.", true),
        prop(
            "sort",
            "class or relation.",
            true,
            Schema::Enum(vec!["class".into(), "relation".into()]),
        ),
        many(
            "domain",
            "Classes of the source (relations); none means any.",
        ),
        many(
            "codomain",
            "Classes of the target (relations); none means any.",
        ),
        flag("single_valued", "A relation takes one value."),
        many("disjoint_with", "Classes that exclude this one (classes)."),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let version = || {
        prop(
            "vocabulary_version",
            "Vocabulary version.",
            true,
            Schema::Integer {
                minimum: Some(1),
                maximum: None,
            },
        )
    };
    vec![
        action(
            "arbitre.memory.vocabulary",
            "The vocabulary: classes and relations, the current version or an older one.",
            vec![prop(
                "at_version",
                "Version to read; the current one if absent.",
                false,
                Schema::Integer {
                    minimum: Some(1),
                    maximum: None,
                },
            )],
            vec![
                version(),
                many("kinds", "Classes."),
                nested(
                    "relations",
                    "Relations.",
                    vec![
                        word("name", "Relation name.", true),
                        word("domain", "Classes of the source.", true),
                        word("codomain", "Classes of the target.", true),
                        flag("single_valued", "At most one value."),
                        flag("frozen", "Part of the starting vocabulary."),
                    ],
                ),
                many("disjoint", "Exclusive classes, `<class>|<class>`."),
                many(
                    "stored",
                    "Entries added by versions: the ones the pilot can edit.",
                ),
                flag("frozen", "The starting entries cannot change."),
                many("refused", "Refused names."),
            ],
        ),
        pilot(action(
            "arbitre.memory.vocabulary.set",
            "Adds an entry to the vocabulary or modifies one added before.",
            entry_props(),
            vec![word("name", "Entry name.", true), version()],
        )),
        pilot(action(
            "arbitre.memory.vocabulary.remove",
            "Removes an entry added before; its name is refused from then on.",
            vec![word("name", "Entry name.", true)],
            vec![word("name", "Entry name.", true), version()],
        )),
        pilot(action(
            "arbitre.memory.answer",
            "Answers a memory question: accept or refuse a name, keep one side of a contradiction or both.",
            vec![
                word("question", "Question id, `mq-...`.", true),
                word(
                    "option",
                    "`accept`, `refuse`, `keep_first`, `keep_second` or `both`.",
                    true,
                ),
                many("domain", "Accept with these source classes instead."),
                many("codomain", "Accept with these target classes instead."),
                word("single_valued", "Accept with `yes` or `no` instead.", false),
            ],
            vec![
                word("question", "Question id.", true),
                word("state", "Always `answered`.", true),
                word(
                    "reconcile",
                    "`pending` when the questions could not be written.",
                    false,
                ),
            ],
        )),
        pilot(action(
            "arbitre.memory.question.list",
            "The open memory questions (every question with `all`).",
            vec![flag("all", "Closed ones too.")],
            vec![nested("questions", "Oldest key first.", question_props())],
        )),
        pilot(action(
            "arbitre.memory.question.show",
            "A question with at most three statements per project of one environment.",
            vec![
                word("question", "Question id, `mq-...`.", true),
                prop(
                    "environment",
                    "employer or personal: the environment whose statements are shown.",
                    true,
                    Schema::Enum(vec!["employer".into(), "personal".into()]),
                ),
            ],
            [
                question_props(),
                vec![nested(
                    "examples",
                    "Statements by project.",
                    vec![
                        word("project", "Project.", true),
                        many("statements", "At most three."),
                        many("first", "The side `keep_first` keeps, at most three."),
                        many("second", "The side `keep_second` keeps, at most three."),
                    ],
                )],
            ]
            .concat(),
        )),
        pilot(action(
            "arbitre.memory.seen",
            "Marks the alert on a knowledge or an edge as seen: it leaves the count of the grouped item, nothing else changes.",
            vec![word("id", "Id of the knowledge or the edge.", true)],
            vec![word("id", "Id.", true), pending()],
        )),
        mutating(action(
            "arbitre.memory.confirm",
            "Adds your attestation to a piece of knowledge, with the files as you see them.",
            vec![
                super::memory::project_prop(),
                word("id", "Knowledge id.", true),
                word("tool", "Declared tool of the author.", false),
            ],
            vec![word("id", "Knowledge id.", true), pending()],
        )),
        mutating(action(
            "arbitre.memory.correct",
            "Replaces a piece of knowledge by a corrected one; the old one is withdrawn and kept.",
            vec![
                super::memory::project_prop(),
                word("id", "Knowledge id.", true),
                word("statement", "The corrected statement.", true),
                word("tool", "Declared tool of the author.", false),
            ],
            vec![
                word("id", "Id of the corrected knowledge.", true),
                word("replaces", "Id of the withdrawn one.", true),
                pending(),
            ],
        )),
        mutating(action(
            "arbitre.memory.reconcile",
            "Repairs the memory questions (idempotent); every write already does it.",
            vec![super::memory::project_prop()],
            vec![word("reconcile", "`done` or `pending`.", true)],
        )),
    ]
}

fn join(xs: &[String]) -> String {
    if xs.is_empty() {
        "any".into()
    } else {
        xs.join("|")
    }
}

fn vocabulary(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let at = match input {
        Value::Object(o) => match o.get("at_version") {
            Some(Value::Int(n)) => u32::try_from(*n).ok(),
            _ => None,
        },
        _ => None,
    };
    let t = run(answer::vocabulary(env.store, at))?;
    let (classes, relations): (Vec<&Entry>, Vec<&Entry>) =
        t.entries().partition(|e| e.sort == Sort::Class);
    let rows = relations.iter().map(|r| {
        object([
            ("name", s(&r.name)),
            ("domain", s(&join(&r.domain))),
            ("codomain", s(&join(&r.codomain))),
            ("single_valued", Value::Bool(r.single_valued)),
            ("frozen", Value::Bool(is_frozen(&r.name))),
        ])
    });
    let disjoint: Vec<String> = classes
        .iter()
        .flat_map(|c| {
            c.disjoint_with
                .iter()
                .map(|d| format!("{}|{d}", c.name))
                .collect::<Vec<_>>()
        })
        .collect();
    let stored: Vec<String> = t
        .entries()
        .filter(|e| !is_frozen(&e.name))
        .map(|e| e.name.clone())
        .collect();
    let names = |xs: &[&Entry]| list_of(&xs.iter().map(|e| e.name.clone()).collect::<Vec<_>>());
    Ok(object([
        ("vocabulary_version", Value::Int(i64::from(t.version))),
        ("kinds", names(&classes)),
        ("relations", Value::List(rows.collect())),
        ("disjoint", list_of(&disjoint)),
        ("stored", list_of(&stored)),
        ("frozen", Value::Bool(true)),
        (
            "refused",
            list_of(&t.refused().cloned().collect::<Vec<_>>()),
        ),
    ]))
}

fn ctx<'a>(env: &Env<'a>, seed: &'a str) -> Ctx<'a> {
    Ctx::new(env.clock, env.author, seed)
}

fn entry_of(input: &Value) -> Entry {
    Entry {
        name: text(input, "name").unwrap_or_default().into(),
        sort: if text(input, "sort") == Some("relation") {
            Sort::Relation
        } else {
            Sort::Class
        },
        domain: strings(input, "domain"),
        codomain: strings(input, "codomain"),
        single_valued: truthy(input, "single_valued"),
        disjoint_with: strings(input, "disjoint_with"),
    }
}

fn version_out(name: &str, n: u32) -> Value {
    object([
        ("name", s(name)),
        ("vocabulary_version", Value::Int(i64::from(n))),
    ])
}

fn question_row(q: &Question) -> Vec<(&'static str, Value)> {
    let mut r = vec![
        ("id", s(&q.id)),
        (
            "kind",
            s(match q.kind {
                QKind::Promotion => "promotion",
                QKind::Contradiction => "contradiction",
            }),
        ),
        ("key", s(&q.key)),
        ("state", s(q.state.as_str())),
        ("generation", Value::Int(i64::from(q.generation))),
        ("by", s(&q.by)),
    ];
    if let Some(a) = &q.answer {
        r.push(("answer", s(a)));
    }
    if let Some(e) = &q.proposal {
        r.push((
            "sort",
            s(if e.sort == Sort::Class {
                "class"
            } else {
                "relation"
            }),
        ));
        r.push(("domain", list_of(&e.domain)));
        r.push(("codomain", list_of(&e.codomain)));
        r.push(("single_valued", Value::Bool(e.single_valued)));
    }
    if let Some(p) = &q.pair {
        r.push(("motif", s(&arbitre_memory::record::motif_text(&p.motif))));
        r.push(("first", s(&p.a)));
        r.push(("second", s(&p.b)));
    }
    r
}

fn answer_action(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let id = text(input, "question").unwrap_or_default();
    let adjust = Adjust {
        domain: Some(strings(input, "domain")).filter(|d| !d.is_empty()),
        codomain: Some(strings(input, "codomain")).filter(|d| !d.is_empty()),
        single_valued: text(input, "single_valued").map(|v| v == "yes"),
    };
    let c = ctx(env, "");
    run(answer::answer(
        env.store,
        &c,
        id,
        text(input, "option").unwrap_or_default(),
        &adjust,
    ))?;
    Ok(with_pending(
        vec![("question", s(id)), ("state", s("answered"))],
        &c,
    ))
}

fn question_list(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let mut all = wait(answer::questions(env.store))?;
    all.retain(|q| truthy(input, "all") || q.is_open());
    all.sort_by(|a, b| (&a.key, &a.id).cmp(&(&b.key, &b.id)));
    Ok(object([(
        "questions",
        Value::List(all.iter().map(|q| object(question_row(q))).collect()),
    )]))
}

fn question_show(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let q = run(answer::question(
        env.store,
        text(input, "question").unwrap_or_default(),
    ))?;
    let found = run(answer::examples(
        env.store,
        &q,
        text(input, "environment").unwrap_or_default(),
    ))?;
    let sides = run(answer::sides(
        env.store,
        &q,
        text(input, "environment").unwrap_or_default(),
    ))?;
    let examples = found.iter().map(|(scope, statements)| {
        let side = sides
            .iter()
            .find(|(s, ..)| s.partition() == scope.partition());
        let (first, second) = side.map_or((&[][..], &[][..]), |(_, a, b)| (a, b));
        object([
            ("project", s(&scope.project)),
            ("statements", list_of(statements)),
            ("first", list_of(first)),
            ("second", list_of(second)),
        ])
    });
    let mut row = question_row(&q);
    row.push(("examples", Value::List(examples.collect())));
    Ok(object(row))
}

/// `repo:path` keys of a knowledge as locators of the project's repositories.
fn locators(keys: &[String], repos: &[String]) -> Vec<Locator> {
    keys.iter()
        .filter_map(|k| Locator::parse(k, repos).ok())
        .collect()
}

fn confirm(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Write)?;
    let id = text(input, "id").unwrap_or_default();
    let keys = run(ops::concerns(env.store, &project.scope(), id))?;
    let files: Vec<Locator> = locators(&keys, &project.repos)
        .into_iter()
        .filter(|l| matches!(l, Locator::File { .. }))
        .collect();
    let attest = attestation(input, env, &project, &files)?;
    if !files.is_empty() {
        let seen = attest.fingerprints.as_ref().ok_or_else(|| {
            ActionError::refusal(
                "memory_no_copy",
                "you are in no copy of the project's repositories: it cannot be confirmed from here",
            )
        })?;
        if let Some((path, _)) = seen.iter().find(|(_, f)| f.is_none()) {
            return Err(ActionError::refusal(
                "memory_path_absent",
                format!("{path} is absent from your copy: correct the knowledge instead"),
            ));
        }
    }
    let seed = seed(env)?;
    let c = ctx(env, &seed);
    run(ops::confirm(env.store, &c, &project.scope(), id, &attest))?;
    Ok(with_pending(vec![("id", s(id))], &c))
}

fn correct(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let project = project_of(input, env, Access::Write)?;
    let id = text(input, "id").unwrap_or_default();
    let keys = run(ops::concerns(env.store, &project.scope(), id))?;
    let attest = attestation(input, env, &project, &locators(&keys, &project.repos))?;
    let seed = seed(env)?;
    let c = ctx(env, &seed);
    let statement = text(input, "statement").unwrap_or_default();
    let new = run(ops::correct(
        env.store, &c, &project, id, statement, &attest,
    ))?;
    Ok(with_pending(vec![("id", s(&new)), ("replaces", s(id))], &c))
}

fn reconcile(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    project_of(input, env, Access::Write)?;
    let (by, _) = who(env)?;
    let c = ctx(env, "");
    run(ops::reconcile(env.store, &c, &by))?;
    Ok(object([(
        "reconcile",
        s(if c.pending.get() { "pending" } else { "done" }),
    )]))
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    match name {
        "arbitre.memory.vocabulary" => vocabulary(&input, env),
        "arbitre.memory.vocabulary.set" => {
            let entry = entry_of(&input);
            let name = entry.name.clone();
            let n = run(answer::set_entry(env.store, &ctx(env, ""), entry))?;
            Ok(version_out(&name, n))
        }
        "arbitre.memory.vocabulary.remove" => {
            let name = text(&input, "name").unwrap_or_default();
            let n = run(answer::remove_entry(env.store, &ctx(env, ""), name))?;
            Ok(version_out(name, n))
        }
        "arbitre.memory.answer" => answer_action(&input, env),
        "arbitre.memory.question.list" => question_list(&input, env),
        "arbitre.memory.question.show" => question_show(&input, env),
        "arbitre.memory.seen" => {
            let id = text(&input, "id").unwrap_or_default();
            let c = ctx(env, "");
            run(ops::seen(env.store, &c, id))?;
            Ok(with_pending(vec![("id", s(id))], &c))
        }
        "arbitre.memory.confirm" => confirm(&input, env),
        "arbitre.memory.correct" => correct(&input, env),
        _ => reconcile(&input, env),
    }
}
#[cfg(test)]
mod tests {
    use arbitre_core::{Author, ready};
    use arbitre_memory::ops::{self, AssertReq};
    use arbitre_memory::record::{Attest, Project};

    use super::super::Modules;
    use super::*;
    use crate::clock::SystemClock;

    struct Fx {
        store: arbitre_sqlite::SqliteStore,
        modules: Modules,
    }

    fn fx(tag: &str) -> Fx {
        let dir = std::env::temp_dir().join(format!("arbitre-vocab-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        Fx {
            store: crate::store::open(&dir.join("s.db")).expect("store"),
            modules: crate::modules::all(),
        }
    }

    impl Fx {
        fn run(&self, name: &str, input: Value) -> Result<Value, ActionError> {
            let env = Env {
                store: &self.store,
                clock: &SystemClock,
                author: Author::UiUser,
                modules: &self.modules,
                #[cfg(feature = "test-actions")]
                caller: None,
                principal: arbitre_core::Principal::Pilot,
            };
            execute(name, input, &env)
        }

        /// A launched session says `kinds`.
        fn say(&self, who: &str, kind: &str, statement: &str) -> String {
            self.say_linked(who, kind, statement, &[])
        }

        fn say_linked(
            &self,
            who: &str,
            kind: &str,
            statement: &str,
            links: &[(&str, &str)],
        ) -> String {
            let project = project();
            let attest = Attest {
                author: who.into(),
                verified: true,
                tool: None,
                revision: None,
                fingerprints: None,
            };
            let req = AssertReq {
                kinds: vec![kind.into()],
                statement: statement.into(),
                concerns: vec![],
                links: links
                    .iter()
                    .map(|(n, t)| ((*n).into(), (*t).into()))
                    .collect(),
                attest,
            };
            let seed = format!("{who}-{statement}");
            let ctx = Ctx::new(&SystemClock, Author::CliUser, &seed);
            ready(ops::assert(&self.store, &ctx, &project, &req)).expect("asserted")
        }

        /// The one open contradiction: `first` and `second` of its only example, then
        /// `keep_first` answered.
        fn show_then_keep_first(&self) -> (Value, Value) {
            let all = self
                .run("arbitre.memory.question.list", input([]))
                .expect("list");
            let q = &rows(&all, "questions")[0];
            assert_eq!(word(q, "kind"), "contradiction");
            let id = s(word(q, "id"));
            let i = input([("question", id.clone()), ("environment", s("employer"))]);
            let shown = self.run("arbitre.memory.question.show", i).expect("show");
            let ex = &rows(&shown, "examples")[0];
            let side = |k: &str| Value::List(rows(ex, k).to_vec());
            let sides = (side("first"), side("second"));
            let keep = input([("question", id), ("option", s("keep_first"))]);
            self.run("arbitre.memory.answer", keep).expect("answered");
            sides
        }

        fn view(&self, id: &str) -> ops::View {
            ready(ops::read(&self.store, &project().scope(), id)).expect("read")
        }
    }

    fn project() -> Project {
        Project {
            name: "p".into(),
            environment: "employer".into(),
            repos: vec!["r1".into()],
        }
    }

    fn texts(l: &[&str]) -> Value {
        Value::List(l.iter().map(|t| s(t)).collect())
    }

    #[test]
    fn show_first_is_the_explicit_side_keep_first_keeps() {
        let f = fx("sides-explicit");
        let one = f.say("s-1", "finding", "the limit is 1.2");
        let two = f.say_linked(
            "s-2",
            "finding",
            "the limit is 1.4",
            &[("contradicts", &one)],
        );
        let (first, second) = f.show_then_keep_first();
        let kept = [&one, &two]
            .into_iter()
            .map(|id| f.view(id).summary)
            .find(|v| !v.withdrawn)
            .expect("one kept");
        let (k, d) = if kept.statement == "the limit is 1.2" {
            ("the limit is 1.2", "the limit is 1.4")
        } else {
            ("the limit is 1.4", "the limit is 1.2")
        };
        assert_eq!((first, second), (texts(&[k]), texts(&[d])));
    }

    #[test]
    fn show_first_is_the_edge_side_keep_first_keeps() {
        let f = fx("sides-edge");
        let rel = input([
            ("name", s("version_min")),
            ("sort", s("relation")),
            ("domain", lists(&[])),
            ("codomain", lists(&[])),
            ("single_valued", Value::Bool(true)),
            ("disjoint_with", lists(&[])),
        ]);
        f.run("arbitre.memory.vocabulary.set", rel)
            .expect("relation");
        let low = f.say("s-1", "finding", "1.2");
        let high = f.say("s-1", "finding", "1.4");
        let app = f.say_linked(
            "s-2",
            "decision",
            "app",
            &[("version_min", &low), ("version_min", &high)],
        );
        let (first, second) = f.show_then_keep_first();
        let live: Vec<String> = f
            .view(&app)
            .edges
            .into_iter()
            .filter(|e| e.edge.name == "version_min" && !e.edge.retired)
            .map(|e| e.edge.to)
            .collect();
        assert_eq!(live.len(), 1, "{live:?}");
        let (kept, gone) = if live[0] == low {
            ((&low, "1.2"), (&high, "1.4"))
        } else {
            ((&high, "1.4"), (&low, "1.2"))
        };
        // A side is the two ends of its edge, in id order.
        let side = |(id, v): (&String, &'static str)| {
            texts(&if app < *id { ["app", v] } else { [v, "app"] })
        };
        assert_eq!((first, second), (side(kept), side(gone)));
    }

    fn word<'a>(v: &'a Value, k: &str) -> &'a str {
        text(v, k).expect(k)
    }

    fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
        let Value::Object(o) = v else { panic!("{v:?}") };
        match o.get(k) {
            Some(Value::List(l)) => l,
            other => panic!("{k}: {other:?}"),
        }
    }

    fn input<const N: usize>(kv: [(&str, Value); N]) -> Value {
        object(kv)
    }

    fn lists(names: &[&str]) -> Value {
        Value::List(names.iter().map(|n| s(n)).collect())
    }

    #[test]
    fn the_pilot_edits_the_vocabulary_and_answers_a_question_as_the_interface() {
        let f = fx("pilot");
        for who in ["s-1", "s-2", "s-3"] {
            f.say(who, "debt", &format!("owed by {who}"));
        }
        let q = f
            .run(
                "arbitre.memory.question.list",
                input([("all", Value::Bool(false))]),
            )
            .expect("list");
        let q = &rows(&q, "questions")[0];
        assert_eq!(
            (word(q, "kind"), word(q, "key"), word(q, "state")),
            ("promotion", "debt", "open")
        );
        let shown = |env: &str| {
            let i = input([("question", s(word(q, "id"))), ("environment", s(env))]);
            f.run("arbitre.memory.question.show", i).expect("show")
        };
        assert!(rows(&shown("personal"), "examples").is_empty(), "row 7");
        assert_eq!(rows(&shown("employer"), "examples").len(), 1);
        let bad = input([
            ("question", s(word(q, "id"))),
            ("option", s("accept")),
            ("domain", lists(&["widget"])),
            ("codomain", lists(&[])),
        ]);
        assert_eq!(
            f.run("arbitre.memory.answer", bad).unwrap_err().id(),
            "memory_vocab_unknown_end"
        );
        let plain = |option: &str| {
            let i = input([
                ("question", s(word(q, "id"))),
                ("option", s(option)),
                ("domain", lists(&[])),
                ("codomain", lists(&[])),
            ]);
            f.run("arbitre.memory.answer", i)
        };
        assert_eq!(plain("maybe").unwrap_err().id(), "memory_option_invalid");
        assert_eq!(
            word(&plain("accept").expect("accepted"), "state"),
            "answered"
        );
        assert_eq!(plain("accept").unwrap_err().id(), "memory_question_closed");
        let v = f
            .run("arbitre.memory.vocabulary", input([]))
            .expect("vocabulary");
        assert_eq!(rows(&v, "stored"), [s("debt")]);
        let rel = |single: bool| {
            input([
                ("name", s("depends_on")),
                ("sort", s("relation")),
                ("domain", lists(&[])),
                ("codomain", lists(&[])),
                ("single_valued", Value::Bool(single)),
                ("disjoint_with", lists(&[])),
            ])
        };
        f.run("arbitre.memory.vocabulary.set", rel(false))
            .expect("added");
        f.run("arbitre.memory.vocabulary.set", rel(true))
            .expect("modified");
        let gone = f.run(
            "arbitre.memory.vocabulary.remove",
            input([("name", s("depends_on"))]),
        );
        assert_eq!(gone.expect("removed").clone(), version_out("depends_on", 5));
        let frozen = f.run(
            "arbitre.memory.vocabulary.remove",
            input([("name", s("concerns"))]),
        );
        assert_eq!(frozen.unwrap_err().id(), "memory_entry_frozen");
        let old = input([("at_version", Value::Int(2))]);
        let v2 = f.run("arbitre.memory.vocabulary", old).expect("version 2");
        assert_eq!(rows(&v2, "stored"), [s("debt")]);
        assert!(
            rows(&v2, "relations")
                .iter()
                .all(|r| word(r, "name") != "depends_on")
        );
    }

    #[test]
    fn the_pilot_marks_an_alert_seen_and_the_count_falls() {
        // rows 62, 64
        let f = fx("seen");
        let mine = f.say("user", "convention", "tabs");
        let ctx = Ctx::new(&SystemClock, Author::CliUser, "");
        ready(ops::withdraw(&f.store, &ctx, &mine, "s-1", true)).expect("withdrawn");
        let group = |f: &Fx| {
            let (items, _) = ready(arbitre_core::read_items(&f.store)).expect("items");
            items
                .into_iter()
                .find(|i| i.id == "mg-1")
                .map(|i| (i.title, i.stored == arbitre_core::StoredStatus::Active))
        };
        assert_eq!(group(&f), Some(("Knowledge to arbitrate (1)".into(), true)));
        let none = f.run("arbitre.memory.seen", input([("id", s("nope"))]));
        assert_eq!(none.unwrap_err().id(), "memory_no_alert");
        let done = f.run("arbitre.memory.seen", input([("id", s(&mine))]));
        assert_eq!(word(&done.expect("seen"), "id"), mine);
        assert_eq!(
            group(&f),
            Some(("Knowledge to arbitrate (1)".into(), false))
        );
    }

    #[test]
    fn the_action_lists_name_exactly_the_pilot_only_ones() {
        let all = descriptors();
        let pilot_only: Vec<&str> = all
            .iter()
            .filter(|a| a.pilot_only)
            .map(|a| a.name.as_str())
            .collect();
        assert_eq!(
            pilot_only,
            [
                "arbitre.memory.vocabulary.set",
                "arbitre.memory.vocabulary.remove",
                "arbitre.memory.answer",
                "arbitre.memory.question.list",
                "arbitre.memory.question.show",
                "arbitre.memory.seen",
            ]
        );
        let names: Vec<&str> = all.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, NAMES);
    }
}
