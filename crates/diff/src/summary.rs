//! The decision summary of a pull request: a pure function of the ST-24 report (ST-64 RG-ST64-2, 4).

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::{Property, Schema, Value, decode, encode};
use anvil_ctdd::contract::{Change, Contract, compile_contract, untested};
use anvil_ctdd::lock::Sealed;

use crate::checkout;
use crate::extract::{Category, Coverage, Risk};
use crate::facts::FileProblem;
use crate::zones::Zone;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ok,
    Weakened,
    Violated,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Ok => "ok",
            State::Weakened => "weakened",
            State::Violated => "violated",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        [State::Ok, State::Weakened, State::Violated]
            .into_iter()
            .find(|x| x.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub name: String,
    pub state: State,
    pub violations: usize,
}

/// One decision as the summary carries it (ST-118): the wire shape `prs.ts` `toDecisions` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryDecision {
    pub id: String,
    pub category: Category,
    pub summary: String,
    pub files: Vec<String>,
    /// `(file, line)`.
    pub locations: Vec<(String, u32)>,
    pub risk: Risk,
    pub coverage: Coverage,
}

impl SummaryDecision {
    /// First 16 hex of the SHA-256 of `category`, `summary` and the sorted `files`, newline-joined:
    /// what a review is tied to (ST-149 RG-149-1).
    pub fn digest(&self) -> String {
        let mut files = self.files.clone();
        files.sort();
        let mut parts = vec![self.category.as_str().to_string(), self.summary.clone()];
        parts.extend(files);
        anvil_codegraph::rust::items::sha256_hex(parts.join("\n").as_bytes())[..16].to_string()
    }
}

/// A symbol that depends on a changed one, in a file the PR does not change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub symbol: String,
    pub file: String,
}

/// The radius of the change in the code graph, minus what the PR already changes (ST-118).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Radius {
    /// Non-test dependents, sorted by symbol.
    pub untouched_callers: Vec<Caller>,
    /// Test symbol ids, sorted.
    pub tests: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub head: String,
    pub base: String,
    /// Sorted by name, one entry per name.
    pub rules: Vec<Rule>,
    pub zones: Vec<Zone>,
    /// Head-tree files whose zone the head lowered against the base; sorted (ST-115 AC-6).
    pub zones_lowered: Vec<String>,
    /// `None` when not computed; exclusive with `decisions_error` (ST-118).
    pub decisions: Option<Vec<SummaryDecision>>,
    /// `change_too_large` or `decisions_unreadable`.
    pub decisions_error: Option<String>,
    /// `None` when the head has no readable Rust.
    pub impact: Option<Radius>,
    /// The base's rules file was refused: only the head's rules were applied. `None` in a body written before the key.
    pub base_refused: Option<bool>,
    /// Version of the analysis that made it (`analyzers::indexed_version`). `None` in a body written before the key.
    pub analysis: Option<String>,
}

/// The report cannot certify the head (RG-ST64-2.1); the message says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

fn unreadable<T>(why: &str) -> Result<T, Unreadable> {
    Err(Unreadable(why.into()))
}

pub(crate) fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// The invariant names of the `key` entries of `report`; an absent key is empty.
fn names_in(report: &Value, key: &str) -> Result<Vec<String>, Unreadable> {
    match field(report, key) {
        None => Ok(Vec::new()),
        Some(Value::List(l)) => l
            .iter()
            .map(|e| match field(e, "invariant") {
                Some(Value::Str(s)) => Ok(s.clone()),
                _ => unreadable(&format!("malformed {key} entry")),
            })
            .collect(),
        Some(_) => unreadable(&format!("malformed {key}")),
    }
}

impl Summary {
    /// `fail` iff some rule is violated.
    pub fn verdict(&self) -> &'static str {
        if self.rules.iter().any(|r| r.state == State::Violated) {
            "fail"
        } else {
            "pass"
        }
    }

    pub fn to_value(&self) -> Value {
        let s = |x: &str| Value::Str(x.into());
        let rule = |r: &Rule| {
            Value::Object(BTreeMap::from([
                ("name".into(), s(&r.name)),
                ("state".into(), s(r.state.as_str())),
                (
                    "violations".into(),
                    Value::Int(i64::try_from(r.violations).unwrap_or(i64::MAX)),
                ),
            ]))
        };
        let mut out = BTreeMap::from([
            ("verdict".into(), s(self.verdict())),
            ("head".into(), s(&self.head)),
            ("base".into(), s(&self.base)),
            (
                "rules".into(),
                Value::List(self.rules.iter().map(rule).collect()),
            ),
            (
                "zones".into(),
                Value::List(self.zones.iter().map(|z| s(z.as_str())).collect()),
            ),
            (
                "zones_lowered".into(),
                Value::List(self.zones_lowered.iter().map(|p| s(p)).collect()),
            ),
        ]);
        let int = |n: u32| Value::Int(i64::from(n));
        let strs = |xs: &[String]| Value::List(xs.iter().map(|x| s(x)).collect());
        let obj = |kv: [(&str, Value); 2]| {
            Value::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
        };
        if let Some(ds) = &self.decisions {
            let one = |d: &SummaryDecision| {
                let locs = d
                    .locations
                    .iter()
                    .map(|(f, l)| obj([("file", s(f)), ("line", int(*l))]));
                Value::Object(BTreeMap::from([
                    ("id".into(), s(&d.id)),
                    ("category".into(), s(d.category.as_str())),
                    ("summary".into(), s(&d.summary)),
                    ("files".into(), strs(&d.files)),
                    ("locations".into(), Value::List(locs.collect())),
                    ("risk".into(), s(d.risk.as_str())),
                    ("coverage".into(), s(d.coverage.as_str())),
                ]))
            };
            out.insert(
                "decisions".into(),
                Value::List(ds.iter().map(one).collect()),
            );
        }
        if let Some(e) = &self.decisions_error {
            out.insert("decisions_error".into(), s(e));
        }
        if let Some(r) = &self.impact {
            let callers = r
                .untouched_callers
                .iter()
                .map(|c| obj([("symbol", s(&c.symbol)), ("file", s(&c.file))]));
            out.insert(
                "impact".into(),
                obj([
                    ("untouched_callers", Value::List(callers.collect())),
                    ("tests", strs(&r.tests)),
                ]),
            );
        }
        if let Some(b) = self.base_refused {
            out.insert("base_refused".into(), Value::Bool(b));
        }
        if let Some(a) = &self.analysis {
            out.insert("analysis".into(), s(a));
        }
        Value::Object(out)
    }

    /// `to_value` with, on each decision, its `digest` and the `review` of `reviews` that applies
    /// (`to_review` when none, with `reason` and `reviewed_head` when one does), and `stale_reviews`
    /// for the reviews that apply to none; the key is absent when there are none (ST-149 RG-149-5).
    /// A rejection that still blocks, or a review that cannot be read (`unreadable`), is in `stale_reviews` with `blocks`.
    pub fn reviewed(
        &self,
        reviews: &[crate::verdict::Review],
        unreadable: &[crate::verdict::Unreadable],
    ) -> Value {
        let mut out = self.to_value();
        let ds = self.decisions.as_deref().unwrap_or_default();
        let digests: Vec<String> = ds.iter().map(SummaryDecision::digest).collect();
        let keyed: Vec<(&str, &str, &str)> = ds
            .iter()
            .zip(&digests)
            .map(|(d, g)| (d.id.as_str(), g.as_str(), d.summary.as_str()))
            .collect();
        let resolved = crate::verdict::resolve(&keyed, reviews);
        let s = |x: &str| Value::Str(x.into());
        let Value::Object(map) = &mut out else {
            return out;
        };
        if let Some(Value::List(items)) = map.get_mut("decisions") {
            for ((item, g), j) in items.iter_mut().zip(&digests).zip(&resolved.decisions) {
                let Value::Object(m) = item else { continue };
                m.insert("digest".into(), s(g));
                m.insert("review".into(), s(j.state.as_str()));
                if let Some(r) = &j.reason {
                    m.insert("reason".into(), s(r));
                }
                if let Some(h) = &j.reviewed_head {
                    m.insert("reviewed_head".into(), s(h));
                }
            }
        }
        let stale = resolved.stale.iter().map(|r| {
            let mut m = BTreeMap::from([
                ("decision".to_string(), s(&r.decision)),
                ("state".into(), s(r.state.as_str())),
                ("digest".into(), s(&r.digest)),
                ("head".into(), s(&r.head)),
                ("summary".into(), s(&r.summary)),
            ]);
            if let Some(x) = &r.reason {
                m.insert("reason".into(), s(x));
            }
            let listed = self.decisions.is_some();
            if r.holds(&self.head, listed, self.analysis.as_deref()) {
                m.insert("blocks".into(), Value::Bool(true));
            }
            (&r.decision, m)
        });
        let unread = unreadable.iter().map(|u| {
            let m = BTreeMap::from([
                ("decision".to_string(), s(&u.decision)),
                ("state".into(), s("unreadable")),
                ("digest".into(), s(&u.digest)),
                ("blocks".into(), Value::Bool(true)),
            ]);
            (&u.decision, m)
        });
        let mut rows: Vec<_> = stale.chain(unread).collect();
        rows.sort_by_key(|(id, _)| *id);
        if !rows.is_empty() {
            let rows = rows.into_iter().map(|(_, m)| Value::Object(m));
            map.insert("stale_reviews".into(), Value::List(rows.collect()));
        }
        out
    }

    /// The bytes of the stored record.
    pub fn to_body(&self) -> Vec<u8> {
        encode(&self.to_value()).into_bytes()
    }

    /// `Some` iff `body` has the contract shape, a consistent verdict and `head == id` (INV-ST64-6);
    /// unknown extra keys are ignored.
    pub fn from_body(id: &str, body: &[u8]) -> Option<Self> {
        let v = decode(std::str::from_utf8(body).ok()?)?;
        let text = |key: &str| match field(&v, key)? {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        };
        let list = |key: &str| match field(&v, key)? {
            Value::List(l) => Some(l),
            _ => None,
        };
        let head = text("head").filter(|h| h == id)?;
        let rules = list("rules")?
            .iter()
            .map(|r| {
                let Some(Value::Int(n)) = field(r, "violations") else {
                    return None;
                };
                let Some(Value::Str(name)) = field(r, "name") else {
                    return None;
                };
                let Some(Value::Str(state)) = field(r, "state") else {
                    return None;
                };
                Some(Rule {
                    name: name.clone(),
                    state: State::parse(state)?,
                    violations: usize::try_from(*n).ok()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let zones = list("zones")?
            .iter()
            .map(|z| match z {
                Value::Str(s) => Zone::parse(s),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let zones_lowered = match field(&v, "zones_lowered") {
            None => Vec::new(),
            Some(Value::List(l)) => l
                .iter()
                .map(|p| match p {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?,
            Some(_) => return None,
        };
        let decisions = match field(&v, "decisions") {
            None => None,
            Some(Value::List(l)) => Some(l.iter().map(decision_of).collect::<Option<Vec<_>>>()?),
            Some(_) => return None,
        };
        let decisions_error = match field(&v, "decisions_error") {
            None => None,
            Some(Value::Str(e)) if ERRORS.contains(&e.as_str()) => Some(e.clone()),
            Some(_) => return None,
        };
        if decisions.is_some() && decisions_error.is_some() {
            return None;
        }
        let impact = match field(&v, "impact") {
            None => None,
            Some(r) => Some(radius_of(r)?),
        };
        let base_refused = match field(&v, "base_refused") {
            None => None,
            Some(Value::Bool(b)) => Some(*b),
            Some(_) => return None,
        };
        let analysis = match field(&v, "analysis") {
            None => None,
            Some(Value::Str(a)) => Some(a.clone()),
            Some(_) => return None,
        };
        let summary = Summary {
            head,
            base: text("base")?,
            rules,
            zones,
            zones_lowered,
            decisions,
            decisions_error,
            impact,
            base_refused,
            analysis,
        };
        (text("verdict")? == summary.verdict()).then_some(summary)
    }
}

const ERRORS: [&str; 2] = ["change_too_large", "decisions_unreadable"];

fn str_of(v: &Value, key: &str) -> Option<String> {
    match field(v, key)? {
        Value::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn strs_of(v: &Value, key: &str) -> Option<Vec<String>> {
    match field(v, key)? {
        Value::List(l) => l
            .iter()
            .map(|x| match x {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

fn list_of<'a>(v: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    match field(v, key)? {
        Value::List(l) => Some(l),
        _ => None,
    }
}

fn decision_of(d: &Value) -> Option<SummaryDecision> {
    let locations = list_of(d, "locations")?
        .iter()
        .map(|l| match field(l, "line")? {
            Value::Int(n) => Some((str_of(l, "file")?, u32::try_from(*n).ok()?)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(SummaryDecision {
        id: str_of(d, "id")?,
        category: Category::parse(&str_of(d, "category")?)?,
        summary: str_of(d, "summary")?,
        files: strs_of(d, "files")?,
        locations,
        risk: Risk::parse(&str_of(d, "risk")?)?,
        coverage: Coverage::parse(&str_of(d, "coverage")?)?,
    })
}

fn radius_of(r: &Value) -> Option<Radius> {
    let untouched_callers = list_of(r, "untouched_callers")?
        .iter()
        .map(|c| {
            Some(Caller {
                symbol: str_of(c, "symbol")?,
                file: str_of(c, "file")?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Radius {
        untouched_callers,
        tests: strs_of(r, "tests")?,
    })
}

/// The summary of `head` from an ST-24 report, the rule names declared at base and head, and the zones.
pub fn from_report(
    head: &str,
    report: &Value,
    declared: &BTreeSet<String>,
    zones: &[Zone],
    zones_lowered: &[String],
) -> Result<Summary, Unreadable> {
    let Some(Value::Str(base)) = field(report, "base") else {
        return unreadable("the report has no base");
    };
    if matches!(field(report, "unreadable"), Some(Value::List(l)) if !l.is_empty()) {
        return unreadable("a file in the scope of a rule could not be read");
    }
    let violated = names_in(report, "violations")?;
    let weakened = names_in(report, "weakened")?;
    let names: BTreeSet<&String> = declared.iter().chain(&violated).chain(&weakened).collect();
    let rules = names
        .into_iter()
        .map(|name| {
            let count = violated.iter().filter(|n| *n == name).count();
            let state = if count > 0 {
                State::Violated
            } else if weakened.contains(name) {
                State::Weakened
            } else {
                State::Ok
            };
            Rule {
                name: name.clone(),
                state,
                violations: count,
            }
        })
        .collect();
    Ok(Summary {
        head: head.into(),
        base: base.clone(),
        rules,
        zones: zones.to_vec(),
        zones_lowered: zones_lowered.to_vec(),
        decisions: None,
        decisions_error: None,
        impact: None,
        base_refused: None,
        analysis: None,
    })
}

/// The blob and the spec of each `laws/*.spec` of a tree, by domain path; `None` for one that cannot be read.
type Specs = BTreeMap<String, (String, Option<anvil_ctdd::spec::Spec>)>;

fn specs_of(root: &std::path::Path, sha: &str) -> Result<Specs, String> {
    let entries = checkout::tree_entries(root, &["ls-tree", "-r", "-z", sha])?;
    let is_spec = |p: &str| {
        p.strip_prefix("laws/")
            .is_some_and(|r| r.ends_with(".spec") && !r.contains('/'))
    };
    let read = |p: &str| {
        let text = checkout::blob_at(root, sha, p).ok()??;
        anvil_ctdd::spec::parse(&text).ok()
    };
    let specs = entries.into_iter().filter(|e| is_spec(&e.path));
    Ok(specs
        .map(|e| {
            let spec = read(&e.path);
            (e.path, (e.oid, spec))
        })
        .collect())
}

/// The sealed form of each of `checks` in the tree `sha`: a test whose local id ends the check path. `Err` names the
/// first test file that has no text when a check was found in none of the others: it may be there.
fn checks_in(
    root: &std::path::Path,
    sha: &str,
    checks: &[String],
    index: &dyn Fn(&str) -> anvil_codegraph::FileIndex,
) -> Result<Vec<Sealed>, String> {
    if checks.is_empty() {
        return Ok(Vec::new());
    }
    let tree = checkout::read_tree(root, sha).map_err(|_| "tests".to_string())?;
    let mut tests: Vec<(String, String)> = Vec::new();
    let mut skipped = None;
    for p in tree.paths.iter().filter(|p| p.ends_with(".rs")) {
        let text = match tree.read(p) {
            Ok(text) => text,
            Err(FileProblem::CannotRead | FileProblem::NotUtf8) => {
                skipped.get_or_insert(p);
                continue;
            }
            Err(FileProblem::Symlink) => continue,
        };
        let index = index(&text);
        let found = index.symbols.into_iter().filter(|s| s.is_test);
        tests.extend(found.map(|s| (s.symbol_id, s.body_hash)));
    }
    tests.sort();
    let mut out = Vec::new();
    for c in checks {
        let path = c.strip_prefix("rust:").unwrap_or(c);
        let rest = path.split_once("::").map_or(path, |x| x.1);
        // ponytail: matched by local path suffix; two crates with the same test path collide. Upgrade: key tests by crate.
        let hit = tests
            .iter()
            .find(|(id, _)| rest == id || rest.ends_with(&format!("::{id}")));
        if let Some((_, hash)) = hit {
            out.push(Sealed {
                symbol: c.clone(),
                body_hash: hash.clone(),
            });
        } else if let Some(p) = skipped {
            return Err(p.clone());
        }
    }
    Ok(out)
}

/// Rules of `laws/*.spec` changed from `base` to `head` whose checks did not change (ST-163), and what could not be
/// read to tell: nothing is claimed of it (ST-225).
pub fn untested_rules(
    root: &std::path::Path,
    (base, head): (&str, &str),
    index: &dyn Fn(&str) -> anvil_codegraph::FileIndex,
) -> (Vec<String>, Vec<String>) {
    let at = |what: &str, sha: &str| format!("{what} at {}", sha.get(..8).unwrap_or(sha));
    let specs = |sha| specs_of(root, sha).map_err(|_| at("laws/", sha));
    let (before, after) = match (specs(base), specs(head)) {
        (Ok(before), Ok(after)) => (before, after),
        (before, after) => {
            return (
                Vec::new(),
                before.err().into_iter().chain(after.err()).collect(),
            );
        }
    };
    let (mut rules, mut unread) = (Vec::new(), Vec::new());
    for path in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
        let absent = (String::new(), Some(anvil_ctdd::spec::Spec::default()));
        let (b, a) = (
            before.get(path).unwrap_or(&absent),
            after.get(path).unwrap_or(&absent),
        );
        if b.0 == a.0 {
            continue;
        }
        if let (Some(b), Some(a)) = (&b.1, &a.1) {
            rules.extend(compile_contract(b, a).rules);
            continue;
        }
        let both = [(&b.1, base), (&a.1, head)];
        unread.extend(both.iter().filter(|s| s.0.is_none()).map(|s| at(path, s.1)));
    }
    // only a changed rule is judged: the check of an added or removed one is rightly absent on one side
    let checks: Vec<String> = (rules.iter().filter(|r| r.change == Change::Changed))
        .flat_map(|r| r.checks.clone())
        .collect();
    let contract = Contract { rules };
    let sealed = |sha| checks_in(root, sha, &checks, index).map_err(|what| at(&what, sha));
    match (sealed(base), sealed(head)) {
        (Ok(before), Ok(after)) => (untested(&contract, &before, &after), unread),
        (before, after) => {
            unread.extend(before.err().into_iter().chain(after.err()));
            (Vec::new(), unread)
        }
    }
}

pub fn output_schema() -> Schema {
    let prop = |name: &str, description: &str, schema: Schema| Property {
        name: name.into(),
        description: description.into(),
        required: true,
        schema,
    };
    let opt = |name: &str, description: &str, schema: Schema| Property {
        required: false,
        ..prop(name, description, schema)
    };
    let text = || Schema::String {
        min_length: None,
        max_length: None,
    };
    let names = |xs: &[&str]| Schema::Enum(xs.iter().map(|x| x.to_string()).collect());
    Schema::Object(vec![
        prop("base", "Commit the head was compared with.", text()),
        prop("head", "Commit the summary describes.", text()),
        prop(
            "rules",
            "Every declared rule, by name.",
            Schema::List(Box::new(Schema::Object(vec![
                prop("name", "Rule name.", text()),
                prop(
                    "state",
                    "ok, weakened or violated.",
                    names(&["ok", "weakened", "violated"]),
                ),
                prop(
                    "violations",
                    "Violations of the rule.",
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: None,
                    },
                ),
            ]))),
        ),
        prop(
            "verdict",
            "fail iff a rule is violated.",
            names(&["pass", "fail"]),
        ),
        prop(
            "zones",
            "Zones of the changed files: Full, Std or Gen, Full first.",
            Schema::List(Box::new(text())),
        ),
        prop(
            "zones_lowered",
            "Head-tree files whose zone the head lowered against the base.",
            Schema::List(Box::new(text())),
        ),
        opt(
            "analysis",
            "Version of the analysis that made the summary; absent when it was made before this key.",
            text(),
        ),
        opt(
            "base_refused",
            "Whether the base's rules file was refused, so that only the head's rules were applied; absent when the summary was made before this key: unknown.",
            Schema::Boolean,
        ),
        opt(
            "decisions",
            "Structural decisions of the change; absent when not computed.",
            Schema::List(Box::new(Schema::Object(vec![
                prop("id", "Decision id.", text()),
                prop(
                    "category",
                    "dependency, public_api, module, migration or config.",
                    text(),
                ),
                prop("summary", "One line.", text()),
                prop(
                    "files",
                    "Files of the decision.",
                    Schema::List(Box::new(text())),
                ),
                prop(
                    "locations",
                    "File and line of each location.",
                    Schema::List(Box::new(Schema::Object(vec![
                        prop("file", "File.", text()),
                        prop(
                            "line",
                            "Line.",
                            Schema::Integer {
                                minimum: Some(0),
                                maximum: None,
                            },
                        ),
                    ]))),
                ),
                prop(
                    "risk",
                    "Risk.",
                    names(&["high", "medium", "low", "unrated"]),
                ),
                prop(
                    "coverage",
                    "Coverage by the rules.",
                    names(&["respects", "violates", "uncovered"]),
                ),
                opt("digest", "What a review is tied to.", text()),
                opt("review", "accepted, rejected or to_review.", text()),
                opt("reason", "Reason of the review, when it has one.", text()),
                opt("reviewed_head", "Head the review was given at.", text()),
            ]))),
        ),
        opt(
            "stale_reviews",
            "Reviews that apply to no decision of this head; absent when none.",
            Schema::List(Box::new(Schema::Object(vec![
                prop("decision", "Decision id.", text()),
                prop(
                    "state",
                    "accepted, rejected or to_review; unreadable when the record does not decode.",
                    text(),
                ),
                prop("digest", "Digest the review was tied to.", text()),
                opt("head", "Head the review was given at.", text()),
                opt("reason", "Reason of the review.", text()),
                opt("summary", "The words that were judged.", text()),
                opt(
                    "blocks",
                    "True when it still blocks the merge; absent otherwise.",
                    Schema::Boolean,
                ),
            ]))),
        ),
        opt(
            "decisions_error",
            "change_too_large or decisions_unreadable; exclusive with decisions.",
            text(),
        ),
        opt(
            "impact",
            "Dependents of the changed symbols outside the PR; absent without readable Rust.",
            Schema::Object(vec![
                prop(
                    "untouched_callers",
                    "Non-test dependents in files the PR does not change.",
                    Schema::List(Box::new(Schema::Object(vec![
                        prop("symbol", "Symbol id.", text()),
                        prop("file", "File.", text()),
                    ]))),
                ),
                prop("tests", "Test symbol ids.", Schema::List(Box::new(text()))),
            ]),
        ),
    ])
}
