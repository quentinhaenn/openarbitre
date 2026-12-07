//! `arbitre diff check` through the binary (ST-22 E-ST22-2, 4; acceptance examples A-1 to A-8).

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use support::*;

const CARGO: &str = "[workspace]\nmembers = [\"core\", \"store\", \"app\"]\n";

fn pkg(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n")
}

const I1: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"The core depends on nothing else in this workspace.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n\n[[invariant]]\nname = \"core-no-std\"\ndescription = \"The core uses only core and alloc.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";

const MONEY: &str = "use std::fmt;\nuse demo_store::{Db, open};\npub struct Money(i64);\n";

struct Repo {
    dir: PathBuf,
    home: PathBuf,
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// Fixture R1 (specs, acceptance examples), `git init`, files left untracked.
fn r1(tag: &str, money: &str, invariants: Option<&str>) -> Repo {
    let home = tmp(tag);
    let dir = home.join("r1");
    std::fs::create_dir_all(&dir).unwrap();
    assert!(
        Command::new("git")
            .current_dir(&dir)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success()
    );
    for (p, t) in [
        (".gitignore", "target/\n"),
        ("Cargo.toml", CARGO),
        ("core/Cargo.toml", &pkg("demo-core")),
        ("core/src/lib.rs", "mod money;\npub use money::Money;\n"),
        ("core/src/money.rs", money),
        ("core/tests/it.rs", "use std::collections::HashMap;\n"),
        ("store/Cargo.toml", &pkg("demo-store")),
        ("store/src/lib.rs", "pub struct Db;\npub fn open() {}\n"),
        ("app/Cargo.toml", &pkg("demo-app")),
        ("app/src/main.rs", "use demo_core::Money;\nfn main() {}\n"),
        ("tools/gen.py", "import json\n"),
        ("tools/run.sh", "echo\n"),
        ("README.md", "# demo\n"),
        ("target/debug/junk.rs", "use std::fs;\n"),
    ] {
        put(&dir, p, t);
    }
    if let Some(i) = invariants {
        put(&dir, ".arbitre/invariants.toml", i);
    }
    let r = Repo { dir, home };
    assert_eq!(
        arbitre(
            &r.home,
            &[
                "module",
                "enable",
                "--module",
                "diff",
                "--store",
                r.store().to_str().unwrap()
            ]
        )
        .code,
        0
    );
    r
}

impl Repo {
    fn store(&self) -> PathBuf {
        store(&self.home)
    }

    fn check_in(&self, cwd: &Path, json: bool) -> Run {
        let mut args = vec!["diff", "check"];
        if json {
            args.push("--json");
        }
        let mut c = on(&self.store(), &[], &args);
        c.current_dir(cwd);
        run(&mut c)
    }

    fn check(&self) -> Run {
        self.check_in(&self.dir, false)
    }
}

const NO_FILE: &str = "counts.bypassed: 0\ncounts.checked_files: 0\ncounts.invariants: 0\ncounts.not_checked: 0\ncounts.suspect: 0\ncounts.unreadable: 0\ncounts.violations: 0\nnote: no invariant declared; write them in .arbitre/invariants.toml\nverdict: pass\n";

const GREEN: &str = "counts.bypassed: 0\ncounts.checked_files: 5\ncounts.invariants: 2\ncounts.not_checked: 1\ncounts.suspect: 0\ncounts.unreadable: 0\ncounts.violations: 0\nnot_checked: tools/gen.py\nverdict: pass\n";

const VIOLATIONS: &str = "error: diff check failed: 3 violations\ncounts.bypassed: 0\ncounts.checked_files: 5\ncounts.invariants: 2\ncounts.not_checked: 1\ncounts.suspect: 0\ncounts.unreadable: 0\ncounts.violations: 3\nnot_checked: tools/gen.py\nverdict: fail\nviolations.at: core/src/money.rs:1:5\nviolations.description: The core uses only core and alloc.\nviolations.found: rust:std::fmt\nviolations.from: rust:demo_core::money\nviolations.imports: rust:std::fmt\nviolations.invariant: core-no-std\nviolations.rule: never_imports\nviolations.at: core/src/money.rs:2:18\nviolations.description: The core depends on nothing else in this workspace.\nviolations.found: rust:demo_store::Db\nviolations.from: rust:demo_core::money\nviolations.imports: rust:demo_store::Db\nviolations.invariant: core-alone\nviolations.rule: never_imports\nviolations.at: core/src/money.rs:2:22\nviolations.description: The core depends on nothing else in this workspace.\nviolations.found: rust:demo_store::open\nviolations.from: rust:demo_core::money\nviolations.imports: rust:demo_store::open\nviolations.invariant: core-alone\nviolations.rule: never_imports\n";

const CLEAN_MONEY: &str = "pub struct Money(i64);\n";

#[test]
fn a1_no_invariants_file() {
    let r = r1("a1", MONEY, None);
    let out = r.check();
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (0, NO_FILE, "")
    );
}

#[test]
fn a2_green() {
    let r = r1("a2", CLEAN_MONEY, Some(I1));
    let out = r.check();
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (0, GREEN, "")
    );
}

#[test]
fn a3_violations_human_and_json() {
    let r = r1("a3", MONEY, Some(I1));
    let out = r.check();
    assert_eq!(
        (out.code, out.stdout.as_str(), out.stderr.as_str()),
        (1, "", VIOLATIONS)
    );
    let j = r.check_in(&r.dir, true);
    assert_eq!(j.code, 1);
    let d = doc(&j);
    assert_eq!(failure(&d), ("refusal".into(), 1, "check_failed".into()));
    assert_eq!(d["error"]["message"], "diff check failed: 3 violations");
    assert_eq!(d["data"]["verdict"], "fail");
    assert_eq!(d["data"]["violations"][0]["at"], "core/src/money.rs:1:5");
    assert_eq!(d["data"]["counts"]["violations"], 3);
}

#[test]
fn a5_refused_file_lists_every_problem() {
    let bad = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\"]\n\n[[invariant]]\nname = \"core-no-std\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
    let r = r1("a5", MONEY, Some(bad));
    let out = r.check();
    assert_eq!(out.code, 3);
    assert_eq!(out.stdout, "");
    assert_eq!(
        out.stderr,
        "error: invariants file refused, no invariant applied (2 problems)\nproblems: .arbitre/invariants.toml:9:1: invariant \"core-no-std\": missing field \"description\"\nproblems: .arbitre/invariants.toml:14:1: invariant \"core-alone\" is declared twice (first at line 3)\n"
    );
}

#[test]
fn a7_suspect_never_changes_the_verdict() {
    let inv = format!(
        "{I1}\n[[invariant]]\nname = \"billing-no-mail\"\ndescription = \"d\"\nfrom = \"rust:demo_billing\"\nnever_imports = [\"rust:demo_mail\"]\n"
    );
    let r = r1("a7", CLEAN_MONEY, Some(&inv));
    let out = r.check();
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("counts.suspect: 1\n"));
    assert!(out.stdout.contains(
        "suspect.invariant: billing-no-mail\nsuspect.no_code_matches: rust:demo_billing\n"
    ));
}

#[test]
fn a8_module_off_outside_repository_and_subdirectory() {
    let r = r1("a8", MONEY, Some(I1));
    let from_root = r.check();
    let from_sub = r.check_in(&r.dir.join("core/src"), false);
    assert_eq!(
        (from_sub.code, &from_sub.stdout, &from_sub.stderr),
        (1, &from_root.stdout, &from_root.stderr)
    );

    let home = tmp("a8-off");
    let mut c = on(&store(&home), &[], &["diff", "check"]);
    c.current_dir(&r.dir);
    let off = run(&mut c);
    assert_eq!(off.code, 4);
    assert_eq!(
        off.stderr,
        "error: module diff is not enabled; run: arbitre module enable --module diff\n"
    );

    let outside = tmp("a8-outside");
    let out = r.check_in(&outside, false);
    assert_eq!(out.code, 3);
    let dir = outside.canonicalize().unwrap();
    assert_eq!(
        out.stderr,
        format!(
            "error: not inside a git repository: {}; run arbitre diff check from your repository\n",
            dir.display()
        )
    );
}

#[test]
fn report_does_not_depend_on_environment_or_store_content() {
    let r = r1("env", MONEY, Some(I1));
    let base = r.check();
    let mut c = on(&r.store(), &[], &["diff", "check"]);
    c.current_dir(&r.dir)
        .env("TZ", "Pacific/Auckland")
        .env("LANG", "tr_TR.UTF-8")
        .env("HOME", "/nonexistent");
    let other = run(&mut c);
    assert_eq!((other.code, &other.stderr), (1, &base.stderr));
    // PROP-ST22-2: a fresh store with only `diff` enabled gives the same report.
    let fresh = r1("env-fresh", MONEY, Some(I1));
    let mut c = on(&fresh.store(), &[], &["diff", "check"]);
    c.current_dir(&r.dir);
    assert_eq!(run(&mut c).stderr, base.stderr);
    // ... and so does a store holding another module's data.
    let busy = tmp("env-busy");
    populate(&store(&busy));
    let mut c = on(
        &store(&busy),
        &[],
        &["module", "enable", "--module", "diff"],
    );
    assert_eq!(run(&mut c).code, 0);
    let mut c = on(&store(&busy), &[], &["diff", "check"]);
    c.current_dir(&r.dir);
    assert_eq!(run(&mut c).stderr, base.stderr);
}

#[test]
fn check_writes_nothing_to_the_store_or_the_repository() {
    let r = r1("nowrite", MONEY, Some(I1));
    let status = |d: &Path| {
        let o = Command::new("git")
            .current_dir(d)
            .args(["status", "--porcelain", "--ignored"])
            .output()
            .unwrap();
        String::from_utf8(o.stdout).unwrap()
    };
    let (before, before_git) = (snapshot(&r.store()), status(&r.dir));
    let out = r.check();
    assert_eq!(out.code, 1);
    let after = snapshot(&r.store());
    assert_eq!(before.0.len(), after.0.len());
    assert_eq!(before.0, after.0);
    assert_eq!(before_git, status(&r.dir));
}

/// Spec Q2 (a): conformance runs `diff.check` in the checkout; a `.git`-less copy (a mutation
/// run without `--copy-vcs=true`) would give exit 3 here and break check 6.
#[test]
fn checkout_run_never_exits_3() {
    let home = tmp("guard");
    assert_eq!(
        on_home(&home, &["module", "enable", "--module", "diff"], false).code,
        0
    );
    let out = on_home(&home, &["diff", "check"], false);
    assert!(
        out.code == 0 || out.code == 1,
        "exit {} from the checkout: {}\nMutation copies must keep .git: cargo mutants --copy-vcs=true (PR 0 / CONTRIBUTING.md)",
        out.code,
        out.stderr
    );
}

/// P-11: what OpenArbitre's own check shows, without depending on other lanes' files.
#[test]
fn dogfooding_on_the_checkout() {
    let home = tmp("dogfood");
    assert_eq!(
        on_home(&home, &["module", "enable", "--module", "diff"], false).code,
        0
    );
    let r = on_home(&home, &["diff", "check"], true);
    assert_eq!(r.code, 0, "{}", r.stdout);
    let data = success(&doc(&r));
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.arbitre/invariants.toml");
    let declared = std::fs::read_to_string(file)
        .unwrap()
        .matches("[[invariant]]")
        .count();
    assert_eq!(data["counts"]["invariants"], declared);
    assert_eq!(data["counts"]["suspect"], 0);
    assert_eq!(data["counts"]["unreadable"], 0);
    let nc: Vec<&str> = data["not_checked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for py in ["graph.py", "judge.py", "mutation.py", "test_ci.py"] {
        assert!(nc.contains(&format!("scripts/lib/{py}").as_str()), "{nc:?}");
    }
    assert!(
        nc.iter()
            .all(|p| arbitre_diff::check::KNOWN.contains(&p.rsplit('.').next().unwrap()))
    );
}
/// ST-23: one violation of each new family, JSON fields, exit 1.
#[test]
fn st23_calls_and_domain_types_are_reported() {
    let money =
        "pub struct Money {\n    amount: f64,\n}\npub fn stop() {\n    std::process::exit(1);\n}\n";
    let inv = "format = 1\n\n[[invariant]]\nname = \"no-exit\"\ndescription = \"Only the CLI exits.\"\nfrom = \"rust:demo_core\"\nnever_calls = [\"rust:std::process::exit\"]\n\n[[invariant]]\nname = \"no-float-money\"\ndescription = \"Amounts are never floats.\"\nfrom = \"rust:demo_core\"\nvalues_named = [\"amount\"]\nnever_typed_as = [\"rust:f64\"]\n";
    let r = r1("st23", money, Some(inv));
    let j = r.check_in(&r.dir, true);
    assert_eq!(j.code, 1);
    let d = doc(&j);
    assert_eq!(d["error"]["message"], "diff check failed: 2 violations");
    let v = &d["data"]["violations"];
    let row = |i: usize| {
        ["at", "invariant", "rule", "found"].map(|k| v[i][k].as_str().unwrap().to_string())
    };
    assert_eq!(
        row(0),
        [
            "core/src/money.rs:2:13",
            "no-float-money",
            "never_typed_as",
            "amount is rust:f64"
        ]
    );
    assert_eq!(
        row(1),
        [
            "core/src/money.rs:5:5",
            "no-exit",
            "never_calls",
            "rust:std::process::exit"
        ]
    );
    assert!(v[1].get("imports").is_none());
}
