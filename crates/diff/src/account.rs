//! `account` and the deterministic profile (ST-206 RG-ST206-40, 41): pure over a comparison.

use std::collections::{BTreeMap, BTreeSet};

use crate::comparison::{Versions, key as comparison_key};
use crate::model::{
    AnalyzerPin, Attributions, BlockCounts, Comparison, Decision, FragmentCounts, Impact,
    Observation, Qualification, REVIEW_UNAVAILABLE_CODE, REVIEW_UNAVAILABLE_TEXT, Rationale,
    Report, ReportBase, ReportLimit, Residuals, Review, Status, Stmt,
};
use anvil_core::Value;
use sha2::{Digest, Sha256};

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

/// Sorted symbols of `fragments` and their untouched callers and tests.
pub(crate) fn scope(c: &Comparison, fragments: &[String]) -> (Vec<String>, Impact) {
    let wanted: BTreeSet<&String> = fragments.iter().collect();
    let symbols: Vec<String> = c
        .blocks
        .iter()
        .flat_map(|b| &b.fragments)
        .filter(|f| wanted.contains(&f.id))
        .filter_map(|f| f.symbol.clone())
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
    (symbols, impact)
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
    let (symbols, impact) = scope(c, &o.fragments);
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

pub(crate) fn digest(v: Value) -> String {
    Sha256::digest(anvil_core::encode(&v).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn text(x: &str) -> Value {
    Value::Str(x.into())
}

/// `hex(sha256(encode({"base_ref", "profile": "deterministic"})))` (P-9).
pub fn context_revision(requested_ref: &str) -> String {
    context_revision_with(requested_ref, "deterministic", None, None)
}

/// `context_revision` with the profile, the sources hash and the run id (ST-207 W2-D, D3).
pub(crate) fn context_revision_with(
    requested_ref: &str,
    profile: &str,
    sources: Option<String>,
    run: Option<&str>,
) -> String {
    let mut m = BTreeMap::from([
        ("base_ref".to_string(), text(requested_ref)),
        ("profile".to_string(), text(profile)),
    ]);
    if let Some(s) = sources {
        m.insert("sources".into(), Value::Str(s));
    }
    if let Some(r) = run {
        m.insert("run".into(), text(r));
    }
    digest(Value::Object(m))
}

/// `hex(sha256(encode({"comparison", "context_revision", "pr", "repo"})))` (RG-42).
pub fn report_key(comparison: &str, context_revision: &str, repo: &str, pr: u32) -> String {
    digest(Value::Object(BTreeMap::from([
        ("comparison".to_string(), text(comparison)),
        ("context_revision".to_string(), text(context_revision)),
        ("pr".to_string(), Value::Int(pr.into())),
        ("repo".to_string(), text(repo)),
    ])))
}

fn pins(it: impl Iterator<Item = (String, String)>) -> Vec<AnalyzerPin> {
    it.map(|(name, version)| AnalyzerPin { name, version })
        .collect()
}

/// The deterministic report of a built comparison (RG-28, 40, 41, 42): status `complete`, or `partial` with
/// `analyzer_failed`; limits are the analyzers' then `review_fields_unavailable`.
pub fn report(c: &Comparison, p: &PrContext, zones: &Zones) -> Report {
    let decisions = deterministic(c, zones);
    let a = account(c, &decisions);
    let ctx = context_revision(&p.requested_ref);
    let complete = c.analyzers.iter().all(|r| r.status == Status::Ok);
    let mut limits: Vec<ReportLimit> = c
        .analyzers
        .iter()
        .flat_map(|r| {
            r.limits.iter().map(|l| ReportLimit {
                analyzer: Some(r.name.clone()),
                code: l.code.clone(),
                text: l.text.clone(),
            })
        })
        .collect();
    limits.push(ReportLimit {
        analyzer: None,
        code: REVIEW_UNAVAILABLE_CODE.into(),
        text: REVIEW_UNAVAILABLE_TEXT.into(),
    });
    Report {
        schema: 1,
        key: report_key(&c.key, &ctx, &p.repo, p.pr),
        repo: p.repo.clone(),
        pr: p.pr,
        base: ReportBase {
            requested_ref: p.requested_ref.clone(),
            requested_oid: c.base.requested_oid.clone(),
            resolved: c.base.resolved.clone(),
        },
        head: c.head.clone(),
        segmentation: c.segmentation.clone(),
        contract: 1,
        analyzers: pins(
            c.analyzers
                .iter()
                .map(|r| (r.name.clone(), r.version.clone())),
        ),
        comparison: c.key.clone(),
        context_revision: ctx,
        profile: "deterministic".into(),
        status: if complete { "complete" } else { "partial" }.into(),
        reason: (!complete).then(|| "analyzer_failed".to_string()),
        interpretation: None,
        declared: None,
        decisions: Some(decisions),
        attributions: a.attributions,
        block_states: a.block_states,
        residuals: Some(a.residuals),
        unaddressed: a.unaddressed,
        withdrawn: vec![],
        limits,
    }
}

/// The report when no comparison exists: status `unavailable`, no decisions, no residuals, no marker limit (RG-28).
pub fn unavailable(
    p: &PrContext,
    versions: &Versions,
    (requested_oid, head): (&str, &str),
    reason: &str,
) -> Report {
    let comparison = comparison_key(versions, requested_oid, head);
    let ctx = context_revision(&p.requested_ref);
    Report {
        schema: 1,
        key: report_key(&comparison, &ctx, &p.repo, p.pr),
        repo: p.repo.clone(),
        pr: p.pr,
        base: ReportBase {
            requested_ref: p.requested_ref.clone(),
            requested_oid: requested_oid.into(),
            resolved: requested_oid.into(),
        },
        head: head.into(),
        segmentation: versions.segmentation.clone(),
        contract: 1,
        analyzers: pins(versions.analyzers.clone().into_iter()),
        comparison,
        context_revision: ctx,
        profile: "deterministic".into(),
        status: "unavailable".into(),
        reason: Some(reason.into()),
        interpretation: None,
        declared: None,
        decisions: None,
        attributions: Attributions::default(),
        block_states: BTreeMap::new(),
        residuals: None,
        unaddressed: vec![],
        withdrawn: vec![],
        limits: vec![ReportLimit {
            analyzer: None,
            code: reason.into(),
            text: format!("comparison unavailable: {reason}"),
        }],
    }
}
