//! ST-207 PR 1a: data policy, answer validator, run record (pure, no `Ai`). Specs: `.ctdd/stories/ST-207/02_specs.md`.
//! Skeleton: every body is `unimplemented!()` until the coder makes the red tests green.

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::{ActionError, AiError, Value};

pub const MODEL: &str = "sonnet";
pub const EFFORT: &str = "medium";
pub const BUDGET_USD: &str = "1.00";
pub const TIMEOUT_MS: u64 = 120_000;
pub const MAX_REQUEST_BYTES: usize = 200_000;
pub const MAX_ANSWER_BYTES: usize = 262_144;
pub const MAX_DECISIONS: usize = 40;
pub const RETENTION_MS: i64 = 2_592_000_000;

/// Compact answer schema passed on `--json-schema` (RG-ST207-12; `validate` is the gate, not this).
pub const SCHEMA_JSON: &str = r##"{"type":"object","additionalProperties":false,"required":["schema","decisions"],"properties":{"schema":{"const":1},"decisions":{"type":"array","maxItems":40,"items":{"$ref":"#/$defs/decision"}}},"$defs":{"stmt":{"type":"object","additionalProperties":false,"required":["text","basis"],"properties":{"text":{"type":"string","minLength":1,"maxLength":500},"basis":{"enum":["declared","inferred"]},"source":{"type":"string"},"measured":{"const":false}}},"decision":{"type":"object","additionalProperties":false,"required":["id","category","importance","before","after","rationale","alternatives","risks","questions","fragments","evidence"],"properties":{"id":{"type":"string","pattern":"^d-[a-z0-9]+(-[a-z0-9]+)*$","maxLength":40},"category":{"enum":["architecture","data","operational","test","behaviour","security","other"]},"importance":{"enum":["high","normal","low"]},"before":{"$ref":"#/$defs/stmt"},"after":{"$ref":"#/$defs/stmt"},"rationale":{"oneOf":[{"const":"unknown"},{"$ref":"#/$defs/stmt"}]},"alternatives":{"type":"array","maxItems":5,"items":{"type":"string","maxLength":300}},"risks":{"type":"array","maxItems":5,"items":{"$ref":"#/$defs/stmt"}},"questions":{"type":"array","maxItems":5,"items":{"type":"string","maxLength":300}},"fragments":{"type":"array","minItems":1,"items":{"type":"string"}},"evidence":{"type":"array","maxItems":8,"items":{"type":"object","additionalProperties":false,"required":["item","role","claim"],"properties":{"item":{"type":"string"},"role":{"enum":["supports","contradicts","context"]},"claim":{"type":"string","maxLength":300},"range":{"type":"object","additionalProperties":false,"required":["start","end"],"properties":{"start":{"type":"integer","minimum":1},"end":{"type":"integer","minimum":1}}}}}}}}}}"##;

// ---- T-2: request builder and data policy (RG-ST207-8, 17, 18, 20-24) ----

/// Closed list of what may be sent (RG-ST207-20). Declaration order = sort order of items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Fragment,
    ContextExcerpt,
    DeclaredRationale,
    MemoryNote,
    CycleDoc,
}

impl Kind {
    /// Wire name: `fragment`, `context_excerpt`, `declared_rationale`, `memory_note`, `cycle_doc`.
    pub fn as_str(self) -> &'static str {
        unimplemented!()
    }
}

/// Default: both false.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Policy {
    pub allow_memory_notes: bool,
    pub allow_cycle_docs: bool,
}

/// One thing the caller would like to send. `id` is the B.1 fragment id for a fragment (opaque here);
/// for other kinds it is a caller key used only to name the item in `withheld` (the sent id is assigned).
#[derive(Debug, Clone)]
pub struct Candidate {
    pub kind: Kind,
    pub repo: String,
    pub path: Option<String>,
    pub id: String,
    pub text: String,
    pub side: Option<String>,
    pub line: Option<i64>,
    pub range: Option<(i64, i64)>,
    pub source: Option<String>,
    pub reference: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct PrMeta {
    pub number: Option<i64>,
    pub title: Option<String>,
}

/// `reason` in `path_invalid`, `excluded_path`, `other_repository`, `kind_not_allowed`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withheld {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Built {
    pub request: Value,
    /// `encode(request)`: the exact bytes written to stdin.
    pub bytes: String,
    pub sha256: String,
    /// Recount over the built `request`, only kinds with count > 0.
    pub kinds: BTreeMap<String, i64>,
    pub withheld: Vec<Withheld>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    /// `bytes.len() > MAX_REQUEST_BYTES`, checked before anything else is returned.
    TooLarge,
}

pub fn build_request(
    _repo: &str,
    _pr: &PrMeta,
    _cands: &[Candidate],
    _policy: &Policy,
) -> Result<Built, RequestError> {
    unimplemented!()
}

// ---- T-3: answer schema, validator V2-V12, floor (RG-ST207-9, 10, 12, 13) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Importance {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Declared,
    Inferred,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub text: String,
    pub basis: Basis,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub item: String,
    pub role: String,
    pub claim: String,
    pub range: Option<(i64, i64)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub id: String,
    pub category: String,
    pub importance: Importance,
    pub before: Statement,
    pub after: Statement,
    /// `None` = the string `"unknown"`.
    pub rationale: Option<Statement>,
    pub alternatives: Vec<String>,
    pub risks: Vec<Statement>,
    pub questions: Vec<String>,
    pub fragments: Vec<String>,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub decisions: Vec<Decision>,
}

/// First failing check, whole answer rejected. `check` is `V1`..`V12`; `path` locates the offending element,
/// e.g. `decisions[1].fragments[0]`, `verdict` (an unknown key), `` (the root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    pub check: &'static str,
    pub path: String,
}

pub fn validate(_raw: &Value, _request: &Value) -> Result<Answer, Invalid> {
    unimplemented!()
}

/// A decision citing a fragment of `full_fragments` gets `max(model, High)`; never lowers.
pub fn apply_floor(_decisions: Vec<Decision>, _full_fragments: &BTreeSet<String>) -> Vec<Decision> {
    unimplemented!()
}

// ---- T-4: run record and outcome mapping (RG-ST207-25, 26, 33, 34) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cost {
    Micro(i64),
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub n: i64,
    pub outcome: String,
    pub duration_ms: i64,
    pub cost: Cost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Ok(Answer),
    /// `id` is an error id of RG-ST207-34; `offline` is true for `ai_unreachable` only;
    /// `detail` is `<check> <path>` (just `<check>` when the path is empty) or the adapter's `failure`.
    Failed {
        id: String,
        detail: Option<String>,
        offline: bool,
    },
}

/// RG-ST207-33/34/46: `res` is what `Ai::complete` returned. `{answer, meta}` with `answer` absent (Value has
/// no null) means "no raw answer"; `meta.failure` then names why.
pub fn outcome(_res: &Result<Value, AiError>, _request: &Value) -> Outcome {
    unimplemented!()
}

/// `request_too_large` is a refusal; every other id is a tool error.
pub fn failure_error(_id: &str, _detail: Option<&str>) -> ActionError {
    unimplemented!()
}

pub struct RunInput<'a> {
    pub repo: &'a str,
    pub pr: i64,
    pub head: &'a str,
    pub trigger: &'a str,
    pub started_ms: i64,
    pub model_id: Option<&'a str>,
    pub claude_version: Option<&'a str>,
    pub argv_sha256: &'a str,
    pub attempts: &'a [Attempt],
    pub outcome: &'a Outcome,
}

/// RG-ST207-25 as a `Value` (integers only; `failure` and `detail` keys absent on success).
pub fn run_record(_input: &RunInput, _built: &Built) -> Value {
    unimplemented!()
}
