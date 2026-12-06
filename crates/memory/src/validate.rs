//! Input rules of an assertion (RG-ST41-1.1). Typing never refuses (INV-ST41-1).

use alloc::format;
use alloc::string::String;

use arbitre_core::ActionError;

/// Longest statement, in characters, after trimming (D-2).
pub const STATEMENT_MAX: usize = 2_000;

fn invalid(why: &str) -> ActionError {
    ActionError::refusal("memory_invalid", why)
}

/// Trimmed statement, 1 to `STATEMENT_MAX` characters.
pub fn statement(text: &str) -> Result<String, ActionError> {
    let t = text.trim();
    match t.chars().count() {
        0 => Err(invalid("the statement is empty")),
        n if n > STATEMENT_MAX => Err(invalid(&format!(
            "the statement has {n} characters, at most {STATEMENT_MAX}"
        ))),
        _ => Ok(t.into()),
    }
}

/// Trimmed kinds: at least one, none empty.
pub fn kinds(kinds: &[String]) -> Result<alloc::vec::Vec<String>, ActionError> {
    if kinds.is_empty() {
        return Err(invalid("at least one kind is needed"));
    }
    kinds
        .iter()
        .map(|k| match k.trim() {
            "" => Err(invalid("a kind is empty")),
            t => Ok(t.into()),
        })
        .collect()
}

/// A typed edge name: free, but never `blocks` or `part_of` (they join work items).
pub fn edge_name(name: &str) -> Result<&str, ActionError> {
    match name.trim() {
        "" => Err(invalid("an edge name is empty")),
        "blocks" | "part_of" => Err(ActionError::refusal(
            "memory_edge_forbidden",
            format!("{name:?} joins work items, never knowledge"),
        )),
        t => Ok(t),
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;

    #[test]
    fn statement_bounds() {
        assert_eq!(statement("  hi  ").unwrap(), "hi");
        assert_eq!(
            statement(&"é".repeat(2_000)).unwrap().chars().count(),
            2_000
        );
        assert_eq!(
            statement(&"é".repeat(2_001)).unwrap_err().id(),
            "memory_invalid"
        );
        assert_eq!(statement(" \n ").unwrap_err().id(), "memory_invalid");
    }

    #[test]
    fn kinds_need_one_non_empty() {
        assert_eq!(kinds(&["a ".to_string()]).unwrap(), vec!["a".to_string()]);
        assert_eq!(kinds(&[]).unwrap_err().id(), "memory_invalid");
        assert_eq!(
            kinds(&["a".into(), " ".into()]).unwrap_err().id(),
            "memory_invalid"
        );
    }

    #[test]
    fn work_edges_are_forbidden_between_knowledge() {
        for n in ["blocks", "part_of"] {
            assert_eq!(edge_name(n).unwrap_err().id(), "memory_edge_forbidden");
        }
        assert_eq!(edge_name("contradicts").unwrap(), "contradicts");
        assert_eq!(edge_name("").unwrap_err().id(), "memory_invalid");
    }
}
