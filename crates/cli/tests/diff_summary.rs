//! `anvil diff summarize`, `diff summary` and `diff hook install` through the binary on
//! temporary repositories and a real push (ST-64 `02_specs.md` cases; each test names its case).
//!
//! | case | test | case | test |
//! |---|---|---|---|
//! | 1 | `case01_violation` | 22 | `case22_pr_input_invalid` |
//! | 2 | `case02_04_verdicts` | 23 | `case23_pr_not_local` |
//! | 3 | `case02_04_verdicts` | 24 | `case24_entry_that_no_longer_holds` |
//! | 4 | `case02_04_verdicts` | 25, 28 | `case25_28_summarize_pr_fetches_and_moves_no_ref` |
//! | 5 | `case05_08_zones` | 26 | `case26_head_present_no_fetch` |
//! | 6 | `case05_08_zones` | 27 | `case27_head_not_fetchable` |
//! | 7 | `case05_08_zones` | 29 | `case29_damaged_record` |
//! | 8 | `case05_08_zones` | 30 | `case30_mismatch_refused` |
//! | 9 | `case09_bad_zones_file` | 31 | `case31_hook_install_fresh` |
//! | 10 | `case10_unreadable_code` | 32 | `case32_hook_foreign` |
//! | 11 | `case11_rules_sorted_all_present` | 33 | `case33_hook_honours_hooks_path` |
//! | 12, 13 | `case12_13_stored_by_head_offline` | 34 | `case34_hook_on_a_real_push` |
//! | 14 | `case14_idempotent` | 35 | `case35_hook_never_blocks` |
//! | 15 | `case15_new_head_old_kept` | 36 | `case36_hook_skips_deletions_and_tags` |
//! | 16 | `case16_dirty_tree` | 37 | `case37_linked_worktree` |
//! | 17 | `case17_head_other_than_head` | 38 | `case38_concurrent_summarize` |
//! | 18 | `case18_base_is_computed_not_stored` | 39 | `crates/web/ui/src/greyed.test.ts` |
//! | 19 | `case19_no_base_ref` | 40 | `tests/conformance.rs`, `tests/network.rs` |
//! | 20, 21 | `case20_21_head_unknown_and_bad_input` | 41 | `case41_summary_is_a_pure_read` |
//! | | | root rule | `hook_install_wants_the_repository_root` |

mod support;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value as Json, json};
use support::network::{Mode, Observer};
use support::*;

const CARGO: &str = "[workspace]\nmembers = [\"core\", \"store\", \"app\"]\n";
const I1: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"The core depends on nothing else in this workspace.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n\n[[invariant]]\nname = \"core-no-std\"\ndescription = \"The core uses only core and alloc.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
const ALONE_ONLY: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"The core depends on nothing else in this workspace.\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n";
const CLEAN: &str = "pub struct Money(i64);\n";
const STD: &str = "use std::fmt;\npub struct Money(i64);\n";
const INV: &str = ".anvil/invariants.toml";
const MONEY: &str = "core/src/money.rs";
const ZONES: &str = ".ctdd/stories/ST-01/zones.toml";
const ZONES_TEXT: &str = "Full = [\"core/**\"]\nStd = [\"app/**\"]\nGen = [\"docs/**\"]\n";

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
            // no background maintenance: its lock comes and goes among the objects case 41 compares
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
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

fn pkg(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n")
}

/// A repository, its store (module `diff` enabled) and the environment of every run.
struct R {
    dir: PathBuf,
    home: PathBuf,
    vars: Vec<(OsString, OsString)>,
}

/// Fixture G1: commit A on `main` (`zones`: with the zones file), then branch `feat`.
fn g1(tag: &str, zones: bool) -> (R, String) {
    let home = tmp(tag);
    let dir = home.join("g1");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    let mut files = vec![
        ("Cargo.toml", CARGO.to_string()),
        ("core/Cargo.toml", pkg("demo-core")),
        (
            "core/src/lib.rs",
            "mod money;\npub use money::Money;\n".into(),
        ),
        (MONEY, CLEAN.into()),
        ("store/Cargo.toml", pkg("demo-store")),
        ("store/src/lib.rs", "pub struct Db;\n".into()),
        ("app/Cargo.toml", pkg("demo-app")),
        ("app/src/main.rs", "fn main() {}\n".into()),
        (INV, I1.into()),
    ];
    if zones {
        files.push((ZONES, ZONES_TEXT.into()));
    }
    for (p, t) in &files {
        put(&dir, p, t);
    }
    let a = commit(&dir);
    git(&dir, &["switch", "-q", "-c", "feat"]);
    let r = R {
        dir,
        home,
        vars: Vec::new(),
    };
    enable(&r.store(), &r.vars);
    (r, a)
}

fn enable(store: &Path, vars: &[(OsString, OsString)]) {
    let r = run(&mut on(
        store,
        vars,
        &["module", "enable", "--module", "diff"],
    ));
    assert_eq!(r.code, 0, "{}", r.stderr);
}

impl R {
    fn store(&self) -> PathBuf {
        store(&self.home)
    }

    fn at(&self, cwd: &Path, args: &[&str]) -> Run {
        let mut a = args.to_vec();
        a.push("--json");
        let mut c = on(&self.store(), &self.vars, &a);
        c.current_dir(cwd);
        run(&mut c)
    }

    fn summarize(&self, args: &[&str]) -> Run {
        self.at(&self.dir, &[&["diff", "summarize"], args].concat())
    }

    fn summary(&self, pr: &str, head: &str) -> Run {
        self.at(&self.dir, &["diff", "summary", "--pr", pr, "--head", head])
    }

    /// Data of a success run.
    fn ok(&self, r: &Run) -> Json {
        assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
        success(&doc(r))
    }
}

/// `(exit code, error id)` of a failed run.
fn fails(r: &Run) -> (i64, String) {
    let (_, code, id) = failure(&doc(r));
    (code, id)
}

fn rule(name: &str, state: &str, n: u64) -> Json {
    json!({"name": name, "state": state, "violations": n})
}

fn summarized(r: &R, args: &[&str]) -> Json {
    let out = r.summarize(args);
    r.ok(&out)
}

// ---- cases 1 to 11: the summary

#[test]
fn case01_violation() {
    let (r, a) = g1("s1", true);
    put(&r.dir, MONEY, STD);
    let b = commit(&r.dir);
    let d = summarized(&r, &[]);
    // ST-118 (add-only keys, 02_specs.md paragraph 1): `decisions` and `impact` join the summary.
    let want = json!({"verdict": "fail", "head": b, "base": a, "written": true, "zones": ["Full"], "zones_lowered": [],
        "rules": [rule("core-alone", "ok", 0), rule("core-no-std", "violated", 1)], "base_refused": false,
        "analysis": format!("1+extractor-{}", anvil_codegraph::EXTRACTOR_VERSION),
        "decisions": [], "impact": {"tests": [], "untouched_callers": []}});
    assert_eq!(d, want);
}

/// Cases 2 to 4. Row: label, files written, verdict, (state, violations) of the two rules, zones if asserted.
#[test]
fn case02_04_verdicts() {
    type Files = &'static [(&'static str, &'static str)];
    type Rules = [(&'static str, u64); 2];
    type Zones = Option<&'static [&'static str]>;
    let rows: [(&str, Files, &str, Rules, Zones); 3] = [
        (
            "case02_weakened_only",
            &[(INV, ALONE_ONLY)],
            "pass",
            [("ok", 0), ("weakened", 0)],
            None,
        ),
        (
            "case03_removed_and_violated",
            &[(INV, ALONE_ONLY), (MONEY, STD)],
            "fail",
            [("ok", 0), ("violated", 1)],
            None,
        ),
        (
            "case04_clean",
            &[("docs/a.md", "x\n")],
            "pass",
            [("ok", 0), ("ok", 0)],
            Some(&["Gen"]),
        ),
    ];
    for (label, files, verdict, [(s1, n1), (s2, n2)], zones) in rows {
        let (r, _) = g1(label, true);
        for (p, t) in files {
            put(&r.dir, p, t);
        }
        commit(&r.dir);
        let d = summarized(&r, &[]);
        assert_eq!(d["verdict"], verdict, "{label}");
        let rules = json!([rule("core-alone", s1, n1), rule("core-no-std", s2, n2)]);
        assert_eq!(d["rules"], rules, "{label}");
        if let Some(z) = zones {
            assert_eq!(d["zones"], json!(z), "{label}");
        }
    }
}

/// Cases 5 to 8. Row: label, zones file present, files written, zones of the summary.
#[test]
fn case05_08_zones() {
    type Files = &'static [(&'static str, &'static str)];
    let rows: [(&str, bool, Files, &[&str]); 4] = [
        (
            "case05_zone_order_and_dedup",
            true,
            &[
                ("docs/a.md", "x\n"),
                ("app/x.rs", "x\n"),
                ("core/y.rs", "x\n"),
                ("core/z.rs", "x\n"),
            ],
            &["Full", "Std", "Gen"],
        ),
        ("case06_no_zones_file", false, &[("docs/a.md", "x\n")], &[]),
        (
            "case07_uncovered_path",
            true,
            &[("scripts/x.sh", "x\n")],
            &["Full"],
        ),
        (
            "case08_strictest_wins",
            true,
            &[
                (ZONES, "Gen = [\"core/**\"]\n"),
                (
                    ".ctdd/stories/ST-02/zones.toml",
                    "Full = [\"core/src/money.rs\"]\n",
                ),
                (MONEY, "pub struct Money(i64, i64);\n"),
            ],
            &["Full"],
        ),
    ];
    for (label, zones_file, files, want) in rows {
        let (r, _) = g1(label, zones_file);
        for (p, t) in files {
            put(&r.dir, p, t);
        }
        commit(&r.dir);
        assert_eq!(summarized(&r, &[])["zones"], json!(want), "{label}");
    }
}

#[test]
fn case09_bad_zones_file() {
    let (r, _) = g1("s9", true);
    put(&r.dir, ZONES, "Fast = [\"core/**\"]\n");
    let b = commit(&r.dir);
    let out = r.summarize(&[]);
    assert_eq!(fails(&out), (1, "check_failed_unreadable".into()));
    assert!(out.stdout.contains(ZONES), "{}", out.stdout);
    let again = r.summary("o/r#1", &b);
    assert_eq!(fails(&again), (1, "pr_not_local".into()), "nothing stored");
}

#[test]
fn case10_unreadable_code() {
    let (r, _) = g1("s10", true);
    std::fs::write(r.dir.join("core/src/bad.rs"), [0xff, 0xfe, 0xfd]).unwrap();
    put(
        &r.dir,
        "core/src/lib.rs",
        "mod money;\nmod bad;\npub use money::Money;\n",
    );
    let b = commit(&r.dir);
    let out = r.summarize(&[]);
    assert_eq!(
        fails(&out),
        (1, "check_failed_unreadable".into()),
        "{}",
        out.stdout
    );
    assert_eq!(
        fails(&r.summary("o/r#1", &b)),
        (1, "pr_not_local".into()),
        "nothing stored"
    );
}

#[test]
fn case11_rules_sorted_all_present() {
    let (r, _) = g1("s11", true);
    let third = "\n[[invariant]]\nname = \"a-first\"\ndescription = \"d\"\nfrom = \"rust:demo_store\"\nnever_imports = [\"rust:demo_app\"]\n";
    put(&r.dir, INV, &format!("{I1}{third}"));
    commit(&r.dir);
    let d = summarized(&r, &[]);
    let names: Vec<&str> = d["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["a-first", "core-alone", "core-no-std"]);
}

// ---- cases 12 to 21: the record and the inputs

#[test]
fn case12_13_stored_by_head_offline() {
    let o = Observer::start(Mode::Cut);
    let (mut r, _) = g1("s12", true);
    r.vars = o.env();
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    let mut stored = summarized(&r, &[]);
    stored.as_object_mut().unwrap().remove("written");
    stored["freshness"] = json!("unknown"); // no clone to read the merge base in (ST-225)
    let read = r.summary("o/r#1", &b);
    assert_eq!(
        r.ok(&read),
        stored,
        "answered from the store, no clone entry needed"
    );
    assert!(o.take().is_empty(), "no connection attempt");
}

#[test]
fn case14_idempotent() {
    let (r, _) = g1("s14", true);
    put(&r.dir, "docs/a.md", "x\n");
    commit(&r.dir);
    assert_eq!(summarized(&r, &[])["written"], true);
    let before = snapshot(&r.store()).0.len();
    let second = summarized(&r, &[]);
    assert_eq!(second["written"], false);
    assert_eq!(
        snapshot(&r.store()).0.len(),
        before,
        "the log gains no write"
    );
}

#[test]
fn case15_new_head_old_kept() {
    let (r, _) = g1("s15", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    summarized(&r, &[]);
    put(&r.dir, MONEY, STD);
    let c = commit(&r.dir);
    summarized(&r, &[]);
    let (sb, sc) = (r.summary("o/r#1", &b), r.summary("o/r#1", &c));
    let (db, dc) = (r.ok(&sb), r.ok(&sc));
    assert_eq!(
        (db["head"].as_str(), db["verdict"].as_str()),
        (Some(b.as_str()), Some("pass"))
    );
    assert_eq!(
        (dc["head"].as_str(), dc["verdict"].as_str()),
        (Some(c.as_str()), Some("fail"))
    );
}

#[test]
fn case16_dirty_tree() {
    let (r, _) = g1("s16", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    put(&r.dir, MONEY, STD);
    put(&r.dir, "untracked.txt", "u\n");
    let status = git(&r.dir, &["status", "--porcelain"]);
    let d = summarized(&r, &[]);
    assert_eq!(
        (d["head"].as_str(), d["verdict"].as_str()),
        (Some(b.as_str()), Some("pass"))
    );
    assert_eq!(
        git(&r.dir, &["status", "--porcelain"]),
        status,
        "working tree untouched"
    );
    assert_eq!(std::fs::read_to_string(r.dir.join(MONEY)).unwrap(), STD);
}

#[test]
fn case17_head_other_than_head() {
    let (r, _) = g1("s17", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    put(&r.dir, MONEY, STD);
    commit(&r.dir);
    let d = summarized(&r, &["--head", &b]);
    assert_eq!(
        (
            d["head"].as_str(),
            d["verdict"].as_str(),
            d["written"].as_bool()
        ),
        (Some(b.as_str()), Some("pass"), Some(true))
    );
    assert_eq!(r.ok(&r.summary("o/r#1", &b))["head"], json!(b));
}

#[test]
fn case18_base_is_computed_not_stored() {
    let (r, a) = g1("s18", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    let d = summarized(&r, &["--base", &a]);
    assert_eq!(
        (d["written"].as_bool(), d["base"].as_str()),
        (Some(false), Some(a.as_str()))
    );
    assert_eq!(fails(&r.summary("o/r#1", &b)), (1, "pr_not_local".into()));
}

#[test]
fn case19_no_base_ref() {
    let (r, _) = g1("s19", true);
    git(&r.dir, &["branch", "-m", "main", "trunk"]);
    let out = r.summarize(&[]);
    assert_eq!(fails(&out), (1, "check_failed_unreadable".into()));
    assert!(out.stdout.contains("no base"), "{}", out.stdout);
}

#[test]
fn case20_21_head_unknown_and_bad_input() {
    let (r, _) = g1("s20", true);
    assert_eq!(
        fails(&r.summarize(&["--head", &"a".repeat(40)])),
        (1, "head_unavailable".into())
    );
    for args in [
        &["--head", "ABC"][..],
        &["--base=-x"],
        &["--base="],
        &["--head", &"A".repeat(40)],
    ] {
        assert_eq!(
            fails(&r.summarize(args)),
            (1, "summarize_input_invalid".into()),
            "{args:?}"
        );
    }
    assert_eq!(
        fails(&r.summarize(&["--pr", "a/b#01"])),
        (1, "pr_input_invalid".into())
    );
}

// ---- cases 22 to 30: the read and the clone path

#[test]
fn case22_pr_input_invalid() {
    let (r, _) = g1("s22", true);
    let head = "a".repeat(40);
    for pr in ["a/b#0", "a/b#01", "a/../x#1", "a b/c#1", "a/b", ""] {
        assert_eq!(
            fails(&r.summary(pr, &head)),
            (1, "pr_input_invalid".into()),
            "{pr:?}"
        );
    }
    for h in [head.to_uppercase(), "a".repeat(39), "a".repeat(41)] {
        assert_eq!(
            fails(&r.summary("a/b#1", &h)),
            (1, "pr_input_invalid".into()),
            "{h:?}"
        );
    }
}

#[test]
fn case23_pr_not_local() {
    let (r, _) = g1("s23", true);
    assert_eq!(
        fails(&r.summary("o/r#7", &"a".repeat(40))),
        (1, "pr_not_local".into())
    );
}

/// G1 whose `origin` is `https://github.com/o/r`, registered by a first `summarize`.
fn registered(tag: &str) -> (R, String) {
    let (r, a) = g1(tag, true);
    git(
        &r.dir,
        &["remote", "add", "origin", "https://github.com/o/r"],
    );
    let out = r.summarize(&[]);
    r.ok(&out);
    (r, a)
}

#[test]
fn case24_entry_that_no_longer_holds() {
    let (r, _) = registered("s24");
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    git(
        &r.dir,
        &["remote", "set-url", "origin", "https://github.com/other/x"],
    );
    assert_eq!(
        fails(&r.summary("o/r#7", &b)),
        (1, "pr_not_local".into()),
        "origin mismatch"
    );
    git(
        &r.dir,
        &["remote", "set-url", "origin", "https://github.com/o/r"],
    );
    assert_eq!(
        r.ok(&r.summary("o/r#7", &b))["head"],
        json!(b),
        "back to a match"
    );
    let moved = r.home.join("moved");
    std::fs::rename(&r.dir, &moved).unwrap();
    assert_eq!(
        fails(&r.at(&moved, &["diff", "summary", "--pr", "o/r#7", "--head", &b])),
        (1, "pr_not_local".into())
    );
}

/// A `git` first on `PATH` that logs each `fetch` and runs the real one; returns the log path.
fn fetch_shim(r: &mut R) -> PathBuf {
    let bin = r.home.join("shim");
    std::fs::create_dir_all(&bin).unwrap();
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let log = r.home.join("fetches.log");
    let body = format!(
        "#!/bin/sh\ncase \"$*\" in *' fetch '*) echo fetch >> {} ;; esac\nexec {} \"$@\"\n",
        log.display(),
        real.trim()
    );
    write_exec(&bin.join("git"), &body, &[&log]);
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    r.vars.push(("PATH".into(), path.into()));
    log
}

/// A clone of G1 at A holding `main` only, registered, whose `origin` github URL is rewritten to a
/// bare repository holding B (and `refs/pull/7/head` = B); returns `(r, shim log, A, B)`.
fn pull_fixture(tag: &str) -> (R, PathBuf, String, String) {
    let (dev, a) = g1(tag, true);
    put(&dev.dir, "docs/a.md", "x\n");
    let b = commit(&dev.dir);
    git(&dev.dir, &["switch", "-q", "main"]);
    let bare = dev.home.join("bare.git");
    git(
        &dev.home,
        &[
            "clone",
            "-q",
            "--bare",
            dev.dir.to_str().unwrap(),
            bare.to_str().unwrap(),
        ],
    );
    git(&bare, &["update-ref", "refs/pull/7/head", &b]);
    let clone = dev.home.join("clone");
    git(
        &dev.home,
        &[
            "clone",
            "-q",
            "--no-local",
            "--single-branch",
            "--branch",
            "main",
            dev.dir.to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
    );
    git(
        &clone,
        &["remote", "set-url", "origin", "https://github.com/o/r"],
    );
    git(
        &clone,
        &[
            "config",
            &format!("url.{}.insteadOf", bare.display()),
            "https://github.com/o/r",
        ],
    );
    let mut r = R {
        dir: clone,
        home: dev.home,
        vars: Vec::new(),
    };
    enable(&r.store(), &r.vars);
    let log = fetch_shim(&mut r);
    r.ok(&r.summarize(&[]));
    (r, log, a, b)
}

fn refs(dir: &Path) -> String {
    git(dir, &["for-each-ref"])
}

#[test]
fn case25_28_summarize_pr_fetches_and_moves_no_ref() {
    let (r, log, a, b) = pull_fixture("s25");
    assert_eq!(
        fails(&r.summary("o/r#7", &b)),
        (1, "head_unavailable".into()),
        "absent, read mode"
    );
    assert!(!log.exists(), "summary never fetches");
    let before = refs(&r.dir);
    let d = r.ok(&r.at(&r.home, &["diff", "summarize", "--pr", "o/r#7"]));
    assert_eq!(
        (
            d["head"].as_str(),
            d["base"].as_str(),
            d["written"].as_bool()
        ),
        (Some(b.as_str()), Some(a.as_str()), Some(true))
    );
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 1);
    assert_eq!(refs(&r.dir), before, "case 28: no ref moves");
    assert!(r.dir.join(".git/FETCH_HEAD").exists());
    let again = r.ok(&r.summary("o/r#7", &b));
    assert_eq!(again["head"], json!(b));
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().lines().count(),
        1,
        "the read needs no fetch"
    );
}

#[test]
fn case26_head_present_no_fetch() {
    let (r, log, _, b) = pull_fixture("s26");
    git(&r.dir, &["fetch", "-q", "origin", "refs/pull/7/head"]);
    assert!(r.dir.join(".git/FETCH_HEAD").exists());
    let before = std::fs::read_to_string(&log).unwrap_or_default();
    let d = r.ok(&r.at(
        &r.home,
        &["diff", "summarize", "--pr", "o/r#7", "--head", &b],
    ));
    assert_eq!(d["head"], json!(b));
    assert_eq!(r.ok(&r.summary("o/r#7", &b))["head"], json!(b));
    assert_eq!(
        std::fs::read_to_string(&log).unwrap_or_default(),
        before,
        "no fetch by either"
    );
}

#[test]
fn case27_head_not_fetchable() {
    let (r, log, a, b) = pull_fixture("s27");
    let bare = r.home.join("bare.git");
    git(&bare, &["update-ref", "-d", "refs/pull/7/head"]);
    let out = r.at(&r.home, &["diff", "summarize", "--pr", "o/r#7"]);
    assert_eq!(fails(&out), (1, "head_unavailable".into()), "ref absent");
    git(&bare, &["update-ref", "refs/pull/7/head", &a]);
    let moved = r.at(
        &r.home,
        &["diff", "summarize", "--pr", "o/r#7", "--head", &b],
    );
    assert_eq!(
        fails(&moved),
        (1, "head_unavailable".into()),
        "the head moved on"
    );
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 2);
    assert_eq!(
        fails(&r.summary("o/r#7", &b)),
        (1, "head_unavailable".into()),
        "nothing stored"
    );
}

/// Writes a record of module `diff` straight into the store of `r`.
fn plant(r: &R, category: &str, id: &str, field: &str, value: &str) {
    use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
    use anvil_sqlite::{Options, SqliteStore};
    let s = SqliteStore::open(&r.store(), &Options::default()).unwrap();
    let change = LocalChange {
        record: RecordId {
            module: "diff".into(),
            category: category.into(),
            id: id.into(),
        },
        change: Change::field(field, value.as_bytes()),
        author: Author::System,
    };
    ready(s.apply_local(2_000, &[change])).unwrap();
}

#[test]
fn case29_damaged_record() {
    let (r, _) = g1("s29", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    plant(&r, "summary", &b, "body", "not json");
    assert_eq!(
        fails(&r.summary("o/r#1", &b)),
        (1, "pr_not_local".into()),
        "treated as absent"
    );
    let toggle = |verb: &str| {
        run(&mut on(
            &r.store(),
            &r.vars,
            &["module", verb, "--module", "diff", "--json"],
        ))
    };
    assert_eq!(toggle("disable").code, 0);
    let problems = success(&doc(&toggle("enable")))["problems"].clone();
    assert_eq!(
        (problems[0]["problem"].as_str(), problems[0]["id"].as_str()),
        (Some("summary_unreadable"), Some(b.as_str()))
    );
    assert_eq!(
        summarized(&r, &[])["written"],
        true,
        "recomputed and replaced"
    );
    assert_eq!(r.ok(&r.summary("o/r#1", &b))["head"], json!(b));
}

#[test]
fn case30_mismatch_refused() {
    let (r, _) = g1("s30", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    let mut forged = summarized(&r, &[]);
    forged.as_object_mut().unwrap().remove("written");
    let other = "b".repeat(40);
    forged["head"] = json!(other);
    plant(&r, "summary", &b, "body", &forged.to_string());
    assert_eq!(fails(&r.summary("o/r#1", &b)), (1, "pr_not_local".into()));
}

// ---- case 41: a pure read

fn objects(dir: &Path) -> Vec<String> {
    fn walk(d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p.display().to_string());
            }
        }
    }
    let mut out = Vec::new();
    walk(&dir.join(".git/objects"), &mut out);
    out.sort();
    out
}

#[test]
fn case41_summary_is_a_pure_read() {
    let (r, log, _, b) = pull_fixture("s41");
    let no_fetch = || {
        assert!(
            !log.exists() || std::fs::read_to_string(&log).unwrap().is_empty(),
            "no fetch"
        )
    };
    // B absent from the clone (the bare remote holds it): head_unavailable, nothing fetched.
    let (store0, objects0) = (snapshot(&r.store()), objects(&r.dir));
    assert_eq!(
        fails(&r.summary("o/r#7", &b)),
        (1, "head_unavailable".into())
    );
    assert_eq!((snapshot(&r.store()), objects(&r.dir)), (store0, objects0));
    no_fetch();
    // B present, no record: computed and answered, nothing written.
    git(&r.dir, &["fetch", "-q", "origin", "refs/pull/7/head"]);
    let (store_before, objects_before) = (snapshot(&r.store()), objects(&r.dir));
    let first = r.ok(&r.summary("o/r#7", &b));
    assert_eq!(first["head"], json!(b));
    assert_eq!(
        r.ok(&r.summary("o/r#7", &b)),
        first,
        "a second call is identical"
    );
    assert_eq!(
        snapshot(&r.store()),
        store_before,
        "no record, no log entry"
    );
    assert_eq!(
        objects(&r.dir),
        objects_before,
        "the object database is unchanged"
    );
    no_fetch();
}

// ---- cases 31 to 38: the hook

fn install(r: &R) -> Run {
    r.at(&r.dir, &["diff", "hook", "install"])
}

#[test]
fn case31_hook_install_fresh() {
    use std::os::unix::fs::PermissionsExt;
    let (r, _) = g1("s31", true);
    let d = r.ok(&install(&r));
    let hook = r.dir.join(".git/hooks/pre-push");
    assert_eq!(d["state"], "installed");
    assert_eq!(
        std::fs::canonicalize(d["path"].as_str().unwrap()).unwrap(),
        std::fs::canonicalize(&hook).unwrap()
    );
    assert_eq!(
        std::fs::metadata(&hook).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert!(
        std::fs::read_to_string(&hook)
            .unwrap()
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("# anvil-diff-summarize")
    );
    assert_eq!(r.ok(&install(&r))["state"], "unchanged");
}

#[test]
fn case32_hook_foreign() {
    let (r, _) = g1("s32", true);
    let hook = r.dir.join(".git/hooks/pre-push");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho mine\n").unwrap();
    assert_eq!(fails(&install(&r)), (1, "hook_foreign".into()));
    assert_eq!(
        std::fs::read_to_string(&hook).unwrap(),
        "#!/bin/sh\necho mine\n"
    );
}

#[test]
fn case33_hook_honours_hooks_path() {
    let (r, _) = g1("s33", true);
    git(&r.dir, &["config", "core.hooksPath", ".githooks"]);
    r.ok(&install(&r));
    assert!(r.dir.join(".githooks/pre-push").is_file());
    assert!(!r.dir.join(".git/hooks/pre-push").exists());
}

#[test]
fn hook_install_wants_the_repository_root() {
    let (r, _) = g1("s33b", true);
    let sub = r.dir.join("core");
    assert_eq!(
        fails(&r.at(&sub, &["diff", "hook", "install"])),
        (1, "hook_not_at_root".into())
    );
    assert!(!r.dir.join(".git/hooks/pre-push").exists());
}

/// The pilot's clone is not a throwaway one: here, a repository outside the temporary directory the
/// command is given. The hooks it would write count, not the directory it runs in.
#[test]
fn a_development_build_installs_no_hook_outside_the_temporary_directory() {
    let (r, _) = g1("s33c", true);
    let tmp = r.dir.with_extension("tmp");
    let copy = tmp.join("copy");
    std::fs::create_dir_all(&tmp).unwrap();
    git(&r.dir, &["worktree", "add", "-q", copy.to_str().unwrap()]);
    let hook = r.dir.join(".git/hooks/pre-push");
    let install = |cwd: &Path| {
        let mut c = on(&r.store(), &r.vars, &["diff", "hook", "install", "--json"]);
        run(c.current_dir(cwd).env("TMPDIR", &tmp))
    };
    let refused = (1, "hook_development_build".to_string());
    assert_eq!(fails(&install(&r.dir)), refused);
    assert_eq!(
        fails(&install(&copy)),
        refused,
        "a worktree shares the hooks"
    );
    assert!(!hook.exists());
    // the hooks of the clone sent elsewhere, the clone itself being a throwaway one
    let own = tmp.join("own");
    std::fs::create_dir_all(&own).unwrap();
    git(&own, &["init", "-q"]);
    let away = r.dir.join(".git/hooks");
    git(&own, &["config", "core.hooksPath", away.to_str().unwrap()]);
    assert_eq!(fails(&install(&own)), refused, "core.hooksPath");
    git(&own, &["config", "--unset", "core.hooksPath"]);
    assert_eq!(r.ok(&install(&own))["state"], "installed");
    assert!(!hook.exists());
}

/// The hooks directory lies in the temporary directory, the file written would not.
#[test]
fn a_development_build_follows_no_link_out_of_the_temporary_directory() {
    use std::os::unix::fs::symlink;
    let (r, _) = g1("s33d", true);
    let tmp = r.dir.with_extension("tmp");
    let hooks = tmp.join(".git/hooks");
    std::fs::create_dir_all(&tmp).unwrap();
    git(&tmp, &["init", "-q", "--template="]);
    let install = || {
        let mut c = on(&r.store(), &r.vars, &["diff", "hook", "install", "--json"]);
        run(c.current_dir(&tmp).env("TMPDIR", &tmp))
    };
    let away = r.dir.join("away");
    std::fs::create_dir_all(&away).unwrap();
    let refused = (1, "hook_development_build".to_string());
    let old = "#!/bin/sh\n# anvil-diff-summarize v1\n";
    let there = away.join("there");
    std::fs::write(&there, old).unwrap();

    std::fs::create_dir_all(&hooks).unwrap();
    for (to, what) in [
        (there.clone(), "a file outside"),
        (away.join("nothing"), "a missing file outside"),
        (hooks.join("nothing"), "a missing file inside"),
    ] {
        symlink(&to, hooks.join("pre-push")).unwrap();
        let got = install();
        assert_eq!(fails(&got), refused, "{what}");
        let says = doc(&got)["error"]["message"].to_string();
        assert_eq!(says.contains("/away/there: "), to == there, "{says}");
        std::fs::remove_file(hooks.join("pre-push")).unwrap();
    }
    std::fs::remove_dir_all(&hooks).unwrap();
    for (to, what) in [
        (away.clone(), "a directory outside"),
        (away.join("nowhere"), "a missing directory outside"),
        (tmp.join("nowhere"), "a missing directory inside"),
    ] {
        symlink(&to, &hooks).unwrap();
        assert_eq!(fails(&install()), refused, "{what}");
        std::fs::remove_file(&hooks).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&there).unwrap(), old);
    assert_eq!(std::fs::read_dir(&away).unwrap().count(), 1);

    // a link that stays inside is followed
    let kept = tmp.join("kept");
    std::fs::write(&kept, old).unwrap();
    std::fs::create_dir_all(&hooks).unwrap();
    symlink(&kept, hooks.join("pre-push")).unwrap();
    assert_eq!(r.ok(&install())["state"], "installed");
    assert_ne!(std::fs::read_to_string(&kept).unwrap(), old);
    assert!(hooks.join("pre-push").is_symlink());
}

/// G1 with the hook installed and a bare `origin`; `anvil` is on the `PATH` of pushes.
struct Pushing {
    r: R,
    bin: PathBuf,
    bare: PathBuf,
    env: Vec<(OsString, OsString)>,
}

fn pushing(tag: &str) -> Pushing {
    let (r, _) = g1(tag, true);
    let bare = r.home.join("remote.git");
    git(&r.home, &["init", "-q", "--bare", bare.to_str().unwrap()]);
    git(&r.dir, &["remote", "add", "origin", bare.to_str().unwrap()]);
    r.ok(&install(&r));
    let bin = r.home.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_anvil"), bin.join("anvil")).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let env = vec![
        ("PATH".into(), path.into()),
        ("HOME".into(), r.home.clone().into()),
        ("ANVIL_STORE".into(), r.store().into()),
    ];
    Pushing { r, bin, bare, env }
}

impl Pushing {
    /// Rewrites the installed hook, pinned to `binary` (ST-187).
    fn pin(&self, binary: &Path) {
        let hook = self.r.dir.join(".git/hooks/pre-push");
        std::fs::write(hook, anvil_diff::hook::script(binary)).unwrap();
    }

    fn push(&self, args: &[&str], env: &[(OsString, OsString)]) -> Run {
        let mut c = Command::new("git");
        c.current_dir(&self.r.dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "push", "-q"])
            .args(args)
            .env_remove("ANVIL_STORE")
            .envs(self.env.iter().cloned())
            .envs(env.iter().cloned());
        run(&mut c)
    }
}

#[test]
fn case34_hook_on_a_real_push() {
    let p = pushing("s34");
    put(&p.r.dir, "docs/a.md", "x\n");
    let b = commit(&p.r.dir);
    assert_eq!(
        fails(&p.r.summary("o/r#1", &b)),
        (1, "pr_not_local".into()),
        "no record before the push"
    );
    let pushed = p.push(&["origin", "feat"], &[]);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    assert_eq!(p.r.ok(&p.r.summary("o/r#1", &b))["head"], json!(b));
    put(&p.r.dir, MONEY, STD);
    let c = commit(&p.r.dir);
    assert_eq!(p.push(&["origin", "feat"], &[]).code, 0);
    assert_eq!(p.r.ok(&p.r.summary("o/r#1", &c))["verdict"], "fail");
    assert_eq!(
        p.r.ok(&p.r.summary("o/r#1", &b))["verdict"],
        "pass",
        "the old head stays readable"
    );
}

#[test]
fn case35_hook_never_blocks() {
    let p = pushing("s35");
    put(&p.r.dir, "docs/a.md", "x\n");
    commit(&p.r.dir);
    // the pinned binary is gone
    p.pin(&p.r.home.join("gone"));
    let out = p.push(&["origin", "feat"], &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stderr
            .contains("anvil: not found, decision summary skipped"),
        "{}",
        out.stderr
    );
    p.pin(Path::new(env!("CARGO_BIN_EXE_anvil")));
    // unwritable store
    let file = p.r.home.join("file");
    std::fs::write(&file, "x").unwrap();
    let bad = file.join("db");
    let out = p.push(
        &["origin", "feat:other"],
        &[("ANVIL_STORE".into(), bad.into())],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stderr.contains("decision summary failed for"),
        "{}",
        out.stderr
    );
    // module disabled (exit 4)
    let off = p.r.home.join("off.db");
    let out = p.push(
        &["origin", "feat:third"],
        &[("ANVIL_STORE".into(), off.into())],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stderr.contains("decision summary failed for"),
        "{}",
        out.stderr
    );
}

#[test]
fn case36_hook_skips_deletions_and_tags() {
    let p = pushing("s36");
    put(&p.r.dir, "docs/a.md", "x\n");
    commit(&p.r.dir);
    git(&p.r.dir, &["push", "-q", "--no-verify", "origin", "feat"]);
    git(&p.r.dir, &["tag", "v1"]);
    let log = p.r.home.join("calls.log");
    std::fs::remove_file(p.bin.join("anvil")).unwrap();
    write_exec(
        &p.bin.join("anvil"),
        &format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display()),
        &[&log],
    );
    p.pin(&p.bin.join("anvil"));
    assert_eq!(p.push(&["origin", ":feat"], &[]).code, 0);
    assert_eq!(p.push(&["origin", "v1"], &[]).code, 0);
    assert!(!log.exists(), "neither a deletion nor a tag runs summarize");
    let b = git(&p.r.dir, &["rev-parse", "HEAD"]);
    assert_eq!(p.push(&["origin", "feat"], &[]).code, 0);
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().trim(),
        format!("diff summarize --head {b}")
    );
    assert!(p.bare.is_dir());
}

#[test]
fn case37_linked_worktree() {
    let (r, _) = g1("s37", true);
    git(
        &r.dir,
        &["remote", "add", "origin", "https://github.com/o/r"],
    );
    let wt = r.home.join("wt");
    git(
        &r.dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            wt.to_str().unwrap(),
            "feat",
        ],
    );
    r.ok(&r.at(&wt, &["diff", "summarize"]));
    let entry = snapshot(&r.store())
        .0
        .into_iter()
        .rfind(|(_, w)| w.record.category == "clone")
        .unwrap()
        .1;
    assert_eq!(entry.record.id, "o/r");
    let anvil_core::Change::Field { value, .. } = entry.change else {
        panic!("a field write")
    };
    let want = std::fs::canonicalize(&r.dir).unwrap();
    assert_eq!(
        std::fs::canonicalize(String::from_utf8(value.0).unwrap()).unwrap(),
        want
    );
}

#[test]
fn case38_concurrent_summarize() {
    let (r, _) = g1("s38", true);
    put(&r.dir, "docs/a.md", "x\n");
    let b = commit(&r.dir);
    let spawn = || {
        let mut c = on(&r.store(), &r.vars, &["diff", "summarize", "--json"]);
        c.current_dir(&r.dir);
        std::thread::spawn(move || run(&mut c))
    };
    let (x, y) = (spawn(), spawn());
    for out in [x.join().unwrap(), y.join().unwrap()] {
        assert_eq!(out.code, 0, "{} {}", out.stdout, out.stderr);
    }
    assert_eq!(r.ok(&r.summary("o/r#1", &b))["head"], json!(b));
}

/// The git guards run before any object read on the summary paths (PR 551 review).
#[test]
fn a_promisor_clone_is_refused_by_summarize_before_any_read() {
    let (r, log, _, b) = pull_fixture("s-guard-sum");
    git(&r.dir, &["config", "remote.origin.promisor", "true"]);
    let out = r.at(
        &r.home,
        &["diff", "summarize", "--pr", "o/r#7", "--head", &b],
    );
    assert_eq!(fails(&out), (1, "partial_clone_unsupported".into()));
    assert!(!log.exists(), "no fetch either");
}

#[test]
fn a_promisor_clone_is_refused_by_summary_before_any_read() {
    let (r, _, _, b) = pull_fixture("s-guard-read");
    git(&r.dir, &["fetch", "-q", "origin", "refs/pull/7/head"]);
    git(&r.dir, &["config", "remote.origin.promisor", "true"]);
    assert_eq!(
        fails(&r.summary("o/r#7", &b)),
        (1, "partial_clone_unsupported".into())
    );
}

#[test]
fn summarize_without_pr_is_refused_on_a_promisor_clone() {
    let (r, _) = g1("s-nopr-promisor", true);
    put(&r.dir, MONEY, STD);
    commit(&r.dir);
    git(&r.dir, &["config", "remote.origin.promisor", "true"]);
    assert_eq!(
        fails(&r.summarize(&[])),
        (1, "partial_clone_unsupported".into())
    );
}

#[test]
fn summarize_without_pr_is_refused_when_info_attributes_exist() {
    let (r, _) = g1("s-nopr-attrs", true);
    put(&r.dir, MONEY, STD);
    commit(&r.dir);
    std::fs::write(r.dir.join(".git/info/attributes"), "* -diff\n").unwrap();
    assert_eq!(fails(&r.summarize(&[])), (1, "unsafe_attributes".into()));
}

#[test]
fn summarize_without_pr_outside_a_repository_still_says_so() {
    let (r, _) = g1("s-nopr-norepo", true);
    let out = r.at(&r.home, &["diff", "summarize"]);
    assert_eq!(fails(&out), (3, "not_a_repository".into()));
}
