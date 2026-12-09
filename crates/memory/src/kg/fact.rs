//! Facts as store records (`kg-model.md` 2, 5): nodes, triples, traces; `by` names the writer.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    Author, Change, LocalChange, Principal, RecordId, RecordState, Status, Store, Value, decode,
    encode,
};

use super::Scope;
use super::tbox::{Class, Polarity, Rel};

pub const NODE: &str = "kg-node";
pub const TRIPLE: &str = "kg-triple";
pub const TRACE: &str = "kg-trace";

/// The writer of a fact. The store's `Author` loses the agent session, so it is a field.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum By {
    Pilot,
    Cli,
    Agent(String),
    System,
}

impl By {
    /// `None` for a principal that may not write (`Agent` without session, `UntrustedClient`).
    pub fn of(principal: &Principal) -> Option<By> {
        match principal {
            Principal::Pilot => Some(By::Pilot),
            Principal::LocalCli => Some(By::Cli),
            Principal::Agent { session: Some(s) } if !s.is_empty() => Some(By::Agent(s.clone())),
            _ => None,
        }
    }

    /// `pilot`, `cli`, `agent:<session>`, `system`.
    pub fn text(&self) -> String {
        match self {
            By::Pilot => "pilot".into(),
            By::Cli => "cli".into(),
            By::Agent(s) => format!("agent:{s}"),
            By::System => "system".into(),
        }
    }

    pub fn parse(text: &str) -> Option<By> {
        match text {
            "pilot" => Some(By::Pilot),
            "cli" => Some(By::Cli),
            "system" => Some(By::System),
            _ => text
                .strip_prefix("agent:")
                .filter(|s| !s.is_empty())
                .map(|s| By::Agent(s.into())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeFact {
    pub id: String,
    pub class: Class,
    pub scope: Scope,
    pub statement: String,
    /// Finding and Hypothesis only.
    pub polarity: Option<Polarity>,
    /// Concept only.
    pub name: Option<String>,
    pub by: By,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripleFact {
    pub s: String,
    pub p: Rel,
    pub o: String,
    /// Scope of each end; `None` for a referenced end.
    pub scope_s: Option<Scope>,
    pub scope_o: Option<Scope>,
    /// Hash per code anchor of the subject at write time (`file:`/`sym:` id -> hash).
    pub revision: BTreeMap<String, String>,
    pub by: By,
}

/// One withdrawal or restoration of a node, never rewritten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceFact {
    pub id: String,
    pub node: String,
    pub withdrawn: bool,
    pub by: By,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fact {
    Node(NodeFact),
    Triple(TripleFact),
    Trace(TraceFact),
    /// Retire the triple `(s, p, o)` (a `Delete` of its record).
    Unlink {
        s: String,
        p: Rel,
        o: String,
    },
}

/// The store record of a fact: module `memory`, `category` one of `NODE`, `TRIPLE`, `TRACE`.
pub fn record(category: &str, id: &str) -> RecordId {
    crate::record::record(category, id)
}

fn text(v: &str) -> Value {
    Value::Str(v.into())
}

/// Record id of a triple: canonical JSON of `[s, p, o]`.
pub fn triple_id(s: &str, p: Rel, o: &str) -> String {
    encode(&Value::List(alloc::vec![text(s), text(p.name()), text(o)]))
}

fn scope_value(scope: &Scope) -> Value {
    let mut l = alloc::vec![text(&scope.environment)];
    l.extend(scope.project.as_deref().map(text));
    Value::List(l)
}

fn scope_of(v: Value) -> Option<Scope> {
    let Value::List(l) = v else { return None };
    let strs: Option<Vec<&String>> = l
        .iter()
        .map(|v| if let Value::Str(s) = v { Some(s) } else { None })
        .collect();
    match strs?.as_slice() {
        [e] => Some(Scope::env(e)),
        [e, p] => Some(Scope::project(e, p)),
        _ => None,
    }
}

/// Typed access to the JSON fields of one record.
struct Fields<'a>(&'a RecordState);

impl Fields<'_> {
    fn val(&self, name: &str) -> Option<Value> {
        self.0.text(name).as_deref().and_then(decode)
    }

    fn str(&self, name: &str) -> Option<String> {
        match self.val(name)? {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    fn by(&self) -> Option<By> {
        By::parse(&self.str("by")?)
    }
}

/// The store changes writing `fact`, authored by `author`.
pub fn changes(fact: &Fact, author: Author) -> Vec<LocalChange> {
    let mut out = Vec::new();
    let mut put = |rec: &RecordId, field: &str, v: Value| {
        out.push(LocalChange {
            record: rec.clone(),
            change: Change::field(field, encode(&v).as_bytes()),
            author,
        });
    };
    match fact {
        Fact::Node(n) => {
            let rec = record(NODE, &n.id);
            put(&rec, "class", text(n.class.name()));
            put(&rec, "scope", scope_value(&n.scope));
            put(&rec, "statement", text(&n.statement));
            if let Some(p) = n.polarity {
                put(&rec, "polarity", text(p.name()));
            }
            if let Some(name) = &n.name {
                put(&rec, "name", text(name));
            }
            put(&rec, "by", text(&n.by.text()));
        }
        Fact::Triple(t) => {
            let rec = record(TRIPLE, &triple_id(&t.s, t.p, &t.o));
            put(&rec, "s", text(&t.s));
            put(&rec, "p", text(t.p.name()));
            put(&rec, "o", text(&t.o));
            if let Some(s) = &t.scope_s {
                put(&rec, "scope_s", scope_value(s));
            }
            if let Some(s) = &t.scope_o {
                put(&rec, "scope_o", scope_value(s));
            }
            let revision = t
                .revision
                .iter()
                .map(|(k, v)| (k.clone(), text(v)))
                .collect();
            put(&rec, "revision", Value::Object(revision));
            put(&rec, "by", text(&t.by.text()));
        }
        Fact::Trace(t) => {
            let rec = record(TRACE, &t.id);
            put(&rec, "node", text(&t.node));
            put(&rec, "withdrawn", Value::Bool(t.withdrawn));
            put(&rec, "by", text(&t.by.text()));
        }
        Fact::Unlink { s, p, o } => out.push(LocalChange {
            record: record(TRIPLE, &triple_id(s, *p, o)),
            change: Change::Delete,
            author,
        }),
    }
    out
}

pub fn decode_node(id: &str, state: &RecordState) -> Option<NodeFact> {
    if state.status != Status::Present {
        return None;
    }
    let f = Fields(state);
    Some(NodeFact {
        id: id.into(),
        class: Class::parse(&f.str("class")?)?,
        scope: scope_of(f.val("scope")?)?,
        statement: f.str("statement")?,
        polarity: match f.str("polarity") {
            Some(p) => Some(Polarity::parse(&p)?),
            None => None,
        },
        name: f.str("name"),
        by: f.by()?,
    })
}

pub fn decode_triple(state: &RecordState) -> Option<TripleFact> {
    if state.status != Status::Present {
        return None;
    }
    let f = Fields(state);
    let scope = |name: &str| match f.val(name) {
        Some(v) => scope_of(v).map(Some),
        None => Some(None),
    };
    let revision = match f.val("revision")? {
        Value::Object(m) => m
            .into_iter()
            .map(|(k, v)| {
                if let Value::Str(s) = v {
                    Some((k, s))
                } else {
                    None
                }
            })
            .collect::<Option<BTreeMap<_, _>>>()?,
        _ => return None,
    };
    Some(TripleFact {
        s: f.str("s")?,
        p: Rel::parse(&f.str("p")?)?,
        o: f.str("o")?,
        scope_s: scope("scope_s")?,
        scope_o: scope("scope_o")?,
        revision,
        by: f.by()?,
    })
}

pub fn decode_trace(id: &str, state: &RecordState) -> Option<TraceFact> {
    if state.status != Status::Present {
        return None;
    }
    let f = Fields(state);
    Some(TraceFact {
        id: id.into(),
        node: f.str("node")?,
        withdrawn: f.val("withdrawn")? == Value::Bool(true),
        by: f.by()?,
    })
}

/// Writes `facts` in one `apply_local` (all or none).
pub async fn write<S: Store>(
    store: &S,
    pt: u64,
    facts: &[Fact],
    author: Author,
) -> Result<(), arbitre_core::ApplyError> {
    let all: Vec<LocalChange> = facts.iter().flat_map(|f| changes(f, author)).collect();
    store.apply_local(pt, &all).await.map(|_| ())
}
