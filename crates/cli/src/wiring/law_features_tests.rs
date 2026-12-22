//! ST-209 REF decision: `law.verify` enables the features a package declares for it (`[package.metadata.law] features`).

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::Value;

use super::*;

const LAW: &str = "\\domain pricing\n\\rigor Full\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const LIB: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n#[test]\nfn plain() {}\n";
// The tagged test lives in an integration test that exists only with the feature `extra`.
const NEEDS: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    for e in anvil_ctdd::rt::examples(\"REF-01\") {\n        e.get(\"discount\");\n    }\n    for i in 0..10 {\n        anvil_ctdd::rt::when(\"REF-01\", anvil_ctdd::rt::case(&i), true);\n    }\n}\n";

fn git(d: &Path, args: &[&str]) {
    assert!(
        Command::new("git")
            .current_dir(d)
            .args(args)
            .status()
            .unwrap()
            .success()
    );
}

/// A crate `pricing` whose only tagged test needs the feature `extra`; `metadata` is appended to its manifest.
fn repo(tag: &str, metadata: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-law-feat-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::create_dir_all(d.join("tests")).unwrap();
    std::fs::create_dir_all(d.join("laws")).unwrap();
    let outer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctdd = outer.join("crates/ctdd").canonicalize().unwrap();
    std::fs::write(
        d.join("Cargo.toml"),
        format!(
            "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{metadata}\n[features]\nextra = []\n\n[[test]]\nname = \"needs\"\nrequired-features = [\"extra\"]\n\n[dependencies]\nanvil-ctdd = {{ path = {:?}, features = [\"rt\"] }}\n",
            ctdd.display().to_string()
        ),
    )
    .unwrap();
    std::fs::copy(outer.join("Cargo.lock"), d.join("Cargo.lock")).unwrap();
    std::fs::write(d.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(d.join("tests/needs.rs"), NEEDS).unwrap();
    std::fs::write(d.join("laws/pricing.law"), LAW).unwrap();
    std::fs::write(d.join(".gitignore"), "target/\n").unwrap();
    super::tests::settle_lock(&d);
    git(&d, &["init", "-q"]);
    git(&d, &["add", "-A"]);
    let input = Value::Object(
        [("check".to_string(), Value::Bool(false))]
            .into_iter()
            .collect(),
    );
    run("law.compile", &input, &d, Path::new("")).expect("compiles");
    d
}

fn verify(cwd: &Path) -> Result<Value, ActionError> {
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let input = Value::Object(
        [("target_dir".to_string(), Value::Str(target))]
            .into_iter()
            .collect(),
    );
    run("law.verify", &input, cwd, Path::new(""))
}

#[test]
fn a_check_behind_a_feature_reads_missing_without_the_declaration() {
    let d = repo("none", "");
    let e = verify(&d).expect_err("the tagged test did not run");
    assert!(e.message().contains("REF-01 MISSING"), "{}", e.message());
}

#[test]
fn a_feature_declared_for_law_verify_runs_the_check() {
    let d = repo(
        "declared",
        "\n[package.metadata.law]\nfeatures = [\"extra\"]\n",
    );
    let v = verify(&d).expect("the tagged test ran");
    let Value::Object(o) = v else {
        panic!("object")
    };
    let Some(Value::List(l)) = o.get("verdicts") else {
        panic!("verdicts")
    };
    let got: Vec<&str> = l
        .iter()
        .filter_map(|x| {
            if let Value::Str(s) = x {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect();
    assert!(got.iter().any(|s| s.starts_with("REF-01 PASS")), "{got:?}");
}

#[test]
fn features_read_only_from_the_law_table() {
    let toml = "[package]\nname = \"x\"\n\n[package.metadata.other]\nfeatures = [\"no\"]\n\n[package.metadata.law]\nfeatures = [\"a\", \"b-c\"]\n\n[features]\nfeatures = [\"no\"]\n";
    assert_eq!(law_features(toml), ["a", "b-c"]);
    assert!(law_features("[package]\nname = \"x\"\n").is_empty());
}
