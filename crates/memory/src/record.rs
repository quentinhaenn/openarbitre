//! Stored formats of the memory (ST-41 archi decision 1; core stays untouched, A-5).
//!
//! Seven dispositions of the module `arbitre`, canonical JSON per field, text empty = absent:
//! `knowledge/<id>` (`scope`, `kinds`, `key`, `withdrawn` = `[action, by, at]`), `knowledge-edge/<id>`
//! (`name`, `from`, `to`, `retired`, `retired_by`, `attestation`), `attestation/<id>`
//! (`knowledge_id`, `author`, `verified`, `tool`, `revision`, `fingerprints`, `at`) and
//! `project/<name>` (`environment`, `repos`), and since ST-42 `tbox-version/<n>` (`at`, `by`, `change`),
//! `compatible/<id>` (`motif`, `a`, `b`) and `memory-question/<id>` (see `Question`, `Group`).
//! The title of a knowledge is the title of its item.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    Author, Change, LocalChange, RecordId, RecordState, Status, Value, decode, encode,
};
use sha2::{Digest, Sha256};

use crate::contradict::{Motif, Pair};
use crate::tbox::{Change as VocabChange, Entry, Sort, Version};

pub const MODULE: &str = "arbitre";
pub const KNOWLEDGE: &str = "knowledge";
pub const EDGE: &str = "knowledge-edge";
pub const ATTESTATION: &str = "attestation";
pub const PROJECT: &str = "project";
pub const TBOX_VERSION: &str = "tbox-version";
pub const COMPATIBLE: &str = "compatible";
pub const QUESTION: &str = "memory-question";
/// Alerts the pilot marked seen (RG-ST42-3.6): `alert-seen/<id>`, field `at`.
pub const ALERT_SEEN: &str = "alert-seen";
/// Id of the record of the grouped stack item among the questions.
pub const GROUP: &str = "group";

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

/// Name of the global scope; no project can take it.
pub const GLOBAL: &str = "global";

impl Scope {
    /// The global scope of an environment (ST-55).
    pub fn global(environment: &str) -> Self {
        Self {
            project: GLOBAL.into(),
            environment: environment.into(),
        }
    }
}

impl Project {
    /// The global scope as a project, citing any of `repos` (those of the environment).
    pub fn global(environment: &str, repos: Vec<String>) -> Self {
        Self {
            name: GLOBAL.into(),
            environment: environment.into(),
            repos,
        }
    }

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

/// What a batch changes in the memory, typed: the reconcile step replays it over the stored state
/// to see the state after the write (RG-ST42-2.2). The statement of a new knowledge is the title
/// of its item op.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ev {
    Knowledge {
        id: String,
        scope: Scope,
        kinds: Vec<String>,
        key: Option<String>,
    },
    Trace {
        id: String,
        trace: Trace,
    },
    Attestation(Attestation),
    Edge(MemEdge),
    Retire {
        id: String,
        by: String,
    },
    Version(Version),
    Compatible(Pair),
    Question(Question),
    /// An alert acknowledged: `at` is the time of the withdrawal seen.
    Seen {
        id: String,
        at: u64,
    },
}

/// Collects the changes of one batch for `author`, and what they mean (`Ev`).
pub struct Out {
    author: Author,
    pub changes: Vec<LocalChange>,
    pub events: Vec<Ev>,
}

impl Out {
    pub fn new(author: Author) -> Self {
        Self {
            author,
            changes: Vec::new(),
            events: Vec::new(),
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
        self.events.push(Ev::Knowledge {
            id: id.into(),
            scope: scope.clone(),
            kinds: kinds.to_vec(),
            key: key.map(Into::into),
        });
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
        self.events.push(Ev::Trace {
            id: id.into(),
            trace: t.clone(),
        });
        self.put(KNOWLEDGE, id, "withdrawn", trace_value(t));
    }

    pub fn attestation(&mut self, id: &str, knowledge_id: &str, a: &Attest, at: u64) {
        self.events.push(Ev::Attestation(Attestation {
            id: id.into(),
            knowledge_id: knowledge_id.into(),
            attest: a.clone(),
            at,
        }));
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
        self.events.push(Ev::Edge(MemEdge {
            id: id.into(),
            name: name.into(),
            from: from.into(),
            to: to.into(),
            retired: false,
            retired_by: None,
            attestation: attestation.into(),
        }));
        self.put_text(EDGE, id, "name", name);
        self.put_text(EDGE, id, "from", from);
        self.put_text(EDGE, id, "to", to);
        self.put(EDGE, id, "retired", Value::Bool(false));
        self.put_text(EDGE, id, "attestation", attestation);
    }

    pub fn retire_edge(&mut self, id: &str, by: &str) {
        self.events.push(Ev::Retire {
            id: id.into(),
            by: by.into(),
        });
        self.put(EDGE, id, "retired", Value::Bool(true));
        self.put_text(EDGE, id, "retired_by", by);
    }

    pub fn project(&mut self, name: &str, environment: &str, repos: &[String]) {
        self.put_text(PROJECT, name, "environment", environment);
        let list = Value::List(repos.iter().map(|r| Value::Str(r.clone())).collect());
        self.put(PROJECT, name, "repos", list);
    }
}

fn strs(xs: &[String]) -> Value {
    Value::List(xs.iter().map(|x| Value::Str(x.clone())).collect())
}

fn entry_value(e: &Entry) -> Value {
    let sort = if e.sort == Sort::Class {
        "class"
    } else {
        "relation"
    };
    Value::Object(BTreeMap::from([
        ("name".into(), Value::Str(e.name.clone())),
        ("sort".into(), Value::Str(sort.into())),
        ("domain".into(), strs(&e.domain)),
        ("codomain".into(), strs(&e.codomain)),
        ("single_valued".into(), Value::Bool(e.single_valued)),
        ("disjoint_with".into(), strs(&e.disjoint_with)),
    ]))
}

fn strings_of(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|v| {
                if let Value::Str(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn entry_from(v: &Value) -> Option<Entry> {
    let Value::Object(o) = v else { return None };
    let Some(Value::Str(name)) = o.get("name") else {
        return None;
    };
    let sort = match o.get("sort") {
        Some(Value::Str(s)) if s == "class" => Sort::Class,
        Some(Value::Str(s)) if s == "relation" => Sort::Relation,
        _ => return None,
    };
    Some(Entry {
        name: name.clone(),
        sort,
        domain: strings_of(o.get("domain")),
        codomain: strings_of(o.get("codomain")),
        single_valued: o.get("single_valued") == Some(&Value::Bool(true)),
        disjoint_with: strings_of(o.get("disjoint_with")),
    })
}

fn change_value(c: &VocabChange) -> Value {
    let (op, name, entry) = match c {
        VocabChange::Add(e) => ("add", e.name.clone(), Some(entry_value(e))),
        VocabChange::Modify(e) => ("modify", e.name.clone(), Some(entry_value(e))),
        VocabChange::Remove(n) => ("remove", n.clone(), None),
        VocabChange::Refuse(n) => ("refuse", n.clone(), None),
    };
    let mut o = BTreeMap::from([
        ("op".into(), Value::Str(op.into())),
        ("name".into(), Value::Str(name)),
    ]);
    o.extend(entry.map(|e| ("entry".into(), e)));
    Value::Object(o)
}

fn change_from(v: &Value) -> Option<VocabChange> {
    let Value::Object(o) = v else { return None };
    let (Some(Value::Str(op)), Some(Value::Str(name))) = (o.get("op"), o.get("name")) else {
        return None;
    };
    let entry = || o.get("entry").and_then(entry_from);
    match op.as_str() {
        "add" => entry().map(VocabChange::Add),
        "modify" => entry().map(VocabChange::Modify),
        "remove" => Some(VocabChange::Remove(name.clone())),
        "refuse" => Some(VocabChange::Refuse(name.clone())),
        _ => None,
    }
}

/// Record id of stored version `n`: zero-padded so the store sorts them.
pub fn version_id(n: u32) -> String {
    format!("{n:010}")
}

pub fn decode_version(id: &str, st: &RecordState) -> Result<Version, String> {
    let f = present(st)?;
    let n = id
        .parse()
        .map_err(|_| String::from("the id is not a number"))?;
    let change = f
        .val("change")
        .as_ref()
        .and_then(change_from)
        .ok_or("field change is missing or malformed")?;
    Ok(Version {
        n,
        at: f.int("at"),
        by: f.req("by")?,
        change,
    })
}

pub fn motif_text(m: &Motif) -> String {
    match m {
        Motif::Explicit => "explicit".into(),
        Motif::Disjoint => "disjoint".into(),
        Motif::SingleValued(r) => format!("single_valued:{r}"),
    }
}

fn motif_from(t: &str) -> Option<Motif> {
    match t {
        "explicit" => Some(Motif::Explicit),
        "disjoint" => Some(Motif::Disjoint),
        _ => t
            .strip_prefix("single_valued:")
            .map(|r| Motif::SingleValued(r.into())),
    }
}

fn hash_id(prefix: &str, parts: &[&str]) -> String {
    let list: Vec<String> = parts.iter().map(|p| (*p).into()).collect();
    let digest = Sha256::digest(encode(&strs(&list)).as_bytes());
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!("{prefix}{hex}")
}

/// Record id of the declaration that `pair` is compatible.
pub fn compatible_id(p: &Pair) -> String {
    hash_id("c", &[&motif_text(&p.motif), &p.a, &p.b])
}

pub fn decode_compatible(st: &RecordState) -> Result<Pair, String> {
    let f = present(st)?;
    let motif = motif_from(&f.req("motif")?).ok_or("field motif is malformed")?;
    Ok(Pair {
        motif,
        a: f.req("a")?,
        b: f.req("b")?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QKind {
    Promotion,
    Contradiction,
}

impl QKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Promotion => "promotion",
            Self::Contradiction => "contradiction",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QState {
    Open,
    Answered,
    /// A contradiction that disappeared without the pilot.
    Lifted,
    /// A promotion that fell below the threshold before the answer.
    Moot,
}

impl QState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Answered => "answered",
            Self::Lifted => "lifted",
            Self::Moot => "moot",
        }
    }

    fn parse(t: &str) -> Option<Self> {
        [Self::Open, Self::Answered, Self::Lifted, Self::Moot]
            .into_iter()
            .find(|s| s.as_str() == t)
    }
}

/// A question to the pilot, stored as a record only: no item, no statement, no example
/// (RG-ST42-2.6). A promotion keeps the definition it proposes, a contradiction its pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Record id `mq-<hash of kind and key>`: what `answer` takes.
    pub id: String,
    pub kind: QKind,
    /// The name (promotion), or motif and pair (contradiction).
    pub key: String,
    pub state: QState,
    /// Who opened it, then who closed it (`lifted by <by>`).
    pub by: String,
    pub generation: u32,
    pub proposal: Option<Entry>,
    pub pair: Option<Pair>,
    /// Counting authors when a promotion went moot (K-14).
    pub authors_at_moot: Vec<String>,
    /// The option the pilot chose.
    pub answer: Option<String>,
}

/// Key of a promotion: the name in normal form.
pub fn promotion_key(name: &str) -> String {
    crate::tbox::normal_form(name)
}

/// Key of a contradiction: its motif and ordered pair.
pub fn pair_key(p: &Pair) -> String {
    encode(&strs(&[motif_text(&p.motif), p.a.clone(), p.b.clone()]))
}

pub fn question_id(kind: QKind, key: &str) -> String {
    hash_id("mq-", &[kind.as_str(), key])
}

impl Question {
    fn new(kind: QKind, key: String, by: &str) -> Self {
        Self {
            id: question_id(kind, &key),
            kind,
            key,
            state: QState::Open,
            by: by.into(),
            generation: 1,
            proposal: None,
            pair: None,
            authors_at_moot: Vec::new(),
            answer: None,
        }
    }

    pub fn promotion(name: &str, proposal: Entry, by: &str) -> Self {
        Self {
            proposal: Some(proposal),
            ..Self::new(QKind::Promotion, promotion_key(name), by)
        }
    }

    pub fn contradiction(pair: Pair, by: &str) -> Self {
        Self {
            pair: Some(pair.clone()),
            ..Self::new(QKind::Contradiction, pair_key(&pair), by)
        }
    }

    pub fn is_open(&self) -> bool {
        self.state == QState::Open
    }
}

pub fn decode_question(id: &str, st: &RecordState) -> Result<Question, String> {
    let f = present(st)?;
    let kind = match f.req("kind")?.as_str() {
        "promotion" => QKind::Promotion,
        "contradiction" => QKind::Contradiction,
        _ => return Err("not a question".into()),
    };
    let pair = match (f.text("motif"), f.text("a"), f.text("b")) {
        (Some(m), Some(a), Some(b)) => motif_from(&m).map(|motif| Pair { motif, a, b }),
        _ => None,
    };
    Ok(Question {
        id: id.into(),
        kind,
        key: f.req("key")?,
        state: QState::parse(&f.req("state")?).ok_or("field state is malformed")?,
        by: f.text("by").unwrap_or_default(),
        generation: u32::try_from(f.int("generation")).unwrap_or(0),
        proposal: f.val("proposal").as_ref().and_then(entry_from),
        pair,
        authors_at_moot: f.strings("authors_at_moot"),
        answer: f.text("answer"),
    })
}

/// The record of the grouped stack item (RG-ST42-2.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub generation: u32,
    pub item: String,
}

/// `at` of an `alert-seen` record, `None` if malformed.
pub fn decode_seen(st: &RecordState) -> Option<u64> {
    present(st).ok().map(|f| f.int("at"))
}

pub fn decode_group(st: &RecordState) -> Option<Group> {
    let f = present(st).ok()?;
    (f.text("kind").as_deref() == Some("group")).then_some(())?;
    Some(Group {
        generation: u32::try_from(f.int("generation")).unwrap_or(0),
        item: f.text("item")?,
    })
}

/// Alerts counted in the title at the last reconcile, kept in the group record (the incremental
/// step starts from it); `None` before ST-62.
pub fn decode_group_alerts(st: &RecordState) -> Option<u64> {
    match present(st).ok()?.val("alerts") {
        Some(Value::Int(n)) => u64::try_from(n).ok(),
        _ => None,
    }
}

/// Id of the grouped item of a generation.
pub fn group_item_id(generation: u32) -> String {
    format!("mg-{generation}")
}

impl Out {
    fn int_of(n: u64) -> Value {
        Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
    }

    pub fn tbox_version(&mut self, v: &Version) {
        self.events.push(Ev::Version(v.clone()));
        let id = version_id(v.n);
        self.put(TBOX_VERSION, &id, "at", Self::int_of(v.at));
        self.put_text(TBOX_VERSION, &id, "by", &v.by);
        self.put(TBOX_VERSION, &id, "change", change_value(&v.change));
    }

    pub fn compatible(&mut self, p: &Pair) {
        self.events.push(Ev::Compatible(p.clone()));
        let id = compatible_id(p);
        self.put_text(COMPATIBLE, &id, "motif", &motif_text(&p.motif));
        self.put_text(COMPATIBLE, &id, "a", &p.a);
        self.put_text(COMPATIBLE, &id, "b", &p.b);
    }

    /// Writes every field of the question; also an event when `track` (the write's own question,
    /// so the reconcile step sees it closed).
    pub fn question(&mut self, q: &Question, track: bool) {
        if track {
            self.events.push(Ev::Question(q.clone()));
        }
        let id = &q.id;
        self.put_text(QUESTION, id, "kind", q.kind.as_str());
        self.put_text(QUESTION, id, "key", &q.key);
        self.put_text(QUESTION, id, "state", q.state.as_str());
        self.put_text(QUESTION, id, "by", &q.by);
        let g = Self::int_of(u64::from(q.generation));
        self.put(QUESTION, id, "generation", g);
        if let Some(e) = &q.proposal {
            self.put(QUESTION, id, "proposal", entry_value(e));
        }
        if let Some(p) = &q.pair {
            self.put_text(QUESTION, id, "motif", &motif_text(&p.motif));
            self.put_text(QUESTION, id, "a", &p.a);
            self.put_text(QUESTION, id, "b", &p.b);
        }
        self.put(QUESTION, id, "authors_at_moot", strs(&q.authors_at_moot));
        if let Some(a) = &q.answer {
            self.put_text(QUESTION, id, "answer", a);
        }
    }

    pub fn seen(&mut self, id: &str, at: u64) {
        self.events.push(Ev::Seen { id: id.into(), at });
        self.put(ALERT_SEEN, id, "at", Self::int_of(at));
    }

    pub fn group_alerts(&mut self, n: u64) {
        self.put(QUESTION, GROUP, "alerts", Self::int_of(n));
    }

    pub fn group(&mut self, g: &Group) {
        self.put_text(QUESTION, GROUP, "kind", "group");
        let n = Self::int_of(u64::from(g.generation));
        self.put(QUESTION, GROUP, "generation", n);
        self.put_text(QUESTION, GROUP, "item", &g.item);
    }
}
