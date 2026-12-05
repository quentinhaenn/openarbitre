//! `.arbitre/invariants.toml`: parsing, every problem with its position (RG-ST22-1.x).

use std::fmt;

use crate::facts::{QName, Reader};

pub const PATH: &str = ".arbitre/invariants.toml";

/// One problem of the file; `line == 0` means no position.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Issue {
    pub line: u32,
    pub column: u32,
    pub text: String,
}

impl fmt::Display for Issue {
    /// `.arbitre/invariants.toml:<line>:<column>: <text>` (no position: `…toml: <text>`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("T-2: Issue display, RG-ST22-1.6")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invariant {
    pub name: String,
    pub description: String,
    pub from: QName,
    pub never_imports: Vec<QName>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bypass {
    pub file: String,
    pub invariant: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invariants {
    pub invariants: Vec<Invariant>,
    pub bypasses: Vec<Bypass>,
}

/// Parses the file. Empty or comments-only text is `Ok(default)` (RG-ST22-1.2).
/// Any problem refuses the whole file: `Err` holds every problem, sorted (RG-ST22-1.6).
pub fn parse(text: &str, readers: &[&dyn Reader]) -> Result<Invariants, Vec<Issue>> {
    let _ = (text, readers);
    todo!("T-2: invariants::parse, RG-ST22-1.1 to 1.8, INV-ST22-2, 3")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust::Rust;

    fn parse_rust(text: &str) -> Result<Invariants, Vec<String>> {
        let r = Rust;
        parse(text, &[&r]).map_err(|v| v.iter().map(ToString::to_string).collect())
    }

    fn problems(text: &str) -> Vec<String> {
        parse_rust(text).expect_err("refused")
    }

    const OK: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n";

    #[test]
    fn accepted_file() {
        let i = parse_rust(OK).unwrap();
        assert_eq!(i.invariants.len(), 1);
        assert_eq!(i.invariants[0].name, "core-alone");
        assert_eq!(i.invariants[0].from.to_string(), "rust:demo_core");
        assert_eq!(i.invariants[0].never_imports.len(), 2);
    }

    #[test]
    fn empty_and_comment_only_are_nothing_declared() {
        for t in ["", "  \n", "# only a comment\n"] {
            assert_eq!(parse_rust(t).unwrap(), Invariants::default());
        }
        assert_eq!(parse_rust("format = 1\n").unwrap(), Invariants::default());
    }

    #[test]
    fn format_problems() {
        assert_eq!(
            problems("[[invariant]]\nname = \"a\"\n")[0],
            ".arbitre/invariants.toml:1:1: missing field \"format\""
        );
        assert_eq!(
            problems("format = 2\n"),
            [
                ".arbitre/invariants.toml:1:10: format 2 is not supported by this arbitre (supported: 1)"
            ]
        );
        assert_eq!(
            problems("format = \"1\"\n"),
            [".arbitre/invariants.toml:1:10: \"format\" must be an integer"]
        );
        assert_eq!(
            problems("format = 1\nextends = \"../org\"\n"),
            [".arbitre/invariants.toml:2:1: unknown field \"extends\""]
        );
    }

    #[test]
    fn missing_description_and_duplicate_are_both_reported_in_order() {
        // A-5.
        let text = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\"]\n\n[[invariant]]\nname = \"core-no-std\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
        assert_eq!(
            problems(text),
            [
                ".arbitre/invariants.toml:9:1: invariant \"core-no-std\": missing field \"description\"",
                ".arbitre/invariants.toml:15:1: invariant \"core-alone\" is declared twice (first at line 3)",
            ]
        );
    }

    #[test]
    fn unknown_rule_family_and_no_rule() {
        let t = "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_calls = [\"rust:y\"]\n";
        let p = problems(t);
        assert!(p.contains(&".arbitre/invariants.toml:6:1: invariant \"a\": unknown field \"never_calls\" (rules known to this arbitre: never_imports)".to_string()), "{p:?}");
        assert!(p.contains(&".arbitre/invariants.toml:2:1: invariant \"a\": no rule (expected one of: never_imports)".to_string()), "{p:?}");
    }

    #[test]
    fn module_name_problems() {
        let t = |from: &str, imp: &str| {
            format!(
                "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"{from}\"\nnever_imports = [\"{imp}\"]\n"
            )
        };
        assert_eq!(
            problems(&t("python:billing", "rust:y")),
            [
                ".arbitre/invariants.toml:5:8: invariant \"a\": language \"python\" is not read by this arbitre (supported: rust)"
            ]
        );
        assert_eq!(
            problems(&t("arbitre_core", "rust:y")),
            [
                ".arbitre/invariants.toml:5:8: invariant \"a\": \"from\" must look like \"rust:crate::module\", got \"arbitre_core\""
            ]
        );
        assert_eq!(
            problems(&t("rust:crate::store", "rust:y"))[0],
            ".arbitre/invariants.toml:5:8: invariant \"a\": \"from\" must look like \"rust:crate::module\", got \"rust:crate::store\""
        );
        assert_eq!(
            problems(&t("rust:a::b", "rust:a"))[0],
            ".arbitre/invariants.toml:6:18: invariant \"a\": \"rust:a\" contains the rule's own scope"
        );
    }

    #[test]
    fn broken_toml_is_one_problem() {
        let p = problems("name = \"x\n");
        assert_eq!(p.len(), 1);
        assert!(p[0].starts_with(".arbitre/invariants.toml:1:"), "{p:?}");
        assert!(p[0].contains(": invalid TOML: "), "{p:?}");
    }

    #[test]
    fn bypass_problems() {
        let base = "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n";
        let p = problems(&format!(
            "{base}[[bypass]]\nfile = \"src/x.rs\"\ninvariant = \"nope\"\nreason = \"r\"\n"
        ));
        assert_eq!(
            p,
            [
                ".arbitre/invariants.toml:9:13: bypass of \"src/x.rs\": invariant \"nope\" is not declared"
            ]
        );
        let ok = format!(
            "{base}[[bypass]]\nfile = \"src/x.rs\"\ninvariant = \"a\"\nreason = \"checked\"\n"
        );
        assert_eq!(parse_rust(&ok).unwrap().bypasses[0].reason, "checked");
    }
}
