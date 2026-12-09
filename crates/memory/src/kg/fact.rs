//! Facts as store records (`kg-model.md` 2, 5): nodes, triples, traces; `by` names the writer.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{Author, LocalChange, Principal, RecordId, RecordState, Store};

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
        let _ = principal;
        todo!()
    }

    /// `pilot`, `cli`, `agent:<session>`, `system`.
    pub fn text(&self) -> String {
        todo!()
    }

    pub fn parse(text: &str) -> Option<By> {
        let _ = text;
        todo!()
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
    let _ = (category, id);
    todo!()
}

/// Record id of a triple: canonical JSON of `[s, p, o]`.
pub fn triple_id(s: &str, p: Rel, o: &str) -> String {
    let _ = (s, p, o);
    todo!()
}

/// The store changes writing `fact`, authored by `author`.
pub fn changes(fact: &Fact, author: Author) -> Vec<LocalChange> {
    let _ = (fact, author);
    todo!()
}

pub fn decode_node(id: &str, state: &RecordState) -> Option<NodeFact> {
    let _ = (id, state);
    todo!()
}

pub fn decode_triple(state: &RecordState) -> Option<TripleFact> {
    let _ = state;
    todo!()
}

pub fn decode_trace(id: &str, state: &RecordState) -> Option<TraceFact> {
    let _ = (id, state);
    todo!()
}

/// Writes `facts` in one `apply_local` (all or none).
pub async fn write<S: Store>(
    store: &S,
    pt: u64,
    facts: &[Fact],
    author: Author,
) -> Result<(), arbitre_core::ApplyError> {
    let _ = (store, pt, facts, author);
    todo!()
}
