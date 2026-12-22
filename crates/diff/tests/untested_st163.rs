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

/// Rule claims and what could not be read, straight from the two trees.
fn rules_of(d: &Path) -> (Vec<String>, Vec<String>) {
    let sha = |r: &str| {
        let out = Command::new("git")
            .current_dir(d)
            .args(["rev-parse", r])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    anvil_diff::summary::untested_rules(
        d,
        (&sha("main"), &sha("HEAD")),
        &anvil_codegraph::extract_rust,
    )
}

/// A check found in no test file may be in the one that has no text: nothing is claimed, the file is named.
#[test]
fn st225_a_test_file_without_text_is_named_when_a_check_is_not_found() {
    let d = repo("bad-test");
    fs::write(
        d.join("src/lib.rs"),
        [LIB.as_bytes(), b"// \xff\n"].concat(),
    )
    .unwrap();
    git(&d, &["commit", "-q", "-am", "not text"]);
    let (rules, unread) = rules_of(&d);
    assert_eq!(rules, Vec::<String>::new());
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(unread[0].starts_with("src/lib.rs at "), "{unread:?}");
}

/// The same with the object of the file missing from the clone.
#[test]
fn st225_a_missing_test_object_is_not_a_missing_test() {
    let d = repo("lost-test");
    let out = Command::new("git")
        .current_dir(&d)
        .args(["rev-parse", "main:src/lib.rs"])
        .output()
        .unwrap();
    let oid = String::from_utf8(out.stdout).unwrap();
    let (dir, file) = oid.trim().split_at(2);
    fs::remove_file(d.join(".git/objects").join(dir).join(file)).unwrap();
    let (rules, unread) = rules_of(&d);
    assert_eq!(rules, Vec::<String>::new());
    assert_eq!(unread.len(), 2, "both sides hold it: {unread:?}");
}

/// A file without text elsewhere is no news when every check is found.
#[test]
fn st225_a_file_without_text_is_not_said_when_the_checks_are_found() {
    let d = repo("bad-other");
    fs::write(d.join("src/other.rs"), b"// \xff\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "a fixture"]);
    let (rules, unread) = rules_of(&d);
    assert_eq!((rules, unread), (vec!["REF-01".to_string()], vec![]));
}

/// The check of a removed rule is not looked for: its absence hides no claim on a changed rule.
#[test]
fn st225_a_removed_rule_hides_no_claim_on_a_changed_one() {
    let d = repo("removed-rule");
    let spec = fs::read_to_string(d.join("laws/pricing.spec")).unwrap();
    let (from, to) = (spec.find("\\rule INV-01"), spec.find("\\rule POL-01"));
    let kept = [&spec[..from.unwrap()], &spec[to.unwrap()..]].concat();
    put(&d, "laws/pricing.spec", &kept);
    fs::write(d.join("src/other.rs"), b"// \xff\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "a rule less"]);
    assert_eq!(rules_of(&d), (vec!["REF-01".to_string()], vec![]));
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
