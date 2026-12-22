//! Evidence revision and the hash of the declared sources (ST-207 wave 2, `02b_wave2.md` W2-D).

use std::collections::BTreeSet;

use anvil_core::Value;

use crate::account::digest;
use crate::compose::{Files, Inputs, at, floor_high, fragment, one_line};
use crate::declared::Declared;
use crate::model::{Decision, Range, Rationale, Side, Stmt};

pub(crate) fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn list<'a>(x: impl IntoIterator<Item = &'a String>) -> Value {
    Value::List(x.into_iter().map(|x| s(x)).collect())
}

/// Hash of the declared items for `context_revision`; `None` when there is none (D3).
pub fn sources(items: &[Declared]) -> Option<String> {
    let item = |d: &Declared| {
        Value::List(vec![
            s(d.source),
            s(d.role.as_str()),
            s(&d.reference.id),
            s(d.path.as_deref().unwrap_or("")),
            s(&d.text),
        ])
    };
    (!items.is_empty()).then(|| digest(Value::List(items.iter().map(item).collect())))
}

/// `(path, side, text)` of the cited fragments and the evidence, in file order, line numbers left out.
fn excerpts(i: &Inputs, d: &Decision) -> Result<Value, String> {
    let c = i.comparison;
    let mut files = Files::new(i.root);
    let mut read = |rev: &str, path: &str, r: Range| {
        files
            .span(rev, path, r)
            .ok_or_else(|| format!("unreadable: {path} at {rev}"))
    };
    let mut out = Vec::new();
    for id in &d.fragments {
        let (b, f) = fragment(c, id).ok_or_else(|| format!("unknown fragment {id}"))?;
        let (rev, path) = at(c, b, f.side);
        out.push((
            path.to_string(),
            f.side == Side::New,
            f.line,
            read(rev, path, one_line(f.line))?,
        ));
    }
    for e in &d.evidence {
        let path = e.path.as_deref().unwrap_or(&e.reference.id);
        let (line, text) = match e.range {
            Some(r) => (r.start, read(&e.reference.revision, path, r)?),
            None => (0, String::new()),
        };
        out.push((path.to_string(), e.side != Some(Side::Old), line, text));
    }
    out.sort();
    let entry = |(path, new, _, text): (String, bool, u32, String)| {
        Value::List(vec![s(&path), Value::Bool(new), s(&text)])
    };
    Ok(Value::List(out.into_iter().map(entry).collect()))
}

/// The text of the quote `x` cites.
pub(crate) fn quote(x: &Stmt) -> Option<&String> {
    match &x.source {
        Some(Value::Object(m)) => match m.get("quote") {
            Some(Value::Str(q)) => Some(q),
            _ => None,
        },
        _ => None,
    }
}

/// Quotes `d` cites, sources on its files and the PR body.
fn rationales(i: &Inputs, d: &Decision) -> Value {
    let rationale = match &d.rationale {
        Rationale::Stmt(x) => Some(x),
        Rationale::Unknown => None,
    };
    let cited = [&d.before, &d.after]
        .into_iter()
        .chain(rationale)
        .chain(&d.risks)
        .filter_map(quote);
    let files: BTreeSet<&str> = d
        .fragments
        .iter()
        .filter_map(|id| Some(fragment(i.comparison, id)?.0.path.as_str()))
        .collect();
    let near = i
        .sources
        .items
        .iter()
        .filter(|x| x.source == "pr_body" || x.path.as_deref().is_some_and(|p| files.contains(p)))
        .map(|x| &x.text);
    list(cited.chain(near).collect::<BTreeSet<_>>())
}

/// What the evidence revision is made of, by name, in the order it is hashed.
pub fn parts(i: &Inputs, d: &Decision) -> Result<Vec<(&'static str, Value)>, String> {
    let sorted = |v: &[String]| list(v.iter().collect::<BTreeSet<_>>());
    Ok(vec![
        ("text", excerpts(i, d)?),
        ("callers", sorted(&d.impact.callers)),
        ("tests", sorted(&d.impact.tests)),
        ("guarantees", Value::List(d.guarantees.clone())),
        ("full_zone", Value::Bool(floor_high(i, &d.fragments))),
        ("sources", rationales(i, d)),
    ])
}

/// Evidence revision of `d` against `i` (D1); `Err` when a cited text cannot be read.
pub fn evidence(i: &Inputs, d: &Decision) -> Result<String, String> {
    let values = parts(i, d)?.into_iter().map(|p| p.1);
    Ok(digest(Value::List(values.collect())))
}
