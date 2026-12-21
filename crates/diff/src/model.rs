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
    pub evidence: Vec<Evidence>,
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
    /// Strict: an unknown key, a wrong type or a missing required key is `Err` (RG-26).
    pub fn from_value(_v: &Value) -> Result<Self, String> {
        unimplemented!("ST-206 T-7")
    }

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
                (
                    "evidence",
                    Value::List(o.evidence.iter().map(Evidence::to_value).collect()),
                ),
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

/// Report-level limit code of the review fields that do not exist until B.3 (P-5 condition).
pub const REVIEW_UNAVAILABLE_CODE: &str = "review_fields_unavailable";
/// Its text; the fields are those of `docs/contract/ST-206.md`, "Review fields unavailable until B.3".
pub const REVIEW_UNAVAILABLE_TEXT: &str = "unavailable until B.3: Decision.evidence_revision, Decision.review_revision, Decision.review.reviewed_revision, Decision.review.actor, Decision.review.at, Decision.review.reason, Decision.review.changed";

/// `{type, id, revision}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub ty: String,
    pub id: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Qualification {
    pub kind: String,
    pub scope: String,
    pub reference: Option<Ref>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub kind: String,
    pub reference: Ref,
    pub path: Option<String>,
    pub side: Option<Side>,
    pub range: Option<Range>,
    pub symbol: Option<String>,
    pub role: String,
    pub claim: String,
    pub support: Vec<Qualification>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub text: String,
    pub basis: String,
    /// B.2/B.3 field, opaque here.
    pub source: Option<Value>,
    pub support: Vec<Qualification>,
}

/// `"unknown"` or a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rationale {
    Unknown,
    Stmt(Stmt),
}

/// `state` is typed; every other key (B.3, unavailable until then) is opaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub state: String,
    pub rest: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Impact {
    pub callers: Vec<String>,
    pub tests: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub id: String,
    /// B.3, optional until then.
    pub evidence_revision: Option<String>,
    /// B.3, optional until then.
    pub review_revision: Option<String>,
    pub category: String,
    pub importance: String,
    pub before: Stmt,
    pub after: Stmt,
    pub rationale: Rationale,
    pub alternatives: Vec<Value>,
    pub risks: Vec<Stmt>,
    pub questions: Vec<String>,
    pub symbols: Vec<String>,
    pub users: Option<Value>,
    pub fragments: Vec<String>,
    pub observations: Vec<String>,
    pub evidence: Vec<Evidence>,
    /// B.2/B.3 type, opaque here.
    pub guarantees: Vec<Value>,
    pub impact: Impact,
    pub review: Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentCounts {
    pub total: u32,
    pub cited: u32,
    pub mechanical: u32,
    pub uncited: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockCounts {
    pub explained: u32,
    pub partial: u32,
    pub unexplained: u32,
    pub mechanical: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Residuals {
    pub fragments: FragmentCounts,
    pub blocks: BlockCounts,
}

/// `requested_ref` lives here and nowhere else (RG-57).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportBase {
    pub requested_ref: String,
    pub requested_oid: String,
    pub resolved: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzerPin {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportLimit {
    pub analyzer: Option<String>,
    pub code: String,
    pub text: String,
}

/// Decision ids per fragment id and per observation id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Attributions {
    pub fragments: BTreeMap<String, Vec<String>>,
    pub observations: BTreeMap<String, Vec<String>>,
}

/// One PR context over one comparison (report contract v1, amended by P-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub schema: u32,
    pub key: String,
    pub repo: String,
    pub pr: u32,
    pub base: ReportBase,
    pub head: String,
    pub segmentation: String,
    pub contract: u32,
    pub analyzers: Vec<AnalyzerPin>,
    pub comparison: String,
    pub context_revision: String,
    pub profile: String,
    pub status: String,
    pub reason: Option<String>,
    /// B.2 field, opaque here.
    pub interpretation: Option<Value>,
    /// Absent when `unavailable`.
    pub decisions: Option<Vec<Decision>>,
    pub attributions: Attributions,
    pub block_states: BTreeMap<String, String>,
    /// Absent when `unavailable`.
    pub residuals: Option<Residuals>,
    pub unaddressed: Vec<String>,
    /// B.3 type, opaque here; always `[]` from the engine.
    pub withdrawn: Vec<Value>,
    pub limits: Vec<ReportLimit>,
}

impl Evidence {
    pub fn from_value(_v: &Value) -> Result<Self, String> {
        unimplemented!("ST-206 T-7")
    }

    pub fn to_value(&self) -> Value {
        unimplemented!("ST-206 T-7")
    }
}

impl Report {
    /// Strict: an unknown key, a wrong type or a missing required key is `Err`; optional keys are absent, never null.
    pub fn from_value(_v: &Value) -> Result<Self, String> {
        unimplemented!("ST-206 T-7")
    }

    pub fn to_value(&self) -> Value {
        unimplemented!("ST-206 T-7")
    }
}
