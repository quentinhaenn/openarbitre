//! Comparison of one `(base, head)` pair: key, statuses, caps (ST-206 T-9, RG-ST206-25 to 29, 50). Library only.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Stdio;

use anvil_core::Value;
use sha2::{Digest, Sha256};

use crate::blocks::{MAX_SECTIONS, SegError, attributes_guard, canon_diff, section_count, segment};
use crate::model::{AnalyzerRun, Block, Comparison, Limit, Observation, Pin, Status};
use crate::reads::ReadError;

/// Encoded comparison over this many bytes is `unavailable comparison_too_large` (RG-50).
pub const MAX_COMPARISON_BYTES: usize = 8_388_608;
/// Segmentation label of ST-199's `canon-2`.
pub const SEGMENTATION: &str = "canon-2";

/// One analyzer: run in name order, isolated; `Err` makes it `failed` with the text as a limit (RG-30).
pub trait Analyzer {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn run(&self, blocks: &[Block]) -> Result<Vec<Observation>, String>;
}

/// Versions that enter the key; a test changes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    pub segmentation: String,
    pub analyzers: BTreeMap<String, String>,
}

impl Versions {
    /// `canon-2` and the given analyzers at their own versions.
    pub fn of(analyzers: &[&dyn Analyzer]) -> Self {
        Self {
            segmentation: SEGMENTATION.into(),
            analyzers: analyzers
                .iter()
                .map(|a| (a.name().into(), a.version().into()))
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Built(Comparison),
    /// `change_too_large`, `no_merge_base`, `too_many_fragments`, `comparison_too_large`.
    Unavailable {
        reason: &'static str,
    },
}

/// `hex(sha256(encode({analyzers, base: requested base oid, head, segmentation})))` (RG-25).
pub fn key(versions: &Versions, base_requested: &str, head: &str) -> String {
    let s = |x: &str| Value::Str(x.into());
    let v = Value::Object(BTreeMap::from([
        (
            "analyzers".to_string(),
            Value::Object(
                versions
                    .analyzers
                    .iter()
                    .map(|(n, ver)| (n.clone(), s(ver)))
                    .collect(),
            ),
        ),
        ("base".to_string(), s(base_requested)),
        ("head".to_string(), s(head)),
        ("segmentation".to_string(), s(&versions.segmentation)),
    ]));
    Sha256::digest(anvil_core::encode(&v).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `Some(reason)` when an encoded comparison of `len` bytes is over the cap (exactly the cap is accepted).
pub fn size_reason(len: usize) -> Option<&'static str> {
    (len > MAX_COMPARISON_BYTES).then_some("comparison_too_large")
}

/// `anvil_core::encode(c.to_value())`.
pub fn encode(c: &Comparison) -> String {
    anvil_core::encode(&c.to_value())
}

/// Pin, guard, section cap, diff, blocks, analyzers (RG-28, 29, 55). `base_oid` is the requested base; the diff
/// runs from `git merge-base base head` to `head`. Errors: git floor and `unsafe_attributes` before anything runs.
pub fn build(
    root: &Path,
    base_oid: &str,
    head_oid: &str,
    versions: &Versions,
    analyzers: &[&dyn Analyzer],
) -> Result<Outcome, SegError> {
    attributes_guard(root)?;
    let Some(resolved) = merge_base(root, base_oid, head_oid)? else {
        return Ok(unavailable("no_merge_base"));
    };
    if section_count(root, &resolved, head_oid)? > MAX_SECTIONS {
        return Ok(unavailable("change_too_large"));
    }
    let diff = canon_diff(root, &resolved, head_oid)?;
    let blocks = match segment(&diff) {
        Ok(b) => b,
        Err(SegError::TooManyFragments) => return Ok(unavailable("too_many_fragments")),
        Err(e) => return Err(e),
    };
    let mut sorted: Vec<&dyn Analyzer> = analyzers.to_vec();
    sorted.sort_by_key(|a| a.name());
    let mut runs = Vec::new();
    let mut observations = Vec::new();
    for a in sorted {
        let (status, limits) = match a.run(&blocks) {
            Ok(obs) => {
                observations.extend(obs);
                (Status::Ok, Vec::new())
            }
            Err(text) => (
                Status::Failed,
                vec![Limit {
                    code: "analyzer_failed".into(),
                    text,
                }],
            ),
        };
        runs.push(AnalyzerRun {
            name: a.name().into(),
            version: a.version().into(),
            status,
            limits,
        });
    }
    observations.sort_by(|x, y| x.id.as_bytes().cmp(y.id.as_bytes()));
    let c = Comparison {
        key: key(versions, base_oid, head_oid),
        base: Pin {
            requested_oid: base_oid.into(),
            resolved,
        },
        head: head_oid.into(),
        segmentation: versions.segmentation.clone(),
        analyzers: runs,
        blocks,
        observations,
    };
    if let Some(reason) = size_reason(encode(&c).len()) {
        return Ok(unavailable(reason));
    }
    Ok(Outcome::Built(c))
}

fn unavailable(reason: &'static str) -> Outcome {
    Outcome::Unavailable { reason }
}

/// First line of `git merge-base`; `None` when the commits share no ancestor (exit 1).
fn merge_base(root: &Path, base: &str, head: &str) -> Result<Option<String>, SegError> {
    let bin = crate::checkout::git_binary().map_err(|e| match e {
        ReadError::GitUnsupported(d) => SegError::GitUnsupported(d),
        ReadError::Git(d) => SegError::Git(d),
        other => SegError::Git(format!("{other:?}")),
    })?;
    let out = crate::repo::git_prog(&bin.path, root, &["merge-base", base, head])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| SegError::Git(format!("cannot run git ({e})")))?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout);
        return Ok(text.lines().next().map(str::to_string));
    }
    if out.status.code() == Some(1) && out.stderr.is_empty() {
        return Ok(None);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(SegError::Git(
        err.lines().next().unwrap_or("git failed").into(),
    ))
}
