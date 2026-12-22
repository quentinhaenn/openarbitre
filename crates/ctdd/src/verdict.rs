//! One verdict per rule from the spec, the hit records and the test outcomes (lang 9.2, L-11, L-24).
use crate::{
    ast::Rigor,
    check::Severity,
    diag::{Diagnostic, Source},
    facts::Explored,
    spec::Spec,
};
use alloc::{collections::BTreeSet, format, string::String, vec::Vec};

/// Where the hit lines are written, repo-relative.
const HITS_FILE: &str = "target/law-hits/hits.tsv";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Call,
    Hit,
    Example,
}

/// A parsed hit line: `call<TAB>id`, `hit<TAB>id<TAB>case-key`, `example<TAB>id<TAB>index`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub line: Line,
    pub id: String,
    /// Set for `Example` lines.
    pub example: Option<usize>,
    /// Set for `Hit` lines: the case key (RG-209-3).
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
    /// Distinct case keys of the rule; `Some` for `Pass` and `Vacuous` (RG-209-4).
    pub cases: Option<usize>,
    pub minimum: Option<usize>,
    /// Number of the rule's `\checks` for which an outcome was found (RG-209-35).
    pub tests: usize,
    /// 0-based indexes of the `\example`s no test read (RG-209-5).
    pub examples_unread: Vec<usize>,
}

/// The four words of a guarantee, never merged (RG-209-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// `passed`, `failed` or `not_run`.
    pub test_passed: &'static str,
    pub rule_exercised: Exercised,
    pub model_checked: Explored,
    /// Always `none`.
    pub proof: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercised {
    /// `met`, `below_minimum` or `not_measured`.
    pub state: &'static str,
    pub cases: Option<usize>,
    pub minimum: Option<usize>,
    pub examples_unread: Vec<usize>,
    /// `14 distinct cases reported by tests, minimum 10`; empty when not measured.
    pub text: String,
}

/// Pure map of a verdict and the domain's exploration to the four words.
pub fn guarantee(v: &Verdict, explored: &Explored) -> Words {
    let test_passed = match v.kind {
        Kind::Pass | Kind::Vacuous => "passed",
        Kind::Fail => "failed",
        Kind::Missing => "not_run",
        Kind::Drift if v.tests > 0 => "passed",
        Kind::Drift => "not_run",
    };
    let state = match v.kind {
        Kind::Pass => "met",
        Kind::Vacuous => "below_minimum",
        _ => "not_measured",
    };
    let measured = state != "not_measured";
    let (cases, minimum) = if measured {
        (v.cases, v.minimum)
    } else {
        (None, None)
    };
    let text = match (cases, minimum) {
        (Some(n), Some(m)) => format!(
            "{n} distinct case{} reported by tests, minimum {m}",
            if n == 1 { "" } else { "s" }
        ),
        _ => String::new(),
    };
    Words {
        test_passed,
        rule_exercised: Exercised {
            state,
            cases,
            minimum,
            examples_unread: v.examples_unread.clone(),
            text,
        },
        model_checked: explored.clone(),
        proof: "none",
    }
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
                Some((Line::Hit, id, None, Some(*key)))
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
                case: case.map(String::from),
            }),
            None => {
                let mut d = Diagnostic::at(
                    Source::Verdict,
                    "record_malformed",
                    u32::try_from(i + 1).unwrap_or(u32::MAX),
                    1,
                    String::from("not a hit record"),
                )
                .in_file(HITS_FILE);
                d.severity = Severity::Warning;
                diags.push(d);
            }
        }
    }
    (out, diags)
}

/// One verdict per rule of `spec`, in rule order, then a `Drift` row per drifted id the spec lacks.
pub fn verdicts(
    spec: &Spec,
    records: &[Record],
    outcomes: &[Outcome],
    drift: &[String],
) -> Vec<Verdict> {
    let mut rows: Vec<Verdict> = spec
        .rules
        .iter()
        .map(|rule| {
            let mut v = row(&rule.id, Kind::Pass, String::new());
            v.tests = rule
                .checks
                .iter()
                .filter(|c| outcomes.iter().any(|o| &o.test == *c))
                .count();
            let failed = outcomes
                .iter()
                .find(|o| !o.passed && rule.checks.contains(&o.test));
            let absent = rule
                .checks
                .iter()
                .filter(|c| !outcomes.iter().any(|o| &o.test == *c))
                .min();
            if let Some(o) = failed {
                v.kind = Kind::Fail;
                v.detail = o.test.clone();
            } else if rule.checks.is_empty() {
                v.kind = Kind::Missing;
                v.detail = String::from("no tagged test");
            } else if let Some(c) = absent {
                v.kind = Kind::Missing;
                v.detail = format!("check {c} did not run");
            } else if drift.contains(&rule.id) {
                v.kind = Kind::Drift;
                v.detail = String::from("differs from the .spec; compile again");
            } else {
                let mine = records.iter().filter(|r| r.id == rule.id);
                let keys: BTreeSet<&str> = mine
                    .clone()
                    .filter(|r| r.line == Line::Hit)
                    .filter_map(|r| r.case.as_deref())
                    .collect();
                let hits = keys.len();
                let min = usize::try_from(rule.min_activations).unwrap_or(usize::MAX);
                v.cases = Some(hits);
                v.minimum = Some(min);
                v.examples_unread = (0..rule.examples.len())
                    .filter(|i| !mine.clone().any(|r| r.example == Some(*i)))
                    .collect();
                let mut why: Vec<String> = Vec::new();
                if hits < min {
                    why.push(format!("{hits} of {min}"));
                }
                why.extend(
                    v.examples_unread
                        .iter()
                        .map(|i| format!("example {i} never read")),
                );
                if why.is_empty() {
                    v.detail = format!("{hits} distinct cases");
                    v.blocking = false;
                } else {
                    v.kind = Kind::Vacuous;
                    v.blocking = spec.rigor == Rigor::Full;
                    v.detail = why.join("; ");
                }
            }
            v
        })
        .collect();
    for id in drift {
        if !rows.iter().any(|r| &r.rule == id) {
            rows.push(row(
                id,
                Kind::Drift,
                String::from("rule not in the .spec; compile again"),
            ));
        }
    }
    rows
}

fn row(id: &str, kind: Kind, detail: String) -> Verdict {
    Verdict {
        rule: String::from(id),
        kind,
        blocking: true,
        detail,
        cases: None,
        minimum: None,
        tests: 0,
        examples_unread: Vec::new(),
    }
}
