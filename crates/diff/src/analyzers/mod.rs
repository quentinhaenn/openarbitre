//! The six analyzers of the comparison (ST-206 RG-30 to 35). Behaviour change: bump `version` (RG-25).

pub mod files;
pub mod impact;
pub mod laws;
pub mod rules;
pub mod structural;
pub mod symbols;
pub mod tests;

use std::collections::{BTreeMap, HashMap};

use crate::comparison::Analyzer;
use crate::model::{Block, Evidence, Observation, Qualification, Range, Ref, Side};

/// Every shipped analyzer, in name order.
pub fn all() -> Vec<Box<dyn Analyzer>> {
    vec![
        Box::new(files::Files),
        Box::new(impact::Impact),
        Box::new(laws::Laws),
        Box::new(rules::Rules),
        Box::new(structural::Structural),
        Box::new(tests::Tests),
    ]
}

/// Makes ids unique: the second of two equal ids becomes `<id>#2`, the third `#3` (RG-31).
pub fn dedupe_ids(obs: &mut [Observation]) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for o in obs {
        let n = seen.entry(o.id.clone()).or_default();
        *n += 1;
        if *n > 1 {
            o.id = format!("{}#{n}", o.id);
        }
    }
}

/// Blocks by their (new) path, in path order.
fn by_path(blocks: &[Block]) -> BTreeMap<&str, Vec<&Block>> {
    let mut m: BTreeMap<&str, Vec<&Block>> = BTreeMap::new();
    for b in blocks {
        m.entry(b.path.as_str()).or_default().push(b);
    }
    m
}

/// Ids of every fragment of `blocks`.
fn fragment_ids(blocks: &[&Block]) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
        .collect()
}

fn observation(
    analyzer: &str,
    kind: &str,
    subject: &str,
    fragments: Vec<String>,
    text: String,
    evidence: Vec<Evidence>,
) -> Observation {
    Observation {
        id: format!("o-{kind}-{subject}"),
        analyzer: analyzer.into(),
        kind: kind.into(),
        fragments,
        text,
        evidence,
    }
}

/// Evidence on `path` at `rev`, supported by its excerpt (`resolved`) and by what the analyzer `observed` (RG-36).
fn evidence(
    (kind, role): (&str, &str),
    (path, rev): (&str, &str),
    side: Side,
    range: Range,
    claim: String,
    observed: &str,
) -> Evidence {
    let q = |kind: &str, scope: &str| Qualification {
        kind: kind.into(),
        scope: scope.into(),
        reference: None,
    };
    Evidence {
        kind: kind.into(),
        reference: Ref {
            ty: "git_blob".into(),
            id: path.into(),
            revision: rev.into(),
        },
        path: Some(path.into()),
        side: Some(side),
        range: Some(range),
        symbol: None,
        role: role.into(),
        claim,
        support: vec![q("resolved", "excerpt"), q("observed", observed)],
    }
}
