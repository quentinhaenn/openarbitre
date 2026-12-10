//! ST-132 T-5 red tests: `law.compile` on a small git repository holding `laws/pricing.law` and crate `pricing`.

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::Value;

use super::*;

const LAW: &str = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const LIB: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {}\n";

fn repo(tag: &str, law: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("arbitre-law-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::create_dir_all(d.join("laws")).unwrap();
    std::fs::write(
        d.join("Cargo.toml"),
        "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(d.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(d.join("laws/pricing.law"), law).unwrap();
    for args in [&["init", "-q"][..], &["add", "-A"]] {
        assert!(
            Command::new("git")
                .current_dir(&d)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    d
}

fn compile(cwd: &Path, check: bool) -> Result<Value, ActionError> {
    let input = Value::Object(
        [("check".to_string(), Value::Bool(check))]
            .into_iter()
            .collect(),
    );
    run("law.compile", &input, cwd, Path::new(""))
}

#[test]
fn compile_writes_the_spec() {
    let d = repo("write", LAW);
    compile(&d, false).expect("compiles");
    let spec = std::fs::read_to_string(d.join("laws/pricing.spec")).expect("spec written");
    assert!(
        spec.starts_with("\\spec pricing \\rigor Std \\law_hash "),
        "{spec}"
    );
    compile(&d, false).expect("compiles again");
    assert_eq!(
        std::fs::read_to_string(d.join("laws/pricing.spec")).unwrap(),
        spec
    );
}

#[test]
fn check_fails_on_drift_and_writes_nothing() {
    let d = repo("drift", LAW);
    compile(&d, false).expect("compiles");
    let before = std::fs::read(d.join("laws/pricing.spec")).expect("spec written");
    std::fs::write(d.join("laws/pricing.law"), LAW.replace("> 50%", "> 51%")).unwrap();
    let e = compile(&d, true).expect_err("drift refused");
    assert!(e.message().contains("spec_drift"), "{}", e.message());
    assert_eq!(std::fs::read(d.join("laws/pricing.spec")).unwrap(), before);
    // After a compile the check passes.
    compile(&d, false).expect("compiles");
    compile(&d, true).expect("no drift");
}

#[test]
fn errors_are_printed_with_line_and_column() {
    let d = repo("errors", "\\domain pricing\n\n\\foo bar\n");
    let e = compile(&d, false).expect_err("unknown keyword");
    assert!(
        e.message().contains("laws/pricing.law:3:1 unknown_keyword"),
        "{}",
        e.message()
    );
}

// ST-133 T-3 red tests: `law.verify` on a temp repository whose crate uses the runtime.

const FULL_LAW: &str = "\\domain pricing\n\\rigor Full\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const HEAD: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n";
const GOOD: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    for e in arbitre_ctdd::rt::examples(\"REF-01\") {\n        e.get(\"discount\");\n    }\n    for _ in 0..10 {\n        arbitre_ctdd::rt::when(\"REF-01\", true);\n    }\n}\n";
const IDLE: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    arbitre_ctdd::rt::when(\"REF-01\", false);\n}\n";

/// A repository with the crate `pricing` (runtime on), the law and its compiled spec, committed.
fn rt_repo(tag: &str, test: &str) -> PathBuf {
    let d = repo(tag, FULL_LAW);
    let outer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctdd = outer.join("crates/ctdd").canonicalize().unwrap();
    std::fs::write(
        d.join("Cargo.toml"),
        format!(
            "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\narbitre-ctdd = {{ path = {:?}, features = [\"rt\"] }}\n",
            ctdd.display().to_string()
        ),
    )
    .unwrap();
    // The outer lock resolves the dependencies of `arbitre-ctdd` without the network.
    std::fs::copy(outer.join("Cargo.lock"), d.join("Cargo.lock")).unwrap();
    std::fs::write(d.join("src/lib.rs"), format!("{HEAD}{test}")).unwrap();
    compile(&d, false).expect("compiles");
    d
}

fn verify(cwd: &Path) -> Result<Value, ActionError> {
    // The nested cargo builds in the outer target dir: building in the temp repository is too slow.
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let input = Value::Object(
        [("target_dir".to_string(), Value::Str(target))]
            .into_iter()
            .collect(),
    );
    run("law.verify", &input, cwd, Path::new(""))
}

fn lines(v: &Value) -> Vec<String> {
    let Value::Object(o) = v else {
        panic!("object")
    };
    let Some(Value::List(l)) = o.get("verdicts") else {
        panic!("verdicts")
    };
    l.iter()
        .map(|x| match x {
            Value::Str(s) => s.clone(),
            _ => panic!("string"),
        })
        .collect()
}

#[test]
fn verify_passes_a_rule_exercised_enough() {
    let d = rt_repo("verify-pass", GOOD);
    let v = verify(&d).expect("no blocking verdict");
    assert!(
        lines(&v).iter().any(|l| l.starts_with("REF-01 PASS")),
        "{:?}",
        lines(&v)
    );
}

#[test]
fn verify_blocks_a_vacuous_rule_in_full() {
    let d = rt_repo("verify-vacuous", IDLE);
    let e = verify(&d).expect_err("vacuous blocks in Full");
    assert!(e.message().contains("REF-01 VACUOUS"), "{}", e.message());
    assert!(e.message().contains("0 of 10"), "{}", e.message());
}

#[test]
fn outcome_maps_to_its_check() {
    let out = "\
     Running unittests src/lib.rs (target/debug/deps/x-1)\n\nrunning 2 tests\ntest tests::a ... ok\ntest tests::c ... FAILED\n\n\
     Running tests/b.rs (target/debug/deps/b-2)\n\nrunning 1 test\ntest a ... ok\n\n\
     Running tests/d.rs (target/debug/deps/d-3)\n\nrunning 1 test\ntest a ... FAILED\n";
    let got: Vec<(String, bool)> = outcomes("x", out)
        .into_iter()
        .map(|o| (o.test, o.passed))
        .collect();
    let want = [
        ("rust:x::tests::a", true),
        ("rust:x::tests::c", false),
        ("rust:x::tests::b::a", true),
        ("rust:x::tests::d::a", false),
    ];
    assert_eq!(
        got,
        want.iter()
            .map(|(t, p)| (t.to_string(), *p))
            .collect::<Vec<_>>()
    );
}

#[test]
fn verify_refuses_on_drift_before_running() {
    let d = rt_repo("verify-drift", GOOD);
    std::fs::write(
        d.join("laws/pricing.law"),
        FULL_LAW.replace("> 50%", "> 51%"),
    )
    .unwrap();
    let e = verify(&d).expect_err("drift refused");
    assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
    let hits = d.join("target/law-hits");
    let n = std::fs::read_dir(&hits).map(|r| r.count()).unwrap_or(0);
    assert_eq!(n, 0, "no test must have run");
}
