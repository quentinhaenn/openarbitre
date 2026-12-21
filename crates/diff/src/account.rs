//! `account` and the deterministic profile (ST-206 RG-ST206-40, 41): pure over a comparison.

use std::collections::{BTreeMap, BTreeSet};

use crate::comparison::Versions;
use crate::model::{
    Attributions, BlockCounts, Comparison, Decision, FragmentCounts, Impact, Observation,
    Qualification, Rationale, Report, Residuals, Review, Stmt,
};
use crate::zones::{Zone, Zones, zone_of};

/// What `account` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub attributions: Attributions,
    pub block_states: BTreeMap<String, String>,
    pub residuals: Residuals,
    pub unaddressed: Vec<String>,
}

fn attribute<'a>(
    decisions: &'a [Decision],
    ids: impl Fn(&'a Decision) -> &'a [String],
) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in decisions {
        for id in ids(d) {
            m.entry(id.clone()).or_default().push(d.id.clone());
        }
    }
    for v in m.values_mut() {
        v.sort();
        v.dedup();
    }
    m
}

pub fn account(c: &Comparison, decisions: &[Decision]) -> Account {
    let attributions = Attributions {
        fragments: attribute(decisions, |d| &d.fragments),
        observations: attribute(decisions, |d| &d.observations),
    };
    let mut frags = FragmentCounts {
        total: 0,
        cited: 0,
        mechanical: 0,
        uncited: 0,
    };
    let mut blocks = BlockCounts {
        explained: 0,
        partial: 0,
        unexplained: 0,
        mechanical: 0,
    };
    let mut block_states = BTreeMap::new();
    for b in &c.blocks {
        let n = b.fragments.len() as u32;
        let hits = b
            .fragments
            .iter()
            .filter(|f| attributions.fragments.contains_key(&f.id))
            .count() as u32;
        frags.total += n;
        let state = if b.mechanical.is_some() {
            frags.mechanical += n;
            blocks.mechanical += 1;
            "mechanical"
        } else {
            frags.cited += hits;
            frags.uncited += n - hits;
            if hits == 0 {
                blocks.unexplained += 1;
                "unexplained"
            } else if hits == n {
                blocks.explained += 1;
                "explained"
            } else {
                blocks.partial += 1;
                "partial"
            }
        };
        block_states.insert(b.occurrence.clone(), state.to_string());
    }
    let unaddressed = c
        .observations
        .iter()
        .filter(|o| !attributions.observations.contains_key(&o.id))
        .map(|o| o.id.clone())
        .collect();
    Account {
        attributions,
        block_states,
        residuals: Residuals {
            fragments: frags,
            blocks,
        },
        unaddressed,
    }
}

fn category(kind: &str) -> &'static str {
    match kind {
        "dependency" | "public-api" | "module" => "architecture",
        "migration" => "data",
        _ => "operational",
    }
}

/// Sorted, deduped `claim`s of the evidence of the `impact` observation `id`.
fn claims(c: &Comparison, id: &str) -> Vec<String> {
    let set: BTreeSet<&str> = c
        .observations
        .iter()
        .filter(|o| o.analyzer == "impact" && o.id == id)
        .flat_map(|o| o.evidence.iter().map(|e| e.claim.as_str()))
        .collect();
    set.into_iter().map(String::from).collect()
}

fn decide(c: &Comparison, zones: &Zones, o: &Observation) -> Decision {
    let frags: Vec<_> = c
        .blocks
        .iter()
        .flat_map(|b| b.fragments.iter().map(move |f| (b, f)))
        .filter(|(_, f)| o.fragments.contains(&f.id))
        .collect();
    let high = frags
        .iter()
        .any(|(b, _)| zone_of(&b.path, zones) == Zone::Full);
    let symbols: Vec<String> = frags
        .iter()
        .filter_map(|(_, f)| f.symbol.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut impact = Impact::default();
    for s in &symbols {
        impact.callers.extend(claims(c, &format!("o-callers-{s}")));
        impact.tests.extend(claims(c, &format!("o-tests-{s}")));
    }
    for v in [&mut impact.callers, &mut impact.tests] {
        v.sort();
        v.dedup();
    }
    Decision {
        id: format!("d-{}", o.id),
        evidence_revision: None,
        review_revision: None,
        category: category(&o.kind).into(),
        importance: if high { "high" } else { "normal" }.into(),
        before: Stmt {
            text: String::new(),
            basis: "observed".into(),
            source: None,
            support: vec![],
        },
        after: Stmt {
            text: o.text.clone(),
            basis: "observed".into(),
            source: None,
            support: vec![Qualification {
                kind: "observed".into(),
                scope: "analyzer structural".into(),
                reference: None,
            }],
        },
        rationale: Rationale::Unknown,
        alternatives: vec![],
        risks: vec![],
        questions: vec![],
        symbols,
        users: None,
        fragments: o.fragments.clone(),
        observations: vec![o.id.clone()],
        evidence: o.evidence.clone(),
        guarantees: vec![],
        impact,
        review: Review {
            state: "to_review".into(),
            rest: BTreeMap::new(),
        },
    }
}

/// One decision per `structural` observation (RG-41); `high` iff a fragment's file is in a `Full` zone of `zones`.
pub fn deterministic(c: &Comparison, zones: &Zones) -> Vec<Decision> {
    c.observations
        .iter()
        .filter(|o| o.analyzer == "structural")
        .map(|o| decide(c, zones, o))
        .collect()
}

/// The PR a report is about (RG-42): `repo` as typed in `owner/repo`, the PR number, the requested base ref name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrContext {
    pub repo: String,
    pub pr: u32,
    pub requested_ref: String,
}

/// `hex(sha256(encode({"base_ref", "profile": "deterministic"})))` (P-9).
pub fn context_revision(requested_ref: &str) -> String {
    let _ = requested_ref;
    todo!("T-15")
}

/// `hex(sha256(encode({"comparison", "context_revision", "pr", "repo"})))` (RG-42).
pub fn report_key(comparison: &str, context_revision: &str, repo: &str, pr: u32) -> String {
    let _ = (comparison, context_revision, repo, pr);
    todo!("T-15")
}

/// The deterministic report of a built comparison (RG-28, 40, 41, 42): status `complete`, or `partial` with
/// `analyzer_failed`; limits are the analyzers' then `review_fields_unavailable`.
pub fn report(c: &Comparison, p: &PrContext, zones: &Zones) -> Report {
    let _ = (c, p, zones);
    todo!("T-15")
}

/// The report when no comparison exists: status `unavailable`, no decisions, no residuals, no marker limit (RG-28).
pub fn unavailable(
    p: &PrContext,
    versions: &Versions,
    (requested_oid, head): (&str, &str),
    reason: &str,
) -> Report {
    let _ = (p, versions, requested_oid, head, reason);
    todo!("T-15")
}
