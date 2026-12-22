//! ST-207 PR 1a: data policy, answer validator, run record (pure, no `Ai`). Specs: `.ctdd/stories/ST-207/02_specs.md`.

use std::collections::{BTreeMap, BTreeSet};

use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{ActionError, AiError, Value, encode};

pub const MODEL: &str = "sonnet";
pub const EFFORT: &str = "medium";
/// Per-run soft budget in micro-USD, recorded in the run record; the argv string is `BUDGET_USD` in `interpret_ai.rs`.
pub const BUDGET_MICROUSD: i64 = 1_000_000;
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
        match self {
            Kind::Fragment => "fragment",
            Kind::ContextExcerpt => "context_excerpt",
            Kind::DeclaredRationale => "declared_rationale",
            Kind::MemoryNote => "memory_note",
            Kind::CycleDoc => "cycle_doc",
        }
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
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
    /// Sent item id to `Candidate.id` (`pr_title` for the title).
    pub origin: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    /// `bytes.len() > MAX_REQUEST_BYTES`, checked before anything else is returned.
    TooLarge,
    /// Two items would carry the same id (fail closed).
    DuplicateId,
}

// ponytail: heuristic on names, content is never scanned (RG-ST207-22); scan content if the corpus shows leaks.
const DENY_COMPONENTS: [&str; 6] = [".git", ".claude", ".ssh", ".gnupg", ".aws", ".env"];
const KEY_NAMES: [&str; 4] = ["id_rsa", "id_ed25519", "id_ecdsa", "id_dsa"];
const DENY_NAMES: [&str; 9] = [
    "secrets.toml",
    "secrets.json",
    "secrets.yaml",
    "secrets.yml",
    "credentials",
    "credentials.json",
    ".netrc",
    ".npmrc",
    ".pypirc",
];
const DENY_SUFFIXES: [&str; 6] = [".pem", ".key", ".p12", ".pfx", ".keystore", ".jsonl"];

/// RG-ST207-18: repository-relative only.
fn path_invalid(p: &str) -> bool {
    p.is_empty()
        || p.starts_with(['/', '~'])
        || p.contains(['\\', '\0'])
        || p.as_bytes().get(1) == Some(&b':')
        || p.split('/').any(|c| c == "..")
}

/// RG-ST207-22.
fn excluded(p: &str) -> bool {
    let p = p.to_lowercase();
    let base = p.rsplit('/').next().unwrap_or("");
    p.split('/').any(|c| DENY_COMPONENTS.contains(&c))
        || base.starts_with(".env")
        || KEY_NAMES.contains(&base.strip_suffix(".pub").unwrap_or(base))
        || DENY_NAMES.contains(&base)
        || DENY_SUFFIXES.iter().any(|x| base.ends_with(x))
        || base.contains("transcript")
}

pub fn build_request(
    repo: &str,
    pr: &PrMeta,
    cands: &[Candidate],
    policy: &Policy,
) -> Result<Built, RequestError> {
    // The title is an item like any other rationale (RG-ST207-24), numbered first.
    let title = pr.title.as_ref().map(|t| Candidate {
        kind: Kind::DeclaredRationale,
        repo: repo.into(),
        path: None,
        id: "pr_title".into(),
        text: t.clone(),
        side: None,
        line: None,
        range: None,
        source: Some("pr_title".into()),
        reference: None,
    });
    let mut withheld = Vec::new();
    let mut origin = BTreeMap::new();
    let mut seq: BTreeMap<Kind, usize> = BTreeMap::new();
    let mut items: Vec<(Kind, Option<&str>, String, Value)> = Vec::new();
    for c in title.iter().chain(cands) {
        let reason = if c.repo != repo {
            Some("other_repository")
        } else if (c.kind == Kind::MemoryNote && !policy.allow_memory_notes)
            || (c.kind == Kind::CycleDoc && !policy.allow_cycle_docs)
        {
            Some("kind_not_allowed")
        } else if c.path.as_deref().is_some_and(path_invalid)
            || (c.path.is_none() && matches!(c.kind, Kind::Fragment | Kind::ContextExcerpt))
        {
            Some("path_invalid")
        } else if c.path.as_deref().is_some_and(excluded) {
            Some("excluded_path")
        } else {
            None
        };
        if let Some(reason) = reason {
            withheld.push(Withheld {
                id: c.id.clone(),
                reason: reason.into(),
            });
            continue;
        }
        let id = match c.kind {
            Kind::Fragment => c.id.clone(),
            k => {
                let n = seq.entry(k).or_insert(0);
                *n += 1;
                let prefix = match k {
                    Kind::ContextExcerpt => "x",
                    Kind::DeclaredRationale => "r",
                    Kind::MemoryNote => "m",
                    _ => "c",
                };
                format!("{prefix}{n}")
            }
        };
        origin.insert(id.clone(), c.id.clone());
        let mut v = vec![
            ("id", s(&id)),
            ("kind", s(c.kind.as_str())),
            ("text", s(&c.text)),
        ];
        if let (Some(p), Kind::Fragment | Kind::ContextExcerpt) = (&c.path, c.kind) {
            v.push(("path", s(p)));
        }
        if let Some(x) = &c.side {
            v.push(("side", s(x)));
        }
        if let Some(x) = c.line {
            v.push(("line", Value::Int(x)));
        }
        if let Some((a, b)) = c.range {
            v.push((
                "range",
                obj(vec![("start", Value::Int(a)), ("end", Value::Int(b))]),
            ));
        }
        if let Some(x) = &c.source {
            v.push(("source", s(x)));
        }
        if let Some(x) = &c.reference {
            v.push(("ref", x.clone()));
        }
        items.push((c.kind, c.path.as_deref(), id, obj(v)));
    }
    let mut ids = BTreeSet::new();
    if !items.iter().all(|i| ids.insert(i.2.as_str())) {
        return Err(RequestError::DuplicateId);
    }
    items.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
    let mut pr_v = vec![("repo", s(repo))];
    if let Some(n) = pr.number {
        pr_v.push(("number", Value::Int(n)));
    }
    let request = obj(vec![
        (
            "items",
            Value::List(items.into_iter().map(|i| i.3).collect()),
        ),
        ("pr", obj(pr_v)),
        ("schema", Value::Int(1)),
        ("task", s("interpret")),
    ]);
    let bytes = encode(&request);
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(RequestError::TooLarge);
    }
    let mut kinds = BTreeMap::new();
    for it in request_items(&request).into_iter().flatten() {
        if let Some(Value::Str(k)) = it.get("kind") {
            *kinds.entry(k.clone()).or_insert(0) += 1;
        }
    }
    Ok(Built {
        sha256: sha256_hex(bytes.as_bytes()),
        request,
        bytes,
        kinds,
        withheld,
        origin,
    })
}

/// `None` when `request` is not an object with an `items` list.
fn request_items(request: &Value) -> Option<impl Iterator<Item = &BTreeMap<String, Value>>> {
    let Value::Object(m) = request else {
        return None;
    };
    let Some(Value::List(l)) = m.get("items") else {
        return None;
    };
    Some(l.iter().filter_map(|i| match i {
        Value::Object(o) => Some(o),
        _ => None,
    }))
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

type Map = BTreeMap<String, Value>;
type Check<T> = Result<T, Invalid>;

fn inv<T>(check: &'static str, path: &str) -> Check<T> {
    Err(Invalid {
        check,
        path: path.into(),
    })
}

fn join(p: &str, k: &str) -> String {
    if p.is_empty() {
        k.into()
    } else {
        format!("{p}.{k}")
    }
}

/// Closed key set: an unknown key, then a missing required one, fails with its own name.
fn closed<'a>(
    v: &'a Value,
    check: &'static str,
    p: &str,
    allowed: &[&str],
    required: &[&str],
) -> Check<&'a Map> {
    let Value::Object(m) = v else {
        return inv(check, p);
    };
    if let Some(k) = m.keys().find(|k| !allowed.contains(&k.as_str())) {
        return inv(check, &join(p, k));
    }
    if let Some(k) = required.iter().find(|k| !m.contains_key(**k)) {
        return inv(check, &join(p, k));
    }
    Ok(m)
}

fn text_of<'a>(m: &'a Map, k: &str) -> Option<&'a str> {
    match m.get(k) {
        Some(Value::Str(x)) => Some(x),
        _ => None,
    }
}

fn str_list<'a>(v: &'a Value, max: usize, max_chars: usize, p: &str) -> Check<Vec<&'a str>> {
    let Value::List(l) = v else {
        return inv("V9", p);
    };
    if l.len() > max {
        return inv("V9", p);
    }
    let mut out = Vec::new();
    for (i, x) in l.iter().enumerate() {
        match x {
            Value::Str(x) if x.chars().count() <= max_chars => out.push(x.as_str()),
            _ => return inv("V9", &format!("{p}[{i}]")),
        }
    }
    Ok(out)
}

fn statement(v: &Value, p: &str, items: &BTreeMap<&str, &Map>) -> Check<Statement> {
    let m = closed(
        v,
        "V7",
        p,
        &["text", "basis", "source", "measured"],
        &["text", "basis"],
    )?;
    let text = match text_of(m, "text") {
        Some(t)
            if (1..=500).contains(&t.chars().count())
                && !t.chars().any(|c| c.is_control() && c != '\n') =>
        {
            t
        }
        _ => return inv("V7", &join(p, "text")),
    };
    let basis = match text_of(m, "basis") {
        Some("declared") => Basis::Declared,
        Some("inferred") => Basis::Inferred,
        _ => return inv("V7", &join(p, "basis")),
    };
    let source = match (basis, m.get("source")) {
        (Basis::Inferred, None) => None,
        (Basis::Declared, Some(Value::Str(src)))
            if items.get(src.as_str()).is_some_and(|i| {
                matches!(
                    text_of(i, "kind"),
                    Some("declared_rationale" | "cycle_doc" | "memory_note")
                )
            }) =>
        {
            Some(src.clone())
        }
        _ => return inv("V7", &join(p, "source")),
    };
    if m.get("measured").is_some_and(|x| *x != Value::Bool(false)) {
        return inv("V7", &join(p, "measured"));
    }
    Ok(Statement {
        text: text.into(),
        basis,
        source,
    })
}

fn evidence(v: &Value, p: &str, items: &BTreeMap<&str, &Map>) -> Check<Evidence> {
    let m = closed(
        v,
        "V10",
        p,
        &["item", "role", "claim", "range"],
        &["item", "role", "claim"],
    )?;
    let item = match text_of(m, "item").and_then(|i| Some((i, items.get(i)?))) {
        Some(x) => x,
        None => return inv("V10", &join(p, "item")),
    };
    let role = match text_of(m, "role") {
        Some(r @ ("supports" | "contradicts" | "context")) => r,
        _ => return inv("V10", &join(p, "role")),
    };
    let claim = match text_of(m, "claim") {
        Some(c) if c.chars().count() <= 300 => c,
        _ => return inv("V10", &join(p, "claim")),
    };
    let range = match m.get("range") {
        None => None,
        Some(r) => {
            let rp = join(p, "range");
            let rm = closed(r, "V10", &rp, &["start", "end"], &["start", "end"])?;
            let (Some(Value::Int(a)), Some(Value::Int(b))) = (rm.get("start"), rm.get("end"))
            else {
                return inv("V10", &rp);
            };
            // Only an item with its own range can be cited by range; it bounds the cited one.
            let outer = match item.1.get("range") {
                Some(Value::Object(o)) => match (o.get("start"), o.get("end")) {
                    (Some(Value::Int(x)), Some(Value::Int(y))) => Some((*x, *y)),
                    _ => None,
                },
                _ => None,
            };
            let Some(outer) = outer else {
                return inv("V10", &rp);
            };
            if *a < outer.0.max(1) || a > b || *b > outer.1 {
                return inv("V10", &rp);
            }
            Some((*a, *b))
        }
    };
    Ok(Evidence {
        item: item.0.into(),
        role: role.into(),
        claim: claim.into(),
        range,
    })
}

const CATEGORIES: [&str; 7] = [
    "architecture",
    "data",
    "operational",
    "test",
    "behaviour",
    "security",
    "other",
];

fn id_ok(id: &str) -> bool {
    id.len() <= 40
        && id.strip_prefix("d-").is_some_and(|r| {
            r.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
        })
}

fn decision(
    v: &Value,
    p: &str,
    request: &BTreeMap<&str, &Map>,
    seen: &mut BTreeSet<String>,
) -> Check<Decision> {
    const KEYS: [&str; 11] = [
        "id",
        "category",
        "importance",
        "before",
        "after",
        "rationale",
        "alternatives",
        "risks",
        "questions",
        "fragments",
        "evidence",
    ];
    let m = closed(v, "V4", p, &KEYS, &KEYS)?;
    let id = match text_of(m, "id") {
        Some(i) if id_ok(i) && seen.insert(i.into()) => i,
        _ => return inv("V4", &join(p, "id")),
    };
    let fp = join(p, "fragments");
    let Value::List(frags) = &m["fragments"] else {
        return inv("V5", &fp);
    };
    if frags.is_empty() {
        return inv("V5", &fp);
    }
    let mut fragments: Vec<String> = Vec::new();
    for (j, f) in frags.iter().enumerate() {
        match f {
            Value::Str(f)
                if !fragments.contains(f)
                    && request
                        .get(f.as_str())
                        .is_some_and(|i| text_of(i, "kind") == Some("fragment")) =>
            {
                fragments.push(f.clone())
            }
            _ => return inv("V5", &format!("{fp}[{j}]")),
        }
    }
    let category = match text_of(m, "category") {
        Some(c) if CATEGORIES.contains(&c) => c,
        _ => return inv("V6", &join(p, "category")),
    };
    let importance = match text_of(m, "importance") {
        Some("high") => Importance::High,
        Some("normal") => Importance::Normal,
        Some("low") => Importance::Low,
        _ => return inv("V6", &join(p, "importance")),
    };
    let before = statement(&m["before"], &join(p, "before"), request)?;
    let after = statement(&m["after"], &join(p, "after"), request)?;
    let rp = join(p, "rationale");
    let rationale = match &m["rationale"] {
        Value::Str(u) if u == "unknown" => None,
        r @ Value::Object(_) => Some(statement(r, &rp, request)?),
        _ => return inv("V8", &rp),
    };
    let alternatives = str_list(&m["alternatives"], 5, 300, &join(p, "alternatives"))?;
    let questions = str_list(&m["questions"], 5, 300, &join(p, "questions"))?;
    let kp = join(p, "risks");
    let risks = match &m["risks"] {
        Value::List(l) if l.len() <= 5 => l
            .iter()
            .enumerate()
            .map(|(i, r)| statement(r, &format!("{kp}[{i}]"), request))
            .collect::<Check<Vec<_>>>()?,
        _ => return inv("V9", &kp),
    };
    let ep = join(p, "evidence");
    let evidence = match &m["evidence"] {
        Value::List(l) if l.len() <= 8 => l
            .iter()
            .enumerate()
            .map(|(i, e)| evidence(e, &format!("{ep}[{i}]"), request))
            .collect::<Check<Vec<_>>>()?,
        _ => return inv("V10", &ep),
    };
    Ok(Decision {
        id: id.into(),
        category: category.into(),
        importance,
        before,
        after,
        rationale,
        alternatives: alternatives.into_iter().map(Into::into).collect(),
        risks,
        questions: questions.into_iter().map(Into::into).collect(),
        fragments,
        evidence,
    })
}

/// V1-V12 of RG-ST207-12; V12 holds because withheld items are absent from `request`.
pub fn validate(raw: &Value, request: &Value) -> Check<Answer> {
    if !matches!(raw, Value::Object(_)) {
        return inv("V1", "");
    }
    if encode(raw).len() > MAX_ANSWER_BYTES {
        return inv("V11", "");
    }
    let top = closed(
        raw,
        "V2",
        "",
        &["schema", "decisions"],
        &["schema", "decisions"],
    )?;
    if top["schema"] != Value::Int(1) {
        return inv("V2", "schema");
    }
    let Value::List(list) = &top["decisions"] else {
        return inv("V3", "decisions");
    };
    if list.len() > MAX_DECISIONS {
        return inv("V3", "decisions");
    }
    let Some(request_items) = request_items(request) else {
        return inv("V1", "");
    };
    let items: BTreeMap<&str, &Map> = request_items
        .filter_map(|i| Some((text_of(i, "id")?, i)))
        .collect();
    let mut seen = BTreeSet::new();
    let decisions = list
        .iter()
        .enumerate()
        .map(|(i, d)| decision(d, &format!("decisions[{i}]"), &items, &mut seen))
        .collect::<Check<Vec<_>>>()?;
    Ok(Answer { decisions })
}

/// A decision citing a fragment of `full_fragments` gets `max(model, High)`; never lowers.
pub fn apply_floor(
    mut decisions: Vec<Decision>,
    full_fragments: &BTreeSet<String>,
) -> Vec<Decision> {
    for d in &mut decisions {
        if d.fragments.iter().any(|f| full_fragments.contains(f)) {
            d.importance = d.importance.max(Importance::High);
        }
    }
    decisions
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
pub fn outcome(res: &Result<Value, AiError>, request: &Value) -> Outcome {
    let failed = |id: &str, detail: Option<String>, offline| Outcome::Failed {
        id: id.into(),
        detail,
        offline,
    };
    let v = match res {
        Err(AiError::NotConfigured) => return failed("ai_not_configured", None, false),
        Err(AiError::Unreachable) => return failed("ai_unreachable", None, true),
        Err(AiError::Timeout) => return failed("ai_timeout", None, false),
        Err(AiError::KeyRefused) => return failed("ai_key_refused", None, false),
        Ok(Value::Object(m)) => m,
        Ok(_) => return failed("output_invalid", Some("V1".into()), false),
    };
    let invalid = |d: String| failed("output_invalid", Some(d), false);
    if let Some(Value::Object(meta)) = v.get("meta")
        && let Some(f) = text_of(meta, "failure")
    {
        return invalid(f.into());
    }
    match v.get("answer").map(|a| validate(a, request)) {
        None => invalid("V1".into()),
        Some(Ok(a)) => Outcome::Ok(a),
        Some(Err(e)) if e.path.is_empty() => invalid(e.check.into()),
        Some(Err(e)) => invalid(format!("{} {}", e.check, e.path)),
    }
}

/// `request_too_large` is a refusal; every other id is a tool error.
pub fn failure_error(id: &str, detail: Option<&str>) -> ActionError {
    let msg = detail.map_or_else(
        || id.replace('_', " "),
        |d| format!("{}: {d}", id.replace('_', " ")),
    );
    if id == "request_too_large" {
        ActionError::refusal(id, msg)
    } else {
        ActionError::tool_error(id, msg)
    }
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

/// The id of the run that sends the request `sha256` at `started_ms`.
pub fn run_id(sha256: &str, started_ms: i64) -> String {
    sha256_hex(format!("{sha256}{started_ms}").as_bytes())
}

/// RG-ST207-25 as a `Value` (integers only; `failure` and `detail` keys absent on success).
pub fn run_record(input: &RunInput, built: &Built) -> Value {
    let micro = |c: &Cost| match c {
        Cost::Micro(n) => obj(vec![("microusd", Value::Int(*n))]),
        Cost::Unknown => s("unknown"),
    };
    let total = input.attempts.iter().try_fold(0i64, |a, t| match t.cost {
        Cost::Micro(n) => a.checked_add(n),
        Cost::Unknown => None,
    });
    let attempts = input
        .attempts
        .iter()
        .map(|a| {
            obj(vec![
                ("n", Value::Int(a.n)),
                ("outcome", s(&a.outcome)),
                ("duration_ms", Value::Int(a.duration_ms)),
                ("cost", micro(&a.cost)),
            ])
        })
        .collect();
    let mut v = vec![
        ("schema", Value::Int(1)),
        ("run", s(&run_id(&built.sha256, input.started_ms))),
        ("repo", s(input.repo)),
        ("pr", Value::Int(input.pr)),
        ("head", s(input.head)),
        ("trigger", s(input.trigger)),
        ("started_ms", Value::Int(input.started_ms)),
        ("model", s(MODEL)),
        ("model_id", s(input.model_id.unwrap_or("unknown"))),
        ("effort", s(EFFORT)),
        ("budget_microusd", Value::Int(BUDGET_MICROUSD)),
        (
            "claude_version",
            s(input.claude_version.unwrap_or("unknown")),
        ),
        (
            "kinds",
            Value::Object(
                built
                    .kinds
                    .iter()
                    .map(|(k, n)| (k.clone(), Value::Int(*n)))
                    .collect(),
            ),
        ),
        (
            "withheld",
            Value::List(
                built
                    .withheld
                    .iter()
                    .map(|w| obj(vec![("id", s(&w.id)), ("reason", s(&w.reason))]))
                    .collect(),
            ),
        ),
        ("bytes", Value::Int(built.bytes.len() as i64)),
        ("request_sha256", s(&built.sha256)),
        ("request", s(&built.bytes)),
        ("argv_sha256", s(input.argv_sha256)),
        ("attempts", Value::List(attempts)),
        ("cost", micro(&total.map_or(Cost::Unknown, Cost::Micro))),
        (
            "expires_ms",
            Value::Int(input.started_ms.saturating_add(RETENTION_MS)),
        ),
    ];
    match input.outcome {
        Outcome::Ok(_) => v.push(("outcome", s("ok"))),
        Outcome::Failed { id, detail, .. } => {
            v.push(("outcome", s("failed")));
            v.push(("failure", s(id)));
            if let Some(d) = detail {
                v.push(("detail", s(d)));
            }
        }
    }
    obj(v)
}
