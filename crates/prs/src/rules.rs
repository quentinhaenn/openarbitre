//! The merge guard and the input grammars (ST-53 RG-ST53-3.2, 3.3, 5.2). Pure: no I/O, no clock.

use crate::model::{CheckState, Mergeable, Pr, PrState, Verdict};

/// Why a merge is refused, in the order `decide` tests them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    NotOpen {
        merged: bool,
    },
    HeadMoved,
    /// The branch it now merges into.
    TargetMoved(String),
    Draft,
    Conflict,
    MergeabilityUnknown,
    ChecksFailed,
    ChecksPending,
    ChecksMissing,
    Behind,
    Blocked,
    /// The decision summary says fail: the violated rules.
    DecisionFailed(Vec<String>),
    DecisionUnreadable,
    /// An override reason was given but is blank, too long or not one line.
    OverrideReasonInvalid,
}

impl Refusal {
    /// Stable error id (add-only, `CONTRIBUTING.md`).
    pub fn id(&self) -> &'static str {
        match self {
            Refusal::NotOpen { .. } => "pr_not_open",
            Refusal::HeadMoved => "pr_head_moved",
            Refusal::TargetMoved(_) => "pr_target_moved",
            Refusal::Draft => "pr_draft",
            Refusal::Conflict => "pr_conflict",
            Refusal::MergeabilityUnknown => "pr_mergeability_unknown",
            Refusal::ChecksFailed => "pr_checks_failed",
            Refusal::ChecksPending => "pr_checks_pending",
            Refusal::ChecksMissing => "pr_checks_missing",
            Refusal::Behind => "pr_behind",
            Refusal::Blocked => "pr_blocked",
            Refusal::DecisionFailed(_) => "pr_decision_failed",
            Refusal::DecisionUnreadable => "pr_decision_unreadable",
            Refusal::OverrideReasonInvalid => "pr_override_reason_invalid",
        }
    }

    pub fn message(&self) -> String {
        let fixed = match self {
            Refusal::NotOpen { merged: true } => "the pull request is already merged",
            Refusal::NotOpen { merged: false } => "the pull request is closed",
            Refusal::HeadMoved => "the pull request changed since it was shown",
            Refusal::TargetMoved(branch) => {
                return format!(
                    "the pull request now merges into {branch}, not into the branch it was shown with"
                );
            }
            Refusal::Draft => "the pull request is a draft",
            Refusal::Conflict => "the pull request has a merge conflict",
            Refusal::MergeabilityUnknown => {
                "GitHub has not computed mergeability yet; try again in a moment"
            }
            Refusal::ChecksFailed => "checks are failing",
            Refusal::ChecksPending => "checks are still running",
            Refusal::ChecksMissing => "the pull request has no checks",
            Refusal::Behind => "the branch is behind its base",
            Refusal::Blocked => "the repository's rules block the merge",
            Refusal::DecisionUnreadable => {
                "the decision summary exists but could not be read; a reason allows Merge anyway"
            }
            Refusal::OverrideReasonInvalid => "the reason must be one line of 1 to 500 characters",
            Refusal::DecisionFailed(rules) => {
                let shown: Vec<String> = rules
                    .iter()
                    .take(20)
                    .map(|r| r.chars().take(120).collect())
                    .collect();
                let list = shown.join(", ");
                return format!("the decision summary fails: {list}; a reason allows Merge anyway");
            }
        };
        fixed.into()
    }
}

/// What a passed `decide` says about the decision check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    /// A verdict was read and it passes.
    Done,
    /// The verdict failed (or could not be read) and the pilot gave a reason.
    Overridden,
    /// No decision summary exists yet: nothing was checked.
    NotAvailable,
}

/// Why an open pull request cannot be merged now, `None` when it can: the first of draft,
/// conflict, mergeability unknown, checks failing, running, none, behind, blocked.
pub fn blocker(pr: &Pr) -> Option<Refusal> {
    state_blocker(pr)
        .or_else(|| checks_blocker(pr))
        .or_else(|| rules_blocker(pr))
}

/// `blocker` for an authorized merge: open first, no checks rows, "unstable" passes (ST-208 N-a).
pub fn held_back(pr: &Pr) -> Option<Refusal> {
    not_open(pr)
        .or_else(|| state_blocker(pr))
        .or_else(|| match pr.merge_state.as_str() {
            "unstable" => None,
            _ => rules_blocker(pr),
        })
}

fn not_open(pr: &Pr) -> Option<Refusal> {
    match pr.state {
        PrState::Merged => Some(Refusal::NotOpen { merged: true }),
        PrState::Closed => Some(Refusal::NotOpen { merged: false }),
        PrState::Open => None,
    }
}

fn state_blocker(pr: &Pr) -> Option<Refusal> {
    if pr.draft {
        return Some(Refusal::Draft);
    }
    match pr.mergeable {
        Mergeable::Conflicting => Some(Refusal::Conflict),
        Mergeable::Unknown => Some(Refusal::MergeabilityUnknown),
        Mergeable::Mergeable => None,
    }
}

fn checks_blocker(pr: &Pr) -> Option<Refusal> {
    match pr.checks {
        CheckState::Failure => Some(Refusal::ChecksFailed),
        CheckState::Pending => Some(Refusal::ChecksPending),
        CheckState::None => Some(Refusal::ChecksMissing),
        CheckState::Success => None,
    }
}

fn rules_blocker(pr: &Pr) -> Option<Refusal> {
    match pr.merge_state.as_str() {
        "clean" => None,
        "behind" => Some(Refusal::Behind),
        _ => Some(Refusal::Blocked),
    }
}

/// `Ok` iff `pr` is open, still at `head` and into `base`, has no blocker, and the decision
/// `verdict` is not a fail (`None` = no summary exists yet: allowed, reported as `NotAvailable`). A fail or an
/// unreadable summary passes only with a valid `override_reason`; nothing else is derogable.
pub fn decide(
    pr: &Pr,
    head: &str,
    base: &str,
    verdict: Option<&Verdict>,
    override_reason: Option<&str>,
) -> Result<Checked, Refusal> {
    let reason = override_reason.map(str::trim);
    if reason.is_some_and(|r| !reason_ok(r)) {
        return Err(Refusal::OverrideReasonInvalid);
    }
    if let Some(r) = not_open(pr) {
        return Err(r);
    }
    if pr.head != head {
        return Err(Refusal::HeadMoved);
    }
    if pr.base != base {
        return Err(Refusal::TargetMoved(pr.base.clone()));
    }
    if let Some(r) = blocker(pr) {
        return Err(r);
    }
    let refusal = match verdict {
        None => return Ok(Checked::NotAvailable),
        Some(Verdict::Pass) => return Ok(Checked::Done),
        Some(Verdict::Fail(rules)) => Refusal::DecisionFailed(rules.clone()),
        Some(Verdict::Unreadable) => Refusal::DecisionUnreadable,
    };
    if reason.is_some() {
        Ok(Checked::Overridden)
    } else {
        Err(refusal)
    }
}

/// An override reason (already trimmed): 1 to 500 characters, no control character, and not blank:
/// something other than whitespace and zero-width characters (U+200B to U+200D, U+FEFF).
pub fn reason_ok(s: &str) -> bool {
    let blank = |c: char| c.is_whitespace() || matches!(c, '\u{200B}'..='\u{200D}' | '\u{FEFF}');
    (1..=500).contains(&s.chars().count())
        && !s.chars().any(char::is_control)
        && !s.chars().all(blank)
}

/// The commit message of an overridden merge: the pilot's message, then the two trailer lines
/// that make the derogation visible on the pull request (RG-ST53-3.9).
pub fn message_with_override(message: &str, reason: &str, verdict: &Verdict) -> String {
    let check = match verdict {
        Verdict::Fail(rules) => {
            let shown: Vec<String> = rules
                .iter()
                .take(20)
                .map(|r| r.chars().filter(|c| !c.is_control()).take(120).collect())
                .collect();
            format!("fail ({})", shown.join(", "))
        }
        Verdict::Pass => "pass".to_string(),
        Verdict::Unreadable => "unreadable".to_string(),
    };
    let trailers = format!(
        "Decision-Override: {}\nDecision-Check: {check}",
        reason.trim()
    );
    if message.trim().is_empty() {
        trailers
    } else {
        format!("{}\n\n{trailers}", message.trim_end())
    }
}

fn segment_ok(s: &str) -> bool {
    !matches!(s, "" | "." | "..")
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// `owner/repo#n` as `(owner, repo, n)`: segments of `[A-Za-z0-9._-]` (not `.`/`..`), `n` digits
/// without a leading zero, within `u64` (as `anvil_sources::forge::pr_locator`).
pub fn parse_locator(s: &str) -> Option<(&str, &str, &str)> {
    let (repo, n) = s.split_once('#')?;
    let (o, r) = repo.split_once('/')?;
    let n_ok = !n.is_empty()
        && !n.starts_with('0')
        && n.bytes().all(|b| b.is_ascii_digit())
        && n.parse::<u64>().is_ok();
    (segment_ok(o) && segment_ok(r) && n_ok).then_some((o, r, n))
}

/// 40 lowercase hexadecimal digits.
pub fn head_ok(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// 1 to 256 characters, no control character (so no line break).
pub fn title_ok(s: &str) -> bool {
    (1..=256).contains(&s.chars().count()) && !s.chars().any(char::is_control)
}

/// Up to 20000 characters, no NUL; may be empty.
pub fn message_ok(s: &str) -> bool {
    s.chars().count() <= 20_000 && !s.contains('\0')
}

/// GitHub's login grammar: 1 to 39 of `[A-Za-z0-9-]`, not starting or ending with `-`.
pub fn login_ok(s: &str) -> bool {
    (1..=39).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}
