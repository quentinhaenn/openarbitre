//! Port of the knowledge-graph adjacency index (`.ctdd/cadre/kg-model/kg-traversal.md` 2, 7):
//! the store keeps it in each write's transaction and checks the declared constraints there.
//! The store reads only this declaration; the model's TBox lives in `arbitre-memory`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use crate::merge::{Log, Status};
use crate::store::StoreError;
use crate::value::{Value, decode, encode};
use crate::write::RecordId;

/// Categories (module `arbitre`) and field names the index reads; values are canonical JSON.
pub mod kg {
    pub const NODE: &str = "kg-node";
    pub const TRIPLE: &str = "kg-triple";
    pub const TRACE: &str = "kg-trace";
    /// Node: class name (string), scope (`[environment]` or `[environment, project]`).
    pub const CLASS: &str = "class";
    pub const SCOPE: &str = "scope";
    /// Triple: subject, relation, object (strings), scope of each stored end.
    pub const S: &str = "s";
    pub const P: &str = "p";
    pub const O: &str = "o";
    pub const SCOPE_S: &str = "scope_s";
    pub const SCOPE_O: &str = "scope_o";
    /// Trace: the node (string), withdrawn (bool); the latest trace of a node decides.
    pub const NODE_OF: &str = "node";
    pub const WITHDRAWN: &str = "withdrawn";
    /// Versioning relation: its rows are keyed by the real ends, every other relation's under heads.
    pub const SUPERSEDES: &str = "supersedes";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    /// The bucket's node is the subject.
    Out,
    /// The bucket's node is the object.
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConstraintKind {
    Acyclic,
    Functional,
    InverseFunctional,
    /// At most one present triple of the relation into one object.
    OneActiveIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constraint {
    pub rel: &'static str,
    pub kind: ConstraintKind,
}

/// Constraints the store checks in the write's transaction (`kg-model.md` INV-KG-8, 13; 3.3).
pub const CONSTRAINTS: [Constraint; 6] = [
    Constraint {
        rel: "derives_from",
        kind: ConstraintKind::Acyclic,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::Acyclic,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::Functional,
    },
    Constraint {
        rel: "supersedes",
        kind: ConstraintKind::InverseFunctional,
    },
    Constraint {
        rel: "answers",
        kind: ConstraintKind::OneActiveIn,
    },
    Constraint {
        rel: "defines",
        kind: ConstraintKind::OneActiveIn,
    },
];

/// The rows of one node, scope of the other end, relation, direction and class of the other end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bucket<'a> {
    /// The node we stand on: a stored id (the head of its chain) or a referenced id.
    pub node: &'a str,
    /// `scope_key` of the other end (a referenced end has the environment of the triple's stored end).
    pub scope: &'a str,
    pub rel: &'a str,
    pub dir: Dir,
    /// Class name of the other end (`ref_class` for a referenced end).
    pub class: &'a str,
}

/// One row of a bucket, in bucket order: newest triple first by the full HLC stamp `(l, c, device)`
/// of the triple record's first write, descending. Stamps are unique, so the order is total and the
/// same on every device; no text comparison is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub other: String,
    /// Full HLC stamp of the triple record's first write: resuming after a row needs the device.
    pub at: crate::hlc::Stamp,
    /// Record id (`kg-triple`) of the triple this row comes from.
    pub record: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeInfo {
    pub class: String,
    pub scope: String,
    /// Active head of its `supersedes` chain (itself when none supersedes it).
    pub head: String,
    /// Latest trace is a withdrawal.
    pub withdrawn: bool,
}

/// A declared constraint broken by present triples (record ids of `kg-triple`, sorted).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub rel: String,
    pub kind: ConstraintKind,
    pub triples: Vec<String>,
}

/// `["environment"]` or `["environment","project"]`: the stored text of a scope.
pub fn scope_key(environment: &str, project: Option<&str>) -> String {
    let mut l = vec![Value::Str(environment.into())];
    l.extend(project.map(|p| Value::Str(p.into())));
    encode(&Value::List(l))
}

/// Class name of a referenced id by its prefix (`sym:` symbol, `file:` file, `repo:` repository,
/// `slot:` slot, `spec:` spec_item, `project:` project); `None` for a stored id.
pub fn ref_class(id: &str) -> Option<&'static str> {
    [
        ("sym:", "symbol"),
        ("file:", "file"),
        ("repo:", "repository"),
        ("slot:", "slot"),
        ("spec:", "spec_item"),
        ("project:", "project"),
    ]
    .iter()
    .find(|(p, _)| id.starts_with(p))
    .map(|(_, c)| *c)
}

/// The adjacency index, kept by the store in each write's transaction. A local write that breaks
/// a `CONSTRAINTS` entry fails with `ApplyError::Violated`; a merged one is kept and listed by
/// `violations`. Rows of a withdrawn node are absent while it is withdrawn.
#[allow(async_fn_in_trait)]
pub trait EdgeIndex {
    /// The row of `bucket` after `after` (the first one when `None`), in bucket order.
    async fn next(
        &self,
        bucket: &Bucket<'_>,
        after: Option<&Row>,
    ) -> Result<Option<Row>, StoreError>;

    /// Class, scope, head and withdrawal of a stored node; `None` if no such node.
    async fn node_info(&self, id: &str) -> Result<Option<NodeInfo>, StoreError>;

    /// Violations among present triples (merged writes), sorted.
    async fn violations(&self) -> Result<Vec<Violation>, StoreError>;

    /// Referenced ids present in the index that start with `prefix`, sorted (a directory seed).
    async fn refs_with_prefix(&self, prefix: &str) -> Result<Vec<String>, StoreError>;
}

/// One row of the adjacency index with its bucket coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdjRow {
    pub node: String,
    pub scope: String,
    pub rel: String,
    pub dir: Dir,
    pub class: String,
    pub other: String,
    pub at: crate::hlc::Stamp,
    /// Record id (`kg-triple`) of the triple.
    pub record: String,
}

/// What the index holds, derived from the `kg-*` records of a log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Derived {
    pub nodes: BTreeMap<String, NodeInfo>,
    pub adj: Vec<AdjRow>,
    pub violations: Vec<Violation>,
}

struct Tr {
    id: String,
    s: String,
    p: String,
    o: String,
}

fn json_str(text: Option<String>) -> Option<String> {
    match decode(&text?)? {
        Value::Str(x) => Some(x),
        _ => None,
    }
}

/// Environment of a stored scope text (`""` when malformed).
pub fn env_of(scope: &str) -> String {
    match decode(scope) {
        Some(Value::List(l)) => match l.first() {
            Some(Value::Str(e)) => e.clone(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Index rows, node facts and violations of the `kg-*` records of `log` (shared by the stores).
pub fn derive(log: &Log) -> Derived {
    let proj = log.projection();
    let mut first: BTreeMap<RecordId, crate::hlc::Stamp> = BTreeMap::new();
    for w in log.writes() {
        let at = w.stamp;
        first
            .entry(w.record)
            .and_modify(|x| *x = (*x).min(at))
            .or_insert(at);
    }
    let mut raw: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut latest: BTreeMap<String, (crate::hlc::Stamp, bool)> = BTreeMap::new();
    let mut triples: Vec<(Tr, crate::hlc::Stamp)> = Vec::new();
    for (r, st) in &proj {
        if r.module != "arbitre" || st.status != Status::Present {
            continue;
        }
        match r.category.as_str() {
            kg::NODE => {
                if let (Some(c), Some(s)) = (json_str(st.text(kg::CLASS)), st.text(kg::SCOPE)) {
                    raw.insert(r.id.clone(), (c, s));
                }
            }
            kg::TRACE => {
                let w = matches!(
                    st.text(kg::WITHDRAWN).and_then(|t| decode(&t)),
                    Some(Value::Bool(true))
                );
                let stamp = st.fields.values().map(|w| w.stamp).max();
                if let (Some(n), Some(stamp)) = (json_str(st.text(kg::NODE_OF)), stamp)
                    && latest.get(&n).is_none_or(|(s, _)| stamp > *s)
                {
                    latest.insert(n, (stamp, w));
                }
            }
            kg::TRIPLE => {
                if let (Some(s), Some(p), Some(o)) = (
                    json_str(st.text(kg::S)),
                    json_str(st.text(kg::P)),
                    json_str(st.text(kg::O)),
                ) {
                    let at = first[r];
                    triples.push((
                        Tr {
                            id: r.id.clone(),
                            s,
                            p,
                            o,
                        },
                        at,
                    ));
                }
            }
            _ => {}
        }
    }
    let mut succ: BTreeMap<&str, &str> = BTreeMap::new();
    for (t, _) in triples.iter().filter(|(t, _)| t.p == kg::SUPERSEDES) {
        let e = succ.entry(&t.o).or_insert(&t.s);
        *e = (*e).min(&t.s);
    }
    let head = |x: &str| -> String {
        let (mut cur, mut seen) = (x, BTreeSet::from([x]));
        while let Some(n) = succ.get(cur)
            && seen.insert(n)
        {
            cur = n;
        }
        cur.into()
    };
    let nodes: BTreeMap<String, NodeInfo> = raw
        .into_iter()
        .map(|(id, (class, scope))| {
            let withdrawn = latest.get(&id).is_some_and(|(_, w)| *w);
            let info = NodeInfo {
                class,
                scope,
                head: head(&id),
                withdrawn,
            };
            (id, info)
        })
        .collect();
    let end = |id: &str| -> Option<(String, Option<String>)> {
        match nodes.get(id) {
            Some(n) => Some((n.class.clone(), Some(n.scope.clone()))),
            None => ref_class(id).map(|c| (c.into(), None)),
        }
    };
    let withdrawn = |id: &str| nodes.get(id).is_some_and(|n| n.withdrawn);
    let key = |p: &str, id: &str| {
        if p == kg::SUPERSEDES {
            id.into()
        } else {
            head(id)
        }
    };
    let mut adj = Vec::new();
    let mut indexed: Vec<&(Tr, crate::hlc::Stamp)> = Vec::new();
    for pair in &triples {
        let (t, at) = pair;
        let (Some((cs, ss)), Some((co, so))) = (end(&t.s), end(&t.o)) else {
            continue;
        };
        let Some(stored) = ss.as_ref().or(so.as_ref()) else {
            continue;
        };
        if withdrawn(&t.s) || withdrawn(&t.o) {
            continue;
        }
        let refscope = scope_key(&env_of(stored), None);
        let (scope_s, scope_o) = (
            ss.clone().unwrap_or_else(|| refscope.clone()),
            so.clone().unwrap_or(refscope),
        );
        let (ks, ko) = (key(&t.p, &t.s), key(&t.p, &t.o));
        let row = |node: &str, scope: &String, dir, class: &String, other: &str| AdjRow {
            node: node.into(),
            scope: scope.clone(),
            rel: t.p.clone(),
            dir,
            class: class.clone(),
            other: other.into(),
            at: *at,
            record: String::new(), // todo(coder): t.id.clone()
        };
        adj.push(row(&ks, &scope_o, Dir::Out, &co, &t.o));
        adj.push(row(&ko, &scope_s, Dir::In, &cs, &t.s));
        indexed.push(pair);
    }
    let violations = violations_of(&indexed, &key);
    Derived {
        nodes,
        adj,
        violations,
    }
}

fn violations_of(
    triples: &[&(Tr, crate::hlc::Stamp)],
    key: &impl Fn(&str, &str) -> String,
) -> Vec<Violation> {
    let mut out = Vec::new();
    for c in CONSTRAINTS {
        let of: Vec<&Tr> = triples
            .iter()
            .map(|(t, _)| t)
            .filter(|t| t.p == c.rel)
            .collect();
        let mut ids: BTreeSet<String> = BTreeSet::new();
        match c.kind {
            ConstraintKind::Acyclic => {
                let mut next: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for t in &of {
                    next.entry(key(&t.p, &t.s))
                        .or_default()
                        .push(key(&t.p, &t.o));
                }
                for t in &of {
                    let (from, to) = (key(&t.p, &t.o), key(&t.p, &t.s));
                    let (mut seen, mut stack) = (BTreeSet::from([from.clone()]), vec![from]);
                    while let Some(x) = stack.pop() {
                        for y in next.get(&x).into_iter().flatten() {
                            if seen.insert(y.clone()) {
                                stack.push(y.clone());
                            }
                        }
                    }
                    if seen.contains(&to) {
                        ids.insert(t.id.clone());
                    }
                }
            }
            ConstraintKind::Functional
            | ConstraintKind::InverseFunctional
            | ConstraintKind::OneActiveIn => {
                let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
                for t in &of {
                    let g = match c.kind {
                        ConstraintKind::Functional => key(&t.p, &t.s),
                        _ => key(&t.p, &t.o),
                    };
                    groups.entry(g).or_default().push(&t.id);
                }
                ids.extend(
                    groups
                        .values()
                        .filter(|g| g.len() > 1)
                        .flatten()
                        .map(|i| String::from(*i)),
                );
            }
        }
        if !ids.is_empty() {
            out.push(Violation {
                rel: c.rel.into(),
                kind: c.kind,
                triples: ids.into_iter().collect(),
            });
        }
    }
    out.sort();
    out
}

/// Whether a write to `record` can change the index.
pub fn touches_edges(record: &RecordId) -> bool {
    record.module == "arbitre"
        && [kg::NODE, kg::TRIPLE, kg::TRACE].contains(&record.category.as_str())
}

/// The rows of `bucket` strictly after `after`, first in bucket order: stamp descending.
pub fn next_row(adj: &[AdjRow], bucket: &Bucket<'_>, after: Option<&Row>) -> Option<Row> {
    let order = |at: crate::hlc::Stamp, other: &str| (core::cmp::Reverse(at), String::from(other));
    let floor = after.map(|a| order(a.at, &a.other));
    adj.iter()
        .filter(|r| {
            r.node == bucket.node
                && r.scope == bucket.scope
                && r.rel == bucket.rel
                && r.dir == bucket.dir
                && r.class == bucket.class
        })
        .map(|r| order(r.at, &r.other))
        .filter(|k| floor.as_ref().is_none_or(|f| k > f))
        .min()
        .map(|(core::cmp::Reverse(at), other)| Row {
            other,
            at,
            record: String::new(), // todo(coder): the AdjRow's record
        })
}
