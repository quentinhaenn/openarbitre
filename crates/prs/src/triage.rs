//! Triage score of a pull request (ST-181, `.ctdd/stories/ST-181/`): plain values, zone words passed in.

use std::cmp::Ordering;

/// Impact rank of a zone, least critical first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Zone {
    Gen,
    Unknown,
    Std,
    Full,
}

impl Zone {
    /// `gen`, `unknown`, `std` or `full`.
    pub fn word(self) -> &'static str {
        todo!()
    }

    /// `low`, `unknown`, `medium` or `high`.
    pub fn impact(self) -> &'static str {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Difficulty {
    S,
    M,
    L,
    Xl,
}

impl Difficulty {
    /// `S`, `M`, `L` or `XL`.
    pub fn word(self) -> &'static str {
        todo!()
    }
}

/// Strictest zone of the paths; each is `Full`, `Std`, `Gen` or uncovered (`None`). No path: `Unknown`.
pub fn strictest(_paths: &[Option<&str>]) -> Zone {
    todo!()
}

/// Distinct `crates/<name>/` among the paths.
pub fn crates_touched(_paths: &[&str]) -> u64 {
    todo!()
}

/// The largest of the three buckets (bounds: the story sheet).
pub fn difficulty(_lines: u64, _files: u64, _crates: u64) -> Difficulty {
    todo!()
}

/// Sort group 1 to 4 (the story sheet).
pub fn group(_open: bool, _draft: bool, _review_requested: bool, _mine: bool) -> u8 {
    todo!()
}

/// What orders two rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key<'a> {
    pub group: u8,
    pub red_ci: bool,
    pub zone: Zone,
    pub decisions: Option<u64>,
    pub difficulty: Difficulty,
    pub updated_at: &'a str,
    pub locator: &'a str,
}

/// Triage order: `Less` comes first.
pub fn compare(_a: &Key, _b: &Key) -> Ordering {
    todo!()
}
