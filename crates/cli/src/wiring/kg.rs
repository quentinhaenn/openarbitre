//! Foundation `anvil.kg.*`: the v2 knowledge-graph actions (ST-122; `.ctdd/stories/ST-122/`,
//! `.ctdd/cadre/kg-model/`). The registry stays `anvil.memory.project.*`.
//! Rules and stored formats: `anvil_memory::kg`; here the surface, the caller's reach, the
//! `Facts` and `Anchors` adapters and the Questions raised by merged writes.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use anvil_codegraph::{EXTRACTOR_VERSION, Project as CodeGraph, blob_sha, index_tree};
use anvil_core::{
    ActionDescriptor, ActionError, Author, Bucket, ConstraintKind, Dir, EdgeIndex, Hit, Schema,
    Status, Store, TextIndex, TextQuery, Value, normal_form, scope_key,
};
use anvil_diff::repo;
use anvil_memory::kg::automata::{self, START};
use anvil_memory::kg::context::{Anchors, context_for};
use anvil_memory::kg::fact::{
    self, By, Fact, NODE, NodeFact, TRIPLE, TraceFact, TripleFact, decode_node, decode_triple,
    record, triple_id,
};
use anvil_memory::kg::tbox::{Class, Polarity, Rel};
use anvil_memory::kg::validate::{self, Facts};
use anvil_memory::kg::{Refusal, Scope, reach, refs::Ref, search::search};
use anvil_memory::ops;
use anvil_memory::record::{ENVIRONMENTS, MODULE, Project};
use anvil_sqlite::SqliteStore;
use sha2::{Digest, Sha256};

use super::memory::{flag, many, nested, pilot, same_dir, seed, session, strings, word};
use super::{Env, action, list, mutating, object, prop, string, text};
use crate::modules::code;
use crate::store::{block_on, map_apply, wait};

/// Every action of this module, for the foundation's dispatch.
pub const NAMES: [&str; 13] = [
    "anvil.kg.node.add",
    "anvil.kg.link",
    "anvil.kg.unlink",
    "anvil.kg.supersede",
    "anvil.kg.withdraw",
    "anvil.kg.restore",
    "anvil.kg.read",
    "anvil.kg.search",
    "anvil.kg.context-for",
    "anvil.kg.lineage",
    "anvil.kg.question.list",
    "anvil.kg.question.show",
    "anvil.kg.question.answer",
];

fn choice(names: impl IntoIterator<Item = &'static str>) -> Schema {
    Schema::Enum(names.into_iter().map(String::from).collect())
}

/// `project` or `environment`: where a node is written (`reach::may_write`).
fn scope_props() -> Vec<anvil_core::Property> {
    vec![
        word(
            "project",
            "Project of the node, as declared in the registry; a bound agent defaults to its own.",
            false,
        ),
        prop(
            "environment",
            "Environment level (no project); with no project and no environment a writer other than a bound agent is refused.",
            false,
            choice(["employer", "personal"]),
        ),
    ]
}

fn polarity() -> anvil_core::Property {
    prop(
        "polarity",
        "Finding and Hypothesis only.",
        false,
        choice(["positive", "negative"]),
    )
}

/// What `read`, `search` and `lineage` say of a node.
fn node_props() -> Vec<anvil_core::Property> {
    vec![
        word("id", "Node id.", true),
        word("class", "Class name.", true),
        word("statement", "What is known.", true),
    ]
}

fn triple_props() -> Vec<anvil_core::Property> {
    vec![
        word("s", "Subject: a stored node id or a referenced id.", true),
        word("rel", "Relation name, snake case.", true),
        word("o", "Object: a stored node id or a referenced id.", true),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let stored = Class::ALL.into_iter().filter(|c| c.is_stored());
    let mut add = vec![
        prop(
            "class",
            "Class of the node.",
            true,
            choice(stored.map(Class::name)),
        ),
        word("statement", "What is known, 1 to 2,000 characters.", true),
        polarity(),
        word("name", "Concept only: its name.", false),
    ];
    add.extend(scope_props());
    add.push(many(
        "links",
        "Triples with this node as subject, `<relation>:<object id>`; a Finding needs a `concerns`.",
    ));
    let mut supersede = vec![
        word(
            "id",
            "Node to replace; the new node has its class and scope.",
            true,
        ),
        word("statement", "The corrected statement.", true),
        polarity(),
        word("name", "Concept only: its name.", false),
    ];
    supersede.push(many("links", "As in `node.add`."));
    let id = || vec![word("id", "Node id.", true)];
    let traced = || {
        vec![
            word("id", "Node id.", true),
            flag("withdrawn", "State after the call."),
        ]
    };
    let reach = || {
        let mut p = vec![word(
            "project",
            "Only this project (inside the caller's reach).",
            false,
        )];
        p.push(word("page", "Token of the next page.", false));
        p
    };
    vec![
        mutating(action(
            "anvil.kg.node.add",
            "Records a node and its triples, in one batch.",
            add,
            vec![word("id", "Id of the new node.", true)],
        )),
        mutating(action(
            "anvil.kg.link",
            "Records one triple between two nodes.",
            triple_props(),
            triple_props(),
        )),
        mutating(action(
            "anvil.kg.unlink",
            "Retires one triple.",
            triple_props(),
            triple_props(),
        )),
        mutating(action(
            "anvil.kg.supersede",
            "Writes a corrected node that supersedes another of the same class.",
            supersede,
            vec![word("id", "Id of the new node.", true)],
        )),
        mutating(action(
            "anvil.kg.withdraw",
            "Withdraws a node; traced, never erased.",
            id(),
            traced(),
        )),
        mutating(action(
            "anvil.kg.restore",
            "Brings a withdrawn node back.",
            id(),
            traced(),
        )),
        action(
            "anvil.kg.read",
            "Reads a node and its neighbours up to `hops` steps.",
            vec![
                word("id", "Node id.", true),
                prop(
                    "hops",
                    "0 to 3, default 0.",
                    false,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: Some(3),
                    },
                ),
            ],
            {
                let mut out = node_props();
                out.extend([
                    word("environment", "Environment of the node.", true),
                    word(
                        "project",
                        "Project of the node; absent at environment level.",
                        false,
                    ),
                    word("by", "`pilot`, `cli`, `agent:<session>` or `system`.", true),
                    word("polarity", "Finding and Hypothesis.", false),
                    word("name", "Concept.", false),
                    flag("withdrawn", "The latest trace is a withdrawal."),
                    nested(
                        "neighbours",
                        "Nodes within `hops` steps, any relation, any direction.",
                        {
                            let mut n = node_props();
                            n.push(word("reason", "`hop1`, `hop2` or `hop3`.", true));
                            n
                        },
                    ),
                ]);
                out
            },
        ),
        action(
            "anvil.kg.search",
            "Full text over the statements the caller may read, best match first.",
            {
                let mut p = vec![word("words", "Words to find.", true)];
                p.extend(reach());
                p
            },
            vec![
                nested("results", "At most 20.", node_props()),
                word("next", "Token of the next page.", false),
            ],
        ),
        action(
            "anvil.kg.context-for",
            "What to know before touching these code anchors.",
            vec![
                many("symbols", "`sym:<repo>:<symbol id>` seeds."),
                many("files", "`file:<repo>:<path>` seeds."),
                many("dirs", "`file:<repo>:<directory>` seeds."),
                word("project", "Project name: seeds its conventions.", false),
                prop(
                    "k",
                    "Budget, 1 to 50, default 10.",
                    false,
                    Schema::Integer {
                        minimum: Some(1),
                        maximum: Some(50),
                    },
                ),
            ],
            vec![nested("picks", "Best first.", {
                let mut n = node_props();
                n.extend([
                    word(
                        "reason",
                        "Why it is there (`symbol`, `file`, `motivated`, `ancestor`, ...).",
                        true,
                    ),
                    word("freshness", "`fresh`, `to_recheck` or `unresolved`.", true),
                ]);
                n
            })],
        ),
        action(
            "anvil.kg.lineage",
            "Where a decision comes from: ancestors, the questions it answers, the findings that motivate it.",
            id(),
            vec![nested("nodes", "Cheapest first.", {
                let mut n = node_props();
                n.push(word("reason", "`ancestor`, `question` or `motive`.", true));
                n
            })],
        ),
        action(
            "anvil.kg.question.list",
            "Questions the caller may read.",
            vec![prop(
                "state",
                "`open` (default), `answered` or `all`.",
                false,
                choice(["open", "answered", "all"]),
            )],
            vec![nested("questions", "Newest first.", {
                let mut n = node_props();
                n.push(word("state", "`open` or `answered`.", true));
                n
            })],
        ),
        action(
            "anvil.kg.question.show",
            "A Question, what it raises and what answers it.",
            id(),
            {
                let mut out = node_props();
                out.extend([
                    word("state", "`open` or `answered`.", true),
                    prop(
                        "raises",
                        "Ids of the nodes it raises.",
                        true,
                        list(string(None)),
                    ),
                    prop(
                        "answers",
                        "Ids of the Decisions that answer it.",
                        true,
                        list(string(None)),
                    ),
                ]);
                out
            },
        ),
        pilot(action(
            "anvil.kg.question.answer",
            "Writes a Decision that answers a Question.",
            vec![
                word("id", "Question id.", true),
                word("statement", "The Decision, 1 to 2,000 characters.", true),
            ],
            vec![word("decision", "Id of the Decision.", true)],
        )),
    ]
}

/// Page size of `search`; a neighbourhood or a lineage is capped at `WALK_CAP` nodes.
const PAGE: usize = 20;
const WALK_CAP: usize = 200;

/// Runs an action on a conforming input. `question.*` first turns merged violations into
/// Questions (`raise_questions`): no store hook exists for a merge, and `violations()` scans the
/// graph, so only the actions that show Questions pay for it.
pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    if name.starts_with("anvil.kg.question.") {
        raise_questions(env.store, env.clock.now())?;
    }
    let cx = Ctx::new(env)?;
    match name {
        "anvil.kg.node.add" => cx.node_add(&input),
        "anvil.kg.link" => cx.link(&input, true),
        "anvil.kg.unlink" => cx.link(&input, false),
        "anvil.kg.supersede" => cx.supersede(&input),
        "anvil.kg.withdraw" => cx.trace(&input, true),
        "anvil.kg.restore" => cx.trace(&input, false),
        "anvil.kg.read" => cx.read(&input),
        "anvil.kg.search" => cx.search(&input),
        "anvil.kg.context-for" => cx.context_for(&input),
        "anvil.kg.lineage" => cx.lineage(&input),
        "anvil.kg.question.list" => cx.question_list(&input),
        "anvil.kg.question.show" => cx.question_show(&input),
        "anvil.kg.question.answer" => cx.question_answer(&input),
        _ => unreachable!("dispatch routes kg::NAMES only"),
    }
}

fn refused(r: Refusal) -> ActionError {
    ActionError::refusal(r.id, r.detail)
}

fn not_found(id: &str) -> ActionError {
    ActionError::refusal("kg_not_found", format!("no node {id}"))
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

/// The first `n` characters of `x`.
fn clip(x: &str, n: usize) -> String {
    x.chars().take(n).collect()
}

/// One call: who acts, the declared projects, the project an agent is bound to, what it reads.
struct Ctx<'a> {
    env: &'a Env<'a>,
    projects: Vec<Project>,
    bound: Option<Project>,
    readable: Vec<Scope>,
    /// My agent: reads every scope, writes none.
    reads_all: bool,
}

impl<'a> Ctx<'a> {
    fn new(env: &'a Env<'a>) -> Result<Self, ActionError> {
        let projects = wait(ops::projects(env.store))?;
        let me = session(env)?;
        let reads_all = me.as_ref().is_some_and(|m| m.reads_all);
        let bound = match me {
            Some(_) if reads_all => None,
            Some(me) => projects
                .iter()
                .find(|p| p.repos.iter().any(|r| same_dir(r, &me.repo)))
                .cloned(),
            None => None,
        };
        let environments: Vec<&str> = match (env.principal.session(), &bound) {
            _ if reads_all => ENVIRONMENTS.to_vec(),
            (Some(_), Some(b)) => vec![b.environment.as_str()],
            (Some(_), None) => vec![],
            (None, _) => ENVIRONMENTS.to_vec(),
        };
        let mut readable: Vec<Scope> = Vec::new();
        for e in environments {
            let names: Vec<String> = projects
                .iter()
                .filter(|p| p.environment == e)
                .map(|p| p.name.clone())
                .collect();
            let own = bound.as_ref().map(|b| b.name.as_str());
            let who = if reads_all {
                &anvil_core::Principal::Pilot
            } else {
                &env.principal
            };
            readable.extend(reach::readable(who, own, e, &names));
        }
        readable.sort();
        readable.dedup();
        Ok(Self {
            env,
            projects,
            bound,
            readable,
            reads_all,
        })
    }

    fn store(&self) -> &SqliteStore {
        self.env.store
    }

    fn facts(&self) -> StoreFacts<'_> {
        StoreFacts {
            store: self.store(),
        }
    }

    fn keys(&self) -> Vec<String> {
        self.readable
            .iter()
            .map(|c| scope_key(&c.environment, c.project.as_deref()))
            .collect()
    }

    fn anchors(&self) -> CodeAnchors {
        let repos = self
            .projects
            .iter()
            .filter(|p| {
                self.readable
                    .contains(&Scope::project(&p.environment, &p.name))
            })
            .flat_map(|p| {
                p.names
                    .iter()
                    .filter_map(|n| Some((n.clone(), p.path_of(n)?.to_string())))
            })
            .collect();
        CodeAnchors::new(repos)
    }

    fn by(&self) -> Result<By, ActionError> {
        By::of(&self.env.principal)
            .filter(|_| !self.reads_all)
            .ok_or_else(|| {
                refused(Refusal {
                    id: reach::SCOPE_FORBIDDEN,
                    detail: "this caller may not write".into(),
                })
            })
    }

    /// A stored node the caller may read; `None` hides the rest (existence is not revealed).
    fn visible(&self, id: &str) -> Option<NodeFact> {
        self.facts()
            .node(id)
            .filter(|n| self.readable.contains(&n.scope))
    }

    fn must_see(&self, id: &str) -> Result<NodeFact, ActionError> {
        self.visible(id).ok_or_else(|| not_found(id))
    }

    fn may_write(&self, scope: &Scope) -> Result<(), ActionError> {
        if self.reads_all {
            return Err(refused(Refusal {
                id: reach::SCOPE_FORBIDDEN,
                detail: "this caller may not write".into(),
            }));
        }
        let own = self.bound.as_ref().map(|b| b.name.as_str());
        reach::may_write(&self.env.principal, own, Some(scope)).map_err(refused)
    }

    /// Where a new node goes: the `project` or `environment` named, else the agent's project.
    fn write_scope(&self, input: &Value) -> Result<Scope, ActionError> {
        let forbidden = |detail: &str| {
            refused(Refusal {
                id: reach::SCOPE_FORBIDDEN,
                detail: detail.into(),
            })
        };
        let environment = text(input, "environment");
        let scope = match text(input, "project") {
            Some(name) => {
                let p = self
                    .projects
                    .iter()
                    .find(|p| p.name == name)
                    .ok_or_else(|| forbidden("unknown project"))?;
                if environment.is_some_and(|e| e != p.environment) {
                    return Err(forbidden("the project is in another environment"));
                }
                Some(Scope::project(&p.environment, &p.name))
            }
            None => match (environment, &self.bound) {
                (Some(e), _) => Some(Scope::env(e)),
                (None, Some(b)) => Some(Scope::project(&b.environment, &b.name)),
                (None, None) => None,
            },
        };
        let own = self.bound.as_ref().map(|b| b.name.as_str());
        reach::may_write(&self.env.principal, own, scope.as_ref()).map_err(refused)?;
        scope.ok_or_else(|| forbidden("no scope"))
    }

    fn node_id(&self) -> Result<String, ActionError> {
        Ok(format!("n-{}", seed(self.env)?))
    }

    /// The triple `s p o`: scopes of its stored ends, the hash of a `concerns` anchor at write time.
    fn triple(
        &self,
        s: &str,
        p: Rel,
        o: &str,
        ends: (Option<Scope>, Option<Scope>),
        by: &By,
    ) -> Fact {
        let mut revision = BTreeMap::new();
        if p == Rel::Concerns
            && let Some(h) = self.anchors().current_hash(o)
        {
            revision.insert(o.to_string(), h);
        }
        Fact::Triple(TripleFact {
            s: s.into(),
            p,
            o: o.into(),
            scope_s: ends.0,
            scope_o: ends.1,
            revision,
            by: by.clone(),
        })
    }

    /// The triples of `links` (`<relation>:<object id>`) with `subject` as subject.
    fn link_facts(
        &self,
        subject: &str,
        scope: &Scope,
        links: &[String],
        by: &By,
    ) -> Result<Vec<Fact>, ActionError> {
        links
            .iter()
            .map(|l| {
                let (rel, object) = l
                    .split_once(':')
                    .and_then(|(r, o)| Rel::parse(r).map(|r| (r, o)))
                    .ok_or_else(|| {
                        ActionError::refusal(
                            "kg_link_invalid",
                            format!("{l:?}: expected <relation>:<object id>"),
                        )
                    })?;
                let end = match self.facts().node(object) {
                    Some(_) => Some(self.must_see(object)?.scope),
                    None => {
                        self.refuse_unnamed_repo(object)?;
                        None
                    }
                };
                Ok(self.triple(subject, rel, object, (Some(scope.clone()), end), by))
            })
            .collect()
    }

    /// A `file:`/`sym:` end must name a readable registry repository: no anchor reaches another spelling (ST-193).
    fn refuse_unnamed_repo(&self, object: &str) -> Result<(), ActionError> {
        let repo = match Ref::parse(object) {
            Some(Ref::File { repo, .. } | Ref::Symbol { repo, .. }) => repo,
            _ => return Ok(()),
        };
        if self.anchors().dir(&repo).is_some() {
            return Ok(());
        }
        Err(ActionError::refusal(
            "kg_link_unresolved",
            format!("{object:?}: {repo:?} is not a registry name readable here"),
        ))
    }

    /// Validates `batch` (ST-120), then writes it all or none; the store checks the graph (ST-121).
    fn commit(&self, batch: &[Fact], author: Author) -> Result<(), ActionError> {
        validate::validate(batch, &self.facts()).map_err(refused)?;
        block_on(fact::write(
            self.store(),
            self.env.clock.now(),
            batch,
            author,
        ))?
        .map_err(map_apply)
    }

    fn new_node(&self, input: &Value, class: Class, scope: Scope, by: &By) -> NodeFact {
        NodeFact {
            id: String::new(),
            class,
            scope,
            statement: text(input, "statement").unwrap_or_default().into(),
            polarity: text(input, "polarity").and_then(Polarity::parse),
            name: text(input, "name").map(String::from),
            by: by.clone(),
        }
    }

    fn node_add(&self, input: &Value) -> Result<Value, ActionError> {
        let by = self.by()?;
        let scope = self.write_scope(input)?;
        let class = Class::parse(text(input, "class").unwrap_or_default())
            .ok_or_else(|| ActionError::refusal(validate::ids::CLASS, "unknown class"))?;
        let mut node = self.new_node(input, class, scope.clone(), &by);
        node.id = self.node_id()?;
        let mut batch = self.link_facts(&node.id, &scope, &strings(input, "links"), &by)?;
        let id = node.id.clone();
        batch.insert(0, Fact::Node(node));
        self.commit(&batch, self.env.author)?;
        Ok(object([("id", s(&id))]))
    }

    /// `link` and `unlink`: one triple between two ends the caller reads; written in the scope of
    /// its stored ends, the project's over the environment's.
    fn link(&self, input: &Value, add: bool) -> Result<Value, ActionError> {
        let by = self.by()?;
        let (sub, obj) = (
            text(input, "s").unwrap_or_default(),
            text(input, "o").unwrap_or_default(),
        );
        let rel_name = text(input, "rel").unwrap_or_default();
        let rel = Rel::parse(rel_name).ok_or_else(|| {
            ActionError::refusal("kg_link_invalid", format!("unknown relation {rel_name:?}"))
        })?;
        let mut stored = Vec::new();
        for id in [sub, obj] {
            stored.push(match self.facts().node(id) {
                Some(_) => Some(self.must_see(id)?.scope),
                None => None,
            });
        }
        let widest = stored
            .iter()
            .flatten()
            .max_by_key(|c| (c.project.is_some(), (*c).clone()));
        if let Some(scope) = widest {
            self.may_write(scope)?;
        }
        let fact = if add {
            self.triple(sub, rel, obj, (stored[0].clone(), stored[1].clone()), &by)
        } else {
            if !self.facts().has_triple(sub, rel, obj) {
                return Err(ActionError::refusal(
                    "kg_not_found",
                    format!("no triple {sub} {rel_name} {obj}"),
                ));
            }
            Fact::Unlink {
                s: sub.into(),
                p: rel,
                o: obj.into(),
            }
        };
        self.commit(&[fact], self.env.author)?;
        Ok(object([("s", s(sub)), ("rel", s(rel_name)), ("o", s(obj))]))
    }

    fn supersede(&self, input: &Value) -> Result<Value, ActionError> {
        let by = self.by()?;
        let old = self.must_see(text(input, "id").unwrap_or_default())?;
        self.may_write(&old.scope)?;
        let mut node = self.new_node(input, old.class, old.scope.clone(), &by);
        node.id = self.node_id()?;
        let mut batch = self.link_facts(&node.id, &old.scope, &strings(input, "links"), &by)?;
        let ends = (Some(old.scope.clone()), Some(old.scope.clone()));
        batch.push(self.triple(&node.id, Rel::Supersedes, &old.id, ends, &by));
        let id = node.id.clone();
        batch.insert(0, Fact::Node(node));
        self.commit(&batch, self.env.author)?;
        Ok(object([("id", s(&id))]))
    }

    /// `withdraw` (`true`) and `restore` (`false`): one new trace fact.
    fn trace(&self, input: &Value, withdrawn: bool) -> Result<Value, ActionError> {
        let by = self.by()?;
        let node = self.must_see(text(input, "id").unwrap_or_default())?;
        self.may_write(&node.scope)?;
        let fact = Fact::Trace(TraceFact {
            id: format!("t-{}", seed(self.env)?),
            node: node.id.clone(),
            withdrawn,
            by,
        });
        self.commit(&[fact], self.env.author)?;
        Ok(object([
            ("id", s(&node.id)),
            ("withdrawn", Value::Bool(withdrawn)),
        ]))
    }

    fn row(&self, id: &str) -> Option<Vec<(&'static str, Value)>> {
        let n = self.visible(id)?;
        Some(vec![
            ("id", s(&n.id)),
            ("class", s(n.class.name())),
            ("statement", s(&n.statement)),
        ])
    }

    /// `row` of each id, plus `extra` on every row; unreadable nodes are left out.
    fn rows<'x>(
        &self,
        picks: impl IntoIterator<Item = (&'x str, Vec<(&'static str, Value)>)>,
    ) -> Value {
        Value::List(
            picks
                .into_iter()
                .filter_map(|(id, extra)| {
                    let mut r = self.row(id)?;
                    r.extend(extra);
                    Some(object(r))
                })
                .collect(),
        )
    }

    fn read(&self, input: &Value) -> Result<Value, ActionError> {
        let n = self.must_see(text(input, "id").unwrap_or_default())?;
        let info = wait(self.store().node_info(&n.id))?;
        let hops = match input {
            Value::Object(o) => match o.get("hops") {
                Some(Value::Int(h)) => *h as u8,
                _ => 0,
            },
            _ => 0,
        };
        let head = info.as_ref().map_or(n.id.clone(), |i| i.head.clone());
        let near = if hops == 0 {
            vec![]
        } else {
            wait(search(
                self.store(),
                &self.keys(),
                &automata::neighbourhood(hops),
                &[(n.id.clone(), START)],
                WALK_CAP,
            ))?
        };
        let neighbours = self.rows(
            near.iter()
                .filter(|p| p.node != n.id && p.node != head)
                .map(|p| (p.node.as_str(), vec![("reason", s(p.reason))])),
        );
        let mut out = vec![
            ("id", s(&n.id)),
            ("class", s(n.class.name())),
            ("statement", s(&n.statement)),
            ("environment", s(&n.scope.environment)),
            ("by", s(&n.by.text())),
            ("withdrawn", Value::Bool(info.is_some_and(|i| i.withdrawn))),
            ("neighbours", neighbours),
        ];
        if let Some(p) = &n.scope.project {
            out.push(("project", s(p)));
        }
        if let Some(p) = n.polarity {
            out.push(("polarity", s(p.name())));
        }
        if let Some(name) = &n.name {
            out.push(("name", s(name)));
        }
        Ok(object(out))
    }

    /// Full text per readable scope, merged by `(score, id)`; the page token is the last hit.
    fn search(&self, input: &Value) -> Result<Value, ActionError> {
        let words = text(input, "words").unwrap_or_default();
        let after = match text(input, "page") {
            Some(t) => Some(parse_page(t)?),
            None => None,
        };
        let only = text(input, "project");
        let mut hits: Vec<Hit> = Vec::new();
        for scope in self
            .readable
            .iter()
            .filter(|c| only.is_none() || c.project.as_deref() == only)
        {
            let partition = scope_key(&scope.environment, scope.project.as_deref());
            let q = TextQuery {
                partition: &partition,
                text: words,
                include_withdrawn: false,
                limit: PAGE + 1,
                after: after.as_ref(),
            };
            hits.extend(wait(self.store().search(&q))?);
        }
        hits.sort_by(|a, b| a.score.total_cmp(&b.score).then_with(|| a.id.cmp(&b.id)));
        let more = hits.len() > PAGE;
        hits.truncate(PAGE);
        let mut out = vec![(
            "results",
            self.rows(hits.iter().map(|h| (h.id.as_str(), vec![]))),
        )];
        if let (true, Some(last)) = (more, hits.last()) {
            out.push((
                "next",
                s(&format!("{:016x}:{}", last.score.to_bits(), last.id)),
            ));
        }
        Ok(object(out))
    }

    fn context_for(&self, input: &Value) -> Result<Value, ActionError> {
        let k = match input {
            Value::Object(o) => match o.get("k") {
                Some(Value::Int(k)) => *k as usize,
                _ => 10,
            },
            _ => 10,
        };
        let project = text(input, "project").map(|p| format!("project:{p}"));
        let picks = wait(context_for(
            self.store(),
            &self.keys(),
            &self.anchors(),
            &strings(input, "symbols"),
            &strings(input, "files"),
            &strings(input, "dirs"),
            project.as_deref(),
            k,
        ))?;
        let freshness = |f| match f {
            anvil_memory::kg::context::Freshness::Fresh => "fresh",
            anvil_memory::kg::context::Freshness::ToRecheck => "to_recheck",
            anvil_memory::kg::context::Freshness::Unresolved => "unresolved",
        };
        let rows = self.rows(picks.iter().map(|p| {
            (
                p.node.as_str(),
                vec![
                    ("reason", s(p.reason)),
                    ("freshness", s(freshness(p.freshness))),
                ],
            )
        }));
        Ok(object([("picks", rows)]))
    }

    fn lineage(&self, input: &Value) -> Result<Value, ActionError> {
        let n = self.must_see(text(input, "id").unwrap_or_default())?;
        let found = wait(search(
            self.store(),
            &self.keys(),
            &automata::lineage(),
            &[(n.id.clone(), START)],
            WALK_CAP,
        ))?;
        let rows = self.rows(
            found
                .iter()
                .map(|p| (p.node.as_str(), vec![("reason", s(p.reason))])),
        );
        Ok(object([("nodes", rows)]))
    }

    /// Ids on the other end of `rel` from `id`, newest first, among the nodes the caller reads.
    fn adjacent(
        &self,
        id: &str,
        rel: Rel,
        dir: Dir,
        classes: &[Class],
    ) -> Result<Vec<String>, ActionError> {
        let head = wait(self.store().node_info(id))?.map_or(id.to_string(), |i| i.head);
        let mut rows = Vec::new();
        for scope in self.keys() {
            for class in classes {
                let bucket = Bucket {
                    node: &head,
                    scope: &scope,
                    rel: rel.name(),
                    dir,
                    class: class.name(),
                };
                let mut after = None;
                while let Some(row) = wait(self.store().next(&bucket, after.as_ref()))? {
                    rows.push((row.at, row.other.clone()));
                    after = Some(row);
                }
            }
        }
        rows.sort_by(|a, b| b.cmp(a));
        Ok(rows.into_iter().map(|(_, o)| o).collect())
    }

    fn answers(&self, question: &str) -> Result<Vec<String>, ActionError> {
        self.adjacent(question, Rel::Answers, Dir::In, &[Class::Decision])
    }

    fn question_list(&self, input: &Value) -> Result<Value, ActionError> {
        let want = text(input, "state").unwrap_or("open");
        let mut found = Vec::new();
        for (r, st) in wait(self.store().records(MODULE, NODE))? {
            let Some(n) = decode_node(&r.id, &st)
                .filter(|n| n.class == Class::Question && self.readable.contains(&n.scope))
            else {
                continue;
            };
            let info = wait(self.store().node_info(&n.id))?;
            if info.is_some_and(|i| i.withdrawn || i.head != n.id) {
                continue;
            }
            let at = st.fields.values().map(|w| w.stamp).max();
            found.push((at, n));
        }
        found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
        let mut out = Vec::new();
        for (_, n) in found {
            let state = if self.answers(&n.id)?.is_empty() {
                "open"
            } else {
                "answered"
            };
            if want == "all" || want == state {
                out.push(object([
                    ("id", s(&n.id)),
                    ("class", s(n.class.name())),
                    ("statement", s(&n.statement)),
                    ("state", s(state)),
                ]));
            }
        }
        Ok(object([("questions", Value::List(out))]))
    }

    fn question(&self, id: &str) -> Result<NodeFact, ActionError> {
        self.visible(id)
            .filter(|n| n.class == Class::Question)
            .ok_or_else(|| not_found(id))
    }

    fn question_show(&self, input: &Value) -> Result<Value, ActionError> {
        let q = self.question(text(input, "id").unwrap_or_default())?;
        let answers = self.answers(&q.id)?;
        let raises = self.adjacent(&q.id, Rel::Raises, Dir::Out, &Class::ALL)?;
        let list = |xs: &[String]| Value::List(xs.iter().map(|x| s(x)).collect());
        Ok(object([
            ("id", s(&q.id)),
            ("class", s(q.class.name())),
            ("statement", s(&q.statement)),
            (
                "state",
                s(if answers.is_empty() {
                    "open"
                } else {
                    "answered"
                }),
            ),
            ("raises", list(&raises)),
            ("answers", list(&answers)),
        ]))
    }

    fn question_answer(&self, input: &Value) -> Result<Value, ActionError> {
        let q = self.question(text(input, "id").unwrap_or_default())?;
        self.may_write(&q.scope)?;
        let by = By::Pilot;
        let mut decision = self.new_node(input, Class::Decision, q.scope.clone(), &by);
        decision.id = self.node_id()?;
        let ends = (Some(q.scope.clone()), Some(q.scope.clone()));
        let batch = [
            self.triple(&decision.id, Rel::Answers, &q.id, ends, &by),
            Fact::Node(decision.clone()),
        ];
        self.commit(&batch, self.env.author)?;
        Ok(object([("decision", s(&decision.id))]))
    }
}

/// `<score bits>:<id>`, the token `search` hands out.
fn parse_page(token: &str) -> Result<Hit, ActionError> {
    let bad = || ActionError::refusal("kg_page_invalid", "not a page token of `search`");
    let (bits, id) = token.split_once(':').ok_or_else(bad)?;
    let bits = u64::from_str_radix(bits, 16).map_err(|_| bad())?;
    Ok(Hit {
        id: id.into(),
        score: f64::from_bits(bits),
    })
}

/// `Facts` of validation, read from the store and its index.
pub(crate) struct StoreFacts<'a> {
    pub store: &'a SqliteStore,
}

impl StoreFacts<'_> {
    fn state(&self, category: &str, id: &str) -> Option<anvil_core::RecordState> {
        block_on(self.store.state(&record(category, id)))
            .ok()?
            .ok()?
            .filter(|s| s.status == Status::Present)
    }
}

impl Facts for StoreFacts<'_> {
    fn node(&self, id: &str) -> Option<NodeFact> {
        decode_node(id, &self.state(NODE, id)?)
    }

    fn has_triple(&self, s: &str, p: Rel, o: &str) -> bool {
        self.state(TRIPLE, &triple_id(s, p, o)).is_some()
    }

    // ponytail: scans the nodes of the store; an index by (scope, name) once a store holds thousands of Concepts.
    fn concept_name_active(&self, scope: &Scope, name: &str) -> bool {
        let Ok(Ok(all)) = block_on(self.store.records(MODULE, NODE)) else {
            return false;
        };
        all.iter()
            .filter_map(|(r, st)| decode_node(&r.id, st))
            .filter(|n| n.class == Class::Concept && &n.scope == scope)
            .filter(|n| n.name.as_deref().map(normal_form).as_deref() == Some(name))
            .any(|n| {
                matches!(block_on(self.store.node_info(&n.id)),
                    Ok(Ok(Some(i))) if !i.withdrawn && i.head == n.id)
            })
    }

    fn concerns_count(&self, id: &str) -> usize {
        let Ok(Ok(Some(info))) = block_on(self.store.node_info(id)) else {
            return 0;
        };
        let Some(Value::List(env)) = anvil_core::decode(&info.scope) else {
            return 0;
        };
        let Some(Value::Str(environment)) = env.first() else {
            return 0;
        };
        let scope = scope_key(environment, None);
        let mut count = 0;
        for class in [Class::Symbol, Class::File, Class::Repository] {
            let bucket = Bucket {
                node: id,
                scope: &scope,
                rel: Rel::Concerns.name(),
                dir: Dir::Out,
                class: class.name(),
            };
            let mut after = None;
            while let Ok(Ok(Some(row))) = block_on(self.store.next(&bucket, after.as_ref())) {
                count += 1;
                if count >= 2 {
                    return count;
                }
                after = Some(row);
            }
        }
        count
    }
}

/// `Anchors` over codegraph: the current `body_hash` of a `sym:` anchor, the blob hash of a
/// `file:` anchor, in the repository the project registry declares under the anchor's `<repo>`.
pub(crate) struct CodeAnchors {
    /// `(registry name, directory)` of the readable repositories.
    repos: Vec<(String, String)>,
    /// One project per repository, built on first use.
    built: RefCell<BTreeMap<String, Option<CodeGraph>>>,
}

impl CodeAnchors {
    pub fn new(repos: Vec<(String, String)>) -> Self {
        Self {
            repos,
            built: RefCell::default(),
        }
    }
}

impl CodeAnchors {
    fn dir(&self, name: &str) -> Option<&str> {
        let (_, dir) = self.repos.iter().find(|(n, _)| n == name)?;
        Some(dir)
    }
}

impl Anchors for CodeAnchors {
    fn current_hash(&self, anchor: &str) -> Option<String> {
        match Ref::parse(anchor)? {
            Ref::File { repo: r, path } => {
                let dir = self.dir(&r)?;
                let root = repo::root(Path::new(dir)).ok()?;
                std::fs::read(root.join(path)).ok().map(|b| blob_sha(&b))
            }
            Ref::Symbol { repo: r, id } => {
                let dir = self.dir(&r)?;
                let mut built = self.built.borrow_mut();
                let project = built.entry(r.clone()).or_insert_with(|| build(dir));
                let (_, node) = project.as_ref()?.node_of(&id)?;
                Some(node.body_hash.clone())
            }
            _ => None,
        }
    }
}

/// The codegraph project of the repository at `dir`, through the shared index cache.
fn build(dir: &str) -> Option<CodeGraph> {
    let root = repo::root(Path::new(dir)).ok()?;
    let names = repo::list(&root).ok()?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (indexed, _) = index_tree(&root, &refs, &code::cache_db(), EXTRACTOR_VERSION);
    let crates = code::crates(&root, &names);
    let crate_refs: Vec<(&str, &str)> = crates
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_str()))
        .collect();
    Some(CodeGraph::build(indexed, &crate_refs))
}

/// Id of the Question raised for a violation: `q-` and the first 16 hex digits of the SHA-256 of
/// the sorted triple ids joined by `\n`.
pub(crate) fn question_id(triples: &[String]) -> String {
    let mut sorted = triples.to_vec();
    sorted.sort();
    let digest = Sha256::digest(sorted.join("\n").as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("q-{hex}")
}

fn kind_name(k: ConstraintKind) -> &'static str {
    match k {
        ConstraintKind::Acyclic => "acyclic",
        ConstraintKind::Functional => "functional",
        ConstraintKind::InverseFunctional => "inverse functional",
        ConstraintKind::OneActiveIn => "one active in",
    }
}

/// Writes one open Question per violation of `EdgeIndex::violations()` that has none yet (as
/// `system`, `raises` each stored node involved); returns the ids written. Idempotent.
pub(crate) fn raise_questions(store: &SqliteStore, now: u64) -> Result<Vec<String>, ActionError> {
    let facts = StoreFacts { store };
    let mut written = Vec::new();
    for v in wait(store.violations())? {
        let id = question_id(&v.triples);
        if facts.node(&id).is_some() {
            continue;
        }
        let triples: Vec<TripleFact> = v
            .triples
            .iter()
            .filter_map(|t| decode_triple(&facts.state(TRIPLE, t)?))
            .collect();
        let ends: BTreeMap<String, NodeFact> = triples
            .iter()
            .flat_map(|t| [t.s.clone(), t.o.clone()])
            .filter_map(|e| facts.node(&e).map(|n| (e, n)))
            .collect();
        let scope = ends
            .values()
            .map(|n| &n.scope)
            .max_by_key(|c| (c.project.is_some(), std::cmp::Reverse((*c).clone())))
            .cloned();
        let Some(scope) = scope else { continue };
        let which: Vec<String> = triples
            .iter()
            .map(|t| format!("{} {} {}", t.s, t.p.name(), t.o))
            .collect();
        let statement = clip(
            &format!(
                "Merged writes broke the {} constraint of `{}`: {}.",
                kind_name(v.kind),
                v.rel,
                which.join("; ")
            ),
            validate::STATEMENT_MAX,
        );
        let question = NodeFact {
            id: id.clone(),
            class: Class::Question,
            scope: scope.clone(),
            statement,
            polarity: None,
            name: None,
            by: By::System,
        };
        let mut batch = vec![Fact::Node(question)];
        for (nid, n) in &ends {
            let same_project = n.scope.project.is_none() || n.scope.project == scope.project;
            if n.scope.environment == scope.environment && same_project {
                batch.push(Fact::Triple(TripleFact {
                    s: id.clone(),
                    p: Rel::Raises,
                    o: nid.clone(),
                    scope_s: Some(scope.clone()),
                    scope_o: Some(n.scope.clone()),
                    revision: BTreeMap::new(),
                    by: By::System,
                }));
            }
        }
        validate::validate(&batch, &facts).map_err(refused)?;
        block_on(fact::write(store, now, &batch, Author::System))?.map_err(map_apply)?;
        written.push(id);
    }
    Ok(written)
}

#[cfg(test)]
#[path = "kg_tests.rs"]
mod tests;
