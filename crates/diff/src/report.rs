//! The report value, its schema, headline and error ids (RG-ST22-2.6, 2.7, G.5).

use arbitre_core::{ActionError, Schema, Value};

use crate::invariants::Issue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub at: String,
    pub description: String,
    pub from: String,
    pub imports: String,
    pub invariant: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableEntry {
    pub at: String,
    pub invariant: String,
    pub problem: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bypassed {
    pub file: String,
    pub invariant: String,
    pub problem: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suspect {
    pub invariant: String,
    pub no_code_matches: String,
}

/// Every list is already sorted (RG-ST22-2.8).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub bypassed: Vec<Bypassed>,
    pub bypasses: usize,
    pub checked_files: usize,
    pub invariants: usize,
    pub note: Option<String>,
    pub not_checked: Vec<String>,
    pub suspect: Vec<Suspect>,
    pub unreadable: Vec<UnreadableEntry>,
    pub violations: Vec<Violation>,
}

impl Report {
    /// `fail` iff violations or unreadable entries (RG-ST22-2.3).
    pub fn failed(&self) -> bool {
        todo!("T-4: Report::failed, RG-ST22-2.3")
    }

    pub fn to_value(&self) -> Value {
        todo!("T-4: Report::to_value, RG-ST22-2.7")
    }

    /// `diff check failed: N violation[s], M unreadable file[s]` (distinct files, D-10).
    pub fn headline(&self) -> String {
        todo!("T-4: Report::headline, RG-ST22-2.7")
    }

    /// Success `Ok(value)`; failed `Err(check_failed)` carrying the value as `data`.
    pub fn into_result(self) -> Result<Value, ActionError> {
        todo!("T-4: Report::into_result, RG-ST22-2.6")
    }
}

/// `invariants_refused`, exit 3, `data = {problems}` (RG-ST22-1.6).
pub fn refused(problems: &[Issue]) -> ActionError {
    let _ = problems;
    todo!("T-4: report::refused, RG-ST22-1.6")
}

pub fn not_a_repository(dir: &str) -> ActionError {
    let _ = dir;
    todo!("T-4: not_a_repository, RG-ST22-2.2")
}

pub fn repository_unreadable(cause: &str) -> ActionError {
    let _ = cause;
    todo!("T-4: repository_unreadable, RG-ST22-2.2")
}

pub fn output_schema() -> Schema {
    todo!("T-4: output_schema, INV-ST22-8")
}

#[cfg(test)]
mod tests {
    use super::*;
    use arbitre_core::{Category, conforms, encode};

    fn violation(at: &str, inv: &str) -> Violation {
        Violation {
            at: at.into(),
            description: "d".into(),
            from: "rust:a".into(),
            imports: "rust:std::fmt".into(),
            invariant: inv.into(),
        }
    }

    fn unreadable(at: &str, inv: &str) -> UnreadableEntry {
        UnreadableEntry {
            at: at.into(),
            invariant: inv.into(),
            problem: "p".into(),
        }
    }

    #[test]
    fn headline_literals() {
        let mut r = Report::default();
        r.violations = vec![violation("a.rs:1:1", "x")];
        assert_eq!(r.headline(), "diff check failed: 1 violation");
        r.violations.push(violation("a.rs:2:1", "x"));
        r.unreadable = vec![unreadable("b.rs:1:1", "x")];
        assert_eq!(
            r.headline(),
            "diff check failed: 2 violations, 1 unreadable file"
        );
        r.violations.clear();
        // 3 entries over 2 files: headline counts distinct files.
        r.unreadable = vec![
            unreadable("b.rs:1:1", "x"),
            unreadable("b.rs:1:1", "y"),
            unreadable("c.rs:4:2", "x"),
        ];
        assert_eq!(r.headline(), "diff check failed: 2 unreadable files");
    }

    #[test]
    fn passing_report_value_and_schema() {
        let r = Report {
            checked_files: 5,
            invariants: 2,
            not_checked: vec!["tools/gen.py".into()],
            ..Report::default()
        };
        assert!(!r.failed());
        let v = r.to_value();
        conforms(&output_schema(), &v).unwrap();
        assert_eq!(
            encode(&v),
            r#"{"bypassed":[],"counts":{"bypassed":0,"checked_files":5,"invariants":2,"not_checked":1,"suspect":0,"unreadable":0,"violations":0},"not_checked":["tools/gen.py"],"suspect":[],"unreadable":[],"verdict":"pass","violations":[]}"#
        );
        assert_eq!(r.into_result().unwrap(), v);
    }

    #[test]
    fn note_only_when_present() {
        let r = Report {
            note: Some("no invariant declared; write them in .arbitre/invariants.toml".into()),
            ..Report::default()
        };
        let v = r.to_value();
        conforms(&output_schema(), &v).unwrap();
        assert!(
            encode(&v).contains(
                r#""note":"no invariant declared; write them in .arbitre/invariants.toml""#
            )
        );
    }

    #[test]
    fn failed_report_is_check_failed_with_data() {
        let r = Report {
            violations: vec![violation("a.rs:1:5", "x")],
            ..Report::default()
        };
        assert!(r.failed());
        let e = r.clone().into_result().unwrap_err();
        assert_eq!(e.category(), Category::Refusal);
        assert_eq!(e.id(), "check_failed");
        assert_eq!(e.message(), "diff check failed: 1 violation");
        assert_eq!(e.data(), Some(&r.to_value()));
        conforms(&output_schema(), &r.to_value()).unwrap();
    }

    #[test]
    fn error_ids_and_categories() {
        let e = refused(&[Issue {
            line: 9,
            column: 1,
            text: "t".into(),
        }]);
        assert_eq!(
            (e.category(), e.id()),
            (Category::ToolError, "invariants_refused")
        );
        assert_eq!(
            e.message(),
            "invariants file refused, no invariant applied (1 problem)"
        );
        assert_eq!(
            encode(e.data().unwrap()),
            r#"{"problems":[".arbitre/invariants.toml:9:1: t"]}"#
        );
        let e = not_a_repository("/tmp/x");
        assert_eq!(e.id(), "not_a_repository");
        assert_eq!(
            e.message(),
            "not inside a git repository: /tmp/x; run arbitre diff check from your repository"
        );
        let e = repository_unreadable("boom");
        assert_eq!(
            (e.category(), e.id()),
            (Category::ToolError, "repository_unreadable")
        );
        assert!(e.message().contains("boom"));
    }
}
