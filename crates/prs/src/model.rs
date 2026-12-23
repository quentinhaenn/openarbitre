//! What GitHub says about a pull request, as plain values.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrState {
    Open,
    Closed,
    Merged,
}

/// GitHub's own mergeability verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mergeable {
    Mergeable,
    Conflicting,
    Unknown,
}

/// Rollup of the checks of the head commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    None,
    Pending,
    Success,
    Failure,
}

/// What one check said; `Skipped` and `Neutral` are not successes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemState {
    Pending,
    Success,
    Skipped,
    Neutral,
    Failure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Assignee,
    ReviewRequested,
    Authored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub state: ItemState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pr {
    /// `owner/repo#n`.
    pub locator: String,
    pub title: String,
    pub author: String,
    pub base: String,
    pub head_ref: String,
    /// Commit id at the tip of the branch.
    pub head: String,
    pub state: PrState,
    pub draft: bool,
    pub cross_repo: bool,
    pub mergeable: Mergeable,
    /// GitHub's `mergeStateStatus`, lowercased.
    pub merge_state: String,
    pub checks: CheckState,
    /// At most 50, for display.
    pub items: Vec<Check>,
    pub review: String,
    pub roles: Vec<Role>,
    pub additions: u64,
    pub deletions: u64,
    pub updated_at: String,
    /// Merge commit, once merged.
    pub merge_sha: Option<String>,
    /// Paths of the changed files, at most 100 (list reads only; empty on `get`).
    pub files: Vec<String>,
    /// All the files GitHub counts, 0 when unread.
    pub changed_files: u64,
    /// `changed_files` exceeds `files`: the paths are a lower bound.
    pub paths_truncated: bool,
    /// Commit of the base branch (zone lookup key); empty when unread.
    pub base_oid: String,
    /// sha256 hex of the description, empty one included; empty when unread.
    pub body_hash: String,
}

/// The decision summary's verdict for a pull request (epic 3, `diff.summary`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    /// The names of the violated rules.
    Fail(Vec<String>),
    /// The summary exists but could not be read.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    /// The login GitHub reports for the token.
    pub viewer: String,
    pub prs: Vec<Pr>,
    /// More exist than `prs` holds.
    pub truncated: bool,
}

/// An account's token. No `Debug`, no `Display`: it cannot reach a log or an error text.
pub struct Token(String);

impl Token {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Only the adapter, to hand it to the child process.
    pub fn expose(&self) -> &str {
        &self.0
    }
}
