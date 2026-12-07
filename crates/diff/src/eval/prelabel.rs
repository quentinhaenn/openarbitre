//! Verifier violations of a case's head, written into its generated region (RG-ST25-9). Local only.

use std::path::Path;

use super::case::{VIOLATIONS_BEGIN, VIOLATIONS_END, Violation};
use crate::facts::Reader;
use crate::{prepare, readers, repo, run};

/// The violations the invariants text finds on the checkout at `root`, sorted; none when it declares none.
pub fn violations_of(root: &Path, invariants_text: &str) -> Result<Vec<Violation>, String> {
    let owned = readers();
    let rs: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let prepared = prepare(Some(invariants_text), &rs).map_err(|issues| {
        let texts: Vec<String> = issues.iter().map(|i| i.to_string()).collect();
        texts.join("; ")
    })?;
    let Some(inv) = prepared else {
        return Ok(Vec::new());
    };
    let paths = repo::list(root).map_err(|e| e.message().to_string())?;
    let report = run(&inv, &repo::snapshot(root, paths), &rs);
    let mut out: Vec<Violation> = report
        .violations
        .iter()
        .filter_map(|v| {
            let mut parts = v.at.rsplitn(3, ':');
            parts.next()?; // column
            let line = parts.next()?.parse().ok()?;
            Some(Violation {
                file: parts.next()?.to_string(),
                line,
                invariant: v.invariant.clone(),
            })
        })
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Byte offset of the line equal to `marker`.
fn line_start(text: &str, marker: &str) -> Option<usize> {
    let mut off = 0;
    for l in text.split_inclusive('\n') {
        if l.trim_end_matches('\n') == marker {
            return Some(off);
        }
        off += l.len();
    }
    None
}

/// `case_text` with its generated region replaced by `violations`; every other byte is kept.
pub fn with_violations(case_text: &str, violations: &[Violation]) -> Result<String, String> {
    let (Some(begin), Some(end)) = (
        line_start(case_text, VIOLATIONS_BEGIN),
        line_start(case_text, VIOLATIONS_END),
    ) else {
        return Err("no generated violations region".into());
    };
    if end < begin {
        return Err("the end marker of the violations region comes first".into());
    }
    let mut region = format!("{VIOLATIONS_BEGIN}\n");
    for v in violations {
        region += &format!(
            "[[violation]]\ninvariant = {}\nfile = {}\nline = {}\n",
            quoted(&v.invariant),
            quoted(&v.file),
            v.line
        );
    }
    Ok(format!(
        "{}{region}{}",
        &case_text[..begin],
        &case_text[end..]
    ))
}
