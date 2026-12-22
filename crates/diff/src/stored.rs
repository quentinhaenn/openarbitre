//! A report as kept for its pull request (ST-207 `02c_wave2b.md`, S3 to S5): pure, no store.

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::Value;

use crate::account::{self, PrContext};
use crate::carry::{self, Carry, Previous, Withdrawn};
use crate::compose::Inputs;
use crate::model::{Comparison, Fields, Report, Status, texts_of};
use crate::revision;

/// The body of one stored report; written once.
#[derive(Debug, Clone, PartialEq)]
pub struct Stored {
    pub report: Report,
    /// Evidence revision per decision id; a decision without one is read again at the next head.
    pub revisions: BTreeMap<String, String>,
    pub base_key: String,
    pub predecessor: Option<String>,
    /// Kept only when an analyzer failed: `diff.report` then stores no comparison.
    pub comparison: Option<Comparison>,
}

/// A base ref without the `origin/` of the clone (S3).
pub fn branch(name: &str) -> &str {
    name.strip_prefix("origin/").unwrap_or(name)
}

/// The key the report of `i` has without a run: same comparison, base ref and declared sources.
pub fn base_key(i: &Inputs, p: &PrContext) -> String {
    let sources = revision::sources(&i.sources.items);
    let context =
        account::context_revision_with(branch(&p.requested_ref), "deterministic", sources, None);
    account::report_key(&i.comparison.key, &context, &p.repo, p.pr)
}

impl Stored {
    pub fn new(i: &Inputs, p: &PrContext, report: Report, predecessor: Option<String>) -> Self {
        let revisions = report
            .decisions
            .iter()
            .flatten()
            .filter_map(|d| Some((d.id.clone(), revision::evidence(i, d).ok()?)))
            .collect();
        let failed = i
            .comparison
            .analyzers
            .iter()
            .any(|a| a.status != Status::Ok);
        Self {
            report,
            revisions,
            base_key: base_key(i, p),
            predecessor,
            comparison: failed.then(|| i.comparison.clone()),
        }
    }

    /// sha256 of the report key and the predecessor id.
    pub fn id(&self) -> String {
        let mut m = BTreeMap::from([("key".to_string(), Value::Str(self.report.key.clone()))]);
        if let Some(p) = &self.predecessor {
            m.insert("predecessor".into(), Value::Str(p.clone()));
        }
        account::digest(Value::Object(m))
    }

    pub fn to_value(&self) -> Value {
        let revisions = self
            .revisions
            .iter()
            .map(|(k, v)| (k.clone(), Value::Str(v.clone())));
        let mut m = BTreeMap::from([
            ("report".to_string(), self.report.to_value()),
            ("revisions".into(), Value::Object(revisions.collect())),
            ("base_key".into(), Value::Str(self.base_key.clone())),
        ]);
        if let Some(p) = &self.predecessor {
            m.insert("predecessor".into(), Value::Str(p.clone()));
        }
        if let Some(c) = &self.comparison {
            m.insert("comparison".into(), c.to_value());
        }
        Value::Object(m)
    }

    /// Strict, as `Report::from_value`.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let mut m = Fields::new(v, "stored report")?;
        let x = Self {
            report: Report::from_value(&m.take("report")?)?,
            revisions: texts_of(m.take("revisions")?, "revisions")?,
            base_key: m.text("base_key")?,
            predecessor: m.opt_text("predecessor")?,
            comparison: m
                .opt("comparison")
                .map(|c| Comparison::from_value(&c))
                .transpose()?,
        };
        m.finish()?;
        Ok(x)
    }

    /// The decisions followed to `i`; `comparison` is the one of this report.
    pub fn carry(&self, i: &Inputs, comparison: &Comparison) -> Result<Carry, String> {
        let decisions = self
            .report
            .decisions
            .as_deref()
            .ok_or("stored report: no decision list")?;
        let withdrawn = self
            .report
            .withdrawn
            .iter()
            .map(Withdrawn::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        let previous = Previous {
            comparison,
            decisions,
            revisions: &self.revisions,
            withdrawn: &withdrawn,
        };
        Ok(carry::carry(i, &previous))
    }

    /// Every decision id it holds, withdrawn ones included (I9).
    pub fn used(&self) -> BTreeSet<String> {
        let withdrawn = self.report.withdrawn.iter().filter_map(|w| match w {
            Value::Object(m) => match m.get("id") {
                Some(Value::Str(id)) => Some(id.clone()),
                _ => None,
            },
            _ => None,
        });
        let decisions = self.report.decisions.iter().flatten();
        decisions.map(|d| d.id.clone()).chain(withdrawn).collect()
    }
}
