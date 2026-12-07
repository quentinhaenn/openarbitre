//! The pure check: matching, verdict, suspect, unreadable, bypass, not checked (RG-ST22-2.3 to 3.4).

use std::collections::{BTreeMap, BTreeSet};

use crate::facts::{Extraction, Location, QName, Reader, Reference, Scope, Snapshot};
use crate::invariants::{self, Bypass, Invariant, Invariants, Issue, Rule};
use crate::report::{Bypassed, Report, Suspect, UnreadableEntry, Violation};

/// Extensions of languages no reader handles (RG-ST22-3.2, D-5).
pub const KNOWN: &[&str] = &[
    "py", "pyi", "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "go", "java", "kt", "kts",
    "scala", "rb", "php", "cs", "fs", "swift", "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "m",
    "mm", "dart", "ex", "exs", "erl", "hs", "ml", "lua", "r", "jl", "zig", "clj", "cljs",
];

/// Parses the invariants text. `Ok(None)`: nothing declared (absent, empty, zero invariants).
pub fn prepare(
    text: Option<&str>,
    readers: &[&dyn Reader],
) -> Result<Option<Invariants>, Vec<Issue>> {
    let Some(text) = text else { return Ok(None) };
    let inv = invariants::parse(text, readers)?;
    Ok((!inv.invariants.is_empty()).then_some(inv))
}

/// The report when nothing is declared (RG-ST22-3.1).
pub fn nothing_declared() -> Report {
    Report {
        note: Some("no invariant declared; write them in .arbitre/invariants.toml".into()),
        ..Report::default()
    }
}

/// `prepare` then `run`; nothing declared reads no file (RG-ST22-3.1).
pub fn check_snapshot(
    snapshot: &Snapshot,
    invariants: Option<&str>,
    readers: &[&dyn Reader],
) -> Result<Report, Vec<Issue>> {
    Ok(match prepare(invariants, readers)? {
        Some(inv) => run(&inv, snapshot, readers),
        None => nothing_declared(),
    })
}

fn in_scope(scope: &Scope, inv: &Invariant) -> bool {
    match scope {
        Scope::Module(m) => inv.from.covers(m) || m.covers(&inv.from),
        Scope::AnyOfLanguage(l) => inv.from.lang == *l,
    }
}

fn extension(path: &str) -> Option<&str> {
    path.rsplit('/').next()?.rsplit_once('.').map(|(_, e)| e)
}

/// The report for declared `invariants` on `snapshot`.
pub fn run(invariants: &Invariants, snapshot: &Snapshot, readers: &[&dyn Reader]) -> Report {
    let mut all = Extraction::default();
    for r in readers {
        let e = r.read(snapshot);
        all.modules.extend(e.modules);
        all.references.extend(e.references);
        all.calls.extend(e.calls);
        all.typed.extend(e.typed);
        all.unreadable.extend(e.unreadable);
        all.not_checked.extend(e.not_checked);
        all.checked.extend(e.checked);
    }
    let (unreadable, bypassed) = unreadable_and_bypassed(invariants, &all, snapshot);
    let mut not_checked: BTreeSet<String> = all.not_checked.iter().cloned().collect();
    not_checked.extend(
        snapshot
            .paths
            .iter()
            .filter(|p| extension(p).is_some_and(|e| KNOWN.contains(&e)))
            .filter(|p| !readers.iter().any(|r| r.handles(p)))
            .cloned(),
    );
    Report {
        bypassed,
        bypasses: invariants.bypasses.len(),
        checked_files: all.checked.len(),
        invariants: invariants.invariants.len(),
        note: None,
        not_checked: not_checked.into_iter().collect(),
        suspect: suspect(invariants, &all.modules),
        unreadable,
        violations: violations(invariants, &all),
    }
}

fn violations(invariants: &Invariants, all: &Extraction) -> Vec<Violation> {
    // (at, invariant, rule, found, from, description): the set dedups and orders.
    let mut found: BTreeSet<(Location, String, &str, String, String, String)> = BTreeSet::new();
    for i in &invariants.invariants {
        let mut add = |at: &Location, rule, what: String, from: &QName| {
            found.insert((
                at.clone(),
                i.name.clone(),
                rule,
                what,
                from.to_string(),
                i.description.clone(),
            ));
        };
        match &i.rule {
            Rule::Imports(list) => hits(i, list, &all.references, |r| {
                add(&r.at, "never_imports", r.target.to_string(), &r.from)
            }),
            Rule::Calls(list) => hits(i, list, &all.calls, |r| {
                add(&r.at, "never_calls", r.target.to_string(), &r.from)
            }),
            Rule::Typed { words, types } => {
                for t in &all.typed {
                    let named = t
                        .name
                        .split('_')
                        .any(|w| words.contains(&w.to_ascii_lowercase()));
                    if i.from.covers(&t.from) && named && types.iter().any(|e| e.covers(&t.ty)) {
                        add(
                            &t.at,
                            "never_typed_as",
                            format!("{} is {}", t.name, t.ty),
                            &t.from,
                        );
                    }
                }
            }
        }
    }
    found
        .into_iter()
        .map(
            |(at, invariant, rule, found, from, description)| Violation {
                at: at.to_string(),
                description,
                from,
                imports: (rule == "never_imports").then(|| found.clone()),
                found,
                invariant,
                rule: rule.to_string(),
            },
        )
        .collect()
}

/// `each` on the references inside `inv.from` whose target a `list` entry covers.
fn hits(inv: &Invariant, list: &[QName], refs: &[Reference], mut each: impl FnMut(&Reference)) {
    for r in refs {
        if inv.from.covers(&r.from) && list.iter().any(|e| e.covers(&r.target)) {
            each(r);
        }
    }
}

fn suspect(invariants: &Invariants, modules: &[QName]) -> Vec<Suspect> {
    let mut out: Vec<Suspect> = invariants
        .invariants
        .iter()
        .filter(|i| !modules.iter().any(|m| i.from.covers(m)))
        .map(|i| Suspect {
            invariant: i.name.clone(),
            no_code_matches: i.from.to_string(),
        })
        .collect();
    out.sort_by(|a, b| a.invariant.cmp(&b.invariant));
    out
}

const NEXT_STEP: &str = "check the file by hand, then add a [[bypass]] for this file and invariant in .arbitre/invariants.toml";

fn unreadable_and_bypassed(
    invariants: &Invariants,
    all: &Extraction,
    snapshot: &Snapshot,
) -> (Vec<UnreadableEntry>, Vec<Bypassed>) {
    // First error (lowest location) per (file, invariant).
    let mut pairs: BTreeMap<(String, String), (Location, String)> = BTreeMap::new();
    for u in &all.unreadable {
        for i in invariants
            .invariants
            .iter()
            .filter(|i| in_scope(&u.scope, i))
        {
            let key = (u.path.clone(), i.name.clone());
            let cand = (u.at.clone(), u.detail.clone());
            if pairs.get(&key).is_none_or(|old| cand.0 < old.0) {
                pairs.insert(key, cand);
            }
        }
    }
    let mut bypassed: Vec<Bypassed> = Vec::new();
    for b in &invariants.bypasses {
        let problem = match pairs.remove(&(b.file.clone(), b.invariant.clone())) {
            Some((at, detail)) => format!("{at}: {detail}"),
            None => stale(b, invariants, all, snapshot),
        };
        bypassed.push(Bypassed {
            file: b.file.clone(),
            invariant: b.invariant.clone(),
            problem,
            reason: b.reason.clone(),
        });
    }
    bypassed.sort_by(|a, b| (&a.file, &a.invariant).cmp(&(&b.file, &b.invariant)));
    let unreadable = pairs
        .into_iter()
        .map(|((_, invariant), (at, detail))| UnreadableEntry {
            at: at.to_string(),
            invariant,
            problem: format!("{detail}; {NEXT_STEP}"),
        })
        .collect();
    (unreadable, bypassed)
}

/// Why a bypass lifts nothing (RG-ST22-3.4).
fn stale(b: &Bypass, invariants: &Invariants, all: &Extraction, snapshot: &Snapshot) -> String {
    let inv = invariants.invariants.iter().find(|i| i.name == b.invariant);
    let scope = all
        .checked
        .iter()
        .find(|(p, _)| *p == b.file)
        .map(|(_, s)| s);
    let msg = if !snapshot.paths.contains(&b.file) {
        "file not found"
    } else if !scope.zip(inv).is_some_and(|(s, i)| in_scope(s, i)) {
        "file is not in this invariant's scope"
    } else {
        "the file now reads fully; this bypass can be removed"
    };
    format!("none: {msg}")
}
