//! Base against head: the union of invariants and the weakenings (RG-ST24-4, 6).

use std::collections::BTreeSet;

use crate::facts::QName;
use crate::invariants::{Invariant, Invariants, Rule};
use crate::report::{Suspect, Violation, Weakened};

/// Head's invariants, then every base invariant that has no identical head copy; bypasses
/// likewise, one per (file, invariant).
pub fn union(base: &Invariants, head: &Invariants) -> Invariants {
    let mut out = head.clone();
    for b in &base.invariants {
        if !head.invariants.contains(b) {
            out.invariants.push(b.clone());
        }
    }
    for b in &base.bypasses {
        if !head
            .bypasses
            .iter()
            .any(|h| (&h.file, &h.invariant) == (&b.file, &b.invariant))
        {
            out.bypasses.push(b.clone());
        }
    }
    out
}

/// Every entry of `base` is covered by an entry of `head`.
fn covered(base: &[QName], head: &[QName]) -> bool {
    base.iter().all(|e| head.iter().any(|x| x.covers(e)))
}

/// True when `head` protects less than `base` does (same name).
pub fn loosened(base: &Invariant, head: &Invariant) -> bool {
    if !head.from.covers(&base.from) {
        return true;
    }
    match (&base.rule, &head.rule) {
        (Rule::Imports(b), Rule::Imports(h)) | (Rule::Calls(b), Rule::Calls(h)) => !covered(b, h),
        (
            Rule::Typed {
                words: bw,
                types: bt,
            },
            Rule::Typed {
                words: hw,
                types: ht,
            },
        ) => !bw.iter().all(|w| hw.contains(w)) || !covered(bt, ht),
        _ => true,
    }
}

/// Violations of `v_base` that `v_head` does not report, for `name`.
fn only_base(v_base: &[Violation], v_head: &[Violation], name: &str) -> usize {
    let key = |v: &Violation| (v.at.clone(), v.rule.clone(), v.found.clone());
    let head: BTreeSet<_> = v_head
        .iter()
        .filter(|v| v.invariant == name)
        .map(key)
        .collect();
    v_base
        .iter()
        .filter(|v| v.invariant == name)
        .filter(|v| !head.contains(&key(v)))
        .count()
}

/// The weakenings of `head` against `base`, sorted by (invariant, kind, detail). `v_base` and
/// `v_head` are the violations of each set alone; `suspect` is the union's.
pub fn weakened(
    base: &Invariants,
    head: &Invariants,
    v_base: &[Violation],
    v_head: &[Violation],
    suspect: &[Suspect],
) -> Vec<Weakened> {
    let mut out = Vec::new();
    for b in &base.invariants {
        let entry = |kind: &str, detail: &str, violations| Weakened {
            invariant: b.name.clone(),
            kind: kind.into(),
            detail: detail.into(),
            violations,
        };
        match head.invariants.iter().find(|h| h.name == b.name) {
            None => out.push(entry(
                "removed",
                "removed from .arbitre/invariants.toml; the base version still applies",
                only_base(v_base, v_head, &b.name),
            )),
            Some(h) => {
                if loosened(b, h) {
                    out.push(entry(
                        "loosened",
                        "loosened (scope narrowed / forbidden entries dropped / rule changed); the base version still applies",
                        only_base(v_base, v_head, &b.name),
                    ));
                }
                let from = b.from.to_string();
                if suspect
                    .iter()
                    .any(|s| s.invariant == b.name && s.no_code_matches == from)
                {
                    out.push(entry(
                        "scope_empty",
                        "matches no code any more (renamed or deleted?); the rule protects nothing",
                        0,
                    ));
                }
            }
        }
    }
    for h in &head.bypasses {
        if !base
            .bypasses
            .iter()
            .any(|b| (&b.file, &b.invariant) == (&h.file, &h.invariant))
        {
            out.push(Weakened {
                invariant: h.invariant.clone(),
                kind: "bypass_added".into(),
                detail: format!("bypass added for {}; check it by hand", h.file),
                violations: 0,
            });
        }
    }
    out.sort_by(|a, b| (&a.invariant, &a.kind, &a.detail).cmp(&(&b.invariant, &b.kind, &b.detail)));
    out
}
