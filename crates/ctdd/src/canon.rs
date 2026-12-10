use crate::ast::{Law, Rule};
use alloc::string::String;

/// Tokens in grammar order, one space, no title, durations in ms (lang 6).
pub fn canonical(_rule: &Rule) -> String {
    todo!()
}

/// Lowercase sha256 hex of the canonical text.
pub fn rule_hash(_rule: &Rule) -> String {
    todo!()
}

/// Lowercase sha256 hex of the rule hashes, sorted and joined by `\n`.
pub fn law_hash(_law: &Law) -> String {
    todo!()
}
