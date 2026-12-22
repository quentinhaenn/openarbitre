//! ST-118 T-2, T-3, T-4 through `summarize` on real git repositories: decisions, coverage, risk, impact.
//! "wrong case" = the mutation that must fail it; "PIN" = already true with the stubs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_codegraph::extract_rust;
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summarize_with;
use anvil_diff::summary::{Caller, Radius, State, Summary, SummaryDecision};

const PKG: &str = "[package]\nname = \"fx\"\n";
const INV_FILE: &str = ".anvil/invariants.toml";
const INV: &str = "format = 1\n[[invariant]]\nname = \"r\"\ndescription = \"d\"\nfrom = \"rust:fx::core\"\nnever_imports = [\"rust:std::fs\"]\n";
const ZONES: &str = ".ctdd/stories/ST-01/zones.toml";
const STORY: &str = ".ctdd/stories/ST-02/zones.toml";

fn repo(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-st118-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let d = d.canonicalize().unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// `main` holds `base`; the branch `pr` holds `head`. `base` and `head` are (path, text) lists.
fn pr(tag: &str, base: &[(&str, &str)], head: &[(&str, &str)]) -> Summary {
    let d = repo(tag);
    for (p, t) in base {
        put(&d, p, t);
    }
    commit(&d);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    for (p, t) in head {
        put(&d, p, t);
    }
    let sha = commit(&d);
    summarize_with(&d, Some(&sha), None, &extract_rust)
        .unwrap()
        .summary
}

fn decisions(s: &Summary) -> &[SummaryDecision] {
    s.decisions.as_deref().expect("decisions computed")
}

// ---- T-2: compute --------------------------------------------------------------------------

#[test]
fn summarize_lists_a_new_public_fn() {
    // wrong case: `Some(vec![])` without running `extract`
    let s = pr(
        "pub-fn",
        &[("Cargo.toml", PKG), ("src/lib.rs", "// c\n")],
        &[("src/lib.rs", "// c\npub fn f() {}\n")],
    );
    let ds = decisions(&s);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].category, Category::PublicApi);
    assert_eq!(ds[0].files, ["src/lib.rs"]);
    assert_eq!(ds[0].locations, [("src/lib.rs".to_string(), 2)]);
    assert_eq!(s.decisions_error, None);
}

#[test]
fn no_structural_change_gives_empty_list() {
    // wrong case: `None` for an empty list
    let s = pr(
        "comment",
        &[("Cargo.toml", PKG), ("src/lib.rs", "pub fn f() {}\n")],
        &[("src/lib.rs", "pub fn f() {}\n// note\n")],
    );
    assert_eq!(s.decisions, Some(vec![]));
    assert_eq!(s.decisions_error, None);
}

#[test]
fn too_large_is_an_error_key() {
    // wrong case: compute past the limit, or drop the rules
    let mut head: Vec<(String, String)> = (0..301)
        .map(|i| (format!("src/m{i}.rs"), "// x\n".to_string()))
        .collect();
    head.push(("src/lib.rs".into(), "pub mod core;\n// changed\n".into()));
    let head: Vec<(&str, &str)> = head.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let s = pr(
        "large",
        &[
            ("Cargo.toml", PKG),
            ("src/lib.rs", "pub mod core;\n"),
            ("src/core/mod.rs", "// c\n"),
            (INV_FILE, INV),
        ],
        &head,
    );
    assert_eq!(s.decisions, None);
    assert_eq!(s.decisions_error.as_deref(), Some("change_too_large"));
    assert_eq!(s.rules.len(), 1);
    assert_eq!(s.rules[0].name, "r");
    assert_eq!(s.rules[0].state, State::Ok);
}

#[test]
fn unreadable_reader_keeps_rules() {
    // wrong case: an extraction problem fails the whole summary, or yields a list that misses the file
    let s = pr(
        "unreadable",
        &[
            ("Cargo.toml", PKG),
            ("src/lib.rs", "pub mod core;\nmod other;\n"),
            ("src/core/mod.rs", "// c\n"),
            ("src/other.rs", "pub fn f() {}\n"),
            (INV_FILE, INV),
        ],
        &[("src/other.rs", "pub fn f( {\n")],
    );
    assert_eq!(s.decisions, None);
    assert_eq!(s.decisions_error.as_deref(), Some("decisions_unreadable"));
    assert_eq!(s.rules.len(), 1);
    assert_eq!(s.rules[0].name, "r");
}

// ---- T-3: coverage and risk ----------------------------------------------------------------

const CORE: &[(&str, &str)] = &[
    ("Cargo.toml", PKG),
    (INV_FILE, INV),
    ("src/lib.rs", "pub mod core;\nmod outside;\n"),
    ("src/outside.rs", "// c\n"),
    ("src/core/mod.rs", "mod bad;\nmod ok;\n"),
    ("src/core/bad.rs", "use std::fmt;\n"),
    ("src/core/ok.rs", "use std::fmt;\n"),
];

fn coverage_of(tag: &str, head: &[(&str, &str)]) -> Vec<(String, Coverage)> {
    let s = pr(tag, CORE, head);
    decisions(&s)
        .iter()
        .map(|d| (d.files[0].clone(), d.coverage))
        .collect()
}

#[test]
fn violating_file_marks_the_decision() {
    // wrong case: coverage left `Uncovered`, or `respects` for a violating file
    let got = coverage_of(
        "violates",
        &[("src/core/bad.rs", "use std::fs;\npub fn g() {}\n")],
    );
    assert_eq!(got, [("src/core/bad.rs".to_string(), Coverage::Violates)]);
}

#[test]
fn covered_file_respects() {
    // wrong case: `respects` for every decision
    let got = coverage_of("respects", &[("src/core/ok.rs", "pub fn h() {}\n")]);
    assert_eq!(got, [("src/core/ok.rs".to_string(), Coverage::Respects)]);
}

#[test]
fn file_outside_every_rule_is_uncovered() {
    // wrong case: `respects` for every decision
    let got = coverage_of("uncovered", &[("src/outside.rs", "pub fn o() {}\n")]);
    assert_eq!(got, [("src/outside.rs".to_string(), Coverage::Uncovered)]);
}

fn risk_of(tag: &str, base: &[(&str, &str)], head: &[(&str, &str)]) -> Risk {
    let s = pr(tag, base, head);
    let ds = decisions(&s);
    // The decision under test is the public API of src/lib.rs; a zones file added by the head is
    // its own `config` decision, which this helper does not measure.
    let api: Vec<_> = ds.iter().filter(|d| d.files == ["src/lib.rs"]).collect();
    assert_eq!(api.len(), 1, "{ds:?}");
    api[0].risk
}

const LIB: (&str, &str) = ("src/lib.rs", "// c\n");
const LIB_PUB: (&str, &str) = ("src/lib.rs", "// c\npub fn f() {}\n");

#[test]
fn risk_comes_from_the_strictest_zone() {
    // wrong case: risk left `Unrated`, or read from the first zone declared
    let base = [("Cargo.toml", PKG), LIB, (ZONES, "Std = [\"src/**\"]\n")];
    assert_eq!(risk_of("std", &base, &[LIB_PUB]), Risk::Medium);
    let base = [("Cargo.toml", PKG), LIB, (ZONES, "Gen = [\"src/**\"]\n")];
    assert_eq!(risk_of("gen", &base, &[LIB_PUB]), Risk::Low);
    let base = [("Cargo.toml", PKG), LIB, (ZONES, "Full = [\"src/**\"]\n")];
    assert_eq!(risk_of("full", &base, &[LIB_PUB]), Risk::High);
}

#[test]
fn no_zones_declared_is_unrated() {
    // wrong case: no zones file read as `Full`
    let base = [("Cargo.toml", PKG), LIB];
    assert_eq!(risk_of("unrated", &base, &[LIB_PUB]), Risk::Unrated);
}

#[test]
fn risk_cannot_be_lowered_by_the_head() {
    // wrong case: risk read from the head zones only; src/lib.rs is uncovered at base (Full)
    let base = [("Cargo.toml", PKG), LIB, (ZONES, "Std = [\"crates/**\"]\n")];
    let head = [LIB_PUB, (STORY, "Gen = [\"src/**\"]\n")];
    assert_eq!(risk_of("lowered", &base, &head), Risk::High);
}

// ---- T-4: impact ---------------------------------------------------------------------------

const A_RS: &str = "pub struct Block { pub id: u32 }\npub fn reconcile(b: &Block) -> u32 { helper(b) }\nfn helper(b: &Block) -> u32 { b.id }";
const B_RS: &str =
    "use crate::a::reconcile;\npub fn run() { reconcile(&todo) }\n#[test]\nfn runs() { run(); }";
const A_NEW: &str = "pub struct Block { pub id: u32 }\npub fn reconcile(b: &Block, k: u32) -> u32 { helper(b) + k }\nfn helper(b: &Block) -> u32 { b.id }";

fn graph_base() -> [(&'static str, &'static str); 3] {
    [("Cargo.toml", PKG), ("a.rs", A_RS), ("b.rs", B_RS)]
}

#[test]
fn untouched_callers_are_listed() {
    // wrong case: no impact computed, or the test listed among the callers
    let s = pr("impact", &graph_base(), &[("a.rs", A_NEW)]);
    assert_eq!(
        s.impact,
        Some(Radius {
            untouched_callers: vec![Caller {
                symbol: "rust:fx::b::run".into(),
                file: "b.rs".into()
            }],
            tests: vec!["rust:fx::b::runs".into()],
        })
    );
}

#[test]
fn callers_changed_by_the_pr_are_not_listed() {
    // wrong case: list every caller, changed files included
    let b_edit = B_RS.replace("reconcile(&todo)", "reconcile(&todo) /* edited */");
    let s = pr(
        "impact-changed",
        &graph_base(),
        &[("a.rs", A_NEW), ("b.rs", &b_edit)],
    );
    assert_eq!(
        s.impact,
        Some(Radius {
            untouched_callers: vec![],
            tests: vec![]
        })
    );
}

#[test]
fn an_unchanged_symbol_has_no_radius() {
    // wrong case: every symbol of a changed file counts as changed (the edit is in `helper` only)
    let a_edit = A_RS.replace("b.id }", "b.id + 1 }");
    let s = pr("impact-helper", &graph_base(), &[("a.rs", &a_edit)]);
    let r = s.impact.expect("rust is readable");
    assert_eq!(
        r.untouched_callers,
        [Caller {
            symbol: "rust:fx::b::run".into(),
            file: "b.rs".into()
        }]
    );
    let s = pr(
        "impact-comment",
        &graph_base(),
        &[("a.rs", &format!("{A_RS}\n// note"))],
    );
    assert_eq!(
        s.impact,
        Some(Radius {
            untouched_callers: vec![],
            tests: vec![]
        })
    );
}

#[test]
fn head_without_rust_has_no_impact_key() {
    // wrong case: an empty radius where nothing was computed
    let s = pr("no-rust", &[("README.md", "a\n")], &[("README.md", "b\n")]);
    assert_eq!(s.impact, None);
    assert_eq!(s.decisions, Some(vec![]));
}

#[test]
fn st225_a_summary_says_whether_the_base_rules_were_applied() {
    let refused = pr(
        "base-refused",
        &[(INV_FILE, "format = 2\n")],
        &[(INV_FILE, INV)],
    );
    assert_eq!(
        (refused.base_refused, refused.verdict()),
        (Some(true), "pass")
    );
    let applied = pr("base-applied", &[(INV_FILE, INV)], &[("a.txt", "x\n")]);
    assert_eq!(applied.base_refused, Some(false));
}

#[test]
fn st225_a_summary_says_which_analysis_made_it() {
    let s = pr("analysis", &[("a.txt", "a\n")], &[("a.txt", "b\n")]);
    let want = format!("1+extractor-{}", anvil_codegraph::EXTRACTOR_VERSION);
    assert_eq!(s.analysis, Some(want));
}
