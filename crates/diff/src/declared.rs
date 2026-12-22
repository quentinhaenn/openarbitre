//! Declared sources (ST-207 wave 2, `02b_wave2.md` W2-A): what authors wrote, verbatim, with its provenance; no model.

use std::path::Path;

use crate::model::{Comparison, Range, Ref};

/// Newest non-merge commits read; more is the limit `declared_truncated`.
pub const MAX_COMMITS: usize = 50;

/// From the source's own heading only (A2); `Unsorted` when it names zero or two roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Prior,
    Target,
    Justification,
    Unknown,
    Unsorted,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Prior => "prior",
            Role::Target => "target",
            Role::Justification => "justification",
            Role::Unknown => "unknown",
            Role::Unsorted => "unsorted",
        }
    }
}

/// One verbatim passage (A1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub id: String,
    pub role: Role,
    /// `commit`, `comment`, `cycle_doc`, `pr_title` or `pr_body`.
    pub source: &'static str,
    pub reference: Ref,
    pub section: Option<String>,
    pub path: Option<String>,
    pub range: Option<Range>,
    pub text: String,
}

/// A passage of a Markdown text: its nearest heading, role, 1-based lines and exact text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub section: Option<String>,
    pub role: Role,
    pub range: Range,
    pub text: String,
}

/// Role named by a heading, closed word list (A2).
pub fn role_of(_heading: &str) -> Role {
    todo!("T-12")
}

/// Blank-line paragraphs of `text`; a fenced block is one passage (A2, A3).
pub fn passages(_text: &str) -> Vec<Passage> {
    todo!("T-12")
}

/// What `collect` returns: items in the order commits, comments, cycle documents, and the limits `(code, text)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sources {
    pub items: Vec<Declared>,
    pub limits: Vec<(String, String)>,
}

/// Local sources of `c` (A4 to A7), read from git objects only; never fetches.
pub fn collect(_root: &Path, _c: &Comparison) -> Sources {
    todo!("T-12")
}
