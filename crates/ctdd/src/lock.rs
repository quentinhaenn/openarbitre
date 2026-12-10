//! The skeleton lock (ST-163, lang 10): sealed tests and law files; pure, no diff types.
use alloc::{string::String, vec::Vec};

/// A sealed test: codegraph symbol id and body hash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sealed {
    pub symbol: String,
    pub body_hash: String,
}

/// Sorted; JSON in the CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lock {
    pub tests: Vec<Sealed>,
    /// `(path, sha256)` of the `.law` and `.spec` of the cited domains.
    pub files: Vec<(String, String)>,
}

/// The files of one domain and the rules it defines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainFiles {
    pub rules: Vec<String>,
    pub files: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ran {
    Failed,
    Passed,
    NotCompiled,
}

/// The result of one sealed test, named by its `Sealed::symbol`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunResult {
    pub test: String,
    pub outcome: Ran,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    VacuousRed,
    NotCompiling,
    NotRun,
    SealedChanged,
    SealedRemoved,
    LawLocked,
    FileOutside,
}

impl Kind {
    /// The refusal word.
    pub fn name(self) -> &'static str {
        match self {
            Kind::VacuousRed => "vacuous_red",
            Kind::NotCompiling => "not_compiling",
            Kind::NotRun => "not_run",
            Kind::SealedChanged => "sealed_changed",
            Kind::SealedRemoved => "sealed_removed",
            Kind::LawLocked => "law_locked",
            Kind::FileOutside => "file_outside",
        }
    }
}

/// Ordered by subject, then kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub subject: String,
    pub kind: Kind,
    /// `sealed_changed`: `<sealed hash> -> <hash now>`; else empty.
    pub detail: String,
}

/// The lock of the story citing `cited`: their tagged tests and the files of their domains, sorted.
pub fn seal(_cited: &[String], _tagged: &[(String, Sealed)], _laws: &[DomainFiles]) -> Lock {
    todo!()
}

/// Every sealed test must have failed: violations sorted.
pub fn check_red(_lock: &Lock, _results: &[RunResult]) -> Vec<Violation> {
    todo!()
}

/// Sealed tests against `now` (a test added since is free): violations sorted.
pub fn verify(_lock: &Lock, _now: &[Sealed]) -> Vec<Violation> {
    todo!()
}
