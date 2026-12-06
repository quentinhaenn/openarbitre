//! Stored formats of the memory (ST-41 archi decision 1; core stays untouched, A-5).
//!
//! Four dispositions of the module `arbitre`, canonical JSON per field, text empty = absent:
//! `knowledge/<id>` (`scope`, `kinds`, `key`, `withdrawn` = `[action, by, at]`), `knowledge-edge/<id>`
//! (`name`, `from`, `to`, `retired`, `retired_by`, `attestation`), `attestation/<id>`
//! (`knowledge_id`, `author`, `verified`, `tool`, `revision`, `fingerprints`, `at`) and
//! `project/<name>` (`environment`, `repos`). The title of a knowledge is the title of its item.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    Author, Change, LocalChange, RecordId, RecordState, Status, Value, decode, encode,
};

pub const MODULE: &str = "arbitre";
pub const KNOWLEDGE: &str = "knowledge";
pub const EDGE: &str = "knowledge-edge";
pub const ATTESTATION: &str = "attestation";
pub const PROJECT: &str = "project";

pub const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];

pub fn record(category: &str, id: &str) -> RecordId {
    RecordId {
        module: MODULE.into(),
        category: category.into(),
        id: id.into(),
    }
}

/// `(project, environment)`; the environment is a copy taken at creation (AC-4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub project: String,
    pub environment: String,
}

impl Scope {
    /// Canonical JSON of the pair: the `scope` field and the index partition.
    pub fn partition(&self) -> String {
        encode(&Value::List(alloc::vec![
            Value::Str(self.project.clone()),
            Value::Str(self.environment.clone()),
        ]))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub environment: String,
    pub repos: Vec<String>,
}

impl Project {
    pub fn scope(&self) -> Scope {
        Scope {
            project: self.name.clone(),
            environment: self.environment.clone(),
        }
    }
}

/// One withdrawal or restoration, never overwritten: the log keeps every one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    pub withdrawn: bool,
    pub by: String,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knowledge {
    pub id: String,
    pub scope: Scope,
    pub kinds: Vec<String>,
    /// Text of the locator of a keyed individual.
    pub key: Option<String>,
    /// Latest trace.
    pub trace: Option<Trace>,
}

impl Knowledge {
    pub fn is_withdrawn(&self) -> bool {
        self.trace.as_ref().is_some_and(|t| t.withdrawn)
    }
}

/// Fingerprint per path; `None` when the path was absent from the copy.
pub type Fingerprints = BTreeMap<String, Option<String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attest {
    pub author: String,
    pub verified: bool,
    pub tool: Option<String>,
    pub revision: Option<String>,
    /// Absent when the writer was in no copy of the project.
    pub fingerprints: Option<Fingerprints>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attestation {
    pub id: String,
    pub knowledge_id: String,
    pub attest: Attest,
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemEdge {
    pub id: String,
    pub name: String,
    pub from: String,
    pub to: String,
    pub retired: bool,
    pub retired_by: Option<String>,
    pub attestation: String,
}

/// Typed access to the JSON fields of one record.
struct Fields<'a>(&'a RecordState);

impl Fields<'_> {
    fn val(&self, name: &str) -> Option<Value> {
        self.0.text(name).as_deref().and_then(decode)
    }

    fn text(&self, name: &str) -> Option<String> {
        match self.val(name) {
            Some(Value::Str(s)) if !s.is_empty() => Some(s),
            _ => None,
        }
    }

    fn req(&self, name: &str) -> Result<String, String> {
        self.text(name)
            .ok_or_else(|| alloc::format!("field {name} is missing"))
    }

    fn strings(&self, name: &str) -> Vec<String> {
        match self.val(name) {
            Some(Value::List(l)) => l
                .into_iter()
                .filter_map(|v| if let Value::Str(s) = v { Some(s) } else { None })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn flag(&self, name: &str) -> bool {
        self.val(name) == Some(Value::Bool(true))
    }

    fn int(&self, name: &str) -> u64 {
        match self.val(name) {
            Some(Value::Int(n)) => u64::try_from(n).unwrap_or(0),
            _ => 0,
        }
    }
}

fn present(st: &RecordState) -> Result<Fields<'_>, String> {
    if st.status == Status::Present {
        Ok(Fields(st))
    } else {
        Err("the record is deleted".into())
    }
}

fn trace_of(v: Option<Value>) -> Option<Trace> {
    let Some(Value::List(l)) = v else { return None };
    match <[Value; 3]>::try_from(l) {
        Ok([Value::Str(a), Value::Str(by), Value::Int(at)]) => Some(Trace {
            withdrawn: a == "withdrawn",
            by,
            at: u64::try_from(at).unwrap_or(0),
        }),
        _ => None,
    }
}

/// Stored form of a trace.
pub fn trace_value(t: &Trace) -> Value {
    Value::List(alloc::vec![
        Value::Str(if t.withdrawn { "withdrawn" } else { "restored" }.into()),
        Value::Str(t.by.clone()),
        Value::Int(i64::try_from(t.at).unwrap_or(i64::MAX)),
    ])
}

/// Trace of a stored `withdrawn` value, `None` if malformed.
pub fn trace_from_text(raw: &str) -> Option<Trace> {
    trace_of(decode(raw))
}

pub fn decode_knowledge(id: &str, st: &RecordState) -> Result<Knowledge, String> {
    let f = present(st)?;
    let scope = match f.val("scope") {
        Some(Value::List(l)) => match <[Value; 2]>::try_from(l) {
            Ok([Value::Str(project), Value::Str(environment)]) => Scope {
                project,
                environment,
            },
            _ => return Err("field scope is not [project, environment]".into()),
        },
        _ => return Err("field scope is missing".into()),
    };
    Ok(Knowledge {
        id: id.into(),
        scope,
        kinds: f.strings("kinds"),
        key: f.text("key"),
        trace: trace_of(f.val("withdrawn")),
    })
}

pub fn decode_edge(id: &str, st: &RecordState) -> Result<MemEdge, String> {
    let f = present(st)?;
    Ok(MemEdge {
        id: id.into(),
        name: f.req("name")?,
        from: f.req("from")?,
        to: f.req("to")?,
        retired: f.flag("retired"),
        retired_by: f.text("retired_by").filter(|_| f.flag("retired")),
        attestation: f.text("attestation").unwrap_or_default(),
    })
}

pub fn decode_attestation(id: &str, st: &RecordState) -> Result<Attestation, String> {
    let f = present(st)?;
    let fingerprints = match f.val("fingerprints") {
        Some(Value::Object(o)) => Some(
            o.into_iter()
                .map(|(p, v)| match v {
                    Value::Str(s) if !s.is_empty() => (p, Some(s)),
                    _ => (p, None),
                })
                .collect(),
        ),
        _ => None,
    };
    Ok(Attestation {
        id: id.into(),
        knowledge_id: f.req("knowledge_id")?,
        attest: Attest {
            author: f.req("author")?,
            verified: f.flag("verified"),
            tool: f.text("tool"),
            revision: f.text("revision"),
            fingerprints,
        },
        at: f.int("at"),
    })
}

pub fn decode_project(name: &str, st: &RecordState) -> Result<Project, String> {
    let f = present(st)?;
    Ok(Project {
        name: name.into(),
        environment: f.req("environment")?,
        repos: f.strings("repos"),
    })
}

/// Collects the changes of one batch for `author`.
pub struct Out {
    author: Author,
    pub changes: Vec<LocalChange>,
}

impl Out {
    pub fn new(author: Author) -> Self {
        Self {
            author,
            changes: Vec::new(),
        }
    }

    fn put(&mut self, category: &str, id: &str, field: &str, v: Value) {
        self.changes.push(LocalChange {
            record: record(category, id),
            change: Change::field(field, encode(&v).as_bytes()),
            author: self.author,
        });
    }

    fn put_text(&mut self, category: &str, id: &str, field: &str, v: &str) {
        self.put(category, id, field, Value::Str(v.into()));
    }

    pub fn knowledge(&mut self, id: &str, scope: &Scope, kinds: &[String], key: Option<&str>) {
        let list = Value::List(kinds.iter().map(|k| Value::Str(k.clone())).collect());
        self.changes.push(LocalChange {
            record: record(KNOWLEDGE, id),
            change: Change::field("scope", scope.partition().as_bytes()),
            author: self.author,
        });
        self.put(KNOWLEDGE, id, "kinds", list);
        if let Some(k) = key {
            self.put_text(KNOWLEDGE, id, "key", k);
        }
    }

    pub fn trace(&mut self, id: &str, t: &Trace) {
        self.put(KNOWLEDGE, id, "withdrawn", trace_value(t));
    }

    pub fn attestation(&mut self, id: &str, knowledge_id: &str, a: &Attest, at: u64) {
        let put = |s: &mut Self, f: &str, v: Value| s.put(ATTESTATION, id, f, v);
        put(self, "knowledge_id", Value::Str(knowledge_id.into()));
        put(self, "author", Value::Str(a.author.clone()));
        put(self, "verified", Value::Bool(a.verified));
        put(
            self,
            "at",
            Value::Int(i64::try_from(at).unwrap_or(i64::MAX)),
        );
        for (name, v) in [("tool", &a.tool), ("revision", &a.revision)] {
            if let Some(v) = v {
                put(self, name, Value::Str(v.clone()));
            }
        }
        if let Some(fp) = &a.fingerprints {
            let o = fp
                .iter()
                .map(|(p, f)| (p.clone(), Value::Str(f.clone().unwrap_or_default())))
                .collect();
            put(self, "fingerprints", Value::Object(o));
        }
    }

    /// Writes the edge active, with the attestation that asserts it.
    pub fn edge(&mut self, id: &str, name: &str, from: &str, to: &str, attestation: &str) {
        self.put_text(EDGE, id, "name", name);
        self.put_text(EDGE, id, "from", from);
        self.put_text(EDGE, id, "to", to);
        self.put(EDGE, id, "retired", Value::Bool(false));
        self.put_text(EDGE, id, "attestation", attestation);
    }

    pub fn retire_edge(&mut self, id: &str, by: &str) {
        self.put(EDGE, id, "retired", Value::Bool(true));
        self.put_text(EDGE, id, "retired_by", by);
    }

    pub fn project(&mut self, name: &str, environment: &str, repos: &[String]) {
        self.put_text(PROJECT, name, "environment", environment);
        let list = Value::List(repos.iter().map(|r| Value::Str(r.clone())).collect());
        self.put(PROJECT, name, "repos", list);
    }
}
