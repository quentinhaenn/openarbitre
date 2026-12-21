//! ST-206 T-9: comparison key, statuses, caps, determinism (RG-ST206-25, 28, 29, 50, 55). Library only.
//! The fixture-backed full-comparison test arrives with PR 3b and the T-1 fixtures.

mod eval_support;

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_diff::comparison::{
    Analyzer, Context, MAX_COMPARISON_BYTES, Outcome, Output, Versions, build, encode, key,
    size_reason,
};
use anvil_diff::model::{Status, Unreadable};
use sha2::{Digest, Sha256};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00+0000")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00+0000")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

fn commit(d: &Path, files: &[(&str, &[u8])]) -> String {
    for (p, b) in files {
        if let Some(par) = d.join(p).parent() {
            fs::create_dir_all(par).unwrap();
        }
        fs::write(d.join(p), b).unwrap();
    }
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(d, &["rev-parse", "HEAD"])
}

fn repo(tag: &str) -> PathBuf {
    let d = eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

struct Stub {
    name: &'static str,
    fail: bool,
    runs: Cell<u32>,
}

impl Analyzer for Stub {
    fn name(&self) -> &'static str {
        self.name
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, _: &Context) -> Result<Output, String> {
        self.runs.set(self.runs.get() + 1);
        if self.fail {
            Err("boom".into())
        } else {
            Ok(Output::default())
        }
    }
}

fn stub(name: &'static str, fail: bool) -> Stub {
    Stub {
        name,
        fail,
        runs: Cell::new(0),
    }
}

fn built(o: Outcome) -> anvil_diff::model::Comparison {
    match o {
        Outcome::Built(c) => c,
        other => panic!("{other:?}"),
    }
}

fn run(d: &Path, base: &str, head: &str, a: &[&dyn Analyzer]) -> Outcome {
    build(d, base, head, a).expect("build")
}

fn sha_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---- (1) determinism ---------------------------------------------------------------------------

#[test]
fn st206_the_comparison_is_byte_identical_at_two_scratch_paths() {
    let d = repo("det");
    let b = commit(&d, &[("a.txt", b"1\n"), ("b.txt", b"x\n")]);
    let h = commit(&d, &[("a.txt", b"2\n"), ("b.txt", b"y\nz\n")]);
    let d2 = eval_support::tmp("det-clone");
    git(
        &d2,
        &["clone", "-q", "--no-checkout", d.to_str().unwrap(), "."],
    );
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    let e1 = encode(&built(run(&d, &b, &h, &a)));
    let e2 = encode(&built(run(&d2, &b, &h, &a)));
    assert_eq!(e1, e2);
    assert!(
        !e1.contains(d.to_str().unwrap()) && !e1.contains(d2.to_str().unwrap()),
        "a machine path leaked"
    );
}

// ---- (2) key ----------------------------------------------------------------------------------

#[test]
fn st206_key_is_the_sha256_of_the_rg25_string_and_has_no_pr_or_git_version() {
    let (b, h) = ("b".repeat(40), "c".repeat(40));
    let v = Versions {
        segmentation: "canon-2".into(),
        analyzers: [("files".to_string(), "1".to_string())].into(),
    };
    let want = sha_hex(&format!(
        "{{\"analyzers\":{{\"files\":\"1\"}},\"base\":\"{b}\",\"head\":\"{h}\",\"segmentation\":\"canon-2\"}}"
    ));
    assert_eq!(key(&v, &b, &h), want);
}

#[test]
fn st206_key_changes_with_an_analyzer_version_the_segmentation_label_the_oids() {
    let (b, h) = ("b".repeat(40), "c".repeat(40));
    let mut v = Versions {
        segmentation: "canon-2".into(),
        analyzers: [("files".to_string(), "1".to_string())].into(),
    };
    let k0 = key(&v, &b, &h);
    v.analyzers.insert("files".into(), "2".into());
    assert_ne!(key(&v, &b, &h), k0);
    v.analyzers.insert("files".into(), "1".into());
    v.segmentation = "canon-1".into();
    assert_ne!(
        key(&v, &b, &h),
        k0,
        "canon-1 and canon-2 must never collide"
    );
    v.segmentation = "canon-2".into();
    assert_eq!(key(&v, &b, &h), k0);
    assert_ne!(key(&v, &h, &b), k0);
}

#[test]
fn st206_the_key_is_of_the_requested_base_not_of_the_merge_base() {
    let d = repo("pin");
    let fork = commit(&d, &[("a.txt", b"1\n")]);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    let head = commit(&d, &[("a.txt", b"2\n")]);
    git(&d, &["checkout", "-q", "main"]);
    let tip = commit(&d, &[("m.txt", b"main moved\n")]);
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    let c = built(run(&d, &tip, &head, &a));
    assert_eq!(
        (c.base.requested_oid.as_str(), c.base.resolved.as_str()),
        (tip.as_str(), fork.as_str())
    );
    assert_eq!(
        c.blocks.iter().map(|b| b.path.as_str()).collect::<Vec<_>>(),
        ["a.txt"]
    );
    assert_eq!(c.key, key(&Versions::of(&a), &tip, &head));
    assert_eq!(c.segmentation, "canon-2");
}

struct Ver(&'static str, &'static str);

impl Analyzer for Ver {
    fn name(&self) -> &'static str {
        self.0
    }
    fn version(&self) -> &'static str {
        self.1
    }
    fn run(&self, _: &Context) -> Result<Output, String> {
        Ok(Output::default())
    }
}

#[test]
fn st206_the_key_follows_the_analyzers_that_run() {
    let d = repo("keyrun");
    let b = commit(&d, &[("a.txt", b"1\n")]);
    let h = commit(&d, &[("a.txt", b"2\n")]);
    let key_of = |a: &[&dyn Analyzer]| built(run(&d, &b, &h, a)).key;
    let (f1, f2, r1) = (Ver("files", "1"), Ver("files", "2"), Ver("rules", "1"));
    let k = key_of(&[&f1]);
    assert_eq!(
        k,
        sha_hex(&format!(
            "{{\"analyzers\":{{\"files\":\"1\"}},\"base\":\"{b}\",\"head\":\"{h}\",\"segmentation\":\"canon-2\"}}"
        ))
    );
    assert_ne!(key_of(&[&f2]), k, "a version bump changes the key");
    assert_ne!(key_of(&[&f1, &r1]), k, "another analyzer changes the key");
    assert_eq!(
        key_of(&[&r1, &f1]),
        key_of(&[&f1, &r1]),
        "order is irrelevant"
    );
}

#[test]
fn st206_two_analyzers_with_one_name_are_refused_before_any_runs() {
    let d = repo("dupname");
    let b = commit(&d, &[("a.txt", b"1\n")]);
    let h = commit(&d, &[("a.txt", b"2\n")]);
    let (x, y) = (stub("files", false), Ver("files", "2"));
    let a: [&dyn Analyzer; 2] = [&x, &y];
    let err = build(&d, &b, &h, &a).unwrap_err();
    assert_eq!(err.id(), "segmentation_failed");
    assert_eq!(x.runs.get(), 0);
}

// ---- (3) statuses and caps ------------------------------------------------------------------------

#[test]
fn st206_a_failing_analyzer_makes_the_comparison_partial_and_keeps_the_blocks() {
    let d = repo("partial");
    let b = commit(&d, &[("a.txt", b"1\n")]);
    let h = commit(&d, &[("a.txt", b"2\n")]);
    let (ok, bad) = (stub("files", false), stub("rules", true));
    let a: [&dyn Analyzer; 2] = [&bad, &ok];
    let c = built(run(&d, &b, &h, &a));
    let names: Vec<_> = c
        .analyzers
        .iter()
        .map(|x| (x.name.as_str(), x.status))
        .collect();
    assert_eq!(
        names,
        [("files", Status::Ok), ("rules", Status::Failed)],
        "name order, isolated"
    );
    let lim = &c.analyzers[1].limits[0];
    assert_eq!(
        (lim.code.as_str(), lim.text.as_str()),
        ("analyzer_failed", "boom")
    );
    assert_eq!(c.blocks.len(), 1);
}

fn many_files(tag: &str, n: usize) -> (PathBuf, String, String) {
    let d = repo(tag);
    let files: Vec<(String, Vec<u8>)> = (0..n)
        .map(|i| (format!("f{i:03}.txt"), b"a\n".to_vec()))
        .collect();
    let r: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    let b = commit(&d, &r);
    let files2: Vec<(String, Vec<u8>)> = (0..n)
        .map(|i| (format!("f{i:03}.txt"), b"b\n".to_vec()))
        .collect();
    let r2: Vec<(&str, &[u8])> = files2
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    let h = commit(&d, &r2);
    (d, b, h)
}

#[test]
fn st206_300_sections_are_analysed_301_are_not_and_no_analyzer_runs() {
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    let (d, b, h) = many_files("s300", 300);
    assert_eq!(built(run(&d, &b, &h, &a)).blocks.len(), 300);
    assert_eq!(s.runs.get(), 1);
    let (d, b, h) = many_files("s301", 301);
    assert_eq!(
        run(&d, &b, &h, &a),
        Outcome::Unavailable {
            reason: "change_too_large"
        }
    );
    assert_eq!(
        s.runs.get(),
        1,
        "an analyzer ran on a change that is too large"
    );
}

#[test]
fn st206_no_merge_base_is_unavailable() {
    let d = repo("nomb");
    let b = commit(&d, &[("a.txt", b"1\n")]);
    git(&d, &["checkout", "-q", "--orphan", "other"]);
    let h = commit(&d, &[("b.txt", b"2\n")]);
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    assert_eq!(
        run(&d, &b, &h, &a),
        Outcome::Unavailable {
            reason: "no_merge_base"
        }
    );
}

#[test]
fn st206_a_binary_file_degrades_only_its_block() {
    let d = repo("bin");
    let b = commit(&d, &[("a.txt", b"1\n"), ("x.bin", b"\0\x01")]);
    let h = commit(&d, &[("a.txt", b"2\n"), ("x.bin", b"\0\x02")]);
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    let c = built(run(&d, &b, &h, &a));
    let by = |p: &str| c.blocks.iter().find(|b| b.path == p).unwrap();
    assert_eq!(by("x.bin").unreadable, Some(Unreadable::Binary));
    assert_eq!(by("a.txt").unreadable, None);
    assert_eq!(c.analyzers[0].status, Status::Ok);
}

fn lines(n: usize, tag: &str) -> Vec<u8> {
    (0..n)
        .map(|i| format!("{tag}{i}\n"))
        .collect::<String>()
        .into_bytes()
}

#[test]
fn st206_20000_fragments_are_accepted_20001_are_not() {
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    // one old line and one new line per replaced line: 10 000 lines = 20 000 fragments
    let d = repo("frag-ok");
    let b = commit(&d, &[("f.txt", &lines(10_000, "a"))]);
    let h = commit(&d, &[("f.txt", &lines(10_000, "b"))]);
    assert_eq!(built(run(&d, &b, &h, &a)).blocks[0].fragments.len(), 20_000);
    let d = repo("frag-over");
    let b = commit(&d, &[("f.txt", &lines(10_000, "a"))]);
    let mut more = lines(10_000, "b");
    more.extend_from_slice(b"extra\n");
    let h = commit(&d, &[("f.txt", &more)]);
    assert_eq!(
        run(&d, &b, &h, &a),
        Outcome::Unavailable {
            reason: "too_many_fragments"
        }
    );
}

#[test]
fn st206_the_byte_cap_is_exact() {
    assert_eq!(MAX_COMPARISON_BYTES, 8_388_608);
    assert_eq!(size_reason(8_388_608), None);
    assert_eq!(size_reason(8_388_609), Some("comparison_too_large"));
}

// ---- (4) refusals before any analyzer ----------------------------------------------------------------

#[test]
fn st206_a_non_empty_info_attributes_refuses_before_any_analyzer() {
    let d = repo("attrs");
    let b = commit(&d, &[("a.txt", b"1\n")]);
    let h = commit(&d, &[("a.txt", b"2\n")]);
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(d.join(".git/info/attributes"), "* -diff\n").unwrap();
    let s = stub("files", false);
    let a: [&dyn Analyzer; 1] = [&s];
    let err = build(&d, &b, &h, &a).unwrap_err();
    assert_eq!(err.id(), "unsafe_attributes");
    assert_eq!(s.runs.get(), 0);
}

// ---- PR 2 review fixes (F-8, F-9) ----------------------------------------------------------------

#[test]
fn st206_build_refuses_a_revision_that_is_not_40_lowercase_hex() {
    let d = repo("rev40");
    let c = commit(&d, &[("a.txt", b"1\n")]);
    let up = c.to_uppercase();
    for (b, h) in [
        ("main", c.as_str()),
        (c.as_str(), "HEAD"),
        (&c[..39], c.as_str()),
        (c.as_str(), up.as_str()),
        ("-x", c.as_str()),
    ] {
        let err = build(&d, b, h, &[]).unwrap_err();
        assert_eq!(err.id(), "invalid_rev", "{b} {h}");
    }
    assert!(matches!(run(&d, &c, &c, &[]), Outcome::Built(_)));
}

#[test]
fn st206_merge_base_ignores_replace_refs() {
    let d = repo("replace");
    let c1 = commit(&d, &[("a.txt", b"1\n")]);
    git(&d, &["checkout", "-q", "-b", "side"]);
    let s1 = commit(&d, &[("s.txt", b"s\n")]);
    git(&d, &["checkout", "-q", "main"]);
    commit(&d, &[("a.txt", b"2\n")]);
    let c3 = commit(&d, &[("a.txt", b"3\n")]);
    // With the graft honoured, `s1` would be an ancestor of `c3` and the merge base.
    git(&d, &["replace", "--graft", &c3, &s1]);
    let c = built(run(&d, &c3, &s1, &[]));
    assert_eq!(c.base.resolved, c1);
}

// ---- (T-15) evidence and mechanical steps of `build` ----------------------------------------------

struct Emit(Vec<anvil_diff::model::Evidence>);

impl Analyzer for Emit {
    fn name(&self) -> &'static str {
        "emit"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let fragments = ctx.blocks[0]
            .fragments
            .iter()
            .map(|f| f.id.clone())
            .collect();
        Ok(Output {
            observations: vec![anvil_diff::model::Observation {
                id: "o-k-x".into(),
                analyzer: "emit".into(),
                kind: "k".into(),
                fragments,
                text: "t".into(),
                evidence: self.0.clone(),
            }],
            limits: vec![],
        })
    }
}

fn blob_evidence(rev: &str, ty: &str, range: (u32, u32)) -> anvil_diff::model::Evidence {
    use anvil_diff::model::{Evidence, Qualification, Range, Ref, Side};
    Evidence {
        kind: "changed".into(),
        reference: Ref {
            ty: ty.into(),
            id: "a.rs".into(),
            revision: rev.into(),
        },
        path: Some("a.rs".into()),
        side: Some(Side::New),
        range: Some(Range {
            start: range.0,
            end: range.1,
        }),
        symbol: None,
        role: "supports".into(),
        claim: "c".into(),
        support: vec![Qualification {
            kind: "resolved".into(),
            scope: "excerpt".into(),
            reference: None,
        }],
    }
}

#[test]
fn build_drops_unverified_evidence_and_records_the_limits_on_the_analyzer() {
    let d = repo("t15-evidence");
    let base = commit(&d, &[("a.rs", b"one\ntwo\n")]);
    let head = commit(&d, &[("a.rs", b"one\ntwo\nthree\n")]);
    let keep = blob_evidence(&head, "git_blob", (1, 3));
    let emit = Emit(vec![
        keep.clone(),
        blob_evidence(&head, "git_blob", (3, 4)),
        blob_evidence(&head, "pr_revision", (1, 1)),
    ]);
    let c = built(run(&d, &base, &head, &[&emit]));
    assert_eq!(c.observations[0].evidence, vec![keep]);
    let codes: Vec<&str> = c.analyzers[0]
        .limits
        .iter()
        .map(|l| l.code.as_str())
        .collect();
    assert_eq!(codes, vec!["evidence_dropped", "ref_unverifiable"]);
    assert_eq!(c.analyzers[0].limits[0].text, "o-k-x: past_end");
}

#[test]
fn build_marks_mechanical_blocks_last() {
    let d = repo("t15-mech");
    let base = commit(&d, &[("a.rs", b"fn a() {\n    x\n}\n")]);
    let head = commit(&d, &[("a.rs", b"fn a() {\n        x\n}\n")]);
    let plain = built(run(&d, &base, &head, &[]));
    assert_eq!(
        plain.blocks[0].mechanical,
        Some(anvil_core::Value::Str("whitespace".into()))
    );
    let seen = built(run(&d, &base, &head, &[&Emit(vec![])]));
    assert_eq!(seen.blocks[0].mechanical, None);
}
