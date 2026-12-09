//! The decision summary of a pull request: a pure function of the ST-24 report (ST-64 RG-ST64-2, 4).

use std::collections::{BTreeMap, BTreeSet};

use arbitre_core::{Property, Schema, Value, decode, encode};

use crate::extract::{Category, Coverage, Risk};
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
        Value::Object(BTreeMap::from([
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
        ]))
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
        let summary = Summary {
            head,
            base: text("base")?,
            rules,
            zones,
            zones_lowered,
            decisions: None,
            decisions_error: None,
            impact: None,
        };
        (text("verdict")? == summary.verdict()).then_some(summary)
    }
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
    })
}

pub fn output_schema() -> Schema {
    let prop = |name: &str, description: &str, schema: Schema| Property {
        name: name.into(),
        description: description.into(),
        required: true,
        schema,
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
    ])
}
