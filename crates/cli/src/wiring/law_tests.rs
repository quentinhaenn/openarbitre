//! ST-132 T-5 red tests: `law.compile` on a small git repository holding `laws/pricing.law` and crate `pricing`.

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::Value;

use super::*;

const LAW: &str = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile != Management\n\\reject \\with authorization_required\n";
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
    assert!(spec.starts_with("\\spec pricing \\law_hash "), "{spec}");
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
