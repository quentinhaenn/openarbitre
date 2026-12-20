//! Typed comparison facts (ST-206 B.1, RG-ST206-16/17/26). Optional keys are absent, never `null`.
//! Report types (T-7) join this file; B.2/B.3 fields stay opaque `Value`s.

use anvil_core::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Old,
    New,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    pub id: String,
    pub side: Side,
    pub line: u32,
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    Binary,
    NotUtf8,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Symbols {
    pub old: Option<String>,
    pub new: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub occurrence: String,
    pub content: String,
    pub path: String,
    pub old_path: Option<String>,
    pub old: Option<Range>,
    pub new: Option<Range>,
    /// `A` of `-A,0`: the anchor line when the block has no old side (RG-18).
    pub after: u32,
    pub symbols: Symbols,
    pub fragments: Vec<Fragment>,
    /// B.2 field, opaque here.
    pub mechanical: Option<Value>,
    pub unreadable: Option<Unreadable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub code: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzerRun {
    pub name: String,
    pub version: String,
    pub status: Status,
    pub limits: Vec<Limit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub id: String,
    pub analyzer: String,
    pub kind: String,
    pub fragments: Vec<String>,
    pub text: String,
    /// Typed in PR 3b (evidence verification); opaque here.
    pub evidence: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub requested_oid: String,
    pub resolved: String,
}

/// Facts for one `(base, head)` pair; no PR, profile, clock or path (RG-26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    pub key: String,
    pub base: Pin,
    pub head: String,
    pub segmentation: String,
    pub analyzers: Vec<AnalyzerRun>,
    pub blocks: Vec<Block>,
    pub observations: Vec<Observation>,
}

/// `(occurrence, side, line)` of `<occurrence>:<side>:<line>`, parsed from the right (RG-53).
pub fn parse_fragment_id(id: &str) -> Option<(&str, Side, u32)> {
    let _ = id;
    unimplemented!("ST-206 T-7")
}

impl Comparison {
    pub fn to_value(&self) -> Value {
        unimplemented!("ST-206 T-7")
    }
}
