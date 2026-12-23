//! ST-244: which question of the pilot reaches which session, once
//! (`.ctdd/stories/ST-223/04b_remaining.md`). Stub: the rules are not written.

use std::collections::BTreeSet;

/// An open question on a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub pr: String,
    pub id: String,
    pub question: String,
    /// What it is about: the decision or the lines.
    pub about: String,
    pub files: Vec<String>,
    pub at: u64,
}

/// An answer of the pilot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub pr: String,
    pub request: String,
    pub event: String,
    pub text: String,
}

/// The session holding the current attempt of a work item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub session: String,
    pub attempt: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Item {
        project: String,
        name: String,
        holder: Option<Holder>,
    },
    /// No work item, or more than one.
    Unrouted,
}

/// A push already stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub key: String,
    pub origin: String,
    pub kind: String,
    pub session: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Push {
    pub key: String,
    pub kind: &'static str,
    pub pr: String,
    pub request: String,
    pub project: String,
    pub name: String,
    pub session: String,
    pub attempt: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Push(Push),
    /// The key of a pending push to mark `skipped`.
    Skip(String),
}

/// What to push and what to withdraw.
pub fn plan(
    _open: &[Asked],
    _replies: &[Reply],
    _route: &dyn Fn(&str) -> Route,
    _sent: &[Sent],
    _told: &BTreeSet<(String, String, String)>,
) -> Vec<Step> {
    Vec::new()
}

/// Whether the push of an open question failed or is uncertain.
pub fn failed(_open: &[Asked], _sent: &[Sent]) -> bool {
    false
}

/// The open questions as a launch message carries them.
pub fn launch_note(_open: &[Asked]) -> String {
    String::new()
}
