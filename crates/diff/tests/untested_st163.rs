//! ST-163 T-3: Decision-Diff lists a changed law rule none of whose checks changed, and still passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::Value;
use anvil_diff::check_against;

const SPEC: &str = include_str!("../../ctdd/tests/laws/pricing.spec");
const REF_HASH: &str = "60ee51bf22bd58ec3f87e09f6699634bca82a2bd474c17549566172b4a45d88d";
const INV: &str = "format = 1\n[[invariant]]\nname = \"r\"\ndescription = \"d\"\nfrom = \"rust:pricing::core\"\nnever_imports = [\"rust:std::fs\"]\n";
const LIB: &str = "#[cfg(test)]\nmod tests {\n    // CTDD: REF-01\n    #[test]\n    fn discount_above_half_is_refused() {\n        assert_eq!(1 + 1, 3);\n    }\n}\n";

fn git(d: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(d)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn put(d: &Path, rel: &str, text: &str) {
    let p = d.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// `main` has the pricing spec; `pr` changes `REF-01` (its hash) and leaves its test as it was.
fn repo(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-st163-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    put(&d, "Cargo.toml", "[package]\nname = \"pricing\"\n");
    put(&d, ".anvil/invariants.toml", INV);
    put(&d, "src/lib.rs", LIB);
    put(&d, "laws/pricing.spec", SPEC);
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "base"]);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    let other = "0".repeat(64);
    put(
        &d,
        "laws/pricing.spec",
        &SPEC
            .replace(REF_HASH, &other)
            .replace("in discount = 51%", "in discount = 52%"),
    );
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "head"]);
    d
}

fn untested(v: &Value) -> Option<&Value> {
    match v {
        Value::Object(m) => m.get("untested_rules"),
        _ => None,
    }
}

#[test]
fn diff_reports_untested_rules_without_failing() {
    let d = repo("untested");
    let out = check_against(&d, Some("main")).expect("a changed rule is a warning, not a failure");
    let want = Value::List(vec![Value::Str("REF-01".into())]);
    assert_eq!(untested(&out), Some(&want));
}

fn note(v: &Value) -> Option<String> {
    match v {
        Value::Object(m) => match m.get("note")? {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// A spec that cannot be read is said; it is not a spec that is not there.
#[test]
fn st225_an_unreadable_spec_is_said_and_a_missing_one_is_not() {
    let d = repo("unread");
    fs::write(d.join("laws/pricing.spec"), b"\xff\xfe\n").unwrap();
    git(&d, &["commit", "-q", "-am", "not text"]);
    let out = check_against(&d, Some("main")).unwrap();
    assert_eq!(untested(&out), None, "nothing is claimed of its rules");
    let said = note(&out).expect("a note");
    assert!(
        said.starts_with("changed law rules not fully compared: laws/pricing.spec at "),
        "{said}"
    );
    fs::remove_file(d.join("laws/pricing.spec")).unwrap();
    git(&d, &["commit", "-q", "-am", "removed"]);
    assert_eq!(note(&check_against(&d, Some("main")).unwrap()), None);
}

/// A spec that was already unreadable and did not change is no news of this change.
#[test]
fn st225_an_unreadable_spec_that_did_not_change_is_not_said() {
    let d = repo("old-unread");
    git(&d, &["checkout", "-q", "main"]);
    fs::write(d.join("laws/pricing.spec"), b"\xff\n").unwrap();
    git(&d, &["commit", "-q", "-am", "unreadable base"]);
    git(&d, &["checkout", "-q", "-b", "elsewhere"]);
    put(&d, "README.md", "x\n");
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "elsewhere"]);
    assert_eq!(note(&check_against(&d, Some("main")).unwrap()), None);
}

/// Two reasons for a note are both kept.
#[test]
fn st225_the_note_keeps_the_refused_base_and_the_unread_spec() {
    let d = repo("two-notes");
    git(&d, &["checkout", "-q", "main"]);
    put(&d, ".anvil/invariants.toml", "format = 2\n");
    git(&d, &["commit", "-q", "-am", "refused base"]);
    git(&d, &["checkout", "-q", "-b", "both"]);
    put(&d, ".anvil/invariants.toml", INV);
    fs::write(d.join("laws/pricing.spec"), b"\xff\n").unwrap();
    git(&d, &["commit", "-q", "-am", "head"]);
    let said = note(&check_against(&d, Some("main")).unwrap()).expect("a note");
    assert!(said.contains("base invariants file refused"), "{said}");
    assert!(
        said.contains("; changed law rules not fully compared: "),
        "{said}"
    );
}
