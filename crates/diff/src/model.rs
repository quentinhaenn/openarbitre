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

#[derive(Debug, Clone, Eq)]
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

fn uint(x: u32) -> Value {
    Value::Int(i64::from(x))
}

fn map<const N: usize>(kv: [(&str, Value); N]) -> BTreeMap<String, Value> {
    kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn obj<const N: usize>(kv: [(&str, Value); N]) -> Value {
    Value::Object(map(kv))
}

fn put(m: &mut BTreeMap<String, Value>, k: &str, v: Option<Value>) {
    if let Some(v) = v {
        m.insert(k.into(), v);
    }
}

fn strs_v(xs: &[String]) -> Value {
    Value::List(xs.iter().map(|x| s(x)).collect())
}

fn range(r: &Range) -> Value {
    obj([("start", uint(r.start)), ("end", uint(r.end))])
}

fn side_v(x: Side) -> Value {
    s(if x == Side::Old { "old" } else { "new" })
}

fn side_of(x: &str) -> Result<Side, String> {
    match x {
        "old" => Ok(Side::Old),
        "new" => Ok(Side::New),
        _ => Err(format!("side: unknown value {x}")),
    }
}

fn status_of(x: &str) -> Result<Status, String> {
    match x {
        "ok" => Ok(Status::Ok),
        "failed" => Ok(Status::Failed),
        "skipped" => Ok(Status::Skipped),
        _ => Err(format!("status: unknown value {x}")),
    }
}

fn unreadable_of(x: &str) -> Result<Unreadable, String> {
    match x {
        "binary" => Ok(Unreadable::Binary),
        "not_utf8" => Ok(Unreadable::NotUtf8),
        _ => Err(format!("unreadable: unknown value {x}")),
    }
}

fn text_of(v: Value, k: &str) -> Result<String, String> {
    match v {
        Value::Str(x) => Ok(x),
        _ => Err(format!("{k}: expected a string")),
    }
}

fn num_of(v: Value, k: &str) -> Result<u32, String> {
    match v {
        Value::Int(i) => u32::try_from(i).map_err(|_| format!("{k}: out of range")),
        _ => Err(format!("{k}: expected an integer")),
    }
}

fn list_of(v: Value, k: &str) -> Result<Vec<Value>, String> {
    match v {
        Value::List(l) => Ok(l),
        _ => Err(format!("{k}: expected a list")),
    }
}

fn strs_of(v: Value, k: &str) -> Result<Vec<String>, String> {
    list_of(v, k)?.into_iter().map(|x| text_of(x, k)).collect()
}

/// Strict reader of one JSON object: each key is taken once, `finish` rejects the leftovers.
pub(crate) struct Fields(BTreeMap<String, Value>);

impl Fields {
    pub(crate) fn new(v: &Value, what: &str) -> Result<Self, String> {
        match v {
            Value::Object(m) => Ok(Self(m.clone())),
            _ => Err(format!("{what}: expected an object")),
        }
    }

    pub(crate) fn take(&mut self, k: &str) -> Result<Value, String> {
        self.0.remove(k).ok_or_else(|| format!("missing key {k}"))
    }

    pub(crate) fn opt(&mut self, k: &str) -> Option<Value> {
        self.0.remove(k)
    }

    pub(crate) fn text(&mut self, k: &str) -> Result<String, String> {
        text_of(self.take(k)?, k)
    }

    pub(crate) fn opt_text(&mut self, k: &str) -> Result<Option<String>, String> {
        self.opt(k).map(|v| text_of(v, k)).transpose()
    }

    fn num(&mut self, k: &str) -> Result<u32, String> {
        num_of(self.take(k)?, k)
    }

    fn strs(&mut self, k: &str) -> Result<Vec<String>, String> {
        strs_of(self.take(k)?, k)
    }

    fn each<T>(&mut self, k: &str, f: fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
        list_of(self.take(k)?, k)?.iter().map(f).collect()
    }

    fn opt_each<T>(
        &mut self,
        k: &str,
        f: fn(&Value) -> Result<T, String>,
    ) -> Result<Option<Vec<T>>, String> {
        match self.opt(k) {
            Some(v) => Ok(Some(
                list_of(v, k)?.iter().map(f).collect::<Result<_, _>>()?,
            )),
            None => Ok(None),
        }
    }

    pub(crate) fn finish(self) -> Result<(), String> {
        match self.0.keys().next() {
            Some(k) => Err(format!("unknown key {k}")),
            None => Ok(()),
        }
    }
}

impl Range {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "range")?;
        let r = Range {
            start: m.num("start")?,
            end: m.num("end")?,
        };
        m.finish()?;
        Ok(r)
    }
}

impl Fragment {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "fragment")?;
        let f = Fragment {
            id: m.text("id")?,
            side: side_of(&m.text("side")?)?,
            line: m.num("line")?,
            symbol: m.opt_text("symbol")?,
        };
        m.finish()?;
        Ok(f)
    }
}

impl Symbols {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "symbols")?;
        let x = Symbols {
            old: m.opt_text("old")?,
            new: m.opt_text("new")?,
        };
        m.finish()?;
        Ok(x)
    }
}

/// Equality over the serialized fields: `after` is not in the contract JSON (RG-18), so it is left out.
impl PartialEq for Block {
    fn eq(&self, o: &Self) -> bool {
        (&self.occurrence, &self.content, &self.path, &self.old_path)
            == (&o.occurrence, &o.content, &o.path, &o.old_path)
            && (&self.old, &self.new, &self.symbols, &self.fragments)
                == (&o.old, &o.new, &o.symbols, &o.fragments)
            && (&self.mechanical, &self.unreadable) == (&o.mechanical, &o.unreadable)
    }
}

impl Block {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "block")?;
        let b = Block {
            occurrence: m.text("occurrence")?,
            content: m.text("content")?,
            path: m.text("path")?,
            old_path: m.opt_text("old_path")?,
            old: m.opt("old").map(|x| Range::from_value(&x)).transpose()?,
            new: m.opt("new").map(|x| Range::from_value(&x)).transpose()?,
            // Not serialized by `to_value`, so always 0 when read back.
            after: 0,
            symbols: Symbols::from_value(&m.take("symbols")?)?,
            fragments: m.each("fragments", Fragment::from_value)?,
            mechanical: m.opt("mechanical"),
            unreadable: m
                .opt_text("unreadable")?
                .map(|x| unreadable_of(&x))
                .transpose()?,
        };
        m.finish()?;
        Ok(b)
    }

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

impl Limit {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "limit")?;
        let x = Limit {
            code: m.text("code")?,
            text: m.text("text")?,
        };
        m.finish()?;
        Ok(x)
    }
}

impl AnalyzerRun {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "analyzer")?;
        let x = AnalyzerRun {
            name: m.text("name")?,
            version: m.text("version")?,
            status: status_of(&m.text("status")?)?,
            limits: m.each("limits", Limit::from_value)?,
        };
        m.finish()?;
        Ok(x)
    }
}

impl Observation {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "observation")?;
        let x = Observation {
            id: m.text("id")?,
            analyzer: m.text("analyzer")?,
            kind: m.text("kind")?,
            fragments: m.strs("fragments")?,
            text: m.text("text")?,
            evidence: m.each("evidence", Evidence::from_value)?,
        };
        m.finish()?;
        Ok(x)
    }
}

impl Pin {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "base")?;
        let x = Pin {
            requested_oid: m.text("requested_oid")?,
            resolved: m.text("resolved")?,
        };
        m.finish()?;
        Ok(x)
    }
}

impl Comparison {
    /// Strict: an unknown key, a wrong type or a missing required key is `Err` (RG-26).
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "comparison")?;
        let c = Comparison {
            key: m.text("key")?,
            base: Pin::from_value(&m.take("base")?)?,
            head: m.text("head")?,
            segmentation: m.text("segmentation")?,
            analyzers: m.each("analyzers", AnalyzerRun::from_value)?,
            blocks: m.each("blocks", Block::from_value)?,
            observations: m.each("observations", Observation::from_value)?,
        };
        m.finish()?;
        Ok(c)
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
    /// Declared sources (`declared::Declared::to_value`), absent when there is none (ST-207 A8).
    pub declared: Option<Value>,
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

fn quals(xs: &[Qualification]) -> Value {
    Value::List(xs.iter().map(Qualification::to_value).collect())
}

impl Ref {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "ref")?;
        let r = Ref {
            ty: m.text("type")?,
            id: m.text("id")?,
            revision: m.text("revision")?,
        };
        m.finish()?;
        Ok(r)
    }

    fn to_value(&self) -> Value {
        obj([
            ("type", s(&self.ty)),
            ("id", s(&self.id)),
            ("revision", s(&self.revision)),
        ])
    }
}

impl Qualification {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "qualification")?;
        let q = Qualification {
            kind: m.text("kind")?,
            scope: m.text("scope")?,
            reference: m.opt("ref").map(|x| Ref::from_value(&x)).transpose()?,
        };
        m.finish()?;
        Ok(q)
    }

    fn to_value(&self) -> Value {
        let mut m = map([("kind", s(&self.kind)), ("scope", s(&self.scope))]);
        put(&mut m, "ref", self.reference.as_ref().map(Ref::to_value));
        Value::Object(m)
    }
}

impl Evidence {
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "evidence")?;
        let e = Evidence {
            kind: m.text("kind")?,
            reference: Ref::from_value(&m.take("ref")?)?,
            path: m.opt_text("path")?,
            side: m.opt_text("side")?.map(|x| side_of(&x)).transpose()?,
            range: m.opt("range").map(|x| Range::from_value(&x)).transpose()?,
            symbol: m.opt_text("symbol")?,
            role: m.text("role")?,
            claim: m.text("claim")?,
            support: m.each("support", Qualification::from_value)?,
        };
        m.finish()?;
        Ok(e)
    }

    pub fn to_value(&self) -> Value {
        let mut m = map([
            ("kind", s(&self.kind)),
            ("ref", self.reference.to_value()),
            ("role", s(&self.role)),
            ("claim", s(&self.claim)),
            ("support", quals(&self.support)),
        ]);
        put(&mut m, "path", self.path.as_deref().map(s));
        put(&mut m, "side", self.side.map(side_v));
        put(&mut m, "range", self.range.as_ref().map(range));
        put(&mut m, "symbol", self.symbol.as_deref().map(s));
        Value::Object(m)
    }
}

impl Stmt {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "statement")?;
        let x = Stmt {
            text: m.text("text")?,
            basis: m.text("basis")?,
            source: m.opt("source"),
            support: m.each("support", Qualification::from_value)?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        let mut m = map([
            ("text", s(&self.text)),
            ("basis", s(&self.basis)),
            ("support", quals(&self.support)),
        ]);
        put(&mut m, "source", self.source.clone());
        Value::Object(m)
    }
}

impl Rationale {
    fn from_value(v: &Value) -> Result<Self, String> {
        match v {
            Value::Str(x) if x == "unknown" => Ok(Rationale::Unknown),
            Value::Object(_) => Ok(Rationale::Stmt(Stmt::from_value(v)?)),
            _ => Err("rationale: expected \"unknown\" or a statement".into()),
        }
    }

    fn to_value(&self) -> Value {
        match self {
            Rationale::Unknown => s("unknown"),
            Rationale::Stmt(x) => x.to_value(),
        }
    }
}

impl Review {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "review")?;
        // Every key but `state` is kept opaque (B.3).
        Ok(Review {
            state: m.text("state")?,
            rest: m.0,
        })
    }

    fn to_value(&self) -> Value {
        let mut m = self.rest.clone();
        m.insert("state".into(), s(&self.state));
        Value::Object(m)
    }
}

impl Impact {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "impact")?;
        let x = Impact {
            callers: m.strs("callers")?,
            tests: m.strs("tests")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        obj([
            ("callers", strs_v(&self.callers)),
            ("tests", strs_v(&self.tests)),
        ])
    }
}

impl Decision {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "decision")?;
        let d = Decision {
            id: m.text("id")?,
            evidence_revision: m.opt_text("evidence_revision")?,
            review_revision: m.opt_text("review_revision")?,
            category: m.text("category")?,
            importance: m.text("importance")?,
            before: Stmt::from_value(&m.take("before")?)?,
            after: Stmt::from_value(&m.take("after")?)?,
            rationale: Rationale::from_value(&m.take("rationale")?)?,
            alternatives: m.each("alternatives", |x| Ok(x.clone()))?,
            risks: m.each("risks", Stmt::from_value)?,
            questions: m.strs("questions")?,
            symbols: m.strs("symbols")?,
            users: m.opt("users"),
            fragments: m.strs("fragments")?,
            observations: m.strs("observations")?,
            evidence: m.each("evidence", Evidence::from_value)?,
            guarantees: m.each("guarantees", |x| Ok(x.clone()))?,
            impact: Impact::from_value(&m.take("impact")?)?,
            review: Review::from_value(&m.take("review")?)?,
        };
        m.finish()?;
        Ok(d)
    }

    fn to_value(&self) -> Value {
        let mut m = map([
            ("id", s(&self.id)),
            ("category", s(&self.category)),
            ("importance", s(&self.importance)),
            ("before", self.before.to_value()),
            ("after", self.after.to_value()),
            ("rationale", self.rationale.to_value()),
            ("alternatives", Value::List(self.alternatives.clone())),
            (
                "risks",
                Value::List(self.risks.iter().map(Stmt::to_value).collect()),
            ),
            ("questions", strs_v(&self.questions)),
            ("symbols", strs_v(&self.symbols)),
            ("fragments", strs_v(&self.fragments)),
            ("observations", strs_v(&self.observations)),
            (
                "evidence",
                Value::List(self.evidence.iter().map(Evidence::to_value).collect()),
            ),
            ("guarantees", Value::List(self.guarantees.clone())),
            ("impact", self.impact.to_value()),
            ("review", self.review.to_value()),
        ]);
        put(
            &mut m,
            "evidence_revision",
            self.evidence_revision.as_deref().map(s),
        );
        put(
            &mut m,
            "review_revision",
            self.review_revision.as_deref().map(s),
        );
        put(&mut m, "users", self.users.clone());
        Value::Object(m)
    }
}

impl FragmentCounts {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "fragments")?;
        let x = FragmentCounts {
            total: m.num("total")?,
            cited: m.num("cited")?,
            mechanical: m.num("mechanical")?,
            uncited: m.num("uncited")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(self) -> Value {
        obj([
            ("total", uint(self.total)),
            ("cited", uint(self.cited)),
            ("mechanical", uint(self.mechanical)),
            ("uncited", uint(self.uncited)),
        ])
    }
}

impl BlockCounts {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "blocks")?;
        let x = BlockCounts {
            explained: m.num("explained")?,
            partial: m.num("partial")?,
            unexplained: m.num("unexplained")?,
            mechanical: m.num("mechanical")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(self) -> Value {
        obj([
            ("explained", uint(self.explained)),
            ("partial", uint(self.partial)),
            ("unexplained", uint(self.unexplained)),
            ("mechanical", uint(self.mechanical)),
        ])
    }
}

impl Residuals {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "residuals")?;
        let x = Residuals {
            fragments: FragmentCounts::from_value(&m.take("fragments")?)?,
            blocks: BlockCounts::from_value(&m.take("blocks")?)?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(self) -> Value {
        obj([
            ("fragments", self.fragments.to_value()),
            ("blocks", self.blocks.to_value()),
        ])
    }
}

impl ReportBase {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "base")?;
        let x = ReportBase {
            requested_ref: m.text("requested_ref")?,
            requested_oid: m.text("requested_oid")?,
            resolved: m.text("resolved")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        obj([
            ("requested_ref", s(&self.requested_ref)),
            ("requested_oid", s(&self.requested_oid)),
            ("resolved", s(&self.resolved)),
        ])
    }
}

impl AnalyzerPin {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "analyzer")?;
        let x = AnalyzerPin {
            name: m.text("name")?,
            version: m.text("version")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        obj([("name", s(&self.name)), ("version", s(&self.version))])
    }
}

impl ReportLimit {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "limit")?;
        let x = ReportLimit {
            analyzer: m.opt_text("analyzer")?,
            code: m.text("code")?,
            text: m.text("text")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        let mut m = map([("code", s(&self.code)), ("text", s(&self.text))]);
        put(&mut m, "analyzer", self.analyzer.as_deref().map(s));
        Value::Object(m)
    }
}

fn lists_of(v: Value, k: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    match v {
        Value::Object(m) => m
            .into_iter()
            .map(|(id, x)| -> Result<_, String> { Ok((id, strs_of(x, k)?)) })
            .collect(),
        _ => Err(format!("{k}: expected an object")),
    }
}

pub(crate) fn texts_of(v: Value, k: &str) -> Result<BTreeMap<String, String>, String> {
    match v {
        Value::Object(m) => m
            .into_iter()
            .map(|(id, x)| -> Result<_, String> { Ok((id, text_of(x, k)?)) })
            .collect(),
        _ => Err(format!("{k}: expected an object")),
    }
}

impl Attributions {
    fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "attributions")?;
        let x = Attributions {
            fragments: lists_of(m.take("fragments")?, "fragments")?,
            observations: lists_of(m.take("observations")?, "observations")?,
        };
        m.finish()?;
        Ok(x)
    }

    fn to_value(&self) -> Value {
        let lists = |m: &BTreeMap<String, Vec<String>>| {
            Value::Object(m.iter().map(|(k, v)| (k.clone(), strs_v(v))).collect())
        };
        obj([
            ("fragments", lists(&self.fragments)),
            ("observations", lists(&self.observations)),
        ])
    }
}

impl Report {
    /// Strict: an unknown key, a wrong type or a missing required key is `Err`; optional keys are absent, never null.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "report")?;
        let r = Report {
            schema: m.num("schema")?,
            key: m.text("key")?,
            repo: m.text("repo")?,
            pr: m.num("pr")?,
            base: ReportBase::from_value(&m.take("base")?)?,
            head: m.text("head")?,
            segmentation: m.text("segmentation")?,
            contract: m.num("contract")?,
            analyzers: m.each("analyzers", AnalyzerPin::from_value)?,
            comparison: m.text("comparison")?,
            context_revision: m.text("context_revision")?,
            profile: m.text("profile")?,
            status: m.text("status")?,
            reason: m.opt_text("reason")?,
            interpretation: m.opt("interpretation"),
            declared: m.opt("declared"),
            decisions: m.opt_each("decisions", Decision::from_value)?,
            attributions: Attributions::from_value(&m.take("attributions")?)?,
            block_states: texts_of(m.take("block_states")?, "block_states")?,
            residuals: m
                .opt("residuals")
                .map(|x| Residuals::from_value(&x))
                .transpose()?,
            unaddressed: m.strs("unaddressed")?,
            withdrawn: m.each("withdrawn", |x| Ok(x.clone()))?,
            limits: m.each("limits", ReportLimit::from_value)?,
        };
        m.finish()?;
        Ok(r)
    }

    pub fn to_value(&self) -> Value {
        let mut m = map([
            ("schema", uint(self.schema)),
            ("key", s(&self.key)),
            ("repo", s(&self.repo)),
            ("pr", uint(self.pr)),
            ("base", self.base.to_value()),
            ("head", s(&self.head)),
            ("segmentation", s(&self.segmentation)),
            ("contract", uint(self.contract)),
            (
                "analyzers",
                Value::List(self.analyzers.iter().map(AnalyzerPin::to_value).collect()),
            ),
            ("comparison", s(&self.comparison)),
            ("context_revision", s(&self.context_revision)),
            ("profile", s(&self.profile)),
            ("status", s(&self.status)),
            ("attributions", self.attributions.to_value()),
            (
                "block_states",
                Value::Object(
                    self.block_states
                        .iter()
                        .map(|(k, v)| (k.clone(), s(v)))
                        .collect(),
                ),
            ),
            ("unaddressed", strs_v(&self.unaddressed)),
            ("withdrawn", Value::List(self.withdrawn.clone())),
            (
                "limits",
                Value::List(self.limits.iter().map(ReportLimit::to_value).collect()),
            ),
        ]);
        put(&mut m, "reason", self.reason.as_deref().map(s));
        put(&mut m, "interpretation", self.interpretation.clone());
        put(&mut m, "declared", self.declared.clone());
        put(
            &mut m,
            "decisions",
            self.decisions
                .as_ref()
                .map(|ds| Value::List(ds.iter().map(Decision::to_value).collect())),
        );
        put(&mut m, "residuals", self.residuals.map(Residuals::to_value));
        Value::Object(m)
    }
}
