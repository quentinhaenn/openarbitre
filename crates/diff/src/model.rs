//! Typed comparison facts (ST-206 B.1, RG-ST206-16/17/26). Optional keys are absent, never `null`.
//! Report types (T-7) join this file; B.2/B.3 fields stay opaque `Value`s.

use std::collections::BTreeMap;

use anvil_core::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Old,
    New,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    pub id: String,
    pub side: Side,
    pub line: u32,
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    Binary,
    NotUtf8,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Symbols {
    pub old: Option<String>,
    pub new: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub occurrence: String,
    pub content: String,
    pub path: String,
    pub old_path: Option<String>,
    pub old: Option<Range>,
    pub new: Option<Range>,
    /// `A` of `-A,0`: the anchor line when the block has no old side (RG-18).
    pub after: u32,
    pub symbols: Symbols,
    pub fragments: Vec<Fragment>,
    /// B.2 field, opaque here.
    pub mechanical: Option<Value>,
    pub unreadable: Option<Unreadable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub code: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzerRun {
    pub name: String,
    pub version: String,
    pub status: Status,
    pub limits: Vec<Limit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub id: String,
    pub analyzer: String,
    pub kind: String,
    pub fragments: Vec<String>,
    pub text: String,
    /// Typed in PR 3b (evidence verification); opaque here.
    pub evidence: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub requested_oid: String,
    pub resolved: String,
}

/// Facts for one `(base, head)` pair; no PR, profile, clock or path (RG-26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub key: String,
    pub base: Pin,
    pub head: String,
    pub segmentation: String,
    pub analyzers: Vec<AnalyzerRun>,
    pub blocks: Vec<Block>,
    pub observations: Vec<Observation>,
}

/// `(occurrence, side, line)` of `<occurrence>:<side>:<line>`, parsed from the right (RG-53).
pub fn parse_fragment_id(id: &str) -> Option<(&str, Side, u32)> {
    let (rest, line) = id.rsplit_once(':')?;
    let (occ, side) = rest.rsplit_once(':')?;
    let side = match side {
        "old" => Side::Old,
        "new" => Side::New,
        _ => return None,
    };
    Some((occ, side, line.parse().ok()?))
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn obj<const N: usize>(kv: [(&str, Value); N]) -> Value {
    Value::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn range(r: &Range) -> Value {
    obj([
        ("start", Value::Int(i64::from(r.start))),
        ("end", Value::Int(i64::from(r.end))),
    ])
}

impl Block {
    fn to_value(&self) -> Value {
        let mut m = BTreeMap::new();
        m.insert("occurrence".to_string(), s(&self.occurrence));
        m.insert("content".to_string(), s(&self.content));
        m.insert("path".to_string(), s(&self.path));
        if let Some(p) = &self.old_path {
            m.insert("old_path".into(), s(p));
        }
        if let Some(r) = &self.old {
            m.insert("old".into(), range(r));
        }
        if let Some(r) = &self.new {
            m.insert("new".into(), range(r));
        }
        let mut sym = BTreeMap::new();
        if let Some(x) = &self.symbols.old {
            sym.insert("old".to_string(), s(x));
        }
        if let Some(x) = &self.symbols.new {
            sym.insert("new".to_string(), s(x));
        }
        m.insert("symbols".into(), Value::Object(sym));
        let frags = self.fragments.iter().map(|f| {
            let mut fm = BTreeMap::new();
            fm.insert("id".to_string(), s(&f.id));
            fm.insert(
                "side".into(),
                s(if f.side == Side::Old { "old" } else { "new" }),
            );
            fm.insert("line".into(), Value::Int(i64::from(f.line)));
            if let Some(x) = &f.symbol {
                fm.insert("symbol".into(), s(x));
            }
            Value::Object(fm)
        });
        m.insert("fragments".into(), Value::List(frags.collect()));
        if let Some(v) = &self.mechanical {
            m.insert("mechanical".into(), v.clone());
        }
        if let Some(u) = self.unreadable {
            m.insert(
                "unreadable".into(),
                s(match u {
                    Unreadable::Binary => "binary",
                    Unreadable::NotUtf8 => "not_utf8",
                }),
            );
        }
        Value::Object(m)
    }
}

impl Comparison {
    pub fn to_value(&self) -> Value {
        let analyzers = self.analyzers.iter().map(|a| {
            let limits = a
                .limits
                .iter()
                .map(|l| obj([("code", s(&l.code)), ("text", s(&l.text))]));
            obj([
                ("name", s(&a.name)),
                ("version", s(&a.version)),
                (
                    "status",
                    s(match a.status {
                        Status::Ok => "ok",
                        Status::Failed => "failed",
                        Status::Skipped => "skipped",
                    }),
                ),
                ("limits", Value::List(limits.collect())),
            ])
        });
        let observations = self.observations.iter().map(|o| {
            obj([
                ("id", s(&o.id)),
                ("analyzer", s(&o.analyzer)),
                ("kind", s(&o.kind)),
                (
                    "fragments",
                    Value::List(o.fragments.iter().map(|f| s(f)).collect()),
                ),
                ("text", s(&o.text)),
                ("evidence", Value::List(o.evidence.clone())),
            ])
        });
        obj([
            ("key", s(&self.key)),
            (
                "base",
                obj([
                    ("requested_oid", s(&self.base.requested_oid)),
                    ("resolved", s(&self.base.resolved)),
                ]),
            ),
            ("head", s(&self.head)),
            ("segmentation", s(&self.segmentation)),
            ("analyzers", Value::List(analyzers.collect())),
            (
                "blocks",
                Value::List(self.blocks.iter().map(Block::to_value).collect()),
            ),
            ("observations", Value::List(observations.collect())),
        ])
    }
}
