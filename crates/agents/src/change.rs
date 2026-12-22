//! The validated change of a work item: patch identity, anchors, cycle gate (ST-208 RG-208-30,
//! 32 to 36, 40). Pure: the wiring runs git, hashes and carries the anchors.

use anvil_core::{Anchor, Carried, LineMap};

use crate::chantier::Chantier;
use crate::refusal::{PR_PATCH_CHANGED, Refusal};

/// One hunk of the PR on the base side; `path` is the base (old) path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorRec {
    pub path: String,
    pub anchor: Anchor,
}

/// What a `submitted` or `rebound` entry records: `patch` is the hash of the normalised text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub merge_base: String,
    pub patch: String,
    pub anchors: Vec<AnchorRec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalised {
    /// The bytes to hash; empty for an empty diff.
    pub text: Vec<u8>,
    pub anchors: Vec<AnchorRec>,
}

/// The PR as read now. `carried` holds `validated_change(..).anchors` carried to
/// `change.merge_base`, in the same order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrChange {
    pub head: String,
    pub change: Change,
    pub carried: Vec<Carried>,
}

/// ponytail: no check facts yet; S-A5 PR 2 passes the refusals of the required checks.
pub const NOT_REQUIRED_YET: &[Refusal] = &[];

/// Patch text and anchors of one `CANON` diff. `Err` is "unreadable", never "unchanged".
pub fn normalise(diff: &[u8]) -> Result<Normalised, String> {
    let body = diff.strip_suffix(b"\n").unwrap_or(diff);
    let mut text = Vec::new();
    let mut index = None;
    let mut keep = |line: &[u8]| {
        text.extend_from_slice(line);
        text.push(b'\n');
    };
    for line in body.split(|&b| b == b'\n').filter(|_| !body.is_empty()) {
        if line.starts_with(b"index ") {
            index = Some(line); // kept in a binary section only
            continue;
        }
        if line.starts_with(b"similarity index ") {
            continue;
        }
        if line.starts_with(b"diff --git ") {
            index = None;
        } else if line.starts_with(b"Binary files ") || line.starts_with(b"GIT binary patch") {
            index.take().into_iter().for_each(&mut keep);
        }
        keep(if line.starts_with(b"@@ ") {
            b"@@"
        } else {
            line
        });
    }
    let lossy = String::from_utf8_lossy(diff);
    let map = LineMap::parse(&lossy).map_err(|e| format!("unreadable diff: {e:?}"))?;
    let utf8 = std::str::from_utf8(diff).is_ok();
    let anchors = map
        .anchors()
        .map(|(path, anchor)| {
            if !utf8 && path.contains('\u{FFFD}') {
                return Err("unreadable diff: a path is not valid UTF-8".to_string());
            }
            Ok(AnchorRec {
                path: path.into(),
                anchor,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Normalised { text, anchors })
}

/// The change of the latest `submitted` or `rebound` entry that has one (RG-208-36).
pub fn validated_change(c: &Chantier) -> Option<&Change> {
    c.history
        .iter()
        .rev()
        .filter(|e| e.kind == "submitted" || e.kind == "rebound")
        .find_map(|e| e.change.as_ref())
}

/// `None` when the PR still is the validated change, else `patch`, `anchors` or `unreadable`
/// (RG-208-34). `pr` is `None` when its facts could not be read.
pub fn patch_differs(c: &Chantier, pr: Option<&PrChange>) -> Option<&'static str> {
    let (Some(pr), Some(old)) = (pr, validated_change(c)) else {
        return Some("unreadable");
    };
    if old.patch != pr.change.patch {
        return Some("patch");
    }
    let now = &pr.change.anchors;
    let same = old.anchors.len() == pr.carried.len()
        && old.anchors.len() == now.len()
        && old
            .anchors
            .iter()
            .zip(&pr.carried)
            .zip(now)
            .all(|((o, c), n)| o.path == n.path && *c == Carried::Mapped(n.anchor));
    (!same).then_some("anchors")
}

/// RG-208-40: the PR head this answer is about (`None` without a PR), or every refusal.
pub fn cycle_gate<'a>(
    c: &Chantier,
    name: &str,
    pr: Option<&'a PrChange>,
    checks: &[Refusal],
) -> Result<Option<&'a str>, Vec<Refusal>> {
    c.gate(name).map_err(|r| vec![r])?;
    let has_pr = !c.review.is_empty();
    let mut refused = Vec::new();
    if let Some(what) = has_pr.then(|| patch_differs(c, pr)).flatten() {
        let why = match what {
            "patch" => "the PR's patch differs from the validated one",
            "anchors" => "the PR's changes no longer sit where they were validated",
            _ => "the PR's change could not be compared with a validated one",
        };
        let why = format!("{why}: `rebind` accepts the new change");
        refused.push(Refusal::new(PR_PATCH_CHANGED, what, why));
    }
    refused.extend_from_slice(checks);
    if !refused.is_empty() {
        return Err(refused);
    }
    Ok(pr.filter(|_| has_pr).map(|p| p.head.as_str()))
}
