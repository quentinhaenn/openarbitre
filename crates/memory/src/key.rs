//! Locators, keyed-individual ids and path rules (RG-ST41-1.3, 2.3; INV-ST41-4, 9).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{ActionError, Value, encode};
use sha2::{Digest, Sha256};

/// What a piece of knowledge is about: a path of a repository (empty = the whole repository)
/// or a session or a gesture (request or plan item, by id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Locator {
    File { repo: String, path: String },
    Session(String),
    Gesture(String),
}

fn invalid(why: &str) -> ActionError {
    ActionError::refusal("memory_locator_invalid", why)
}

/// Relative `/` path with no `..`, no empty or `.` component, no control character, no leading `-`.
pub fn valid_path(path: &str) -> bool {
    path.is_empty()
        || (!path.starts_with('-')
            && !path.contains('\\')
            && !path.chars().any(char::is_control)
            && path.split('/').all(|c| !matches!(c, "" | "." | "..")))
}

impl Locator {
    /// `session:<id>` or `<repo>:<path>` (split at the first `:`); `repos` are the project's.
    pub fn parse(text: &str, repos: &[String]) -> Result<Self, ActionError> {
        if let Some(id) = text.strip_prefix("session:") {
            if id.trim().is_empty() {
                return Err(invalid("empty session id"));
            }
            return Ok(Self::Session(id.into()));
        }
        if let Some(id) = text.strip_prefix(GESTURE) {
            if id.trim().is_empty() || id.contains('/') || id.chars().any(char::is_control) {
                return Err(invalid("a gesture id is non-empty, without `/`"));
            }
            return Ok(Self::Gesture(id.into()));
        }
        let (repo, path) = text
            .split_once(':')
            .ok_or_else(|| invalid("expected <repo>:<path>, session:<id> or gesture:<id>"))?;
        if !repos.iter().any(|r| r == repo) {
            return Err(ActionError::refusal(
                "memory_repo_outside_project",
                format!("{repo:?} is not a repository of the project"),
            ));
        }
        if !valid_path(path) {
            return Err(invalid("the path is not a clean relative path"));
        }
        Ok(Self::File {
            repo: repo.into(),
            path: path.into(),
        })
    }

    /// The text form, also the statement of its individual.
    pub fn text(&self) -> String {
        match self {
            Self::File { repo, path } => format!("{repo}:{path}"),
            Self::Session(id) => format!("session:{id}"),
            Self::Gesture(id) => format!("{GESTURE}{id}"),
        }
    }

    /// Class of the individual's key.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::File { .. } => "file/component",
            Self::Session(_) => "session",
            Self::Gesture(_) => "gesture",
        }
    }

    /// Whether the key text names a path of a repository (not a session or a gesture).
    pub fn has_path(key: &str) -> bool {
        !key.starts_with("session:") && !key.starts_with(GESTURE)
    }
}

/// Prefix of the text form of a gesture locator.
pub const GESTURE: &str = "gesture:";

/// Id of the keyed individual `(partition, locator)`: stable across devices (INV-ST41-4).
pub fn key_id(partition: &str, locator: &Locator) -> String {
    let key = encode(&Value::List(alloc::vec![
        Value::Str(partition.into()),
        Value::Str(locator.text()),
    ]));
    let digest = Sha256::digest(key.as_bytes());
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!("k{hex}")
}

/// `path` equals `prefix` or lies under it, component-wise; empty prefix matches all (INV-ST41-9).
pub fn path_matches(prefix: &str, path: &str) -> bool {
    prefix.is_empty()
        || path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// At most the 8 longest distinct words of `statement` of 3 characters or more (RG-ST41-2.5).
pub fn neighbour_terms(statement: &str) -> Vec<String> {
    let mut words: Vec<String> = statement
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(str::to_lowercase)
        .collect();
    words.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()).then(a.cmp(b)));
    words.dedup();
    words.truncate(8);
    words
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    fn repos() -> Vec<String> {
        alloc::vec!["r1".into()]
    }

    #[test]
    fn prefix_is_component_wise() {
        assert!(path_matches("src/auth", "src/auth/jwt.rs"));
        assert!(path_matches("src/auth", "src/auth"));
        assert!(!path_matches("src/auth", "src/authz.rs"));
        assert!(!path_matches("src/auth", "src"));
        assert!(path_matches("", "anything/at/all"));
    }

    #[test]
    fn hostile_paths_are_refused() {
        for p in [
            "../x", "/etc", "-rf", "a/./b", "a//b", "a/", "a\\b", "a\u{0}b", "a/..",
        ] {
            let e = Locator::parse(&format!("r1:{p}"), &repos()).unwrap_err();
            assert_eq!(e.id(), "memory_locator_invalid", "{p:?}");
        }
        for p in ["", "src/a.rs", "a/b-c/.hidden"] {
            assert!(
                Locator::parse(&format!("r1:{p}"), &repos()).is_ok(),
                "{p:?}"
            );
        }
    }

    #[test]
    fn locator_forms_and_repo_rule() {
        let l = Locator::parse("r1:src/a.rs", &repos()).unwrap();
        assert_eq!(
            (l.text().as_str(), l.kind()),
            ("r1:src/a.rs", "file/component")
        );
        let s = Locator::parse("session:s9", &repos()).unwrap();
        assert_eq!((s.text().as_str(), s.kind()), ("session:s9", "session"));
        let e = Locator::parse("other:a", &repos()).unwrap_err();
        assert_eq!(e.id(), "memory_repo_outside_project");
        let bad = |t: &str| Locator::parse(t, &repos()).unwrap_err().id().to_string();
        assert_eq!(bad("nocolon"), "memory_locator_invalid");
        assert_eq!(bad("session: "), "memory_locator_invalid");
    }

    #[test]
    fn gesture_locator() {
        let g = Locator::parse("gesture:rq1", &repos()).unwrap();
        assert_eq!((g.text().as_str(), g.kind()), ("gesture:rq1", "gesture"));
        for t in ["gesture:", "gesture: ", "gesture:a/b", "gesture:a\u{0}b"] {
            let e = Locator::parse(t, &repos()).unwrap_err();
            assert_eq!(e.id(), "memory_locator_invalid", "{t:?}");
        }
        assert!(Locator::has_path("r1:src/a.rs"));
        assert!(!Locator::has_path("session:s9"));
        assert!(!Locator::has_path("gesture:rq1"));
    }

    #[test]
    fn key_id_golden_value() {
        // First 16 bytes of sha256 over `["[\"p\",\"employer\"]","r1:src/a.rs"]`, from `shasum`.
        let scope = "[\"p\",\"employer\"]";
        let l = Locator::parse("r1:src/a.rs", &repos()).unwrap();
        assert_eq!(key_id(scope, &l), "kc8aaad6a4c66971a8a05302b54ff70d6");
        let other = Locator::parse("r1:src/b.rs", &repos()).unwrap();
        assert_ne!(key_id(scope, &other), key_id(scope, &l));
        assert_ne!(key_id("[\"q\",\"employer\"]", &l), key_id(scope, &l));
    }

    #[test]
    fn neighbour_terms_keeps_the_eight_longest_distinct() {
        let t = neighbour_terms(
            "aa abc abc abcd abcde abcdef abcdefg abcdefgh abcdefghi abcdefghij abcdefghijk",
        );
        assert_eq!(
            t,
            [
                "abcdefghijk",
                "abcdefghij",
                "abcdefghi",
                "abcdefgh",
                "abcdefg",
                "abcdef",
                "abcde",
                "abcd"
            ]
        );
        assert!(neighbour_terms("a b").is_empty());
    }
}
