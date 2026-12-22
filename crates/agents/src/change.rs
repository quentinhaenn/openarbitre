//! The validated change of a work item: patch identity, anchors, cycle gate (ST-208 RG-208-30,
//! 32 to 36, 40). Pure: the wiring runs git, hashes and carries the anchors.

use anvil_core::{Anchor, Carried, LineMap};

use crate::chantier::{Chantier, Entry, State};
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
    /// The branch it merges into; empty when unknown, which never compares as the same.
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalised {
    /// The bytes to hash; empty for an empty diff.
    pub text: Vec<u8>,
    pub anchors: Vec<AnchorRec>,
}

/// The PR as read now. `carried` holds `validated_change(..).anchors` carried to
/// `change.merge_base`, in the same order: the caller re-checks `rev` under the lock, else they
/// may belong to another validated change.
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
            index = Some(line); // kept in a binary section only, which always has its own
            continue;
        }
        if line.starts_with(b"similarity index ") {
            continue;
        }
        if line.starts_with(b"Binary files ") || line.starts_with(b"GIT binary patch") {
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
            if matches!(anchor, Anchor::Range { start, end } if end < start) {
                return Err("unreadable diff: a line number does not fit".to_string());
            }
            Ok(AnchorRec {
                path: path.into(),
                anchor,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Normalised { text, anchors })
}

/// The change of `validated_entry`.
pub fn validated_change(c: &Chantier) -> Option<&Change> {
    validated_entry(c)?.change.as_ref()
}

/// The latest `rebound` entry, or `submitted` entry of a phase still validated, that has a change
/// (RG-208-36). `amend` can drop a phase whose submission was never accepted.
pub fn validated_entry(c: &Chantier) -> Option<&Entry> {
    let done = |e: &Entry| {
        let mut phases = c.phases.iter();
        phases.any(|p| p.name == e.phase && p.state == State::Validated)
    };
    c.history
        .iter()
        .rev()
        .filter(|e| e.kind == "rebound" || (e.kind == "submitted" && done(e)))
        .find(|e| e.change.is_some())
}

/// `None` when the PR still is the validated change, else `target`, `patch`, `anchors` or `unreadable`
/// (RG-208-34). `pr` is `None` when its facts could not be read.
pub fn patch_differs(c: &Chantier, pr: Option<&PrChange>) -> Option<&'static str> {
    let (Some(pr), Some(old)) = (pr, validated_change(c)) else {
        return Some("unreadable");
    };
    if old.target.is_empty() || pr.change.target.is_empty() {
        return Some("unreadable");
    }
    if old.target != pr.change.target {
        return Some("target");
    }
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

/// RG-208-40: the PR head this answer is about, or every refusal. `Ok(None)` is "no PR", never
/// a permission to merge one.
pub fn cycle_gate<'a>(
    c: &Chantier,
    name: &str,
    pr: Option<&'a PrChange>,
    checks: &[Refusal],
) -> Result<Option<&'a str>, Vec<Refusal>> {
    c.gate(name).map_err(|r| vec![r])?;
    let has_pr = pr.is_some() || !c.review.is_empty();
    let mut refused = Vec::new();
    if let Some(what) = has_pr.then(|| patch_differs(c, pr)).flatten() {
        let why = match what {
            "target" => "the PR now merges into another branch than the validated one",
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
    Ok(pr.map(|p| p.head.as_str()))
}

/// A `+` or `-` line that only one of two changes has, its sign kept (RG-208-43).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMove {
    pub path: String,
    /// In the second change only, else in the first only.
    pub added: bool,
    pub text: String,
}

/// The lines two normalised texts do not share, those of `old` first; at most `max`, and whether
/// some are left out.
pub fn lines_between(old: &[u8], new: &[u8], max: usize) -> (Vec<LineMove>, bool) {
    let (old, new) = (signed_lines(old), signed_lines(new));
    let only = |of: &[(String, String)], other: &[(String, String)], added| {
        let mut left = std::collections::BTreeMap::new();
        for l in other {
            *left.entry(l.clone()).or_insert(0usize) += 1;
        }
        let mut out = Vec::new();
        for l in of {
            match left.get_mut(l) {
                Some(n) if *n > 0 => *n -= 1,
                _ => out.push(LineMove {
                    path: l.0.clone(),
                    added,
                    text: l.1.clone(),
                }),
            }
        }
        out
    };
    let mut all = only(&old, &new, false);
    all.extend(only(&new, &old, true));
    let more = all.len() > max;
    all.truncate(max);
    (all, more)
}

/// `(path, line)` of the `+` and `-` lines of a normalised text; the header lines of a file end at
/// its first `@@`.
fn signed_lines(text: &[u8]) -> Vec<(String, String)> {
    let text = String::from_utf8_lossy(text);
    let (mut path, mut hunk, mut out) = (String::new(), false, Vec::new());
    for l in text.lines() {
        if l.starts_with("diff --git ") {
            (path, hunk) = (String::new(), false);
        } else if l == "@@" {
            hunk = true;
        } else if hunk && l.starts_with(['+', '-']) {
            out.push((path.clone(), l.to_string()));
        } else if let Some(p) = l.strip_prefix("--- a/").or(l.strip_prefix("+++ b/")) {
            path = p.to_string();
        }
    }
    out
}
