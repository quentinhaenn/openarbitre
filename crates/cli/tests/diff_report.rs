//! ST-206 PR 3b, T-15 (RG-ST206-42, 43, 51, 52): `diff.report` through the binary on a scratch clone.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value as Json, json};
use support::*;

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

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

const LIB_A: &str = "pub fn a() -> u32 {\n    1\n}\n";
const LIB_B: &str = "pub fn a() -> u32 {\n    2\n}\n\npub fn b() -> u32 {\n    a()\n}\n";
const CARGO_A: &str = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n";
const CARGO_B: &str =
    "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n";

/// A clone of `o/r`: `A` on `main`, `B` on `feat`; module `diff` on, the clone registered by a `summarize`.
struct R {
    dir: PathBuf,
    home: PathBuf,
    a: String,
    b: String,
}

fn fixture(tag: &str) -> R {
    let home = tmp(tag);
    let dir = home.join("clone");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    put(&dir, "Cargo.toml", CARGO_A);
    put(&dir, "src/lib.rs", LIB_A);
    let a = commit(&dir);
    git(&dir, &["remote", "add", "origin", "https://github.com/o/r"]);
    git(&dir, &["switch", "-q", "-c", "feat"]);
    put(&dir, "Cargo.toml", CARGO_B);
    put(&dir, "src/lib.rs", LIB_B);
    let b = commit(&dir);
    let r = R { dir, home, a, b };
    let en = run(&mut on(
        &r.store(),
        &[],
        &["module", "enable", "--module", "diff"],
    ));
    assert_eq!(en.code, 0, "{}", en.stderr);
    let reg = r.call(&["diff", "summarize"]);
    assert_eq!(reg.code, 0, "{} {}", reg.stdout, reg.stderr);
    r
}

impl R {
    fn store(&self) -> PathBuf {
        store(&self.home)
    }

    fn call(&self, args: &[&str]) -> Run {
        let mut a = args.to_vec();
        a.push("--json");
        let mut c = on(&self.store(), &[], &a);
        c.current_dir(&self.dir);
        run(&mut c)
    }

    fn report(&self, extra: &[&str]) -> Run {
        self.call(&[&["diff", "report"], extra].concat())
    }

    fn data(&self, extra: &[&str]) -> Json {
        let r = self.report(extra);
        assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
        success(&doc(&r))
    }

    fn comparisons(&self) -> usize {
        let s = anvil_sqlite::SqliteStore::open(&self.store(), &anvil_sqlite::Options::default())
            .unwrap();
        anvil_core::ready(anvil_core::Store::records(&s, "diff", "comparison"))
            .unwrap()
            .len()
    }
}

fn fails(r: &Run) -> (i64, String) {
    let (_, code, id) = failure(&doc(r));
    (code, id)
}

#[test]
fn a_complete_deterministic_report_over_a_registered_clone() {
    let r = fixture("rep-ok");
    let d = r.data(&["--pr", "o/r#7", "--head", &r.b]);
    let (rep, cmp) = (&d["report"], &d["comparison"]);
    assert_eq!(
        (
            &rep["status"],
            &rep["profile"],
            &rep["schema"],
            &rep["contract"]
        ),
        (
            &json!("complete"),
            &json!("deterministic"),
            &json!(1),
            &json!(1)
        )
    );
    assert_eq!(
        (&rep["repo"], &rep["pr"], &rep["head"]),
        (&json!("o/r"), &json!(7), &json!(r.b))
    );
    assert_eq!(
        rep["base"],
        json!({"requested_ref": "main", "requested_oid": r.a, "resolved": r.a})
    );
    assert_eq!(rep["segmentation"], "canon-2");
    assert_eq!(rep["comparison"], cmp["key"]);
    // The commit message is a source, so the revision is no longer the one of a report without any (W-3).
    assert_ne!(
        rep["context_revision"],
        "9670b5bfb5adf62f45dcee54bf3405a7d8b59ebe1f26bf76e8d787110ee6df9c"
    );
    assert_eq!(
        rep["declared"],
        json!([{
            "id": format!("s-commit-{}-1", &r.b[..12]),
            "role": "unsorted",
            "source": "commit",
            "ref": {"type": "git_commit", "id": r.b, "revision": r.b},
            "text": "c",
        }])
    );
    let names: Vec<&str> = rep["analyzers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        vec!["files", "impact", "laws", "rules", "structural", "tests"]
    );
    assert!(
        rep["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["id"].as_str().unwrap().starts_with("d-o-"))
    );
    assert!(!rep["block_states"].as_object().unwrap().is_empty());
    assert_eq!(rep["withdrawn"], json!([]));
    assert!(
        rep["limits"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["code"] == "review_fields_unavailable")
    );
    assert!(rep.get("interpretation").is_none());
    assert_eq!(cmp["head"], json!(r.b));
}

#[test]
fn a_second_call_returns_the_same_bytes_and_writes_one_comparison() {
    let r = fixture("rep-twice");
    let first = r.report(&["--pr", "o/r#7", "--head", &r.b]);
    let second = r.report(&["--pr", "o/r#7", "--head", &r.b]);
    assert_eq!((first.code, second.code), (0, 0));
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(r.comparisons(), 1);
}

#[test]
fn late_results_are_kept_h1_h2_then_h1_again() {
    let r = fixture("rep-late");
    let h1 = r.b.clone();
    put(&r.dir, "src/lib.rs", "pub fn a() -> u32 {\n    3\n}\n");
    let h2 = commit(&r.dir);
    let c1 = r.data(&["--pr", "o/r#7", "--head", &h1]);
    let c2 = r.data(&["--pr", "o/r#7", "--head", &h2]);
    let again = r.data(&["--pr", "o/r#7", "--head", &h1]);
    assert_eq!(r.comparisons(), 2);
    assert_ne!(c1["comparison"]["key"], c2["comparison"]["key"]);
    assert_eq!(again, c1);
}

#[test]
fn an_explicit_base_and_its_ref_name_enter_the_report_key_not_the_comparison() {
    let r = fixture("rep-base");
    let dflt = r.data(&["--pr", "o/r#7", "--head", &r.b]);
    let same = r.data(&[
        "--pr",
        "o/r#7",
        "--head",
        &r.b,
        "--base",
        &r.a,
        "--base-ref",
        "main",
    ]);
    assert_eq!(dflt, same);
    let other = r.data(&[
        "--pr",
        "o/r#7",
        "--head",
        &r.b,
        "--base",
        &r.a,
        "--base-ref",
        "release",
    ]);
    assert_eq!(other["comparison"], dflt["comparison"]);
    assert_ne!(other["report"]["key"], dflt["report"]["key"]);
    assert_ne!(
        other["report"]["context_revision"],
        dflt["report"]["context_revision"]
    );
    assert_eq!(other["report"]["base"]["requested_ref"], "release");
}

#[test]
fn the_largest_pr_number_is_kept_exact() {
    let r = fixture("rep-maxpr");
    let d = r.data(&["--pr", "o/r#4294967295", "--head", &r.b]);
    assert_eq!(d["report"]["pr"], json!(4_294_967_295u64));
}

#[test]
fn refusals() {
    let r = fixture("rep-refuse");
    let z = "a".repeat(40);
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["--pr", "nope", "--head", &r.b], "pr_input_invalid"),
        (vec!["--pr", "o/r#7", "--head", "abc"], "pr_input_invalid"),
        (
            vec!["--pr", "o/r#7", "--head", &r.b, "--base", &r.a],
            "pr_input_invalid",
        ),
        (
            vec!["--pr", "o/r#7", "--head", &r.b, "--base-ref", "main"],
            "pr_input_invalid",
        ),
        (
            vec!["--pr", "o/r#4294967296", "--head", &r.b],
            "pr_input_invalid",
        ),
        (vec!["--pr", "x/y#1", "--head", &r.b], "pr_not_local"),
        (vec!["--pr", "o/r#7", "--head", &z], "head_unavailable"),
        (
            vec![
                "--pr",
                "o/r#7",
                "--head",
                &r.b,
                "--base",
                &z,
                "--base-ref",
                "gone",
            ],
            "base_unavailable",
        ),
    ];
    for (args, id) in cases {
        let out = r.report(&args);
        assert_eq!(fails(&out), (1, id.to_string()), "{args:?}");
    }
    assert_eq!(r.comparisons(), 0);
}

#[test]
fn a_change_of_301_files_is_a_report_not_a_refusal_and_stores_nothing() {
    let r = fixture("rep-large");
    for i in 0..301 {
        put(&r.dir, &format!("many/f{i}.txt"), "x\n");
    }
    let h = commit(&r.dir);
    let d = r.data(&["--pr", "o/r#7", "--head", &h]);
    let rep = &d["report"];
    assert_eq!(
        (&rep["status"], &rep["reason"]),
        (&json!("unavailable"), &json!("change_too_large"))
    );
    assert!(rep.get("decisions").is_none() && rep.get("residuals").is_none());
    assert!(d.get("comparison").is_none());
    assert_eq!(r.comparisons(), 0);
}

/// RB-E4: `diff.excerpt` of a block's old range at `base.resolved` and new range at `head` gives its removed and added lines.
#[test]
fn every_block_is_reconstructed_by_two_excerpt_calls() {
    let r = fixture("rep-e4");
    {
        use anvil_core::{Author, SimClock, ready};
        use anvil_memory::ops::{self, Ctx};
        let st =
            anvil_sqlite::SqliteStore::open(&r.store(), &anvil_sqlite::Options::default()).unwrap();
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = Ctx::new(&clock, Author::UiUser, "declare");
        let repo = r.dir.canonicalize().unwrap().display().to_string();
        ready(ops::set_project(&st, &ctx, "p", "employer", &[repo])).unwrap();
    }
    let d = r.data(&["--pr", "o/r#7", "--head", &r.b]);
    let cmp = &d["comparison"];
    let (base, head) = (
        cmp["base"]["resolved"].as_str().unwrap(),
        cmp["head"].as_str().unwrap(),
    );
    let lines_at = |rev: &str, path: &str, range: &Json| -> Vec<String> {
        let (s, e) = (
            range["start"].as_u64().unwrap(),
            range["end"].as_u64().unwrap(),
        );
        let args = [
            "diff",
            "excerpt",
            "--repo",
            r.dir.to_str().unwrap(),
            "--ref",
            rev,
            "--path",
            path,
            "--side",
            "new",
            "--start",
            &s.to_string(),
            "--end",
            &e.to_string(),
            "--context",
            "0",
        ];
        let out = r.call(&args);
        assert_eq!(out.code, 0, "{} {}", out.stdout, out.stderr);
        success(&doc(&out))["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["text"].as_str().unwrap().to_string())
            .collect()
    };
    let blocks = cmp["blocks"].as_array().unwrap();
    assert!(!blocks.is_empty());
    let diff = git(&r.dir, &["diff", "-U0", "--no-ext-diff", base, head]);
    let (mut removed, mut added) = (Vec::<String>::new(), Vec::<String>::new());
    for l in diff.lines() {
        if let Some(x) = l.strip_prefix('-').filter(|_| !l.starts_with("---")) {
            removed.push(x.to_string());
        } else if let Some(x) = l.strip_prefix('+').filter(|_| !l.starts_with("+++")) {
            added.push(x.to_string());
        }
    }
    let (mut got_removed, mut got_added) = (Vec::new(), Vec::new());
    for b in blocks {
        let path = b["path"].as_str().unwrap();
        if let Some(o) = b.get("old") {
            got_removed.extend(lines_at(base, b["old_path"].as_str().unwrap_or(path), o));
        }
        if let Some(n) = b.get("new") {
            got_added.extend(lines_at(head, path, n));
        }
    }
    assert_eq!((got_removed, got_added), (removed, added));
}

/// The git guards run before any object read, also when the comparison is already stored (PR 551 review).
#[test]
fn a_stored_comparison_is_not_served_once_the_clone_becomes_a_promisor() {
    let r = fixture("rep-guard-promisor");
    r.data(&["--pr", "o/r#7", "--head", &r.b]);
    assert_eq!(r.comparisons(), 1);
    git(&r.dir, &["config", "remote.origin.promisor", "true"]);
    let out = r.report(&["--pr", "o/r#7", "--head", &r.b]);
    assert_eq!(fails(&out), (1, "partial_clone_unsupported".into()));
}

#[test]
fn a_stored_comparison_is_not_served_once_info_attributes_appears() {
    let r = fixture("rep-guard-attrs");
    r.data(&["--pr", "o/r#7", "--head", &r.b]);
    std::fs::write(r.dir.join(".git/info/attributes"), "* -diff\n").unwrap();
    let out = r.report(&["--pr", "o/r#7", "--head", &r.b]);
    assert_eq!(fails(&out), (1, "unsafe_attributes".into()));
}
