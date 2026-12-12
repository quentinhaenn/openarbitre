//! Triage score of a pull request (ST-181, `.ctdd/stories/ST-181/`): plain values, zone words passed in.

use std::cmp::Ordering;
use std::collections::BTreeSet;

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
        match self {
            Zone::Gen => "gen",
            Zone::Unknown => "unknown",
            Zone::Std => "std",
            Zone::Full => "full",
        }
    }

    /// `low`, `unknown`, `medium` or `high`.
    pub fn impact(self) -> &'static str {
        match self {
            Zone::Gen => "low",
            Zone::Unknown => "unknown",
            Zone::Std => "medium",
            Zone::Full => "high",
        }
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
        match self {
            Difficulty::S => "S",
            Difficulty::M => "M",
            Difficulty::L => "L",
            Difficulty::Xl => "XL",
        }
    }
}

/// Strictest zone of the paths; each is `Full`, `Std`, `Gen` or uncovered (`None`). No path: `Unknown`.
pub fn strictest(paths: &[Option<&str>]) -> Zone {
    let rank = |p: &Option<&str>| match p {
        Some("Full") => Zone::Full,
        Some("Std") => Zone::Std,
        Some("Gen") => Zone::Gen,
        _ => Zone::Unknown,
    };
    paths.iter().map(rank).max().unwrap_or(Zone::Unknown)
}

/// Distinct `crates/<name>/` among the paths.
pub fn crates_touched(paths: &[&str]) -> u64 {
    let name = |p: &&str| Some(p.strip_prefix("crates/")?.split_once('/')?.0.to_string());
    let names: BTreeSet<String> = paths.iter().filter_map(name).collect();
    names.len() as u64
}

/// The largest of the three buckets (bounds: the story sheet).
pub fn difficulty(lines: u64, files: u64, crates: u64) -> Difficulty {
    let bucket = |n: u64, [s, m, l]: [u64; 3]| match n {
        n if n <= s => Difficulty::S,
        n if n <= m => Difficulty::M,
        n if n <= l => Difficulty::L,
        _ => Difficulty::Xl,
    };
    bucket(lines, [50, 250, 1000])
        .max(bucket(files, [3, 10, 30]))
        .max(bucket(crates, [1, 2, 4]))
}

/// Sort group 1 to 4 (the story sheet).
pub fn group(open: bool, draft: bool, review_requested: bool, mine: bool) -> u8 {
    match (open, draft) {
        (true, false) if review_requested => 1,
        (true, false) if mine => 2,
        (true, true) if mine => 3,
        _ => 4,
    }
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
pub fn compare(a: &Key, b: &Key) -> Ordering {
    let red = |k: &Key| k.group == 2 && k.red_ci;
    a.group
        .cmp(&b.group)
        .then_with(|| red(b).cmp(&red(a)))
        .then_with(|| b.zone.cmp(&a.zone))
        .then_with(|| b.decisions.cmp(&a.decisions))
        .then_with(|| b.difficulty.cmp(&a.difficulty))
        .then_with(|| b.updated_at.cmp(a.updated_at))
        .then_with(|| a.locator.cmp(b.locator))
}
