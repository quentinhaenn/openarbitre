//! A result the pilot asked for: awaited, ready, closed (ST-224 RG-224-1, 2, 5, 6, 8). Pure rules;
//! the store and the callers are in `crates/cli/src/wiring/agents_result.rs`.

use crate::refusal::Refusal;

/// Results not closed a project may hold (RG-224-7).
pub const OPEN_MAX: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Awaited,
    Ready,
    Closed,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Awaited => "awaited",
            State::Ready => "ready",
            State::Closed => "closed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [State::Awaited, State::Ready, State::Closed]
            .into_iter()
            .find(|x| x.as_str() == s)
    }
}

/// What a delivery says; equal contents are one delivery (RG-224-2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    pub result: String,
    /// `<kind>:<locator>` (RG-224-6).
    pub place: String,
    /// Empty when no decision is expected.
    pub decision: String,
}

/// One stored result. Times in ms, 0 when it has not happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub what: String,
    /// Work item, may be empty.
    pub chantier: String,
    pub asked_by: String,
    pub asked_at: u64,
    pub state: State,
    pub rev: u64,
    pub content: Content,
    pub ready_by: String,
    pub ready_at: u64,
    pub closed_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Await { what: String, chantier: String },
    Deliver(Content),
    Close { rev: u64 },
}

/// The row after `event` sent by `by` at `now`, `None` when it changes nothing (RG-224-2).
/// The texts of `event` are checked first (RG-224-5).
pub fn step(row: Option<&Row>, event: &Event, by: &str, now: u64) -> Result<Option<Row>, Refusal> {
    let _ = (row, event, by, now);
    todo!("ST-224 T-1")
}

/// `[a-z0-9-]`, 1 to 64 characters (RG-224-5).
pub fn check_key(key: &str) -> Result<(), Refusal> {
    let _ = key;
    todo!("ST-224 T-1")
}

/// Ready, newest first, then awaited, oldest first; closed ones leave (RG-224-8). `key` orders ties.
pub fn listed<K: Ord>(rows: Vec<(K, Row)>) -> Vec<(K, Row)> {
    let _ = rows;
    todo!("ST-224 T-1")
}
