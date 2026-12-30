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
    NotGreen,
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
            Kind::NotGreen => "test_not_green",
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
pub fn seal(cited: &[String], tagged: &[(String, Sealed)], laws: &[DomainFiles]) -> Lock {
    let mut tests: Vec<Sealed> = tagged
        .iter()
        .filter(|(rule, _)| cited.contains(rule))
        .map(|(_, s)| s.clone())
        .collect();
    tests.sort();
    tests.dedup();
    let mut files: Vec<(String, String)> = laws
        .iter()
        .filter(|d| d.rules.iter().any(|r| cited.contains(r)))
        .flat_map(|d| d.files.iter().cloned())
        .collect();
    files.sort();
    files.dedup();
    Lock { tests, files }
}

fn violation(subject: &str, kind: Kind, detail: String) -> Violation {
    Violation {
        subject: subject.into(),
        kind,
        detail,
    }
}

/// Every sealed test must have failed: violations sorted.
pub fn check_red(lock: &Lock, results: &[RunResult]) -> Vec<Violation> {
    let mut out: Vec<Violation> = lock
        .tests
        .iter()
        .filter_map(|s| {
            let kind = match results
                .iter()
                .find(|r| r.test == s.symbol)
                .map(|r| r.outcome)
            {
                Some(Ran::Failed) => return None,
                Some(Ran::Passed) => Kind::VacuousRed,
                Some(Ran::NotCompiled) => Kind::NotCompiling,
                None => Kind::NotRun,
            };
            Some(violation(&s.symbol, kind, String::new()))
        })
        .collect();
    out.sort();
    out
}

/// Every sealed test must have passed (ST-252 RG-252-6): violations sorted.
pub fn check_green(lock: &Lock, results: &[RunResult]) -> Vec<Violation> {
    let mut out: Vec<Violation> = lock
        .tests
        .iter()
        .filter_map(|s| {
            let kind = match results
                .iter()
                .find(|r| r.test == s.symbol)
                .map(|r| r.outcome)
            {
                Some(Ran::Passed) => return None,
                Some(Ran::Failed) => Kind::NotGreen,
                Some(Ran::NotCompiled) => Kind::NotCompiling,
                None => Kind::NotRun,
            };
            Some(violation(&s.symbol, kind, String::new()))
        })
        .collect();
    out.sort();
    out
}

/// Sealed tests against `now` (a test added since is free): violations sorted.
pub fn verify(lock: &Lock, now: &[Sealed]) -> Vec<Violation> {
    let mut out: Vec<Violation> = lock
        .tests
        .iter()
        .filter_map(|s| match now.iter().find(|n| n.symbol == s.symbol) {
            None => Some(violation(&s.symbol, Kind::SealedRemoved, String::new())),
            Some(n) if n.body_hash != s.body_hash => Some(violation(
                &s.symbol,
                Kind::SealedChanged,
                alloc::format!("{} -> {}", s.body_hash, n.body_hash),
            )),
            Some(_) => None,
        })
        .collect();
    out.sort();
    out
}

/// Stories of `locks` holding a file of `domain`.
pub fn locked_by(locks: &[(String, Vec<String>)], domain: &str) -> Vec<String> {
    let held = [alloc::format!("laws/{domain}.law"), spec_path(domain)];
    locks
        .iter()
        .filter(|(_, files)| files.iter().any(|f| held.contains(f)))
        .map(|(story, _)| story.clone())
        .collect()
}

pub fn spec_path(domain: &str) -> String {
    alloc::format!("laws/{domain}.spec")
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn both_files_hold_once_and_similar_domains_do_not_hold() {
        let locks = [
            (
                "ST-1".into(),
                vec!["laws/review.law".into(), "laws/review.spec".into()],
            ),
            ("ST-2".into(), vec!["laws/review2.spec".into()]),
            ("ST-3".into(), vec!["laws/review.spec".into()]),
            ("ST-4".into(), vec!["laws/review.law".into()]),
        ];
        assert_eq!(locked_by(&locks, "review"), ["ST-1", "ST-3", "ST-4"]);
    }
}
