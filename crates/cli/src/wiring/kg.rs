//! Foundation `arbitre.kg.*`: the v2 knowledge-graph actions (ST-122; `.ctdd/stories/ST-122/`,
//! `.ctdd/cadre/kg-model/`). They live beside the v1 `arbitre.memory.*` until ST-123 removes it.
//! Rules and stored formats: `arbitre_memory::kg`; here the surface, the caller's reach, the
//! `Facts` and `Anchors` adapters and the Questions raised by merged writes.

use arbitre_core::{ActionDescriptor, ActionError, Schema, Value};
use arbitre_memory::kg::Scope;
use arbitre_memory::kg::context::Anchors;
use arbitre_memory::kg::fact::NodeFact;
use arbitre_memory::kg::tbox::{Class, Rel};
use arbitre_memory::kg::validate::Facts;
use arbitre_sqlite::SqliteStore;

use super::memory::{flag, many, nested, pilot, word};
use super::{Env, action, list, mutating, prop, string};

/// Every action of this module, for the foundation's dispatch.
pub const NAMES: [&str; 13] = [
    "arbitre.kg.node.add",
    "arbitre.kg.link",
    "arbitre.kg.unlink",
    "arbitre.kg.supersede",
    "arbitre.kg.withdraw",
    "arbitre.kg.restore",
    "arbitre.kg.read",
    "arbitre.kg.search",
    "arbitre.kg.context-for",
    "arbitre.kg.lineage",
    "arbitre.kg.question.list",
    "arbitre.kg.question.show",
    "arbitre.kg.question.answer",
];

fn choice(names: impl IntoIterator<Item = &'static str>) -> Schema {
    Schema::Enum(names.into_iter().map(String::from).collect())
}

/// `project` or `environment`: where a node is written (`reach::may_write`).
fn scope_props() -> Vec<arbitre_core::Property> {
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

fn polarity() -> arbitre_core::Property {
    prop(
        "polarity",
        "Finding and Hypothesis only.",
        false,
        choice(["positive", "negative"]),
    )
}

/// What `read`, `search` and `lineage` say of a node.
fn node_props() -> Vec<arbitre_core::Property> {
    vec![
        word("id", "Node id.", true),
        word("class", "Class name.", true),
        word("statement", "What is known.", true),
    ]
}

fn triple_props() -> Vec<arbitre_core::Property> {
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
            "arbitre.kg.node.add",
            "Records a node and its triples, in one batch.",
            add,
            vec![word("id", "Id of the new node.", true)],
        )),
        mutating(action(
            "arbitre.kg.link",
            "Records one triple between two nodes.",
            triple_props(),
            triple_props(),
        )),
        mutating(action(
            "arbitre.kg.unlink",
            "Retires one triple.",
            triple_props(),
            triple_props(),
        )),
        mutating(action(
            "arbitre.kg.supersede",
            "Writes a corrected node that supersedes another of the same class.",
            supersede,
            vec![word("id", "Id of the new node.", true)],
        )),
        mutating(action(
            "arbitre.kg.withdraw",
            "Withdraws a node; traced, never erased.",
            id(),
            traced(),
        )),
        mutating(action(
            "arbitre.kg.restore",
            "Brings a withdrawn node back.",
            id(),
            traced(),
        )),
        action(
            "arbitre.kg.read",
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
            "arbitre.kg.search",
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
            "arbitre.kg.context-for",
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
            "arbitre.kg.lineage",
            "Where a decision comes from: ancestors, the questions it answers, the findings that motivate it.",
            id(),
            vec![nested("nodes", "Cheapest first.", {
                let mut n = node_props();
                n.push(word("reason", "`ancestor`, `question` or `motive`.", true));
                n
            })],
        ),
        action(
            "arbitre.kg.question.list",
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
            "arbitre.kg.question.show",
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
            "arbitre.kg.question.answer",
            "Writes a Decision that answers a Question.",
            vec![
                word("id", "Question id.", true),
                word("statement", "The Decision, 1 to 2,000 characters.", true),
            ],
            vec![word("decision", "Id of the Decision.", true)],
        )),
    ]
}

/// Runs an action on a conforming input. Before any action, merged violations become Questions
/// (`raise_questions`): no store hook exists for a merge, so the module checks on every call.
pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let _ = (name, &input, env);
    todo!("ST-122 T-1: raise_questions, then the action")
}

/// `Facts` of validation, read from the store and its index.
#[allow(dead_code)] // skeleton: used by the write actions
pub(crate) struct StoreFacts<'a> {
    pub store: &'a SqliteStore,
}

impl Facts for StoreFacts<'_> {
    fn node(&self, _id: &str) -> Option<NodeFact> {
        todo!("ST-122 T-1")
    }

    fn has_triple(&self, _s: &str, _p: Rel, _o: &str) -> bool {
        todo!("ST-122 T-1")
    }

    fn concept_name_active(&self, _scope: &Scope, _name: &str) -> bool {
        todo!("ST-122 T-1")
    }

    fn concerns_count(&self, _id: &str) -> usize {
        todo!("ST-122 T-1")
    }
}

/// `Anchors` over codegraph: the current `body_hash` of a `sym:` anchor, the blob hash of a
/// `file:` anchor, in the repository the project registry declares under the anchor's `<repo>`.
#[allow(dead_code)] // skeleton: used by `context_for` and by the writes that stamp a revision
pub(crate) struct CodeAnchors {
    /// Directories of the declared repositories, as the registry gives them.
    pub repos: Vec<String>,
}

impl Anchors for CodeAnchors {
    fn current_hash(&self, _anchor: &str) -> Option<String> {
        todo!("ST-122 T-1")
    }
}

/// Id of the Question raised for a violation: `q-` and the first 16 hex digits of the SHA-256 of
/// the sorted triple ids joined by `\n`.
#[allow(dead_code)] // skeleton: used by `raise_questions`
pub(crate) fn question_id(_triples: &[String]) -> String {
    todo!("ST-122 T-2")
}

/// Writes one open Question per violation of `EdgeIndex::violations()` that has none yet (as
/// `system`, `raises` each stored node involved); returns the ids written. Idempotent.
#[allow(dead_code)] // skeleton: called first by `execute`
pub(crate) fn raise_questions(_store: &SqliteStore, _now: u64) -> Result<Vec<String>, ActionError> {
    todo!("ST-122 T-2")
}

#[cfg(test)]
#[path = "kg_tests.rs"]
mod tests;
