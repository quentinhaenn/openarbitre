//! Execution revision of a verdict, the stored record and `stale` (RG-209-8..11).
use alloc::{string::String, vec::Vec};

/// `law_hash` and `spec_hash` are sha256 hex of the file bytes, not the `.spec` header's `\law_hash`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub head: String,
    pub clean: bool,
    pub law_hash: String,
    pub spec_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub verdict: String,
    pub detail: String,
    pub blocking: bool,
    pub cases: Option<usize>,
    pub minimum: Option<usize>,
    pub tests: Option<usize>,
    /// 0-based indexes of the unread `\example`s (RG-209-5).
    pub examples_unread: Vec<usize>,
}

/// What `law.verify` stores per repository and domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerdictRecord {
    pub repo: String,
    pub domain: String,
    pub rev: Revision,
    pub at: u64,
    pub action: String,
    pub commands: Vec<String>,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stale {
    pub stale: bool,
    /// Ordered subset of `head`, `law`, `spec`, `dirty`.
    pub reasons: Vec<&'static str>,
}

/// sha256 of `bytes`, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    crate::canon::sha_hex(bytes)
}

/// Pure: `dirty` when the record's tree or the current tree is not clean (INV-209-2).
pub fn stale(rec: &VerdictRecord, current: &Revision) -> Stale {
    let r = &rec.rev;
    let reasons: Vec<&'static str> = [
        ("head", r.head != current.head),
        ("law", r.law_hash != current.law_hash),
        ("spec", r.spec_hash != current.spec_hash),
        ("dirty", !r.clean || !current.clean),
    ]
    .into_iter()
    .filter_map(|(name, differs)| differs.then_some(name))
    .collect();
    Stale {
        stale: !reasons.is_empty(),
        reasons,
    }
}
