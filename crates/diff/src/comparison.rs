//! Comparison of one `(base, head)` pair: key, statuses, caps (ST-206 T-9, RG-ST206-25 to 29, 50). Library only.

use std::collections::BTreeMap;
use std::path::Path;

use anvil_codegraph::FileIndex;
use anvil_core::Value;
use sha2::{Digest, Sha256};

use crate::blobs::Blobs;
use crate::blocks::{
    MAX_GIT_BYTES, MAX_SECTIONS, SegError, attributes_guard, canon_diff, partial_clone_guard,
    run_git_output, section_count, segment,
};
use crate::model::{AnalyzerRun, Block, Comparison, Limit, Observation, Pin, Side, Status};

/// Encoded comparison over this many bytes is `unavailable comparison_too_large` (RG-50).
pub const MAX_COMPARISON_BYTES: usize = 8_388_608;
/// Segmentation label of ST-199's `canon-2`.
pub const SEGMENTATION: &str = "canon-2";
/// Bump when `symbols::annotate`, `mechanical` or `evidence` change what a comparison holds: they have no analyzer version.
pub const PASSES_VERSION: u32 = 1;

/// What an analyzer returns: its observations and the limits it states (RG-30).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub observations: Vec<Observation>,
    pub limits: Vec<Limit>,
}

/// The same read-only inputs for every analyzer (RG-30): the segmented blocks, both trees through `text`, the injected indexer.
pub struct Context<'a> {
    pub root: &'a Path,
    /// Resolved base (merge base) and head commit.
    pub base: &'a str,
    pub head: &'a str,
    pub blocks: &'a [Block],
    pub index: &'a dyn Fn(&str) -> FileIndex,
    /// The reads of this build, shared by every analyzer.
    pub blobs: &'a Blobs<'a>,
}

impl Context<'_> {
    /// Commit read on `side`.
    pub fn rev(&self, side: Side) -> &str {
        if side == Side::Old {
            self.base
        } else {
            self.head
        }
    }

    /// UTF-8 text of `path` on `side`; `None` when absent, not a regular file, over `MAX_READ` or not text.
    pub fn text(&self, side: Side, path: &str) -> Option<String> {
        self.blobs.text(self.rev(side), path).map(|t| t.to_string())
    }
}

/// One analyzer: run in name order, isolated; `Err` makes it `failed` with the text as a limit (RG-30).
pub trait Analyzer {
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn run(&self, ctx: &Context) -> Result<Output, String>;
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

/// The git guards (RG-49, RG-55), to run before any object read, cached comparison or not.
pub fn guards(root: &Path) -> Result<(), SegError> {
    partial_clone_guard(root)?;
    attributes_guard(root)
}

/// Pin, guard, section cap, diff, blocks, analyzers (RG-28, 29, 55); key and pins come from the analyzers run. `base_oid` is the requested base; the diff
/// runs from `git merge-base base head` to `head`. Errors: git floor and `unsafe_attributes` before anything runs.
pub fn build(
    root: &Path,
    base_oid: &str,
    head_oid: &str,
    analyzers: &[&dyn Analyzer],
) -> Result<Outcome, SegError> {
    build_with(root, base_oid, head_oid, analyzers, &|_| {
        FileIndex::default()
    })
}

/// `build` on an injected per-file indexer (the code-graph analyzers read it).
pub fn build_with(
    root: &Path,
    base_oid: &str,
    head_oid: &str,
    analyzers: &[&dyn Analyzer],
    index: &dyn Fn(&str) -> FileIndex,
) -> Result<Outcome, SegError> {
    build_checked(root, base_oid, head_oid, analyzers, index).map(|(outcome, _)| outcome)
}

/// `build_with`, and whether the result is sound: every analyzer succeeded and no git read of the build failed.
pub fn build_checked(
    root: &Path,
    base_oid: &str,
    head_oid: &str,
    analyzers: &[&dyn Analyzer],
    index: &dyn Fn(&str) -> FileIndex,
) -> Result<(Outcome, bool), SegError> {
    let hex = |o: &str| o.len() == 40 && o.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !(hex(base_oid) && hex(head_oid)) {
        return Err(SegError::InvalidRev);
    }
    let versions = Versions::of(analyzers);
    if versions.analyzers.len() != analyzers.len() {
        let name = analyzers
            .iter()
            .map(|a| a.name())
            .find(|n| analyzers.iter().filter(|b| b.name() == *n).count() > 1)
            .unwrap_or_default();
        return Err(SegError::Malformed(format!(
            "duplicate analyzer name {name}"
        )));
    }
    guards(root)?;
    let Some(resolved) = merge_base(root, base_oid, head_oid)? else {
        return Ok((unavailable("no_merge_base"), true));
    };
    let blobs = Blobs::new(root);
    blobs.known(&resolved);
    blobs.known(head_oid);
    let count = match section_count(root, &resolved, head_oid) {
        Ok(n) => n,
        Err(SegError::TooLarge) => return Ok((unavailable("comparison_too_large"), true)),
        Err(e) => return Err(e),
    };
    if count > MAX_SECTIONS {
        return Ok((unavailable("change_too_large"), true));
    }
    let diff = match canon_diff(root, &resolved, head_oid) {
        Ok(d) => d,
        Err(SegError::TooLarge) => return Ok((unavailable("comparison_too_large"), true)),
        Err(e) => return Err(e),
    };
    let mut blocks = match segment(&diff) {
        Ok(b) => b,
        Err(SegError::TooLarge) => return Ok((unavailable("comparison_too_large"), true)),
        Err(SegError::TooManyFragments) => return Ok((unavailable("too_many_fragments"), true)),
        Err(e) => return Err(e),
    };
    crate::analyzers::symbols::annotate(&blobs, &resolved, head_oid, &mut blocks, index);
    let mut sorted: Vec<&dyn Analyzer> = analyzers.to_vec();
    sorted.sort_by_key(|a| a.name());
    let mut runs = Vec::new();
    let mut observations = Vec::new();
    let ctx = Context {
        root,
        base: &resolved,
        head: head_oid,
        blocks: &blocks,
        index,
        blobs: &blobs,
    };
    for a in sorted {
        let (status, limits) = match a.run(&ctx) {
            Ok(out) => {
                observations.extend(out.observations);
                (Status::Ok, out.limits)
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
    let mut c = Comparison {
        key: key(&versions, base_oid, head_oid),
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
    // ponytail: non-git refs fail closed until B.2/B.3/S-A4/S-A5 supply the port.
    let dropped = crate::evidence::filter_in(
        &blobs,
        (&c.base.resolved, head_oid),
        &mut c.observations,
        &|_| Ok(false),
    );
    for (name, limit) in dropped {
        if let Some(r) = c.analyzers.iter_mut().find(|r| r.name == name) {
            r.limits.push(limit);
        }
    }
    crate::mechanical::mark_in(&blobs, &mut c);
    if let Some(reason) = size_reason(encode(&c).len()) {
        return Ok((unavailable(reason), !blobs.failed()));
    }
    let sound = !blobs.failed() && c.analyzers.iter().all(|a| a.status == Status::Ok);
    Ok((Outcome::Built(c), sound))
}

fn unavailable(reason: &'static str) -> Outcome {
    Outcome::Unavailable { reason }
}

/// First line of `git merge-base`; `None` when the commits share no ancestor (exit 1).
pub fn merge_base(root: &Path, base: &str, head: &str) -> Result<Option<String>, SegError> {
    let args = [
        "--no-replace-objects",
        "--no-lazy-fetch",
        "merge-base",
        base,
        head,
    ];
    let out = run_git_output(root, &args, MAX_GIT_BYTES)?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout);
        return Ok(text.lines().next().map(str::to_string));
    }
    if out.status.code() == Some(1) && out.stderr.is_empty() {
        return Ok(None);
    }
    Err(git_failed(&out.stderr))
}

/// `(first parent, merge)` of the merge made on `target` itself whose second parent is `head`; one
/// that came with another branch is not.
pub fn merge_of(
    root: &Path,
    target: &str,
    head: &str,
) -> Result<Option<(String, String)>, SegError> {
    let range = format!("{head}..{target}");
    let args = [
        "--no-replace-objects",
        "--no-lazy-fetch",
        "rev-list",
        "--merges",
        "--parents",
        "--first-parent",
        "--reverse",
        &range,
    ];
    let out = run_git_output(root, &args, MAX_GIT_BYTES)?;
    if !out.status.success() {
        return Err(git_failed(&out.stderr));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text.lines().find_map(|line| {
        let mut ids = line.split(' ');
        let (merge, first) = (ids.next()?, ids.next()?);
        (ids.next()? == head).then(|| (first.into(), merge.into()))
    }))
}

/// The commits of `to` that none of `not` has, oldest first, each with whether it is a merge.
pub fn commits_between(
    root: &Path,
    not: &[&str],
    to: &str,
) -> Result<Vec<(String, bool)>, SegError> {
    let not: Vec<String> = not.iter().map(|n| format!("^{n}")).collect();
    let args = [
        "--no-replace-objects",
        "--no-lazy-fetch",
        "rev-list",
        "--parents",
        "--topo-order",
        "--reverse",
        to,
    ];
    let args: Vec<&str> = args
        .into_iter()
        .chain(not.iter().map(String::as_str))
        .collect();
    let out = run_git_output(root, &args, MAX_GIT_BYTES)?;
    if !out.status.success() {
        return Err(git_failed(&out.stderr));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let row = |l: &str| {
        let mut ids = l.split(' ');
        Some((ids.next()?.to_string(), ids.count() > 1))
    };
    Ok(text.lines().filter_map(row).collect())
}

/// Git's first stderr line as an error.
fn git_failed(stderr: &[u8]) -> SegError {
    let err = String::from_utf8_lossy(stderr);
    SegError::Git(err.lines().next().unwrap_or("git failed").into())
}
