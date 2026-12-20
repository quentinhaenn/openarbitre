//! ST-200 fixture F-476: expected values live in `fixtures/f476/expected.json` only.
mod eval_support;
mod f476_support;

use eval_support::{fixtures, tmp};
use f476_support::{F476, build, build_ambient, git, make_hostile, require_commits};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// RB-B6 pinned segmentation command (without the revisions).
const PINNED: [&str; 11] = [
    "diff",
    "-U0",
    "--inter-hunk-context=0",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--diff-algorithm=histogram",
    "--indent-heuristic",
    "--find-renames=50%",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

fn read(name: &str) -> String {
    let p = fixtures().join("f476").join(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn clean(v: &str) -> String {
    v.trim().trim_end_matches(',').trim_matches('"').to_string()
}

/// Value of a `"key": value` line; `a.b` finds `b` after the line of `a`.
fn field(text: &str, path: &str) -> String {
    let mut lines = text.lines();
    let mut found = None;
    for seg in path.split('.') {
        let pat = format!("\"{seg}\":");
        found = lines
            .by_ref()
            .find_map(|l| l.trim().strip_prefix(&pat).map(clean));
        assert!(found.is_some(), "missing key {path} (at {seg})");
    }
    found.unwrap()
}

/// Items of a `"key": [` array, one per line.
fn list(text: &str, key: &str) -> Vec<String> {
    let head = format!("\"{key}\": [");
    let mut it = text.lines().skip_while(|l| l.trim() != head);
    assert!(it.next().is_some(), "missing list {key}");
    it.take_while(|l| !l.trim().starts_with(']'))
        .map(clean)
        .collect()
}

fn exp(path: &str) -> String {
    field(&read("expected.json"), path)
}

fn exp_list(key: &str) -> Vec<String> {
    list(&read("expected.json"), key)
}

fn exp_num(path: &str) -> usize {
    let v = exp(path);
    v.parse()
        .unwrap_or_else(|_| panic!("{path} = {v:?}: not a number"))
}

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn done(f: &F476) {
    let _ = fs::remove_dir_all(&f.dir);
}

fn numstat(f: &F476, to: &str) -> Vec<String> {
    git(&f.dir, &["diff", "--numstat", "main", to])
        .lines()
        .map(|l| l.replace('\t', " "))
        .collect()
}

fn pinned(f: &F476) -> String {
    let mut a = PINNED.to_vec();
    a.extend(["main", "pr-476"]);
    git(&f.dir, &a)
}

fn hunks(diff: &str) -> Vec<String> {
    diff.lines()
        .filter(|l| l.starts_with("@@ "))
        .map(|l| l[..l[2..].find(" @@").expect("hunk header") + 5].to_string())
        .collect()
}

fn per_file(diff: &str) -> Vec<usize> {
    let mut v: Vec<usize> = vec![];
    for l in diff.lines() {
        if l.starts_with("diff --git ") {
            v.push(0);
        } else if l.starts_with("@@ ") {
            *v.last_mut().expect("hunk before file header") += 1;
        }
    }
    v
}

fn headers(diff: &str) -> Vec<String> {
    diff.lines()
        .filter(|l| l.starts_with("diff --git "))
        .map(String::from)
        .collect()
}

fn base_and_heads() -> [String; 4] {
    let h = exp_list("heads");
    [exp("base"), h[0].clone(), h[1].clone(), h[2].clone()]
}

#[test]
fn ac1_require_commits_reports_missing_and_build_is_fast() {
    let [base, h1, ..] = base_and_heads();
    let empty = tmp("f476-ac1");
    git(&empty, &["init", "--quiet"]);
    let e = require_commits(&empty, &[&base, &h1]).unwrap_err();
    assert_eq!(e.lines().count(), 1, "one line: {e:?}");
    assert!(e.contains(&base), "names the missing sha {base}: {e:?}");
    assert!(e.contains("git fetch --unshallow --tags"), "remedy: {e:?}");
    let _ = fs::remove_dir_all(&empty);
    assert_eq!(require_commits(root(), &[&base, &h1]), Ok(()));
    let t = Instant::now();
    let f = build("f476-ac1");
    assert!(
        t.elapsed().as_secs_f64() < 10.0,
        "build took {:?}",
        t.elapsed()
    );
    done(&f);
}

#[test]
fn ac2_forge_snapshot_and_scratch_refs() {
    let forge = read("forge.json");
    assert_eq!(field(&forge, "number"), "476");
    assert_eq!(field(&forge, "state"), "open");
    assert_eq!(field(&forge, "base"), "main");
    assert_eq!(field(&forge, "head_ref"), "pr-476");
    assert_eq!(
        field(&forge, "title"),
        "Faster test runs: check 5 per module, cargo nextest"
    );
    assert_eq!(field(&forge, "head"), exp_list("heads")[0]);
    let f = build("f476-ac2");
    assert_eq!(git(&f.dir, &["rev-parse", "main"]), exp("base"));
    assert_eq!(git(&f.dir, &["rev-parse", "pr-476"]), field(&forge, "head"));
    assert_eq!(git(&f.dir, &["remote"]), "");
    done(&f);
}

#[test]
fn ac3_numstat_main_h1() {
    let f = build("f476-ac3");
    let got = numstat(&f, "pr-476");
    assert_eq!(got, exp_list("numstat"));
    assert_eq!(got.len(), exp_list("files").len());
    let sum = |col: usize| -> usize {
        got.iter()
            .map(|l| l.split(' ').nth(col).unwrap().parse::<usize>().unwrap())
            .sum()
    };
    assert_eq!(sum(0), exp_num("added"));
    assert_eq!(sum(1), exp_num("removed"));
    assert_eq!(sum(0) + sum(1), exp_num("changed_lines"));
    done(&f);
}

#[test]
fn ac4_pinned_command_plain_and_hostile() {
    let f = build("f476-ac4");
    let check = |when: &str| {
        let d = pinned(&f);
        assert_eq!(
            hunks(&d).len(),
            exp_num("pinned_hunks"),
            "{when}: hunk count"
        );
        assert_eq!(
            per_file(&d),
            exp_list("per_file")
                .iter()
                .map(|s| s.parse().unwrap())
                .collect::<Vec<usize>>(),
            "{when}: per file"
        );
        assert_eq!(
            headers(&d),
            exp_list("diff_headers"),
            "{when}: file headers"
        );
        assert_eq!(hunks(&d), exp_list("hunk_headers"), "{when}: hunk headers");
    };
    check("plain");
    make_hostile(&f);
    check("hostile");
    done(&f);
}

#[test]
fn ac5_hostile_configuration_is_effective() {
    let f = build("f476-ac5");
    let plain = git(&f.dir, &["diff", "-U0", "main", "pr-476"]);
    assert_eq!(
        hunks(&plain).len(),
        exp_num("hostile.pinned_hunks"),
        "plain -U0"
    );
    make_hostile(&f);
    let d = git(&f.dir, &["diff", "-U0", "main", "pr-476"]);
    assert_eq!(
        hunks(&d).len(),
        exp_num("hostile.plain_hunks"),
        "hostile -U0"
    );
    let first = exp_list("files")[0].clone();
    assert_eq!(
        d.lines().next().unwrap(),
        format!("diff --git {first} {first}")
    );
    done(&f);
}

#[test]
fn ac6_h2_is_the_pinned_synthetic_child_of_h1() {
    let [_, h1, h2, h3] = base_and_heads();
    let f = build("f476-ac6");
    assert_eq!(f.heads[1], h2);
    assert_eq!(git(&f.dir, &["rev-parse", &format!("{h2}^")]), h1);
    let src = git(
        &f.dir,
        &[
            "show",
            &format!("{h2}:crates/cli/tests/support/conformance.rs"),
        ],
    );
    assert!(src.contains("(1..n)"), "h2 subsets body");
    assert!(!src.contains("(0..n)"), "h2 subsets body");
    assert_eq!(numstat(&f, &h2), exp_list("numstat"));
    let g = build("f476-ac6b");
    assert_eq!(
        (g.heads[1].as_str(), g.heads[2].as_str()),
        (h2.as_str(), h3.as_str())
    );
    done(&f);
    done(&g);
}

#[test]
fn ac7_h3_reverts_the_whole_change() {
    let [_, _, h2, h3] = base_and_heads();
    let f = build("f476-ac7");
    assert_eq!(f.heads[2], h3);
    assert_eq!(git(&f.dir, &["rev-parse", &format!("{h3}^")]), h2);
    assert_eq!(
        git(&f.dir, &["rev-parse", &format!("{h3}^{{tree}}")]),
        exp("base_tree")
    );
    assert_eq!(git(&f.dir, &["rev-parse", "main^{tree}"]), exp("base_tree"));
    assert_eq!(numstat(&f, &h3), Vec::<String>::new());
    done(&f);
}

#[test]
fn ac8_expected_json_is_complete_and_consistent() {
    let sha = |s: &str| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit());
    assert!(sha(&exp("base")) && sha(&exp("base_tree")));
    let heads = exp_list("heads");
    assert!(
        heads.len() == 3 && heads.iter().all(|h| sha(h)),
        "heads: {heads:?}"
    );
    assert_eq!(exp_list("files").len(), 5);
    assert_eq!(exp_list("numstat").len(), 5);
    assert_eq!(exp_list("diff_headers").len(), 5);
    assert_eq!(exp_list("hunk_headers").len(), 8);
    let per: usize = exp_list("per_file")
        .iter()
        .map(|s| s.parse::<usize>().unwrap())
        .sum();
    assert_eq!(per, exp_num("pinned_hunks"));
    assert_eq!(
        exp_num("added") + exp_num("removed"),
        exp_num("changed_lines")
    );
    let col = |c: usize| -> usize {
        exp_list("numstat")
            .iter()
            .map(|l| l.split(' ').nth(c).unwrap().parse::<usize>().unwrap())
            .sum()
    };
    assert_eq!((col(0), col(1)), (exp_num("added"), exp_num("removed")));
    exp_num("hostile.pinned_hunks");
    exp_num("hostile.plain_hunks");
}

#[test]
fn ac9_only_main_and_pr_476_no_remote() {
    let f = build("f476-ac9");
    let refs = git(&f.dir, &["for-each-ref", "--format=%(refname)"]);
    let mut got: Vec<&str> = refs.lines().collect();
    got.sort();
    assert_eq!(got, ["refs/heads/main", "refs/heads/pr-476"]);
    assert_eq!(git(&f.dir, &["remote"]), "");
    done(&f);
}

#[test]
fn ac10_reads_without_working_tree() {
    let f = build("f476-ac10");
    let spec = git(
        &f.dir,
        &[
            "cat-file",
            "-p",
            &format!("{}:.ctdd/stories/ST-04/02_specs.md", f.heads[0]),
        ],
    );
    assert!(
        spec.lines().nth(204).unwrap().contains("subsets"),
        "ST-04 specs l.205"
    );
    assert!(!git(&f.dir, &["diff", "main", "pr-476"]).is_empty());
    done(&f);
}

#[test]
fn ac11_build_is_hermetic_against_ambient_git_config() {
    let [_, _, h2, h3] = base_and_heads();
    let d = tmp("f476-ac11");
    let enc = d.join("enc.cfg");
    fs::write(&enc, "[i18n]\n\tcommitEncoding = ISO-8859-1\n[diff]\n\trenames = false\n\talgorithm = patience\n").unwrap();
    let enc = enc.to_str().unwrap();
    let probe = Command::new("git")
        .args(["config", "--get", "i18n.commitEncoding"])
        .env("GIT_CONFIG_GLOBAL", enc)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&probe.stdout).trim(),
        "ISO-8859-1",
        "ambient file is effective"
    );
    let f = build_ambient("f476-ac11", &[("GIT_CONFIG_GLOBAL", enc)]);
    assert_eq!(
        (f.heads[1].as_str(), f.heads[2].as_str()),
        (h2.as_str(), h3.as_str())
    );
    assert_eq!(numstat(&f, "pr-476"), exp_list("numstat"));
    done(&f);
    let _ = fs::remove_dir_all(&d);
}
