//! ST-209 T-14, T-15: the S1 verdict on the instrumented Atlas copy `B0'` and the real `law.check` diagnostic (RG-209-29, -31, -32).
//! The generator is ST-201's, included as a test module (std only).
mod support;

#[path = "../../agents/tests/common/atlas.rs"]
mod atlas;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use anvil_core::{Author, SimClock, ready};
use anvil_ctdd::ast::Rigor;
use anvil_ctdd::spec::{Spec, SpecRule};
use anvil_ctdd::verdict::{Kind, Outcome, guarantee, records, verdicts};
use anvil_memory::ops::{self, Ctx};
use anvil_sqlite::{Options, SqliteStore};
use support::*;

const B0: &str = "b41400e5d9cf641ea953fbb70ed96ce2256d8e8e";
/// `git hash-object` of `tests/expiry.rs` of the copy (the fixture above).
const FIXTURE_BLOB: &str = "927bf980045f85bd67f32e936b9527f88616f972";
const FIXTURE: &str = include_str!("fixtures/s1/expiry_instrumented.rs");
const EXPECTED: &str = include_str!("../../../fixtures/mvp/atlas/expected.json");

fn hermetic(dir: &Path, args: &[&str]) -> String {
    let when = "@1767225600 +0000";
    let out = Command::new("git")
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("TZ", "UTC")
        .env("GIT_AUTHOR_NAME", "S1 Fixture")
        .env("GIT_AUTHOR_EMAIL", "s1@example.com")
        .env("GIT_COMMITTER_NAME", "S1 Fixture")
        .env("GIT_COMMITTER_EMAIL", "s1@example.com")
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// The Atlas checkout at `B0` copied into `dest`, `tests/expiry.rs` replaced by the fixture, `anvil-ctdd` (feature `rt`) added, committed as `B0'`.
/// Returns `(B0', B0)`.
fn instrumented_b0(dest: &Path) -> (String, String) {
    let a = atlas::generate(&dest.join("atlas"));
    assert_eq!(a.b0, B0);
    let copy = dest.join("copy");
    hermetic(dest, &["clone", "-q", "--no-checkout", "atlas", "copy"]);
    hermetic(&copy, &["checkout", "-q", "-b", "s1", &a.b0]);
    std::fs::write(copy.join("tests/expiry.rs"), FIXTURE).unwrap();
    let ctdd = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ctdd")
        .canonicalize()
        .unwrap();
    let mut manifest = std::fs::read_to_string(copy.join("Cargo.toml")).unwrap();
    manifest.push_str(&format!(
        "anvil-ctdd = {{ path = {:?}, features = [\"rt\"] }}\n",
        ctdd.display().to_string()
    ));
    std::fs::write(copy.join("Cargo.toml"), manifest).unwrap();
    std::fs::write(copy.join(".gitignore"), "target/\n").unwrap();
    let st = Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&copy)
        .output()
        .unwrap();
    assert!(
        st.status.success(),
        "cargo generate-lockfile --offline: {}",
        String::from_utf8_lossy(&st.stderr)
    );
    hermetic(&copy, &["add", "-A"]);
    hermetic(
        &copy,
        &["commit", "-q", "-m", "S1: instrumented expiry tests (B0')"],
    );
    let b0p = hermetic(&copy, &["rev-parse", "HEAD"]);
    // `B0'` embeds the absolute path of `crates/ctdd`, so its sha is not a source literal: its parent and the fixture blob are.
    assert_eq!(hermetic(&copy, &["rev-parse", "HEAD^"]), B0);
    assert_eq!(
        hermetic(&copy, &["rev-parse", "HEAD:tests/expiry.rs"]),
        FIXTURE_BLOB
    );
    (b0p, a.b0)
}

fn enable_law(home: &Path) {
    assert_eq!(
        on_home(home, &["module", "enable", "--module", "law"], true).code,
        0
    );
}

fn verify_in(home: &Path, copy: &Path) -> serde_json::Value {
    let mut c = cmd(
        home,
        &[
            "law",
            "verify",
            "--repo",
            copy.to_str().unwrap(),
            "--store",
            store(home).to_str().unwrap(),
            "--json",
        ],
    );
    // the local command line, also when the tests run inside an agent session
    let o = c.env_remove("ANVIL_SESSION").output().unwrap();
    let run = Run {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into(),
        stderr: String::from_utf8_lossy(&o.stderr).into(),
    };
    assert_eq!(run.code, 0, "{} {}", run.stdout, run.stderr);
    success(&doc(&run))
}

fn status_in(home: &Path, copy: &Path) -> serde_json::Value {
    let r = on_home(
        home,
        &["law", "status", "--repo", copy.to_str().unwrap()],
        true,
    );
    assert_eq!(r.code, 0, "{}", r.stdout);
    success(&doc(&r))
}

struct Runs {
    b0p: String,
    first: serde_json::Value,
    second: serde_json::Value,
    /// Hit lines of two more runs, case keys included.
    hits: [Vec<String>; 2],
    status: serde_json::Value,
}

/// Sorted hit lines of one run of the copy's tests (`law verify` deletes its own).
fn hits_of(copy: &Path, dir: PathBuf) -> Vec<String> {
    std::fs::create_dir_all(&dir).unwrap();
    let o = Command::new("cargo")
        .args(["test", "-q", "-p", "atlas"])
        .current_dir(copy)
        .env("LAW_HITS_DIR", &dir)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = std::fs::read_to_string(dir.join("hits.tsv")).unwrap();
    let mut hits: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("hit\t"))
        .map(String::from)
        .collect();
    hits.sort();
    hits
}

/// One verify and its re-run on the same revision (nested cargo builds are slow: once for the file).
fn runs() -> &'static Runs {
    static R: OnceLock<Runs> = OnceLock::new();
    R.get_or_init(|| {
        let home = tmp("s1-verdict");
        enable_law(&home);
        let (b0p, _) = instrumented_b0(&home);
        let copy = home.join("copy");
        let first = verify_in(&home, &copy);
        let second = verify_in(&home, &copy);
        let hits = ["hits-1", "hits-2"].map(|n| hits_of(&copy, home.join(n)));
        let status = status_in(&home, &copy);
        Runs {
            b0p,
            first,
            second,
            hits,
            status,
        }
    })
}

#[test]
fn s1_ref01_passes_with_14_distinct_cases() {
    let Runs {
        b0p, first, status, ..
    } = runs();
    let row = &first["rows"][0];
    assert_eq!(row["id"], "REF-01");
    assert_eq!(row["verdict"], "PASS");
    assert_eq!(row["detail"], "14 distinct cases");
    assert_eq!(
        (
            row["cases"].as_i64(),
            row["minimum"].as_i64(),
            row["tests"].as_i64()
        ),
        (Some(14), Some(10), Some(3))
    );
    assert_eq!(
        row["words"]["rule_exercised"]["text"],
        "14 distinct cases reported by tests, minimum 10"
    );
    let rev = &first["revisions"][0];
    assert_eq!(
        (rev["head"].as_str(), rev["clean"].as_bool()),
        (Some(b0p.as_str()), Some(true))
    );
    let v = &status["domains"][0]["verdicts"][0];
    assert_eq!(
        (
            v["head"].as_str(),
            v["clean"].as_bool(),
            v["stale"].as_bool()
        ),
        (Some(b0p.as_str()), Some(true), Some(false))
    );
}

#[test]
fn s1_two_runs_identical_records() {
    let r = runs();
    assert_eq!(r.first["rows"], r.second["rows"]);
    assert_eq!(r.first["revisions"], r.second["revisions"]);
    // The count alone would hide a key taken from a clock: 14 inputs give 14 keys either way.
    assert_eq!(r.hits[0].len(), 14);
    assert_eq!(r.hits[0], r.hits[1]);
}

// Wrong cases at the pure level (no cargo): the same rule fed by hit text.

fn ref01() -> Spec {
    Spec {
        domain: "sharing".into(),
        rigor: Rigor::Full,
        rules: vec![SpecRule {
            id: "REF-01".into(),
            obligation: "refuse_and_unchanged".into(),
            min_activations: 10,
            checks: [
                "first_open_refused",
                "next_page_refused_after_noon",
                "refusal_names_link_expired",
            ]
            .iter()
            .map(|c| format!("rust:atlas::tests::expiry::{c}"))
            .collect(),
            ..SpecRule::default()
        }],
        ..Spec::default()
    }
}

fn outcomes() -> Vec<Outcome> {
    ref01().rules[0]
        .checks
        .iter()
        .map(|c| Outcome {
            test: c.clone(),
            passed: true,
        })
        .collect()
}

fn hit_text(keys: &[String]) -> String {
    keys.iter().map(|k| format!("hit\tREF-01\t{k}\n")).collect()
}

fn verdict_of(keys: &[String]) -> anvil_ctdd::verdict::Verdict {
    let (recs, d) = records(&hit_text(keys));
    assert_eq!(d.len(), 0);
    verdicts(&ref01(), &recs, &outcomes(), &[]).remove(0)
}

fn keys(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("{i:016x}")).collect()
}

#[test]
fn s1_14_distinct_requests_pass() {
    let v = verdict_of(&keys(14));
    assert_eq!(
        (v.kind, v.cases, v.detail.as_str()),
        (Kind::Pass, Some(14), "14 distinct cases")
    );
}

#[test]
fn s1_duplicated_request_gives_13() {
    let mut k = keys(14);
    k[13] = k[0].clone();
    let v = verdict_of(&k);
    assert_eq!(
        (v.cases, v.detail.as_str()),
        (Some(13), "13 distinct cases")
    );
}

#[test]
fn s1_constant_key_is_vacuous_1_of_10() {
    let k = vec!["73475cb40a568e8d".to_string(); 14];
    let v = verdict_of(&k);
    assert_eq!(
        (v.kind, v.blocking, v.detail.as_str()),
        (Kind::Vacuous, true, "1 of 10")
    );
}

#[test]
fn s1_four_distinct_reads_4_distinct_cases_minimum_10() {
    let v = verdict_of(&keys(4));
    assert!(v.blocking);
    let w = guarantee(&v, &anvil_ctdd::facts::Explored::Not("no_state_rules"));
    assert_eq!(
        w.rule_exercised.text,
        "4 distinct cases reported by tests, minimum 10"
    );
}

// T-15: the real `law.check` on the v2 draft.

/// `dir` as the repository of a declared project: `law.check` reads no other.
fn declare(home: &Path, dir: &Path) {
    let db = SqliteStore::open(&store(home), &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = Ctx::new(&clock, Author::UiUser, "declare");
    let repos = [dir.display().to_string()];
    ready(ops::set_project(&db, &ctx, "p", "employer", &repos)).unwrap();
}

fn check_in(dir: &Path, text: &str) -> serde_json::Value {
    let home = tmp("s1-check");
    enable_law(&home);
    declare(&home, dir);
    let o = cmd(
        &home,
        &[
            "law",
            "check",
            "--domain",
            "sharing",
            "--text",
            text,
            "--repo",
            dir.to_str().unwrap(),
            "--store",
            store(&home).to_str().unwrap(),
            "--json",
        ],
    )
    .current_dir(dir)
    .output()
    .unwrap();
    let run = Run {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into(),
        stderr: String::from_utf8_lossy(&o.stderr).into(),
    };
    assert_eq!(run.code, 0, "{} {}", run.stdout, run.stderr);
    success(&doc(&run))
}

#[test]
fn s1_v1_check_covers_exactly_link_grace_ends() {
    let home = tmp("s1-atlas");
    let a = atlas::generate(&home.join("atlas"));
    hermetic(&a.dir, &["checkout", "-q", "--detach", &a.b0]);
    let v2 = std::fs::read_to_string(&a.proposed_law).unwrap();
    let out = check_in(&a.dir, &v2);
    let diags = out["diagnostics"].as_array().unwrap();
    let errors: Vec<_> = diags.iter().filter(|d| d["severity"] == "error").collect();
    assert_eq!(errors.len(), 1, "{diags:?}");
    let d = errors[0];
    assert_eq!(
        (d["file"].as_str(), d["source"].as_str(), d["code"].as_str()),
        (Some("laws/sharing.law"), Some("resolve"), Some("missing"))
    );
    assert!(d["message"].as_str().unwrap().contains("link.grace_ends"));
    assert_eq!(
        d["range"]["start"],
        serde_json::json!({"line": 12, "col": 55})
    );
    assert_eq!(
        d["range"]["end"],
        serde_json::json!({"line": 12, "col": 69})
    );
    // cross-check with expected.json and with the text itself
    let exp: serde_json::Value = serde_json::from_str(EXPECTED).unwrap();
    let p = &exp["proposed_law"];
    assert_eq!(
        (
            p["line"].as_i64(),
            p["cols"][0].as_i64(),
            p["cols"][1].as_i64()
        ),
        (Some(12), Some(55), Some(69))
    );
    let line: String = v2
        .lines()
        .nth(11)
        .unwrap()
        .chars()
        .skip(54)
        .take(15)
        .collect();
    assert_eq!(line, p["text"].as_str().unwrap());
    assert_eq!(line, "link.grace_ends");
    let r = &out["rules"][0]["resolves"];
    assert!(
        r.as_array()
            .unwrap()
            .iter()
            .any(|x| x["term"] == "link.grace_ends"
                && x["status"] == "missing"
                && x["ids"] == serde_json::json!([]))
    );
    // the base text has no error
    let base = std::fs::read_to_string(a.dir.join("laws/sharing.law")).unwrap();
    let out = check_in(&a.dir, &base);
    assert!(
        out["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["severity"] != "error")
    );
}
