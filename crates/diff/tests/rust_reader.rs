//! The Rust reader through the public port (matrix US-4, RG-ST22-4.x, A-6).

use arbitre_diff::facts::{Extraction, Reader, Scope, Snapshot};
use arbitre_diff::rust::Rust;

const CORE_TOML: &str = "[package]\nname = \"demo-core\"\n[dependencies]\ndemo-store = \"1\"\n";

fn read(files: &[(&str, &str)]) -> Extraction {
    Rust.read(&Snapshot::from_files(files))
}

/// `(at, from, target)` of every reference, as strings.
fn refs(e: &Extraction) -> Vec<(String, String, String)> {
    let mut v: Vec<_> = e
        .references
        .iter()
        .map(|r| (r.at.to_string(), r.from.to_string(), r.target.to_string()))
        .collect();
    v.sort();
    v
}

fn core(lib: &str) -> Extraction {
    read(&[("Cargo.toml", CORE_TOML), ("src/lib.rs", lib)])
}

fn targets(lib: &str) -> Vec<String> {
    refs(&core(lib)).into_iter().map(|r| r.2).collect()
}

#[test]
fn use_forms_with_literal_names() {
    assert_eq!(
        targets("use std::{fmt, collections::{HashMap, self as c}};"),
        [
            "rust:std::fmt",
            "rust:std::collections::HashMap",
            "rust:std::collections"
        ]
    );
    assert_eq!(targets("use std::io::*;"), ["rust:std::io"]);
    assert_eq!(targets("use std::fmt as f;"), ["rust:std::fmt"]);
    assert_eq!(targets("extern crate std;"), ["rust:std"]);
    assert_eq!(targets("pub use crate::a::B;"), ["rust:demo_core::a::B"]);
    assert_eq!(targets("use ::std::fmt;"), ["rust:std::fmt"]);
}

#[test]
fn grouped_import_columns() {
    let e = read(&[
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", "mod money;\n"),
        (
            "src/money.rs",
            "use std::fmt;\nuse demo_store::{Db, open};\n",
        ),
    ]);
    assert_eq!(
        refs(&e),
        [
            (
                "src/money.rs:1:5".into(),
                "rust:demo_core::money".into(),
                "rust:std::fmt".into()
            ),
            (
                "src/money.rs:2:18".into(),
                "rust:demo_core::money".into(),
                "rust:demo_store::Db".into()
            ),
            (
                "src/money.rs:2:22".into(),
                "rust:demo_core::money".into(),
                "rust:demo_store::open".into()
            ),
        ]
    );
}

#[test]
fn relative_paths_resolve_to_full_names() {
    let e = read(&[
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", ""),
        ("src/a/mod.rs", ""),
        (
            "src/a/b.rs",
            "use super::money::Money;\nuse self::x::Y;\nuse crate::z::W;\n",
        ),
    ]);
    let t: Vec<String> = refs(&e).into_iter().map(|r| r.2).collect();
    assert_eq!(
        t,
        [
            "rust:demo_core::a::money::Money",
            "rust:demo_core::a::b::x::Y",
            "rust:demo_core::z::W"
        ]
    );
    assert!(refs(&e).iter().all(|r| r.1 == "rust:demo_core::a::b"));
}

#[test]
fn local_module_wins_over_crate_of_the_same_name() {
    let e = read(&[
        ("Cargo.toml", "[package]\nname = \"demo-core\"\n"),
        ("src/lib.rs", "mod store;\nuse store::Db;\nuse other::T;\n"),
        ("src/store.rs", ""),
    ]);
    let t: Vec<String> = refs(&e).into_iter().map(|r| r.2).collect();
    assert_eq!(t, ["rust:demo_core::store::Db", "rust:other::T"]);
}

#[test]
fn module_level_macro_body_is_read_in_place() {
    let e = core("cfg_std! { use std::fmt; }\n");
    assert_eq!(
        refs(&e),
        [(
            "src/lib.rs:1:16".into(),
            "rust:demo_core".into(),
            "rust:std::fmt".into()
        )]
    );
}

#[test]
fn unparsable_macro_bodies_are_skipped() {
    // ST-116 AC-2: a `macro_rules!` body is read; its `use` is a fact like any other.
    assert_eq!(
        targets("macro_rules! m { () => { use std::fmt; } }\n"),
        ["rust:std::fmt"]
    );
    assert!(
        targets("cfg_if! { if #[cfg(x)] { use std::fmt; } else { use std::io; } }\n").is_empty()
    );
    let e = core("cfg_if! { if #[cfg(x)] { use std::fmt; } }\n");
    assert!(
        e.unreadable.is_empty(),
        "a skipped macro body is not an unreadable file"
    );
}

#[test]
fn nested_macro_bodies_stop_at_depth_32_without_crash() {
    let depth = |n: usize| format!("{}use std::fmt;{}\n", "m! { ".repeat(n), " }".repeat(n));
    assert_eq!(targets(&depth(30)), ["rust:std::fmt"]);
    assert!(targets(&depth(40)).is_empty());
}

#[test]
fn cfg_test_and_inline_modules_name_the_deepest_module() {
    let e = core(
        "#[cfg(test)]\nmod t {\n    use std::fmt;\n    mod u { use std::io; }\n}\nuse std::mem;\n",
    );
    assert_eq!(
        refs(&e),
        [
            (
                "src/lib.rs:3:9".into(),
                "rust:demo_core::t".into(),
                "rust:std::fmt".into()
            ),
            (
                "src/lib.rs:4:17".into(),
                "rust:demo_core::t::u".into(),
                "rust:std::io".into()
            ),
            (
                "src/lib.rs:6:5".into(),
                "rust:demo_core".into(),
                "rust:std::mem".into()
            ),
        ]
    );
    let mods: Vec<String> = e.modules.iter().map(ToString::to_string).collect();
    assert!(
        mods.contains(&"rust:demo_core::t::u".to_string()),
        "{mods:?}"
    );
}

#[test]
fn code_paths_count_only_from_a_crate_or_a_known_module() {
    let src = "fn f() {\n    let d = demo_store::open();\n    let m = Money::new();\n    let o = Option::Some(1);\n    let s = Self::x();\n    let t = \"a::b\";\n    let u = std::mem::take(&mut v);\n}\n";
    assert_eq!(
        refs(&core(src)),
        [
            (
                "src/lib.rs:2:13".into(),
                "rust:demo_core".into(),
                "rust:demo_store::open".into()
            ),
            (
                "src/lib.rs:7:13".into(),
                "rust:demo_core".into(),
                "rust:std::mem::take".into()
            ),
        ]
    );
}

#[test]
fn alias_paths_after_use_add_nothing() {
    let t = targets("use std::fmt;\nfn f(_: &dyn fmt::Debug) {}\n");
    assert_eq!(t, ["rust:std::fmt"]);
}

#[test]
fn types_patterns_attributes_and_struct_literals() {
    let src = "struct S { a: demo_store::Db }\n#[tokio::main]\nfn f() { let demo_store::Db { .. } = x; let _ = demo_store::Db {}; }\n";
    let mut t = targets(src);
    t.sort();
    assert_eq!(
        t,
        [
            "rust:demo_store::Db",
            "rust:demo_store::Db",
            "rust:demo_store::Db",
        ]
    );
    // `tokio` is not in this package's prelude: not a reference.
    assert!(!targets(src).iter().any(|x| x.contains("tokio")));
    let with_tokio = read(&[
        (
            "Cargo.toml",
            "[package]\nname = \"p\"\n[dependencies]\ntokio = \"1\"\n",
        ),
        ("src/lib.rs", "#[tokio::main]\nfn f() {}\n"),
    ]);
    assert_eq!(refs(&with_tokio)[0].2, "rust:tokio::main");
}

#[test]
fn macro_arguments_are_scanned_but_strings_are_not() {
    let src = "fn f() {\n    assert_eq!(x, demo_store::open());\n    println!(\"{}\", std::f64::consts::PI);\n    println!(\"demo_store::nope\");\n    let v = vec![demo_store::a(), Money::b()];\n}\n";
    let t = targets(src);
    assert_eq!(
        t,
        [
            "rust:demo_store::open",
            "rust:std::f64::consts::PI",
            "rust:demo_store::a",
        ]
    );
}

#[test]
fn integration_tests_benches_and_build_scripts_are_not_covered() {
    let e = read(&[
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", ""),
        ("tests/it.rs", "use std::fmt;\n"),
        ("build.rs", "use std::fmt;\n"),
    ]);
    assert!(e.references.is_empty());
    assert_eq!(e.checked.len(), 3);
    let covered = |m: &str| {
        e.checked
            .iter()
            .any(|(_, s)| matches!(s, Scope::Module(q) if q.to_string().starts_with(m)))
    };
    assert!(covered("rust:demo_core#tests"));
    assert!(!e.modules.iter().any(|m| m.to_string().contains('#')));
}

#[test]
fn lib_name_and_files_outside_standard_targets() {
    let e = read(&[
        (
            "Cargo.toml",
            "[package]\nname = \"demo-core\"\n[lib]\nname = \"core_lib\"\n",
        ),
        ("src/lib.rs", "use std::fmt;\n"),
        ("custom/x.rs", "use std::fmt;\n"),
        ("stray/y.rs", ""),
    ]);
    assert_eq!(refs(&e)[0].1, "rust:core_lib");
    assert_eq!(e.not_checked, ["custom/x.rs", "stray/y.rs"]);
}

#[test]
fn syntax_error_gives_first_error_location_and_keeps_the_other_facts() {
    let e = read(&[
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", "mod odd;\n"),
        ("src/odd.rs", "use std::io;\npub fn f(\n\nuse std::fmt;\n"),
    ]);
    assert_eq!(e.unreadable.len(), 1);
    let u = &e.unreadable[0];
    assert_eq!(u.path, "src/odd.rs");
    assert_eq!((u.at.line, u.at.column), (4, 1));
    assert!(
        u.detail
            .starts_with("the reader could not parse this part ("),
        "{}",
        u.detail
    );
    assert_eq!(
        u.scope,
        Scope::Module(arbitre_diff::QName::new(
            "rust",
            "::",
            &["demo_core", "odd"]
        ))
    );
    assert!(refs(&e).iter().any(|r| r.2 == "rust:std::io"));
    assert!(
        e.modules
            .iter()
            .any(|m| m.to_string() == "rust:demo_core::odd")
    );
}

#[test]
fn missing_token_is_named() {
    let e = core("fn f() { let x = 1 }\n");
    assert_eq!(e.unreadable.len(), 1);
    assert!(
        e.unreadable[0].detail.contains("missing \";\""),
        "{}",
        e.unreadable[0].detail
    );
}

#[test]
fn unreadable_files_and_broken_manifests() {
    let snap = Snapshot::new(
        vec!["Cargo.toml".into(), "src/lib.rs".into(), "src/b.rs".into()],
        |p| match p {
            "Cargo.toml" => Ok(CORE_TOML.to_string()),
            "src/lib.rs" => Err(arbitre_diff::facts::FileProblem::NotUtf8),
            _ => Err(arbitre_diff::facts::FileProblem::Symlink),
        },
    );
    let e = Rust.read(&snap);
    let d: Vec<(&str, &str, u32, u32)> = e
        .unreadable
        .iter()
        .map(|u| (u.path.as_str(), u.detail.as_str(), u.at.line, u.at.column))
        .collect();
    assert_eq!(
        d,
        [
            ("src/lib.rs", "the file is not valid UTF-8", 1, 1),
            ("src/b.rs", "symbolic link, not followed", 1, 1)
        ]
    );
    let e = read(&[
        ("Cargo.toml", "[package"),
        ("src/lib.rs", "use std::fmt;\n"),
    ]);
    assert_eq!(e.unreadable[0].scope, Scope::AnyOfLanguage("rust"));
    assert!(e.references.is_empty());
}

#[test]
fn lib_and_bin_of_the_same_name_share_modules() {
    let e = read(&[
        ("Cargo.toml", "[package]\nname = \"app\"\n"),
        ("src/lib.rs", "use std::fmt;\n"),
        ("src/main.rs", "use std::io;\n"),
    ]);
    assert!(refs(&e).iter().all(|r| r.1 == "rust:app"));
    assert_eq!(e.checked.len(), 2);
}

fn run_rust(files: &[(&str, &str)], inv: &str) -> arbitre_diff::Report {
    let r = Rust;
    arbitre_diff::check_snapshot(&Snapshot::from_files(files), Some(inv), &[&r]).unwrap()
}

fn rule(name: &str, from: &str, never: &str) -> String {
    format!(
        "[[invariant]]\nname = \"{name}\"\ndescription = \"d\"\nfrom = \"{from}\"\nnever_imports = [\"{never}\"]\n"
    )
}

#[test]
fn unreadable_scope_rules_matrix_us3() {
    let inv = format!(
        "format = 1\n{}{}",
        rule("one", "rust:demo_core", "rust:std"),
        rule("two", "rust:demo_core", "rust:demo_store")
    );
    let files = [
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", "mod odd;\n"),
        ("src/odd.rs", "use std::fmt;\nfn f( {\n"),
    ];
    // Row 6 and 8: in scope, both invariants; the violation before the error is kept.
    let r = run_rust(&files, &inv);
    assert_eq!(r.unreadable.len(), 2);
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.violations[0].at, "src/odd.rs:1:5");
    assert!(r.unreadable[0].problem.ends_with("; check the file by hand, then add a [[bypass]] for this file and invariant in .arbitre/invariants.toml"));
    // Row 7: the same file out of scope costs nothing but is counted.
    let out = run_rust(
        &files,
        &format!("format = 1\n{}", rule("x", "rust:other", "rust:std")),
    );
    assert!(out.unreadable.is_empty());
    assert_eq!(out.checked_files, 2);
    // Row 14: a rule on an inline module of an unreadable file.
    let inline = [
        ("Cargo.toml", CORE_TOML),
        ("src/lib.rs", "mod money;\n"),
        ("src/money.rs", "mod inner { use std::io; }\nfn f( {\n"),
    ];
    let r = run_rust(
        &inline,
        &format!(
            "format = 1\n{}",
            rule("in", "rust:demo_core::money::inner", "rust:std")
        ),
    );
    assert_eq!(r.unreadable.len(), 1);
    assert_eq!(r.violations.len(), 1);
}
/// `(at, target)` of every call, sorted.
fn calls(lib: &str) -> Vec<(String, String)> {
    let mut v: Vec<_> = core(lib)
        .calls
        .iter()
        .map(|r| (r.at.to_string(), r.target.to_string()))
        .collect();
    v.sort();
    v
}

fn call(at: &str, target: &str) -> (String, String) {
    (at.to_string(), target.to_string())
}

#[test]
fn calls_through_use_forms() {
    let exit = call("src/lib.rs:3:5", "rust:std::process::exit");
    assert_eq!(
        calls("use std::process::exit;\nfn f() {\n    exit(1);\n}\n"),
        std::slice::from_ref(&exit)
    );
    assert_eq!(
        calls("use std::process;\nfn f() {\n    process::exit(1);\n}\n"),
        std::slice::from_ref(&exit)
    );
    assert_eq!(
        calls("use std::process::exit as quit;\nfn f() {\n    quit(1);\n}\n"),
        [exit]
    );
    assert_eq!(
        calls("fn f() {\n    std::process::exit(1);\n}\n"),
        [call("src/lib.rs:2:5", "rust:std::process::exit")]
    );
}

#[test]
fn use_after_the_call_still_resolves_it() {
    assert_eq!(
        calls("fn f() {\n    exit(1);\n}\nuse std::process::exit;\n"),
        [call("src/lib.rs:2:5", "rust:std::process::exit")]
    );
}

#[test]
fn a_call_is_not_an_import_a_local_function_a_glob_or_another_module() {
    for lib in [
        "use std::process::exit;\n",
        "fn exit() {}\nfn f() {\n    exit();\n}\n",
        "use std::process::*;\nfn f() {\n    exit(1);\n}\n",
        "mod m {\n    use std::process::exit;\n}\nfn f() {\n    exit(1);\n}\n",
        "fn f() {\n    x.exit();\n}\n",
    ] {
        assert_eq!(calls(lib), [], "{lib}");
    }
}

#[test]
fn macros_bare_and_written_fully() {
    assert_eq!(
        calls("fn f() {\n    dbg!(x);\n    std::dbg!(x);\n    core::panic!();\n}\n"),
        [
            call("src/lib.rs:2:5", "rust:std::dbg"),
            call("src/lib.rs:3:5", "rust:std::dbg"),
            call("src/lib.rs:4:5", "rust:core::panic"),
        ]
    );
}

#[test]
fn bare_call_in_a_macro_argument_needs_its_use() {
    assert_eq!(
        calls("use std::process::exit;\nfn f() {\n    println!(\"{}\", exit(1));\n}\n"),
        [
            call("src/lib.rs:3:20", "rust:std::process::exit"),
            call("src/lib.rs:3:5", "rust:std::println")
        ]
    );
    assert_eq!(
        calls("fn exit() {}\nfn f() {\n    println!(\"{}\", exit(1));\n}\n"),
        [call("src/lib.rs:3:5", "rust:std::println")]
    );
}

#[test]
fn conflicting_use_names_first_by_offset_wins() {
    let lib = "fn a() {\n    use std::process::exit as e;\n    e(1);\n}\nfn b() {\n    use std::mem::take as e;\n    e(2);\n}\n";
    assert_eq!(
        calls(lib),
        [
            call("src/lib.rs:3:5", "rust:std::process::exit"),
            call("src/lib.rs:7:5", "rust:std::process::exit"),
        ]
    );
}

#[test]
fn local_crate_call_resolves_to_this_crate() {
    assert_eq!(
        calls("fn f() {\n    crate::a::g();\n}\n"),
        [call("src/lib.rs:2:5", "rust:demo_core::a::g")]
    );
}

#[test]
fn typed_leaves_carry_module_name_and_written_type() {
    let e = core("mod m {\n    struct I { amount: Option<f64> }\n}\n");
    let mut t: Vec<_> = e
        .typed
        .iter()
        .map(|t| {
            (
                t.at.to_string(),
                t.from.to_string(),
                t.name.clone(),
                t.ty.to_string(),
            )
        })
        .collect();
    t.sort();
    let want = |at: &str, ty: &str| {
        (
            at.to_string(),
            "rust:demo_core::m".to_string(),
            "amount".to_string(),
            ty.to_string(),
        )
    };
    assert_eq!(
        t,
        [
            want("src/lib.rs:2:24", "rust:Option"),
            want("src/lib.rs:2:31", "rust:f64")
        ]
    );
}
