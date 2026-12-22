//! `anvil diff check --base` through the binary on two-commit repositories (ST-24 cases 2, 3, 7,
//! 12, 13, 15, 17, 18, 22, 23, 24; human and `--json`).

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use support::*;

const CARGO: &str = "[workspace]\nmembers = [\"core\", \"store\", \"app\"]\n";
const I1: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"The core depends on nothing else in this workspace.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n\n[[invariant]]\nname = \"core-no-std\"\ndescription = \"The core uses only core and alloc.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
const ALONE_ONLY: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"The core depends on nothing else in this workspace.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n";
const NO_STD_ONLY: &str = "format = 1\n\n[[invariant]]\nname = \"core-no-std\"\ndescription = \"The core uses only core and alloc.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
const CLEAN: &str = "pub struct Money(i64);\n";
const STD: &str = "use std::fmt;\npub struct Money(i64);\n";
const INV: &str = ".anvil/invariants.toml";
const REMOVED: &str = "removed from .anvil/invariants.toml; the base version still applies";

struct Repo {
    dir: PathBuf,
    home: PathBuf,
}

fn pkg(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n")
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// Fixture R1 as commit A (`money`, `inv`); returns the repository and A's sha.
fn base(tag: &str, money: &str, inv: &str) -> (Repo, String) {
    let home = tmp(tag);
    let dir = home.join("r1");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    for (p, t) in [
        ("Cargo.toml", CARGO),
        ("core/Cargo.toml", &pkg("demo-core")),
        ("core/src/lib.rs", "mod money;\npub use money::Money;\n"),
        ("core/src/money.rs", money),
        ("store/Cargo.toml", &pkg("demo-store")),
        ("store/src/lib.rs", "pub struct Db;\n"),
        ("app/Cargo.toml", &pkg("demo-app")),
        ("app/src/main.rs", "fn main() {}\n"),
        (INV, inv),
    ] {
        put(&dir, p, t);
    }
    let a = commit(&dir);
    let r = Repo { dir, home };
    let store_path = r.store();
    let enable = [
        "module",
        "enable",
        "--module",
        "diff",
        "--store",
        store_path.to_str().unwrap(),
    ];
    assert_eq!(anvil(&r.home, &enable).code, 0);
    (r, a)
}

impl Repo {
    fn store(&self) -> PathBuf {
        store(&self.home)
    }

    fn check(&self, args: &[&str]) -> Run {
        let mut a = vec!["diff", "check"];
        a.extend(args);
        let mut c = on(&self.store(), &[], &a);
        c.current_dir(&self.dir);
        run(&mut c)
    }

    fn json(&self, base: &str) -> serde_json::Value {
        let r = self.check(&["--json", &format!("--base={base}")]);
        doc(&r)
    }
}

/// Commit B of case 2: `core-no-std` removed, `money.rs` uses `std::fmt`.
fn case2(tag: &str) -> (Repo, String) {
    let (r, a) = base(tag, CLEAN, I1);
    put(&r.dir, INV, ALONE_ONLY);
    put(&r.dir, "core/src/money.rs", STD);
    commit(&r.dir);
    (r, a)
}

fn field<'a>(d: &'a serde_json::Value, path: &[&str]) -> &'a serde_json::Value {
    path.iter().fold(d, |v, k| &v[*k])
}

#[test]
fn removed_and_violated_fails_with_the_base_rule() {
    let (r, a) = case2("c2");
    assert_eq!(r.check(&[]).code, 0, "without --base the removal passes");
    let out = r.check(&[&format!("--base={a}")]);
    assert_eq!((out.code, out.stdout.as_str()), (1, ""));
    assert!(
        out.stderr.starts_with(&format!(
            "error: diff check failed: 1 violation, 1 invariant weakened\nbase: {a}\nchanged_files: .anvil/invariants.toml\nchanged_files: core/src/money.rs\ncounts.bypassed: 0\ncounts.changed_files: 2\n"
        )),
        "{}",
        out.stderr
    );
    let tail = format!(
        "violations.invariant: core-no-std\nviolations.rule: never_imports\nweakened.detail: {REMOVED}\nweakened.invariant: core-no-std\nweakened.kind: removed\nweakened.violations: 1\n"
    );
    assert!(out.stderr.ends_with(&tail), "{}", out.stderr);
    assert!(
        out.stderr
            .contains("violations.at: core/src/money.rs:1:5\n")
    );

    let j = r.check(&["--json", "--base", &a]);
    assert_eq!(j.code, 1);
    let d = doc(&j);
    assert_eq!(failure(&d), ("refusal".into(), 1, "check_failed".into()));
    assert_eq!(
        d["error"]["message"],
        "diff check failed: 1 violation, 1 invariant weakened"
    );
    assert_eq!(d["data"]["base"], a.as_str());
    assert_eq!(d["data"]["weakened"].as_array().unwrap().len(), 1);
    assert_eq!(
        d["data"]["weakened"][0],
        serde_json::json!({"invariant":"core-no-std","kind":"removed","detail":REMOVED,"violations":1})
    );
    assert_eq!(
        d["data"]["changed_files"],
        serde_json::json!([INV, "core/src/money.rs"])
    );
    assert_eq!(field(&d, &["data", "counts", "weakened"]), 1);
    assert_eq!(field(&d, &["data", "counts", "changed_files"]), 2);
    assert_eq!(d["data"]["violations"][0]["at"], "core/src/money.rs:1:5");
    assert_eq!(d["data"]["verdict"], "fail");
}

#[test]
fn removed_with_clean_code_passes_with_a_warning_entry() {
    let (r, a) = base("c3", CLEAN, I1);
    put(&r.dir, INV, NO_STD_ONLY);
    commit(&r.dir);
    let out = r.check(&[&format!("--base={a}")]);
    assert_eq!((out.code, out.stderr.as_str()), (0, ""));
    assert!(out.stdout.ends_with(&format!(
        "verdict: pass\nweakened.detail: {REMOVED}\nweakened.invariant: core-alone\nweakened.kind: removed\nweakened.violations: 0\n"
    )), "{}", out.stdout);
}

#[test]
fn loosened_entry_dropped_fails_through_the_base_version() {
    let (r, a) = base("c7", CLEAN, I1);
    put(&r.dir, INV, &I1.replace(", \"rust:demo_app\"", ""));
    put(
        &r.dir,
        "core/src/money.rs",
        "use demo_app::Thing;\npub struct Money(i64);\n",
    );
    commit(&r.dir);
    let d = r.json(&a);
    assert_eq!(d["ok"], false);
    let w = &d["data"]["weakened"][0];
    assert_eq!(
        (
            w["invariant"].as_str(),
            w["kind"].as_str(),
            &w["violations"]
        ),
        (Some("core-alone"), Some("loosened"), &serde_json::json!(1))
    );
    assert_eq!(d["data"]["violations"][0]["invariant"], "core-alone");
    assert_eq!(d["data"]["violations"][0]["found"], "rust:demo_app::Thing");
}

#[test]
fn scope_lost_by_a_rename_is_flagged_for_both_rules() {
    let (r, a) = base("c12", CLEAN, I1);
    put(&r.dir, "core/Cargo.toml", &pkg("demo-kernel"));
    commit(&r.dir);
    let d = r.json(&a);
    assert_eq!(d["ok"], true);
    let w: Vec<(&str, &str)> = d["data"]["weakened"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["invariant"].as_str().unwrap(),
                w["kind"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        w,
        [
            ("core-alone", "scope_empty"),
            ("core-no-std", "scope_empty")
        ]
    );
    assert_eq!(d["data"]["counts"]["suspect"], 2);
}

#[test]
fn bypass_added_for_an_unreadable_file_is_reported_and_lifts_it() {
    let (r, a) = base("c13", CLEAN, NO_STD_ONLY);
    put(&r.dir, "core/src/money.rs", "fn f( {\n");
    commit(&r.dir);
    let broken = r.check(&["--json", &format!("--base={a}")]);
    assert_eq!(broken.code, 1);
    let bypass = "\n[[bypass]]\nfile = \"core/src/money.rs\"\ninvariant = \"core-no-std\"\nreason = \"checked by hand\"\n";
    put(&r.dir, INV, &format!("{NO_STD_ONLY}{bypass}"));
    commit(&r.dir);
    let d = r.json(&a);
    assert_eq!(d["ok"], true, "{d}");
    assert_eq!(
        d["data"]["weakened"],
        serde_json::json!([{"invariant":"core-no-std","kind":"bypass_added","detail":"bypass added for core/src/money.rs; check it by hand","violations":0}])
    );
}

#[test]
fn refused_base_file_is_a_note_and_the_head_rules_apply() {
    let (r, a) = base("c15", CLEAN, "format = 2\n");
    put(&r.dir, INV, I1);
    put(&r.dir, "core/src/money.rs", STD);
    commit(&r.dir);
    let d = r.json(&a);
    assert_eq!(
        d["data"]["note"],
        "base invariants file refused (1 problem): treated as none"
    );
    assert_eq!(d["data"]["weakened"], serde_json::json!([]));
    assert_eq!(d["data"]["counts"]["violations"], 1);
    assert_eq!(
        d["error"]["message"],
        "diff check failed: 1 violation; the base's rules were not applied"
    );
    put(&r.dir, "core/src/money.rs", CLEAN);
    let out = r.check(&[&format!("--base={a}")]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("verdict: pass-without-base-rules\n"),
        "{}",
        out.stdout
    );
}

#[test]
fn unknown_history_and_option_like_bases_are_tool_errors() {
    let (r, _) = base("c17", CLEAN, I1);
    let zeros = "0".repeat(40);
    let out = r.check(&[&format!("--base={zeros}")]);
    assert_eq!((out.code, out.stdout.as_str()), (3, ""));
    assert_eq!(
        out.stderr,
        format!(
            "error: cannot read base {zeros}: no merge-base with the checked-out code; fetch the history (actions/checkout: fetch-depth: 0)\n"
        )
    );
    for bad in ["--base=-x", "--base="] {
        let out = r.check(&[bad]);
        assert_eq!(out.code, 3, "{bad}");
        assert_eq!(
            out.stderr,
            "error: base must be a revision, not an option\n"
        );
    }
    assert_eq!(r.check(&["--base"]).code, 2);
}

#[test]
fn output_is_deterministic_human_and_json() {
    let (r, a) = case2("c22");
    let arg = format!("--base={a}");
    let (h1, h2) = (r.check(&[&arg]), r.check(&[&arg]));
    assert_eq!((h1.code, &h1.stderr), (h2.code, &h2.stderr));
    let (j1, j2) = (r.check(&["--json", &arg]), r.check(&["--json", &arg]));
    assert_eq!(j1.stdout, j2.stdout);
}

#[test]
fn merge_base_ignores_what_the_target_branch_did_since() {
    let (r, a) = base("c23", CLEAN, I1);
    git(&r.dir, &["switch", "-q", "-c", "target"]);
    put(&r.dir, INV, NO_STD_ONLY);
    put(&r.dir, "unrelated.txt", "x\n");
    commit(&r.dir);
    git(&r.dir, &["switch", "-q", "-c", "pr", &a]);
    put(&r.dir, "pr.txt", "y\n");
    commit(&r.dir);
    let d = r.json("target");
    assert_eq!(d["ok"], true);
    assert_eq!(d["data"]["base"], a.as_str());
    assert_eq!(d["data"]["weakened"], serde_json::json!([]));
    assert_eq!(d["data"]["changed_files"], serde_json::json!(["pr.txt"]));
}

/// Dogfood: this checkout against itself; what does not depend on other lanes' files.
#[test]
fn dogfooding_with_base_head_changes_nothing() {
    let home = tmp("dogfood-base");
    assert_eq!(
        on_home(&home, &["module", "enable", "--module", "diff"], false).code,
        0
    );
    let r = on_home(&home, &["diff", "check", "--base=HEAD"], true);
    assert_eq!(r.code, 0, "{}", r.stdout);
    let data = success(&doc(&r));
    assert_eq!(data["weakened"], serde_json::json!([]));
    assert_eq!(data["base"].as_str().unwrap().len(), 40);
}
