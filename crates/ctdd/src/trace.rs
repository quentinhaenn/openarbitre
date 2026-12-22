//! Traceability and drift (lang 9.1, pass 5; L-25).
use crate::{
    ast::Law,
    canon::rule_hash,
    check::Severity,
    diag::{Diagnostic, Source},
    spec::Spec,
    symbols::{Report, Symbols},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone)]
pub struct LawFile {
    pub path: String,
    pub law: Law,
}

/// A story task: its line in the sheet and the ids of its `- Rules:` bullet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub line: u32,
    pub rules: Vec<String>,
}

pub struct Input<'a> {
    /// Every `laws/*.law` of the project, sorted by path.
    pub laws: &'a [LawFile],
    pub syms: &'a dyn Symbols,
    /// The committed `.spec` files (drift).
    pub committed: &'a [Spec],
    /// The `.spec` files at the story's base (planning).
    pub base: &'a [Spec],
    /// `None`: no story sheet, no planning check.
    pub tasks: Option<&'a [Task]>,
    /// `no_check` is an error once the skeleton phase is done, a warning before.
    pub phase_skeleton_done: bool,
}

const PREFIXES: [&str; 7] = ["INV-", "REF-", "POL-", "TR-", "TMP-", "PROP-", "DEG-"];

/// A law id (`REF-04`), not a legacy `RG-` id.
pub fn is_law_id(id: &str) -> bool {
    PREFIXES.iter().any(|p| id.starts_with(p))
}

/// Codes: `duplicate_id`, `no_check`, `unknown_rule_tag`, `rule_not_planned`, `unknown_rule`, `spec_drift`.
pub fn check(input: &Input) -> Vec<Report> {
    let mut out = Vec::new();
    let mut rep = |sev, file: &str, line, code, message: String| {
        out.push(Report {
            severity: sev,
            file: file.to_string(),
            diag: Diagnostic {
                severity: sev,
                ..Diagnostic::at(Source::Trace, code, line, 1, message).in_file(file)
            },
        });
    };
    let tests = input.syms.tagged_tests();
    let mut ids: BTreeMap<&str, (&str, u32)> = BTreeMap::new();
    for f in input.laws {
        for r in &f.law.rules {
            if let Some((file, line)) = ids.insert(&r.id, (&f.path, r.line)) {
                let m = format!(
                    "`{}` is defined in {file}:{line} and {}:{}",
                    r.id, f.path, r.line
                );
                rep(Severity::Error, &f.path, r.line, "duplicate_id", m);
            }
        }
    }
    let no_check = if input.phase_skeleton_done {
        Severity::Error
    } else {
        Severity::Warning
    };
    for f in input.laws {
        for r in &f.law.rules {
            if !tests.iter().any(|t| t.tags.contains(&r.id)) {
                let m = format!("rule {} has no tagged test", r.id);
                rep(no_check, &f.path, r.line, "no_check", m);
            }
        }
    }
    for t in &tests {
        for tag in t.tags.iter().filter(|g| is_law_id(g)) {
            if !ids.contains_key(tag.as_str()) {
                let m = format!("test {} is tagged {tag}, which is no rule", t.id);
                rep(Severity::Error, "", 0, "unknown_rule_tag", m);
            }
        }
    }
    if let Some(tasks) = input.tasks {
        let mut planned: BTreeSet<&str> = BTreeSet::new();
        for t in tasks {
            for id in t.rules.iter().filter(|i| is_law_id(i)) {
                planned.insert(id);
                if !ids.contains_key(id.as_str()) {
                    let m = format!("the task cites {id}, which is no rule");
                    rep(Severity::Error, "", t.line, "unknown_rule", m);
                }
            }
        }
        for f in input.laws {
            let base = input.base.iter().find(|s| s.domain == f.law.domain);
            for r in &f.law.rules {
                let old = base.and_then(|s| s.rules.iter().find(|x| x.id == r.id));
                let moved = old.is_none_or(|x| x.hash != rule_hash(r));
                if moved && !planned.contains(r.id.as_str()) {
                    let what = if old.is_some() { "changed" } else { "new" };
                    let m = format!("rule {} is {what} and no task cites it", r.id);
                    rep(Severity::Error, &f.path, r.line, "rule_not_planned", m);
                }
            }
        }
    }
    for f in input.laws {
        let Some(spec) = input.committed.iter().find(|s| s.domain == f.law.domain) else {
            continue;
        };
        // A `\rigor` change moves every rule's minimum (ST-209 T-18).
        let rigor = (spec.rigor != f.law.rigor).then(|| {
            format!(
                ": \\rigor changed from {:?} to {:?}",
                spec.rigor, f.law.rigor
            )
        });
        for r in &f.law.rules {
            if rigor.is_some()
                || spec
                    .rules
                    .iter()
                    .find(|x| x.id == r.id)
                    .is_none_or(|x| x.hash != rule_hash(r))
            {
                let why = rigor.as_deref().unwrap_or("");
                let m = format!(
                    "rule {} differs from the committed .spec{why}; compile again",
                    r.id
                );
                rep(Severity::Error, &f.path, r.line, "spec_drift", m);
            }
        }
        for x in &spec.rules {
            if !f.law.rules.iter().any(|r| r.id == x.id) {
                let m = format!("rule {} is in the committed .spec but not in the law", x.id);
                rep(Severity::Error, &f.path, 1, "spec_drift", m);
            }
        }
    }
    out
}
