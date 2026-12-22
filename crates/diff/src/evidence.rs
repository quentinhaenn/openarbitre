//! Evidence verification (ST-206 RG-ST206-36 to 38): nothing unverified is published.

use std::path::Path;

use crate::analyzers::rules::rule_ids;
use crate::blobs::Blobs;
use crate::checkout;
use crate::model::{Evidence, Limit, Observation, Ref, Side};

/// Port for the reference types git cannot check; B.1's wiring passes `|_| Ok(false)` (fail closed).
pub type Exists<'a> = &'a dyn Fn(&Ref) -> Result<bool, String>;

/// `Ok` when `r` verifies; else the drop code: `ref_absent`, `ref_unverifiable`, `ref_unreadable`, `ref_type_unknown`.
pub fn verify(root: &Path, r: &Ref, exists: Exists) -> Result<(), &'static str> {
    verify_in(&Blobs::new(root), r, exists)
}

fn verify_in(blobs: &Blobs, r: &Ref, exists: Exists) -> Result<(), &'static str> {
    let ok = match r.ty.as_str() {
        "git_blob" => blobs
            .commit(&r.revision)
            .is_some_and(|oid| blobs.regular(&oid, &r.id)),
        "git_commit" => {
            r.id.len() == 40
                && r.id.bytes().all(|c| c.is_ascii_hexdigit())
                && r.revision == r.id
                && checkout::has_commit(blobs.root(), &r.id)
        }
        "pr_revision" | "knowledge_revision" | "cycle_doc_revision" | "test_run"
        | "law_verdict" => {
            return match exists(r) {
                Ok(true) => Ok(()),
                Ok(false) => Err("ref_unverifiable"),
                Err(_) => Err("ref_unreadable"),
            };
        }
        _ => return Err("ref_type_unknown"),
    };
    if ok { Ok(()) } else { Err("ref_absent") }
}

/// Detail of the RG-38 failure of `e`'s range, if any.
fn range_failure(blobs: &Blobs, (base, head): (&str, &str), e: &Evidence) -> Option<&'static str> {
    let r = e.range.as_ref()?;
    let rev = if e.side == Some(Side::Old) {
        base
    } else {
        head
    };
    let path = e.path.as_deref().unwrap_or(&e.reference.id);
    let Some(text) = blobs.commit(rev).and_then(|oid| blobs.text(&oid, path)) else {
        return Some("past_end");
    };
    let lines: Vec<&str> = text.lines().collect();
    if r.start < 1 || r.start > r.end || r.end as usize > lines.len() {
        return Some("past_end");
    }
    let span = &lines[r.start as usize - 1..r.end as usize];
    let id = e
        .claim
        .lines()
        .find_map(|l| rule_ids(l).first().map(|(id, _)| *id))?;
    // exact id: `rule_ids` takes the longest id, so `RG-ST04-5` never matches `RG-ST04-5.2`.
    let found = span
        .iter()
        .any(|l| rule_ids(l).iter().any(|(f, _)| *f == id));
    (!found).then_some("identifier_absent")
}

/// Drops the evidence that does not verify or whose range fails RG-38; returns `(analyzer, limit)` per drop.
/// Limit text is `<observation id>: <detail>`; codes are the `verify` codes or `evidence_dropped` (`past_end`, `identifier_absent`).
pub fn filter(
    root: &Path,
    revs: (&str, &str),
    observations: &mut [Observation],
    exists: Exists,
) -> Vec<(String, Limit)> {
    filter_in(&Blobs::new(root), revs, observations, exists)
}

/// `filter` on the reads of a build.
pub(crate) fn filter_in(
    blobs: &Blobs,
    revs: (&str, &str),
    observations: &mut [Observation],
    exists: Exists,
) -> Vec<(String, Limit)> {
    let mut out = Vec::new();
    for o in observations {
        let (id, analyzer) = (o.id.clone(), o.analyzer.clone());
        o.evidence.retain(|e| {
            let (code, text) = match verify_in(blobs, &e.reference, exists) {
                Err(c) => (c, format!("{id}: {} {}", e.reference.ty, e.reference.id)),
                Ok(()) => match range_failure(blobs, revs, e) {
                    Some(d) => ("evidence_dropped", format!("{id}: {d}")),
                    None => return true,
                },
            };
            out.push((
                analyzer.clone(),
                Limit {
                    code: code.into(),
                    text,
                },
            ));
            false
        });
    }
    out
}
