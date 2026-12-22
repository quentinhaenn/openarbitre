//! The report value, its schema, headline and error ids (RG-ST22-2.6, 2.7, G.5).

use std::collections::BTreeSet;

use anvil_core::{ActionError, Property, Schema, Value};

use crate::invariants::Issue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub at: String,
    pub description: String,
    pub from: String,
    /// Which rule fired: `never_imports`, `never_calls` or `never_typed_as`.
    pub rule: String,
    /// The target path, or `<name> is <type>`.
    pub found: String,
    /// Same as `found`, for `never_imports` only.
    pub imports: Option<String>,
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

/// A base invariant the PR removed or weakened, or an alert of the same family (RG-ST24-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weakened {
    pub invariant: String,
    /// `bypass_added`, `loosened`, `removed` or `scope_empty`.
    pub kind: String,
    pub detail: String,
    /// Violations only the base version reports.
    pub violations: usize,
}

/// Every list is already sorted (RG-ST22-2.8). `base`, `weakened` and `changed_files` are
/// emitted only when `base` is set (RG-ST24-7).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub base: Option<String>,
    pub changed_files: Vec<String>,
    pub weakened: Vec<Weakened>,
    /// Changed `.spec` rules with no changed check (ST-163); a warning, never a failure.
    pub untested_rules: Vec<String>,
    pub bypassed: Vec<Bypassed>,
    pub bypasses: usize,
    pub checked_files: usize,
    pub invariants: usize,
    pub note: Option<String>,
    /// The base invariants file is refused: only the head's rules were applied.
    pub base_refused: bool,
    pub not_checked: Vec<String>,
    pub suspect: Vec<Suspect>,
    pub unreadable: Vec<UnreadableEntry>,
    pub violations: Vec<Violation>,
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn obj<const N: usize>(kv: [(&str, Value); N]) -> Value {
    Value::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn int(n: usize) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

fn strs(v: &[String]) -> Value {
    Value::List(v.iter().map(|x| s(x)).collect())
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

impl Report {
    /// `fail` iff violations or unreadable entries (RG-ST22-2.3).
    pub fn failed(&self) -> bool {
        !self.violations.is_empty() || !self.unreadable.is_empty()
    }

    fn verdict(&self) -> &'static str {
        match (self.failed(), self.base_refused) {
            (true, _) => "fail",
            (false, true) => "pass-without-base-rules",
            (false, false) => "pass",
        }
    }

    pub fn to_value(&self) -> Value {
        let mut out = obj([
            (
                "bypassed",
                Value::List(
                    self.bypassed
                        .iter()
                        .map(|b| {
                            obj([
                                ("file", s(&b.file)),
                                ("invariant", s(&b.invariant)),
                                ("problem", s(&b.problem)),
                                ("reason", s(&b.reason)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "counts",
                obj([
                    ("bypassed", int(self.bypasses)),
                    ("checked_files", int(self.checked_files)),
                    ("invariants", int(self.invariants)),
                    ("not_checked", int(self.not_checked.len())),
                    ("suspect", int(self.suspect.len())),
                    ("unreadable", int(self.unreadable.len())),
                    ("violations", int(self.violations.len())),
                ]),
            ),
            ("not_checked", strs(&self.not_checked)),
            (
                "suspect",
                Value::List(
                    self.suspect
                        .iter()
                        .map(|x| {
                            obj([
                                ("invariant", s(&x.invariant)),
                                ("no_code_matches", s(&x.no_code_matches)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "unreadable",
                Value::List(
                    self.unreadable
                        .iter()
                        .map(|u| {
                            obj([
                                ("at", s(&u.at)),
                                ("invariant", s(&u.invariant)),
                                ("problem", s(&u.problem)),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("verdict", s(self.verdict())),
            (
                "violations",
                Value::List(
                    self.violations
                        .iter()
                        .map(|v| {
                            let mut o = obj([
                                ("at", s(&v.at)),
                                ("description", s(&v.description)),
                                ("found", s(&v.found)),
                                ("from", s(&v.from)),
                                ("invariant", s(&v.invariant)),
                                ("rule", s(&v.rule)),
                            ]);
                            if let (Some(i), Value::Object(m)) = (&v.imports, &mut o) {
                                m.insert("imports".into(), s(i));
                            }
                            o
                        })
                        .collect(),
                ),
            ),
        ]);
        let Value::Object(o) = &mut out else {
            unreachable!("obj builds an object")
        };
        if let Some(note) = &self.note {
            o.insert("note".into(), s(note));
        }
        if let Some(base) = &self.base {
            o.insert("base".into(), s(base));
            o.insert("changed_files".into(), strs(&self.changed_files));
            o.insert("weakened".into(), self.weakened_value());
            if !self.untested_rules.is_empty() {
                o.insert("untested_rules".into(), strs(&self.untested_rules));
            }
            if let Some(Value::Object(c)) = o.get_mut("counts") {
                c.insert("weakened".into(), int(self.weakened.len()));
                c.insert("changed_files".into(), int(self.changed_files.len()));
            }
        }
        out
    }

    fn weakened_value(&self) -> Value {
        Value::List(
            self.weakened
                .iter()
                .map(|w| {
                    obj([
                        ("detail", s(&w.detail)),
                        ("invariant", s(&w.invariant)),
                        ("kind", s(&w.kind)),
                        ("violations", int(w.violations)),
                    ])
                })
                .collect(),
        )
    }

    /// `diff check failed: N violation[s], M unreadable file[s][, K invariant[s] weakened]`
    /// (distinct files, D-10).
    pub fn headline(&self) -> String {
        let files: BTreeSet<&str> = self
            .unreadable
            .iter()
            .map(|u| u.at.rsplitn(3, ':').nth(2).unwrap_or(&u.at))
            .collect();
        let weakened = self.weakened.len();
        let parts: Vec<String> = [
            (self.violations.len(), "violation", ""),
            (files.len(), "unreadable file", ""),
            (weakened, "invariant", " weakened"),
        ]
        .into_iter()
        .filter(|(n, ..)| *n > 0)
        .map(|(n, w, tail)| plural(n, w) + tail)
        .collect();
        let tail = if self.base_refused {
            "; the base's rules were not applied"
        } else {
            ""
        };
        format!("diff check failed: {}{tail}", parts.join(", "))
    }

    /// Success `Ok(value)`; failed `Err(check_failed)` carrying the value as `data`.
    pub fn into_result(self) -> Result<Value, ActionError> {
        let v = self.to_value();
        if self.failed() {
            Err(ActionError::refusal("check_failed", self.headline()).with_data(v))
        } else {
            Ok(v)
        }
    }
}

/// `invariants_refused`, exit 3, `data = {problems}` (RG-ST22-1.6).
pub fn refused(problems: &[Issue]) -> ActionError {
    refused_as("invariants file refused, no invariant applied", problems)
}

/// `invariants_refused` for a refused base file that the head replaces with no rule (ST-225).
pub fn base_refused(problems: &[Issue]) -> ActionError {
    refused_as(
        "base invariants file refused and no valid rule replaces it, nothing would be checked",
        problems,
    )
}

fn refused_as(what: &str, problems: &[Issue]) -> ActionError {
    let msg = format!("{what} ({})", plural(problems.len(), "problem"));
    let list = problems.iter().map(|p| s(&p.to_string())).collect();
    ActionError::tool_error("invariants_refused", msg)
        .with_data(obj([("problems", Value::List(list))]))
}

pub fn base_invalid() -> ActionError {
    ActionError::tool_error("base_invalid", "base must be a revision, not an option")
}

pub fn base_unreadable(rev: &str) -> ActionError {
    ActionError::tool_error(
        "base_unreadable",
        format!(
            "cannot read base {rev}: no merge-base with the checked-out code; fetch the history (actions/checkout: fetch-depth: 0)"
        ),
    )
}

/// Note when the base invariants file is refused and treated as none (RG-ST24-3).
pub fn base_refused_note(problems: usize) -> String {
    format!(
        "base invariants file refused ({}): treated as none",
        plural(problems, "problem")
    )
}

/// Note when changed law rules could not be compared with their checks (ST-225).
pub fn unread_rules_note(what: &[String]) -> String {
    format!(
        "changed law rules not fully compared: {} cannot be read or parsed",
        what.join(", ")
    )
}

pub fn not_a_repository(dir: &str) -> ActionError {
    ActionError::tool_error(
        "not_a_repository",
        format!("not inside a git repository: {dir}; run anvil diff check from your repository"),
    )
}

pub fn repository_unreadable(cause: &str) -> ActionError {
    ActionError::tool_error(
        "repository_unreadable",
        format!("cannot list the repository files: {cause}"),
    )
}

fn prop(name: &str, description: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: description.into(),
        required,
        schema,
    }
}

fn text(name: &str, description: &str) -> Property {
    prop(
        name,
        description,
        true,
        Schema::String {
            min_length: None,
            max_length: None,
        },
    )
}

fn list_of(name: &str, description: &str, props: Vec<Property>) -> Property {
    prop(
        name,
        description,
        true,
        Schema::List(Box::new(Schema::Object(props))),
    )
}

pub fn output_schema() -> Schema {
    let count = |n: &str, d: &str| {
        prop(
            n,
            d,
            true,
            Schema::Integer {
                minimum: Some(0),
                maximum: None,
            },
        )
    };
    let optional = |p: Property| Property {
        required: false,
        ..p
    };
    Schema::Object(vec![
        optional(text("base", "Merge-base sha; only with --base.")),
        list_of(
            "bypassed",
            "The [[bypass]] tables of the invariants file.",
            vec![
                text("file", "Bypassed file."),
                text("invariant", "Bypassed invariant."),
                text("problem", "Why it is needed, or why it is not."),
                text("reason", "The reason written in the file."),
            ],
        ),
        optional(prop(
            "changed_files",
            "Tracked paths changed from the base to the working tree; only with --base.",
            true,
            Schema::List(Box::new(Schema::String {
                min_length: None,
                max_length: None,
            })),
        )),
        prop(
            "counts",
            "Totals.",
            true,
            Schema::Object(vec![
                count("bypassed", "Bypass tables."),
                optional(count("changed_files", "Changed files; only with --base.")),
                count("checked_files", "Files a reader handled."),
                count("invariants", "Declared invariants."),
                count("not_checked", "Files no reader handles."),
                count("suspect", "Invariants matching no code."),
                count("unreadable", "Unreadable entries."),
                count("violations", "Violations."),
                optional(count("weakened", "Weakenings; only with --base.")),
            ]),
        ),
        prop(
            "note",
            "Present when no invariant is declared, the base file is refused, or a law spec or its tests cannot be read.",
            false,
            Schema::String {
                min_length: None,
                max_length: None,
            },
        ),
        prop(
            "not_checked",
            "Source files in a language no reader handles.",
            true,
            Schema::List(Box::new(Schema::String {
                min_length: None,
                max_length: None,
            })),
        ),
        list_of(
            "suspect",
            "Invariants whose scope matches no code.",
            vec![
                text("invariant", "Invariant name."),
                text("no_code_matches", "Its `from`."),
            ],
        ),
        list_of(
            "unreadable",
            "Files in scope the reader could not read entirely.",
            vec![
                text("at", "First error, path:line:column."),
                text("invariant", "Invariant name."),
                text("problem", "What to do."),
            ],
        ),
        prop(
            "verdict",
            "pass, fail, or pass-without-base-rules: the base invariants file is refused and only the head's rules were applied.",
            true,
            Schema::Enum(vec![
                "pass".into(),
                "pass-without-base-rules".into(),
                "fail".into(),
            ]),
        ),
        list_of(
            "violations",
            "Rule violations found.",
            vec![
                text("at", "path:line:column."),
                text("description", "The invariant's description."),
                text("found", "Imported or called item, or `<name> is <type>`."),
                text("from", "Module holding the code."),
                prop(
                    "imports",
                    "Imported item; only for never_imports.",
                    false,
                    Schema::String {
                        min_length: None,
                        max_length: None,
                    },
                ),
                text("invariant", "Invariant name."),
                text("rule", "never_imports, never_calls or never_typed_as."),
            ],
        ),
        optional(prop(
            "untested_rules",
            "Changed law rules none of whose checks changed; only with --base.",
            true,
            Schema::List(Box::new(Schema::String {
                min_length: None,
                max_length: None,
            })),
        )),
        optional(list_of(
            "weakened",
            "Base invariants removed or weakened, and bypasses added; only with --base.",
            vec![
                text("detail", "What changed."),
                text("invariant", "Invariant name."),
                text(
                    "kind",
                    "removed, loosened, scope_empty or bypass_added (add-only).",
                ),
                prop(
                    "violations",
                    "Violations only the base version reports.",
                    true,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: None,
                    },
                ),
            ],
        )),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvil_core::{Category, conforms, encode};

    fn violation(at: &str, inv: &str) -> Violation {
        Violation {
            at: at.into(),
            description: "d".into(),
            from: "rust:a".into(),
            rule: "never_imports".into(),
            found: "rust:std::fmt".into(),
            imports: Some("rust:std::fmt".into()),
            invariant: inv.into(),
        }
    }

    #[test]
    fn violation_value_per_rule_conforms_to_schema() {
        let calls = Violation {
            rule: "never_calls".into(),
            found: "rust:std::process::exit".into(),
            imports: None,
            ..violation("a.rs:3:5", "x")
        };
        let typed = Violation {
            rule: "never_typed_as".into(),
            found: "amount is rust:f64".into(),
            imports: None,
            ..violation("a.rs:2:21", "y")
        };
        let r = Report {
            violations: vec![violation("a.rs:1:5", "x"), calls, typed],
            ..Report::default()
        };
        let v = r.to_value();
        conforms(&output_schema(), &v).unwrap();
        let e = encode(&v);
        assert!(e.contains(r#"{"at":"a.rs:1:5","description":"d","found":"rust:std::fmt","from":"rust:a","imports":"rust:std::fmt","invariant":"x","rule":"never_imports"}"#), "{e}");
        assert!(e.contains(r#"{"at":"a.rs:3:5","description":"d","found":"rust:std::process::exit","from":"rust:a","invariant":"x","rule":"never_calls"}"#), "{e}");
        assert!(e.contains(r#"{"at":"a.rs:2:21","description":"d","found":"amount is rust:f64","from":"rust:a","invariant":"y","rule":"never_typed_as"}"#), "{e}");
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
        let mut r = Report {
            violations: vec![violation("a.rs:1:1", "x")],
            ..Report::default()
        };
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
            note: Some("no invariant declared; write them in .anvil/invariants.toml".into()),
            ..Report::default()
        };
        let v = r.to_value();
        conforms(&output_schema(), &v).unwrap();
        assert!(
            encode(&v).contains(
                r#""note":"no invariant declared; write them in .anvil/invariants.toml""#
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

    fn weak(kind: &str) -> Weakened {
        Weakened {
            invariant: "x".into(),
            kind: kind.into(),
            detail: "dd".into(),
            violations: 2,
        }
    }

    #[test]
    fn base_keys_only_with_a_base_and_conform_to_the_schema() {
        let mut r = Report {
            violations: vec![violation("a.rs:1:5", "x")],
            ..Report::default()
        };
        let plain = encode(&r.to_value());
        assert!(
            !plain.contains("weakened")
                && !plain.contains("changed_files")
                && !plain.contains("\"base\"")
        );
        r.base = Some("0123456789012345678901234567890123456789".into());
        r.changed_files = vec!["a.rs".into()];
        r.weakened = ["bypass_added", "loosened", "removed", "scope_empty"]
            .map(weak)
            .to_vec();
        let v = r.to_value();
        conforms(&output_schema(), &v).unwrap();
        let e = encode(&v);
        assert!(e.starts_with(r#"{"base":"0123456789012345678901234567890123456789","bypassed":[],"changed_files":["a.rs"],"counts":{"bypassed":0,"changed_files":1,"#), "{e}");
        assert!(e.contains(r#""weakened":[{"detail":"dd","invariant":"x","kind":"bypass_added","violations":2},"#), "{e}");
        assert!(e.contains(r#""violations":1,"weakened":4}"#), "{e}");
        assert_eq!(
            r.headline(),
            "diff check failed: 1 violation, 4 invariants weakened"
        );
        r.weakened.truncate(1);
        assert_eq!(
            r.headline(),
            "diff check failed: 1 violation, 1 invariant weakened"
        );
        // A weakening alone never fails the check.
        r.violations.clear();
        assert!(!r.failed());
        assert!(r.into_result().is_ok());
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
            r#"{"problems":[".anvil/invariants.toml:9:1: t"]}"#
        );
        let e = not_a_repository("/tmp/x");
        assert_eq!(e.id(), "not_a_repository");
        assert_eq!(
            e.message(),
            "not inside a git repository: /tmp/x; run anvil diff check from your repository"
        );
        let e = repository_unreadable("boom");
        assert_eq!(
            (e.category(), e.id()),
            (Category::ToolError, "repository_unreadable")
        );
        assert!(e.message().contains("boom"));
    }
}
