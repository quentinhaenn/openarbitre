//! Facts of a law for `law.status` v2 and `law.check` (RG-209-20..30): projections over the existing passes.
use crate::{
    ast::{Law, Rule},
    check::{Exploration, Severity, explore},
    diag::{Diagnostic, Pos, Range, Source},
    examples::{Example, of_rule},
    lex::{Kw, Tok, lex},
    parse::parse,
    resolve::{Status, resolve},
    revision::sha256_hex,
    sort::{Sorts, infer},
    spec::{Spec, build, print},
    symbols::Symbols,
    trace::{self, LawFile},
};
use alloc::{format, string::String, vec, vec::Vec};

/// Exactly one of the two per domain (RG-209-20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Explored {
    Explored {
        states: u64,
        bound: u32,
    },
    /// `parse_error`, `no_state_rules`, `no_initial` or `state_space_too_large`.
    Not(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolves {
    pub term: String,
    pub ids: Vec<String>,
    /// `exact`, `ambiguous` or `missing`.
    pub status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleFacts {
    pub id: String,
    pub hash: String,
    pub range: Option<Range>,
    pub resolves: Vec<Resolves>,
    pub checks: Vec<String>,
    pub examples: Vec<Example>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftResult {
    pub diagnostics: Vec<Diagnostic>,
    pub law_hash: String,
    /// `""` when the draft does not parse.
    pub spec_hash: String,
    pub explored: Explored,
    pub rules: Vec<RuleFacts>,
}

/// `None` law: the text did not parse (RG-209-20).
pub fn explored(law: Option<&Law>, exp: Option<&Exploration>) -> Explored {
    let (Some(_), Some(exp)) = (law, exp) else {
        return Explored::Not("parse_error");
    };
    let found = |code| exp.findings.iter().any(|f| f.code == code);
    if found("state_space_too_large") {
        Explored::Not("state_space_too_large")
    } else if found("not_explored") {
        Explored::Not("no_initial")
    } else if exp.reached.is_empty() {
        Explored::Not("no_state_rules")
    } else {
        Explored::Explored {
            states: exp.reached.iter().map(|&n| n as u64).sum(),
            bound: u32::try_from(exp.reached.len() - 1).unwrap_or(u32::MAX),
        }
    }
}

/// One entry per rule of the law as compiled now in memory, in id order; never read from the committed `.spec` (RG-209-22, -23).
pub fn rule_facts(
    law: &Law,
    sorts: &Sorts,
    syms: &dyn Symbols,
    exp: &Exploration,
) -> Vec<RuleFacts> {
    facts_of(law, sorts, syms, &build(law, sorts, syms, exp))
}

fn facts_of(law: &Law, sorts: &Sorts, syms: &dyn Symbols, spec: &Spec) -> Vec<RuleFacts> {
    // Same stable order as `spec.rules`.
    let mut rules: Vec<&Rule> = law.rules.iter().collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    rules
        .into_iter()
        .zip(&spec.rules)
        .map(|(rule, compiled)| {
            let one = Law {
                rules: vec![rule.clone()],
                ..law.clone()
            };
            let resolves = resolve(&one, sorts, syms, true)
                .resolutions
                .into_iter()
                .map(|r| Resolves {
                    term: r.term,
                    ids: r.ids,
                    status: match r.status {
                        Status::Exact => "exact",
                        Status::Ambiguous => "ambiguous",
                        Status::Missing => "missing",
                    },
                })
                .collect();
            RuleFacts {
                id: compiled.id.clone(),
                hash: compiled.hash.clone(),
                range: Some(Range {
                    start: Pos {
                        line: rule.line,
                        col: rule.col,
                    },
                    end: Pos {
                        line: rule.end.0,
                        col: rule.end.1,
                    },
                }),
                resolves,
                checks: compiled.checks.clone(),
                examples: of_rule(rule),
            }
        })
        .collect()
}

/// Compiles `text` as `laws/<domain>.law` against `syms`; `others` are `(domain, law text)` of the other laws; `spec_drift` is not raised (RG-209-25, -26).
pub fn draft(
    domain: &str,
    text: &str,
    syms: &dyn Symbols,
    others: &[(String, String)],
) -> DraftResult {
    let file = format!("laws/{domain}.law");
    let law_hash = sha256_hex(text.as_bytes());
    let (law, mut diagnostics) = parse(text);
    if !diagnostics.is_empty() {
        return DraftResult {
            diagnostics: diagnostics.into_iter().map(|d| d.in_file(&file)).collect(),
            law_hash,
            spec_hash: String::new(),
            explored: explored(None, None),
            rules: Vec::new(),
        };
    }
    if law.domain != domain {
        diagnostics.extend(mismatch(domain, text, &law.domain));
    }
    let (sorts, sort_diags) = infer(&law);
    diagnostics.extend(sort_diags);
    let exp = explore(&law, &sorts);
    diagnostics.extend(
        exp.findings
            .iter()
            .filter(|f| f.severity != Severity::Note)
            .map(|f| f.to_diagnostic(&law)),
    );
    diagnostics.extend(
        resolve(&law, &sorts, syms, true)
            .reports
            .into_iter()
            .map(|r| r.diag),
    );
    // The draft goes last: a rule id already taken is reported on it.
    let mut laws: Vec<LawFile> = Vec::new();
    // Parse diagnostics of the other laws, under their own file (RG-209-25).
    let mut elsewhere = Vec::new();
    for (d, t) in others {
        let path = format!("laws/{d}.law");
        let (law, diags) = parse(t);
        if diags.is_empty() {
            laws.push(LawFile { path, law });
        } else {
            elsewhere.extend(diags.into_iter().map(|x| x.in_file(&path)));
        }
    }
    laws.push(LawFile {
        path: file.clone(),
        law: law.clone(),
    });
    let traced = trace::check(&trace::Input {
        laws: &laws,
        syms,
        committed: &[],
        base: &[],
        tasks: None,
        phase_skeleton_done: false,
    });
    diagnostics.extend(
        traced
            .into_iter()
            .filter(|r| r.file == file)
            .map(|r| r.diag),
    );
    let spec = build(&law, &sorts, syms, &exp);
    DraftResult {
        diagnostics: diagnostics
            .into_iter()
            .map(|d| d.in_file(&file))
            .chain(elsewhere)
            .collect(),
        law_hash,
        spec_hash: sha256_hex(print(&spec).as_bytes()),
        explored: explored(Some(&law), Some(&exp)),
        rules: facts_of(&law, &sorts, syms, &spec),
    }
}

/// `domain_mismatch` on the `\domain` term (RG-209-26).
pub fn mismatch(domain: &str, text: &str, written: &str) -> Option<Diagnostic> {
    let (toks, _) = lex(text);
    let at = &toks
        .windows(2)
        .find(|w| w[0].kind == Tok::Keyword(Kw::Domain))?[1];
    let mut d = Diagnostic::at(
        Source::Parse,
        "domain_mismatch",
        at.line,
        at.col,
        format!("the law is domain `{written}`, not `{domain}`"),
    );
    let end = u32::try_from(written.chars().count()).unwrap_or(u32::MAX);
    d.range = d.range.map(|mut r| {
        r.end.col = at.col.saturating_add(end).saturating_sub(1);
        r
    });
    Some(d)
}
