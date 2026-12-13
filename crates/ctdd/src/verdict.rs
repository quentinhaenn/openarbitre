//! One verdict per rule from the spec, the hit records and the test outcomes (lang 9.2, L-11, L-24).
use crate::{ast::Rigor, diag::Diagnostic, spec::Spec};
use alloc::collections::BTreeSet;
use alloc::{format, string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Call,
    Hit,
    Example,
}

/// A parsed hit line: `call|hit<TAB>id`, `example<TAB>id<TAB>index`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub line: Line,
    pub id: String,
    /// Set for `Example` lines.
    pub example: Option<usize>,
    /// Case key of a `Hit` line (E-1).
    pub case: Option<String>,
}

/// A test result; `test` is the check id as in `\checks` (`rust:pricing::tests::a`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub test: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pass,
    Fail,
    Vacuous,
    Missing,
    Drift,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub rule: String,
    pub kind: Kind,
    /// `VACUOUS` blocks only when `spec.rigor` is `Full`.
    pub blocking: bool,
    /// `9 of 10`, `example 1 never read`, the failed test, ...
    pub detail: String,
}

/// Parses the hit file; a line that is not a record is skipped and reported (`record_malformed`, line number).
pub fn records(text: &str) -> (Vec<Record>, Vec<Diagnostic>) {
    let mut out = Vec::new();
    let mut diags = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let rec = match f.as_slice() {
            ["call", id] if !id.is_empty() => Some((Line::Call, id, None, None)),
            ["hit", id, key] if !id.is_empty() && !key.is_empty() => {
                Some((Line::Hit, id, None, Some(String::from(*key))))
            }
            ["example", id, n] if !id.is_empty() => {
                n.parse().ok().map(|n| (Line::Example, id, Some(n), None))
            }
            _ => None,
        };
        match rec {
            Some((line, id, example, case)) => out.push(Record {
                line,
                id: String::from(*id),
                example,
                case,
            }),
            None => diags.push(Diagnostic {
                code: "record_malformed",
                line: u32::try_from(i + 1).unwrap_or(u32::MAX),
                col: 1,
                message: String::from("not a hit record"),
            }),
        }
    }
    (out, diags)
}

/// One verdict per rule of `spec`, in rule order; `drift` lists the ids whose law changed since the `.spec`.
pub fn verdicts(
    spec: &Spec,
    records: &[Record],
    outcomes: &[Outcome],
    drift: &[String],
) -> Vec<Verdict> {
    spec.rules
        .iter()
        .map(|rule| {
            let mut v = Verdict {
                rule: rule.id.clone(),
                kind: Kind::Pass,
                blocking: true,
                detail: String::new(),
            };
            let failed = outcomes
                .iter()
                .find(|o| !o.passed && rule.checks.contains(&o.test));
            if let Some(o) = failed {
                v.kind = Kind::Fail;
                v.detail = o.test.clone();
            } else if rule.checks.is_empty() {
                v.kind = Kind::Missing;
                v.detail = String::from("no tagged test");
            } else if drift.contains(&rule.id) {
                v.kind = Kind::Drift;
                v.detail = String::from("law changed since the .spec");
            } else {
                let mine = records.iter().filter(|r| r.id == rule.id);
                let cases: BTreeSet<&str> =
                    mine.clone().filter_map(|r| r.case.as_deref()).collect();
                let hits = cases.len();
                let min = usize::try_from(rule.min_activations).unwrap_or(usize::MAX);
                let mut why: Vec<String> = Vec::new();
                if hits < min {
                    why.push(format!("{hits} of {min}"));
                }
                for i in 0..rule.examples.len() {
                    if !mine.clone().any(|r| r.example == Some(i)) {
                        why.push(format!("example {i} never read"));
                    }
                }
                if why.is_empty() {
                    v.detail = format!("{hits} cases");
                    v.blocking = false;
                } else {
                    v.kind = Kind::Vacuous;
                    v.blocking = spec.rigor == Rigor::Full;
                    v.detail = why.join("; ");
                }
            }
            v
        })
        .collect()
}
