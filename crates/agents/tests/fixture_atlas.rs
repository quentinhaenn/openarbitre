//! Tests of the F-ATLAS generator (ST-201). Expected values: `fixtures/mvp/atlas/expected.json`.
#[path = "../../../fixtures/mvp/atlas/mod.rs"]
mod atlas;

use atlas::{Atlas, Pr};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXPECTED: &str = include_str!("../../../fixtures/mvp/atlas/expected.json");
const CHILD_DEST: &str = "ATLAS_CHILD_DEST";

fn expected() -> Value {
    serde_json::from_str(EXPECTED).unwrap()
}

/// A fresh, not yet existing path under the temp dir, removed on drop.
struct Tmp(PathBuf);
impl Tmp {
    fn new(tag: &str) -> Tmp {
        let p = std::env::temp_dir().join(format!("atlas-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        Tmp(p)
    }
}
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn gen_tmp(tag: &str) -> (Tmp, Atlas) {
    let t = Tmp::new(tag);
    let a = atlas::generate(&t.0);
    (t, a)
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn show(a: &Atlas, sha: &str, path: &str) -> String {
    git(&a.dir, &["show", &format!("{sha}:{path}")])
}

fn line(text: &str, n: usize) -> &str {
    text.lines().nth(n - 1).unwrap()
}

fn pr_of<'a>(a: &'a Atlas, key: &str) -> &'a Pr {
    match key {
        "33_one" => &a.pr33_one,
        "33_two" => &a.pr33_two,
        "37" => &a.pr37,
        _ => panic!("unknown pr {key}"),
    }
}

const PRS: [&str; 3] = ["33_one", "33_two", "37"];

/// Every head by index name (stable without `expected.json`).
fn sha_map(a: &Atlas) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, v) in [
        ("b0", &a.b0),
        ("main_head", &a.main_head),
        ("s1.h1", &a.s1.h1),
        ("s1.h2", &a.s1.h2),
    ] {
        m.insert(k.to_string(), v.clone());
    }
    for key in PRS {
        for (i, s) in pr_of(a, key).heads.iter().enumerate() {
            m.insert(format!("{key}.{i}"), s.clone());
        }
    }
    m
}

/// Symbolic names of `expected.json` (`b0`, `s1.h1`, `33_one.h2_moved`) to SHAs.
fn named(a: &Atlas, exp: &Value) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, v) in [
        ("b0", &a.b0),
        ("main_head", &a.main_head),
        ("s1.h1", &a.s1.h1),
        ("s1.h2", &a.s1.h2),
    ] {
        m.insert(k.to_string(), v.clone());
    }
    for key in PRS {
        for (i, h) in exp["prs"][key]["heads"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            m.insert(
                format!("{key}.{}", h["name"].as_str().unwrap()),
                pr_of(a, key).heads[i].clone(),
            );
        }
    }
    m
}

/// `(sha, expected entry, diff base sha)` for every head of `expected.json`.
fn entries<'e>(a: &Atlas, exp: &'e Value) -> Vec<(String, &'e Value, Option<String>)> {
    let n = named(a, exp);
    let mut v = vec![(n["b0"].clone(), &exp["b0"], None)];
    let mut push = |name: &str, e: &'e Value| {
        v.push((
            n[name].clone(),
            e,
            Some(n[e["diff_base"].as_str().unwrap()].clone()),
        ));
    };
    push("main_head", &exp["main_head"]);
    push("s1.h1", &exp["s1"]["h1"]);
    push("s1.h2", &exp["s1"]["h2"]);
    for key in PRS {
        for h in exp["prs"][key]["heads"].as_array().unwrap() {
            push(&format!("{key}.{}", h["name"].as_str().unwrap()), h);
        }
    }
    v
}

fn names(out: &str) -> Vec<String> {
    out.lines().map(str::to_string).collect()
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect()
}

/// Old-side `(start, len)` of each hunk of `git diff <base>..<head> -- src/share.rs`.
fn hunks(a: &Atlas, base: &str, head: &str, ctx: u32) -> Vec<(usize, usize)> {
    let out = git(
        &a.dir,
        &[
            "diff",
            &format!("-U{ctx}"),
            &format!("{base}..{head}"),
            "--",
            "src/share.rs",
        ],
    );
    out.lines()
        .filter_map(|l| l.strip_prefix("@@ -"))
        .map(|l| {
            let r = l.split(' ').next().unwrap();
            match r.split_once(',') {
                Some((s, n)) => (s.parse().unwrap(), n.parse().unwrap()),
                None => (r.parse().unwrap(), 1),
            }
        })
        .collect()
}

/// Old line numbers touched by the diff (zero-context hunks).
fn changed_lines(a: &Atlas, base: &str, head: &str) -> Vec<usize> {
    hunks(a, base, head, 0)
        .into_iter()
        .flat_map(|(s, n)| s..s + n)
        .collect()
}

fn hunk_count(a: &Atlas, base: &str, head: &str) -> usize {
    hunks(a, base, head, 3).len()
}

// ---- T-1: determinism and hermeticity (criteria 1, 2) ----

#[test]
fn shas_are_stable_across_two_runs() {
    let (_t1, a) = gen_tmp("run1");
    let (_t2, b) = gen_tmp("run2");
    let m = sha_map(&a);
    assert_eq!(m.len(), 4 + 4 + 3 + 1, "every head is in the map");
    assert_eq!(m, sha_map(&b));
}

#[test]
fn generation_ignores_hostile_global_config() {
    let dir = Tmp::new("hostile-home");
    std::fs::create_dir_all(&dir.0).unwrap();
    let cfg = dir.0.join("gitconfig");
    std::fs::write(
        &cfg,
        "[init]\n\tdefaultBranch = trunk\n\ttemplateDir = /nonexistent\n[core]\n\tautocrlf = true\n\thooksPath = /nonexistent\n[commit]\n\tgpgsign = true\n[user]\n\tname = Hostile\n\temail = hostile@example.com\n[merge]\n\tff = only\n",
    )
    .unwrap();
    let child_dest = Tmp::new("hostile-child");
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "child_prints_shas",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("HOME", &dir.0)
        .env("GIT_CONFIG_GLOBAL", &cfg)
        .env(CHILD_DEST, &child_dest.0)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "child failed: {text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let child: BTreeMap<String, String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("ATLAS_SHA "))
        .map(|l| {
            let (k, v) = l.split_once('=').unwrap();
            (k.to_string(), v.to_string())
        })
        .collect();
    let (_t, a) = gen_tmp("hostile-ref");
    assert_eq!(child, sha_map(&a));
}

/// Child of `generation_ignores_hostile_global_config` (run by it, with a hostile env).
#[test]
#[ignore = "ST-201: child process of generation_ignores_hostile_global_config"]
fn child_prints_shas() {
    let dest = PathBuf::from(std::env::var(CHILD_DEST).unwrap());
    let a = atlas::generate(&dest);
    for (k, v) in sha_map(&a) {
        println!("ATLAS_SHA {k}={v}");
    }
}

// ---- T-1: structure against expected.json (criteria 5-11) ----

#[test]
fn expected_file_matches_generated_structure() {
    let (_t, a) = gen_tmp("structure");
    let exp = expected();
    let n = named(&a, &exp);
    for (sha, e, base) in entries(&a, &exp) {
        let parents: Vec<String> = git(&a.dir, &["rev-list", "--parents", "-n1", &sha])
            .split_whitespace()
            .skip(1)
            .map(str::to_string)
            .collect();
        let want: Vec<String> = strs(&e["parents"]).iter().map(|p| n[p].clone()).collect();
        assert_eq!(parents, want, "parents of {sha}");
        let Some(base) = base else { continue };
        let files = names(&git(
            &a.dir,
            &["diff", "--name-only", &format!("{base}..{sha}")],
        ));
        assert_eq!(files, strs(&e["files"]), "files of {sha}");
        if e.get("hunks").is_some() {
            assert_eq!(
                hunk_count(&a, &base, &sha),
                e["hunks"].as_u64().unwrap() as usize,
                "hunks of {sha}"
            );
            let want: Vec<usize> = e["changed_lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as usize)
                .collect();
            assert_eq!(
                changed_lines(&a, &base, &sha),
                want,
                "changed lines of {sha}"
            );
        }
    }
    for key in PRS {
        let (p, e) = (pr_of(&a, key), &exp["prs"][key]);
        assert_eq!(p.number as u64, e["number"].as_u64().unwrap());
        assert_eq!(p.title, e["title"].as_str().unwrap());
        assert_eq!(p.branch, e["branch"].as_str().unwrap());
        assert_eq!(p.base, n[e["base"].as_str().unwrap()]);
        assert_eq!(p.heads.len(), e["heads"].as_array().unwrap().len());
    }
    assert_eq!(a.s1.branch, exp["s1"]["h1"]["branch"].as_str().unwrap());
}

#[test]
fn shas_are_pinned_in_expected_file() {
    let (_t, a) = gen_tmp("pinned");
    let exp = expected();
    for (sha, e, _) in entries(&a, &exp) {
        assert_eq!(e["sha"].as_str(), Some(sha.as_str()), "pinned sha of {e}");
    }
}

// ---- T-4: base, PR shapes, heads (criteria 3, 5-10) ----

#[test]
fn base_tree_and_pinned_lines() {
    let (_t, a) = gen_tmp("base");
    let exp = expected();
    let tree = names(&git(&a.dir, &["ls-tree", "-r", "--name-only", &a.b0]));
    assert_eq!(tree, strs(&exp["b0"]["tree"]));
    let share = show(&a, &a.b0, "src/share.rs");
    let r = &exp["b0"]["share_rs"];
    let at = |k: &str| r[k].as_u64().unwrap() as usize;
    assert!(line(&share, at("can_share_fn")).contains("fn can_share"));
    assert!(line(&share, at("lock")).contains("lock"));
    assert!(line(&share, at("is_admin")).contains("is_admin"));
    assert_eq!(line(&share, at("dup_of_lock")), line(&share, at("lock")));
    assert!(line(&share, at("may_share_auth")).contains("authoriz"));
    let hits = Command::new("git")
        .args(["grep", "-q", "grace_ends", &a.b0])
        .current_dir(&a.dir)
        .status()
        .unwrap();
    assert_eq!(hits.code(), Some(1), "grace_ends appears nowhere in B0");
    let tests = show(&a, &a.b0, "tests/expiry.rs");
    assert_eq!(tests.matches("#[test]").count(), 3);
    for name in [
        "next_page_refused_after_noon",
        "first_open_refused",
        "refusal_names_link_expired",
    ] {
        assert!(tests.contains(&format!("fn {name}(")), "{name}");
    }
}

#[test]
fn main_adds_a_caller_of_can_share() {
    let (_t, a) = gen_tmp("main");
    assert!(show(&a, &a.main_head, "src/api.rs").contains("can_share("));
    assert_eq!(
        git(&a.dir, &["rev-parse", "refs/heads/main"]).trim(),
        a.main_head
    );
}

#[test]
fn s1_h1_has_grace_tests() {
    let (_t, a) = gen_tmp("s1h1");
    assert!(show(&a, &a.s1.h1, "src/share.rs").contains("grace_ends"));
    let t = show(&a, &a.s1.h1, "tests/grace.rs");
    assert_eq!(t.matches("#[test]").count(), 2);
    assert!(t.contains("12:00") && t.contains("12:15"));
}

#[test]
fn s1_h2_is_a_merge_of_main_without_touching_pr_lines() {
    let (_t, a) = gen_tmp("s1h2");
    let parents = git(&a.dir, &["rev-list", "--parents", "-n1", &a.s1.h2]);
    assert_eq!(
        parents.split_whitespace().skip(1).collect::<Vec<_>>(),
        [a.s1.h1.as_str(), a.main_head.as_str()]
    );
    let files = names(&git(
        &a.dir,
        &["diff", "--name-only", &format!("{}..{}", a.s1.h1, a.s1.h2)],
    ));
    assert_eq!(files, ["src/api.rs", "src/lib.rs"]);
    assert_eq!(
        git(
            &a.dir,
            &["rev-parse", &format!("refs/heads/{}", a.s1.branch)]
        )
        .trim(),
        a.s1.h2
    );
}

#[test]
fn pr33_one_is_one_hunk() {
    let (_t, a) = gen_tmp("one");
    let h = &a.pr33_one.heads;
    assert_eq!(hunk_count(&a, &a.b0, &h[0]), 1);
    let s = show(&a, &h[0], "src/share.rs");
    assert!(line(&s, 42).contains("read") && !line(&s, 42).contains("lock"));
    assert!(line(&s, 43).contains("is_authenticated") && !line(&s, 43).contains("is_admin"));
}

#[test]
fn pr33_two_is_two_independent_hunks() {
    let (_t, a) = gen_tmp("two");
    let h = &a.pr33_two.heads;
    assert_eq!(hunk_count(&a, &a.b0, &h[0]), 2);
    let r = hunks(&a, &a.b0, &h[0], 3);
    assert!(
        r[0].0 <= 42 && 42 < r[0].0 + r[0].1,
        "first hunk covers l.42: {r:?}"
    );
    assert!(
        r[1].0 <= 51 && 51 < r[1].0 + r[1].1,
        "second hunk covers l.51: {r:?}"
    );
    assert!(r[0].0 + r[0].1 <= r[1].0, "hunks do not overlap: {r:?}");
}

#[test]
fn h2_shrinks_to_line_42() {
    let (_t, a) = gen_tmp("h2");
    let h = &a.pr33_one.heads;
    assert_eq!(changed_lines(&a, &a.b0, &h[1]), [42]);
    let (base, s) = (
        show(&a, &a.b0, "src/share.rs"),
        show(&a, &h[1], "src/share.rs"),
    );
    assert_eq!(line(&s, 43), line(&base, 43));
    assert!(line(&s, 42).contains("read"));
}

#[test]
fn h2_moved_keeps_text_changes_line() {
    let (_t, a) = gen_tmp("moved");
    let m = &a.pr33_one.heads[3];
    assert_eq!(hunk_count(&a, &a.b0, m), 1);
    assert_eq!(changed_lines(&a, &a.b0, m), [46]);
    let (base, s) = (show(&a, &a.b0, "src/share.rs"), show(&a, m, "src/share.rs"));
    assert_eq!(line(&s, 42), line(&base, 42));
    assert_eq!(line(&s, 43), line(&base, 43));
    assert!(line(&s, 46).contains("read") && !line(&s, 46).contains("lock"));
    assert_eq!(
        line(&base, 46),
        line(&base, 42),
        "the moved line has text identical to l.42"
    );
}

#[test]
fn h3_removes_the_change() {
    let (_t, a) = gen_tmp("h3");
    let one = &a.pr33_one.heads[2];
    assert_eq!(
        show(&a, one, "src/share.rs"),
        show(&a, &a.b0, "src/share.rs")
    );
    assert_eq!(
        names(&git(
            &a.dir,
            &["diff", "--name-only", &format!("{}..{one}", a.b0)]
        )),
        ["docs/access-notes.md"]
    );
    let two = &a.pr33_two.heads;
    assert_eq!(changed_lines(&a, &a.b0, &two[2]), [42]);
    assert_eq!(hunk_count(&a, &a.b0, &two[2]), 1);
    // h2 rewrote only the l.51 change: l.42 is untouched between h1 and h2
    let (h1, h2) = (
        show(&a, &two[0], "src/share.rs"),
        show(&a, &two[1], "src/share.rs"),
    );
    assert_eq!(line(&h1, 42), line(&h2, 42));
    assert_ne!(line(&h1, 51), line(&h2, 51));
}

#[test]
fn head_parentage_refs_and_tips() {
    let (_t, a) = gen_tmp("parentage");
    let parent = |s: &str| {
        git(&a.dir, &["rev-parse", &format!("{s}^")])
            .trim()
            .to_string()
    };
    for p in [&a.pr33_one, &a.pr33_two] {
        assert_eq!(parent(&p.heads[0]), a.b0);
        assert_eq!(parent(&p.heads[1]), p.heads[0]);
        assert_eq!(parent(&p.heads[2]), p.heads[1]);
        assert_eq!(
            git(&a.dir, &["rev-parse", &format!("refs/heads/{}", p.branch)]).trim(),
            p.heads[2],
            "tip = h3"
        );
    }
    assert_eq!(
        parent(&a.pr33_one.heads[3]),
        a.pr33_one.heads[0],
        "h2_moved is a sibling of h2"
    );
    for (key, p) in [
        ("33_one", &a.pr33_one),
        ("33_two", &a.pr33_two),
        ("37", &a.pr37),
    ] {
        let exp = expected();
        for (i, h) in exp["prs"][key]["heads"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let r = format!("refs/atlas/{key}/{}", h["name"].as_str().unwrap());
            assert_eq!(git(&a.dir, &["rev-parse", &r]).trim(), p.heads[i], "{r}");
        }
    }
    for (h, r) in [
        (&a.s1.h1, "refs/atlas/s1/h1"),
        (&a.s1.h2, "refs/atlas/s1/h2"),
    ] {
        assert_eq!(git(&a.dir, &["rev-parse", r]).trim(), *h);
    }
}

#[test]
fn pr37_has_no_at_branch_and_base_main_head() {
    let (_t, a) = gen_tmp("pr37");
    let p = &a.pr37;
    assert_eq!((p.number, p.title.as_str()), (37, "Fix typo in README"));
    assert!(!p.branch.contains("at-"));
    assert_eq!(p.base, a.main_head);
    assert_eq!(p.heads.len(), 1);
    assert_eq!(
        git(
            &a.dir,
            &[
                "rev-list",
                "--count",
                &format!("{}..{}", a.main_head, p.heads[0])
            ]
        )
        .trim(),
        "1"
    );
    assert_eq!(
        git(&a.dir, &["rev-parse", &format!("refs/heads/{}", p.branch)]).trim(),
        p.heads[0]
    );
}

#[test]
fn proposed_law_has_one_unresolved_symbol() {
    let (_t, a) = gen_tmp("law");
    let want = &expected()["proposed_law"];
    let text = std::fs::read_to_string(&a.proposed_law).unwrap();
    let (n, cols) = (
        want["line"].as_u64().unwrap() as usize,
        want["cols"].as_array().unwrap(),
    );
    let (start, end) = (
        cols[0].as_u64().unwrap() as usize,
        cols[1].as_u64().unwrap() as usize,
    );
    assert_eq!(end, start + 14, "D-3: 1-based, inclusive, 15 characters");
    let span: String = line(&text, n)
        .chars()
        .skip(start - 1)
        .take(end - start + 1)
        .collect();
    assert_eq!(span, "link.grace_ends");
    assert_eq!(span, want["text"].as_str().unwrap());
    assert_eq!(text.matches("link.grace_ends").count(), 1);
    assert!(
        !git(&a.dir, &["ls-tree", "-r", "--name-only", &a.b0]).contains("sharing.v2"),
        "draft is not in the repository"
    );
}

// ---- T-5: a head runs under cargo (criterion 12) ----

fn passed(out: &str) -> usize {
    out.lines()
        .filter(|l| l.starts_with("test result: ok."))
        .filter_map(|l| l.split_whitespace().nth(3)?.parse::<usize>().ok())
        .sum()
}

#[test]
#[ignore = "ST-201: runs cargo test in a generated head, slow"]
fn heads_pass_cargo_test_in_a_copy() {
    let (_t, a) = gen_tmp("cargo");
    let target = std::env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| {
        std::env::temp_dir()
            .join("atlas-target")
            .display()
            .to_string()
    });
    for (tag, sha, want) in [("base", &a.b0, 3), ("s1h1", &a.s1.h1, 5)] {
        let copy = Tmp::new(&format!("copy-{tag}"));
        std::fs::create_dir_all(&copy.0).unwrap();
        let tar = Command::new("sh")
            .arg("-c")
            .arg(format!(
                "git archive {sha} | tar -x -C '{}'",
                copy.0.display()
            ))
            .current_dir(&a.dir)
            .status()
            .unwrap();
        assert!(tar.success());
        let manifest = copy.0.join("Cargo.toml");
        let mut toml = std::fs::read_to_string(&manifest).unwrap();
        toml.push_str("\n[workspace]\n");
        std::fs::write(&manifest, toml).unwrap();
        let out = Command::new("cargo")
            .args(["test", "--offline"])
            .current_dir(&copy.0)
            .env("CARGO_TARGET_DIR", &target)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(
            out.status.success(),
            "{tag}: {text}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(passed(&text), want, "{tag}: {text}");
    }
}
