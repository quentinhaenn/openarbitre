//! ST-23: `never_calls` and `never_typed_as` end to end, Rust sources through the public check.

use arbitre_core::{conforms, encode};
use arbitre_diff::facts::{Reader, Snapshot};
use arbitre_diff::report::output_schema;
use arbitre_diff::rust::Rust;
use arbitre_diff::{Report, check_snapshot};
use proptest::prelude::*;

const TOML: &str = "[package]\nname = \"billing\"\n";

fn inv(rule: &str) -> String {
    format!(
        "format = 1\n[[invariant]]\nname = \"r\"\ndescription = \"d\"\nfrom = \"rust:billing\"\n{rule}\n"
    )
}

fn check_files(files: &[(&str, &str)], invariants: &str) -> Report {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    check_snapshot(&Snapshot::from_files(files), Some(invariants), &readers).expect("accepted")
}

fn check(lib: &str, rule: &str) -> Report {
    check_files(&[("Cargo.toml", TOML), ("src/lib.rs", lib)], &inv(rule))
}

/// `(at, rule, found)` of every violation.
fn found(r: &Report) -> Vec<(String, String, String)> {
    r.violations
        .iter()
        .map(|v| (v.at.clone(), v.rule.clone(), v.found.clone()))
        .collect()
}

fn hit(at: &str, rule: &str, what: &str) -> (String, String, String) {
    (at.into(), rule.into(), what.into())
}

const EXIT: &str = "never_calls = [\"rust:std::process::exit\"]";
const F64: &str = "values_named = [\"amount\"]\nnever_typed_as = [\"rust:f64\"]";

#[test]
fn forbidden_call_is_reported_with_every_field() {
    let r = check("fn f() {\n    std::process::exit(1);\n}\n", EXIT);
    assert!(r.failed());
    assert_eq!(
        found(&r),
        [hit(
            "src/lib.rs:2:5",
            "never_calls",
            "rust:std::process::exit"
        )]
    );
    let v = &r.violations[0];
    assert_eq!(
        (
            v.invariant.as_str(),
            v.description.as_str(),
            v.from.as_str(),
            v.imports.as_deref()
        ),
        ("r", "d", "rust:billing", None)
    );
}

#[test]
fn calls_through_use_alias_and_macro() {
    let at = |l: &str| vec![hit(l, "never_calls", "rust:std::process::exit")];
    for (lib, want) in [
        (
            "use std::process::exit;\nfn f() {\n    exit(1);\n}\n",
            "src/lib.rs:3:5",
        ),
        (
            "use std::process;\nfn f() {\n    process::exit(1);\n}\n",
            "src/lib.rs:3:5",
        ),
        (
            "use std::process::exit as quit;\nfn f() {\n    quit(1);\n}\n",
            "src/lib.rs:3:5",
        ),
        (
            "fn f() {\n    exit(1);\n}\nuse std::process::exit;\n",
            "src/lib.rs:2:5",
        ),
        (
            "use std::process::exit;\nfn f() {\n    println!(\"{}\", exit(1));\n}\n",
            "src/lib.rs:3:20",
        ),
    ] {
        assert_eq!(found(&check(lib, EXIT)), at(want), "{lib}");
    }
    let r = check(
        "fn f() {\n    dbg!(x);\n    std::dbg!(x);\n}\n",
        "never_calls = [\"rust:std::dbg\"]",
    );
    assert_eq!(
        found(&r),
        [
            hit("src/lib.rs:2:5", "never_calls", "rust:std::dbg"),
            hit("src/lib.rs:3:5", "never_calls", "rust:std::dbg"),
        ]
    );
}

#[test]
fn what_is_not_a_forbidden_call() {
    for lib in [
        "use std::process::exit;\n",
        "fn f() {\n    std::process::abort();\n}\n",
        "fn exit() {}\nfn f() {\n    exit();\n}\n",
        "use std::process::*;\nfn f() {\n    exit(1);\n}\n",
        "fn f() {\n    x.exit();\n}\n",
    ] {
        let r = check(lib, EXIT);
        assert_eq!(found(&r), [], "{lib}");
        assert!(!r.failed());
    }
}

#[test]
fn call_outside_from_is_not_reported_and_entry_may_cover_a_module() {
    let lib = "mod other {}\nfn f() {\n    std::process::exit(1);\n}\n";
    let files = [("Cargo.toml", TOML), ("src/lib.rs", lib)];
    let outside = inv(EXIT).replace("rust:billing", "rust:billing::other");
    assert_eq!(found(&check_files(&files, &outside)), []);
    assert_eq!(
        found(&check(lib, "never_calls = [\"rust:std::process\"]")),
        [hit(
            "src/lib.rs:3:5",
            "never_calls",
            "rust:std::process::exit"
        )]
    );
}

#[test]
fn two_entries_covering_one_call_give_one_violation() {
    let r = check(
        "fn f() {\n    std::process::exit(1);\n}\n",
        "never_calls = [\"rust:std::process\", \"rust:std::process::exit\"]",
    );
    assert_eq!(r.violations.len(), 1);
}

#[test]
fn domain_type_field_word_split_and_nesting() {
    let r = check("struct I {\n    amount: f64,\n}\n", F64);
    assert_eq!(
        found(&r),
        [hit(
            "src/lib.rs:2:13",
            "never_typed_as",
            "amount is rust:f64"
        )]
    );

    let r = check(
        "struct I {\n    total_amount: f64,\n    Amount: f64,\n    amounts: f64,\n    TotalAmount: f64,\n}\n",
        F64,
    );
    assert_eq!(
        found(&r),
        [
            hit(
                "src/lib.rs:2:19",
                "never_typed_as",
                "total_amount is rust:f64"
            ),
            hit("src/lib.rs:3:13", "never_typed_as", "Amount is rust:f64"),
        ]
    );

    let r = check("struct I {\n    amount: Option<f64>,\n}\n", F64);
    assert_eq!(
        found(&r),
        [hit(
            "src/lib.rs:2:20",
            "never_typed_as",
            "amount is rust:f64"
        )]
    );

    let r = check("struct I {\n    amount: HashMap<f64, f64>,\n}\n", F64);
    assert_eq!(
        found(&r),
        [
            hit("src/lib.rs:2:21", "never_typed_as", "amount is rust:f64"),
            hit("src/lib.rs:2:26", "never_typed_as", "amount is rust:f64"),
        ]
    );
}

#[test]
fn domain_type_other_types_and_untyped_values_pass() {
    for lib in [
        "struct I {\n    amount: Money,\n    amount2: u64,\n    price: f64,\n}\n",
        "struct I {\n    amount: u64,\n}\n",
        "fn f() {\n    let amount = 1.5;\n}\n",
        "struct I {\n    amount: std::primitive::f64,\n}\n",
    ] {
        assert_eq!(found(&check(lib, F64)), [], "{lib}");
    }
}

#[test]
fn domain_type_parameter_return_let_const_and_trait() {
    let lib = "fn pay(amount: f64) {}\nfn amount() -> f64 {\n    1.0\n}\nconst AMOUNT: f64 = 1.0;\nfn g() {\n    let amount: f64 = 1.0;\n}\ntrait T {\n    fn amount(&self) -> f64;\n}\n";
    let t = |at: &str, name: &str| hit(at, "never_typed_as", &format!("{name} is rust:f64"));
    let want = vec![
        t("src/lib.rs:1:16", "amount"),
        t("src/lib.rs:2:16", "amount"),
        t("src/lib.rs:5:15", "AMOUNT"),
        t("src/lib.rs:7:17", "amount"),
        t("src/lib.rs:10:25", "amount"),
    ];
    let r = check(lib, F64);
    assert_eq!(found(&r), want);
}

#[test]
fn st22_file_gives_the_same_violations_with_rule_and_found() {
    let r = check("use std::fmt;\n", "never_imports = [\"rust:std\"]");
    assert_eq!(
        found(&r),
        [hit("src/lib.rs:1:5", "never_imports", "rust:std::fmt")]
    );
    assert_eq!(r.violations[0].imports.as_deref(), Some("rust:std::fmt"));
}

#[test]
fn refused_files_name_the_problem_and_apply_nothing() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let text = inv("never_imports = [\"rust:std\"]\nnever_calls = [\"rust:std::dbg\"]");
    let e = check_snapshot(&Snapshot::from_files(&[]), Some(&text), &readers).unwrap_err();
    assert_eq!(
        e[0].to_string(),
        ".arbitre/invariants.toml:2:1: invariant \"r\": more than one rule (never_imports, never_calls)"
    );
}

#[test]
fn suspect_unreadable_and_bypass_work_for_new_rules() {
    let files = |lib| [("Cargo.toml", TOML), ("src/lib.rs", lib)];
    let nothing = inv(EXIT).replace("rust:billing", "rust:nothing");
    let r = check_files(&files("fn f() {}\n"), &nothing);
    assert_eq!((r.suspect.len(), r.failed()), (1, false));

    let broken = "fn f( {\n";
    let r = check_files(&files(broken), &inv(EXIT));
    assert!(r.failed());
    assert_eq!(
        (r.unreadable.len(), r.unreadable[0].at.as_str()),
        (1, "src/lib.rs:1:1")
    );

    let with_bypass = format!(
        "{}[[bypass]]\nfile = \"src/lib.rs\"\ninvariant = \"r\"\nreason = \"checked\"\n",
        inv(EXIT)
    );
    let r = check_files(&files(broken), &with_bypass);
    assert!(!r.failed());
    assert_eq!((r.unreadable.len(), r.bypassed.len()), (0, 1));
}

#[test]
fn report_of_each_family_conforms_to_the_schema() {
    let lib =
        "use std::fmt;\nstruct I {\n    amount: f64,\n}\nfn f() {\n    std::process::exit(1);\n}\n";
    let text = format!(
        "{}[[invariant]]\nname = \"c\"\ndescription = \"d\"\nfrom = \"rust:billing\"\n{EXIT}\n[[invariant]]\nname = \"t\"\ndescription = \"d\"\nfrom = \"rust:billing\"\n{F64}\n",
        inv("never_imports = [\"rust:std::fmt\"]")
    );
    let r = check_files(&[("Cargo.toml", TOML), ("src/lib.rs", lib)], &text);
    assert_eq!(r.violations.len(), 3);
    conforms(&output_schema(), &r.to_value()).unwrap();
}

const MULTI: [(&str, &str); 4] = [
    ("Cargo.toml", TOML),
    (
        "src/lib.rs",
        "mod a;\nmod b;\nfn f() {\n    std::process::exit(1);\n}\n",
    ),
    ("src/a.rs", "struct I {\n    amount: f64,\n}\n"),
    (
        "src/b.rs",
        "use std::process::exit;\nfn g() {\n    exit(2);\n}\nfn broken( {\n",
    ),
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn report_is_independent_of_file_order(order in Just(MULTI.to_vec()).prop_shuffle()) {
        let text = format!("{}[[invariant]]\nname = \"t\"\ndescription = \"d\"\nfrom = \"rust:billing\"\n{F64}\n", inv(EXIT));
        let canon = check_files(&MULTI, &text);
        let shuffled = check_files(&order, &text);
        prop_assert_eq!(encode(&canon.to_value()), encode(&shuffled.to_value()));
        prop_assert_eq!(canon.violations.len(), 3);
    }
}

/// `(line, found)` of every violation (`at` is `src/lib.rs:LINE:COL`).
fn lines(r: &Report) -> Vec<(String, String)> {
    r.violations
        .iter()
        .map(|v| {
            (
                v.at.split(':').nth(1).unwrap_or("").to_string(),
                v.found.clone(),
            )
        })
        .collect()
}

fn line1(found: &str) -> Vec<(String, String)> {
    vec![("1".into(), found.into())]
}

const EXIT_T: &str = "rust:std::process::exit";

#[test]
fn forbidden_call_in_a_macro_body_is_a_violation() {
    let r = check(
        "macro_rules! die { () => { std::process::exit(1) } }\n",
        EXIT,
    );
    assert_eq!(lines(&r), line1(EXIT_T));
    // Wrong case: `macro_definition` stays `Skip` -> 0 violations.
}

#[test]
fn unused_macro_still_counts() {
    let r = check(
        "macro_rules! die { () => { std::process::exit(1) } }\nfn f() {}\n",
        EXIT,
    );
    assert_eq!(lines(&r), line1(EXIT_T));
    // Wrong case: only invoked macros checked -> 0 violations.
}

#[test]
fn metavariable_call_is_no_violation() {
    let r = check(
        "use std::process::exit;\nmacro_rules! m { ($exit:expr) => { $exit(1) } }\n",
        EXIT,
    );
    assert_eq!(lines(&r), []);
    // Wrong case: `$exit(` read as the imported `exit` -> 1 violation. Pin: passes before the change.
}

#[test]
fn leading_colons_in_a_token_tree_is_a_violation() {
    let r = check("fn f() { dbg!(::std::process::exit(1)); }\n", EXIT);
    assert_eq!(lines(&r), line1(EXIT_T));
    let r = check(
        "macro_rules! die { () => { ::std::process::exit(1) } }\n",
        EXIT,
    );
    assert_eq!(lines(&r), line1(EXIT_T));
    // Wrong case: the word after a leading `::` dropped -> 0 violations.
}
