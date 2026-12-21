//! ST-206 PR 1, T-5 (AC-10; RG-ST206-10, 11): `diff.excerpt` through the real binary. The F-476
//! literals are read from this repository's own history (commits `87f4fefe` and `2ee6b939`).

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{Author, SimClock, ready};
use anvil_memory::ops::{self, Ctx as MemCtx};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::{Value as Json, json};
use support::surfaces::{Env, all};
use support::*;

const BASE: &str = "87f4fefef4d40fc95d3ce39610c9751837784e3d";
const H1: &str = "2ee6b93981c80a9d87817f3c5d152ca08e4f4325";
const SUPPORT: &str = "crates/cli/tests/support/conformance.rs";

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

/// A store with `diff` on and `repo` declared as project `p`.
fn stage(tag: &str, repo: impl FnOnce(&Path) -> PathBuf) -> (Env, PathBuf) {
    let home = tmp(tag).canonicalize().unwrap();
    let env = Env {
        store: home.join("anvil.db"),
        vars: vec![],
    };
    let r = run(&mut on(
        &env.store,
        &env.vars,
        &["module", "enable", "--module", "diff"],
    ));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let repo = repo(&home);
    let s = SqliteStore::open(&env.store, &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
    ready(ops::set_project(
        &s,
        &ctx,
        "p",
        "employer",
        &[repo.display().to_string()],
    ))
    .unwrap();
    (env, repo)
}

/// This repository's own top level (the project root of the F-476 literals).
fn own_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    for sha in [BASE, H1] {
        let ok = Command::new("git")
            .current_dir(&root)
            .args(["cat-file", "-e", &format!("{sha}^{{commit}}")])
            .status()
            .is_ok_and(|s| s.success());
        assert!(
            ok,
            "commit {sha} is missing (shallow clone?): git fetch --unshallow --tags"
        );
    }
    PathBuf::from(git(&root, &["rev-parse", "--show-toplevel"]))
}

fn excerpt(
    repo: &Path,
    rev: &str,
    path: &str,
    side: &str,
    (start, end): (u64, u64),
    context: u64,
) -> Json {
    json!({"repo": repo.display().to_string(), "ref": rev, "path": path, "side": side, "start": start, "end": end, "context": context})
}

fn line(n: u64, text: &str, in_range: bool) -> Json {
    json!({"line": n, "text": text, "in_range": in_range})
}

#[test]
fn st206_the_f476_literals_of_ac_10_on_every_surface() {
    let (env, root) = stage("ex-f476", |_| own_root());
    for s in all() {
        let c = s.call(
            &env,
            "diff.excerpt",
            &excerpt(&root, H1, SUPPORT, "new", (68, 72), 0),
        );
        let d = success(&c.doc);
        assert_eq!(d["ref"], H1, "{}", s.name());
        assert_eq!(
            (&d["side"], &d["range"], &d["window"]),
            (
                &json!("new"),
                &json!({"start": 68, "end": 72}),
                &json!({"start": 68, "end": 72})
            )
        );
        let lines = d["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 5);
        assert_eq!(
            lines[0],
            line(
                68,
                "/// Subsets of `n` modules checked by check 5: each module alone (pilot, 2026-12-13; was every",
                true
            )
        );
        assert!(lines.iter().all(|l| l["in_range"] == true));
    }
    let c = via_cli(&env, &excerpt(&root, BASE, SUPPORT, "old", (68, 69), 0));
    let l = &success(&c.doc)["lines"][0];
    assert_eq!(l["line"], 68);
    assert!(
        l["text"]
            .as_str()
            .unwrap()
            .ends_with("(RG-ST04-5.2 item 5): all non-empty ones up to"),
        "{l}"
    );
}

fn via_cli(env: &Env, input: &Json) -> support::surfaces::Called {
    support::surfaces::Surface::call(&support::surfaces::cli::Cli, env, "diff.excerpt", input)
}

#[test]
fn st206_context_clamps_at_line_one_and_the_end_is_refused() {
    let (env, root) = stage("ex-ctx", |_| own_root());
    let d = success(&via_cli(&env, &excerpt(&root, H1, SUPPORT, "new", (1, 1), 5)).doc);
    assert_eq!(d["window"], json!({"start": 1, "end": 6}));
    let lines = d["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 6);
    assert_eq!(
        lines[0],
        line(
            1,
            "//! Helpers of the generic conformance test (ST-04 specs RG-ST04-5.1 to 5.3; plan P-15, P-16).",
            true
        )
    );
    assert_eq!(lines[1]["in_range"], false);
    let c = via_cli(
        &env,
        &excerpt(&root, H1, SUPPORT, "new", (99_999, 99_999), 0),
    );
    assert_eq!(failure(&c.doc).2, "range_invalid");
}

/// A repo where `main` gained 3 lines at the top after the branch point (RG-10, DA O-11).
/// `(b0, b1, head)`: the merge base (`resolved`), the new tip of `main` (`requested`), the PR head.
fn forked(d: &Path) -> (String, String, String) {
    let numbered = |prefix: &str, n: u32| {
        (1..=n)
            .map(|i| format!("{prefix}{i}\n"))
            .collect::<String>()
    };
    git(d, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("x.rs"), numbered("m", 20)).unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "b0"]);
    let b0 = git(d, &["rev-parse", "HEAD"]);
    git(d, &["checkout", "-q", "-b", "pr"]);
    let mut t = numbered("m", 20);
    t = t.replace("m10\n", "CHANGED\n");
    std::fs::write(d.join("x.rs"), t).unwrap();
    git(d, &["commit", "-q", "-am", "pr"]);
    let head = git(d, &["rev-parse", "HEAD"]);
    git(d, &["checkout", "-q", "main"]);
    std::fs::write(
        d.join("x.rs"),
        format!("top1\ntop2\ntop3\n{}", numbered("m", 20)),
    )
    .unwrap();
    git(d, &["commit", "-q", "-am", "b1"]);
    (b0, git(d, &["rev-parse", "HEAD"]), head)
}

#[test]
fn st206_the_old_side_is_read_at_the_resolved_base_not_the_requested_one() {
    let mut oids = None;
    let (env, repo) = stage("ex-fork", |home| {
        let d = home.join("r");
        std::fs::create_dir_all(&d).unwrap();
        oids = Some(forked(&d));
        d
    });
    let (b0, b1, head) = oids.unwrap();
    let text_at = |rev: &str, side: &str| {
        let d = success(&via_cli(&env, &excerpt(&repo, rev, "x.rs", side, (10, 10), 0)).doc);
        assert_eq!(d["ref"], rev, "the commit read is echoed");
        d["lines"][0]["text"].as_str().unwrap().to_string()
    };
    assert_eq!(
        text_at(&b0, "old"),
        "m10",
        "the base the fragment numbers are relative to"
    );
    assert_eq!(
        text_at(&b1, "old"),
        "m7",
        "the requested tip: other text, a valid range, no refusal"
    );
    assert_eq!(text_at(&head, "new"), "CHANGED");
    // `side` is a label: it never selects the tree.
    assert_eq!(text_at(&b0, "new"), "m10");
    assert_eq!(text_at(&head, "old"), "CHANGED");
}

#[test]
fn st206_refusals_and_the_schemas_own_invalid_value() {
    let (env, repo) = stage("ex-refuse", |home| {
        let d = home.join("r");
        std::fs::create_dir_all(&d).unwrap();
        forked(&d);
        std::fs::write(d.join("pic.png"), [0x89, 0x50, 0x4E, 0x47]).unwrap();
        std::fs::write(d.join("empty.txt"), "").unwrap();
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-q", "-m", "files"]);
        d
    });
    let tip = git(&repo, &["rev-parse", "HEAD"]);
    let ok = |rev: &str, path: &str, r: (u64, u64)| {
        via_cli(&env, &excerpt(&repo, rev, path, "new", r, 0))
    };
    assert_eq!(failure(&ok("HEAD", "x.rs", (1, 1)).doc).2, "invalid_rev");
    assert_eq!(failure(&ok("-x", "x.rs", (1, 1)).doc).2, "invalid_rev");
    assert_eq!(failure(&ok(&tip, "../x", (1, 1)).doc).2, "path_absent");
    assert_eq!(failure(&ok(&tip, "nope.rs", (1, 1)).doc).2, "path_absent");
    assert_eq!(failure(&ok(&tip, "pic.png", (1, 1)).doc).2, "not_text");
    assert_eq!(
        failure(&ok(&tip, "empty.txt", (1, 1)).doc).2,
        "range_invalid"
    );
    assert_eq!(failure(&ok(&tip, "x.rs", (5, 4)).doc).2, "range_invalid");
    assert_eq!(
        failure(&ok(&tip, "x.rs", (24, 24)).doc).2,
        "range_invalid",
        "x.rs has 23 lines"
    );
    assert!(ok(&tip, "x.rs", (23, 23)).doc["ok"] == true);
    assert_eq!(failure(&ok(&tip, "x.rs", (23, 24)).doc).2, "range_invalid");
    // The input schema answers its own `invalid_value` (side outside the enum, context 201, start 0).
    for s in all().into_iter().filter(|s| s.name() != "gui") {
        for bad in [
            excerpt(&repo, &tip, "x.rs", "left", (1, 1), 0),
            excerpt(&repo, &tip, "x.rs", "new", (1, 1), 201),
            excerpt(&repo, &tip, "x.rs", "new", (0, 1), 0),
        ] {
            let c = s.call(&env, "diff.excerpt", &bad);
            assert_eq!(failure(&c.doc).2, "invalid_value", "{} {bad}", s.name());
        }
    }
}

#[test]
fn st206_a_full_ref_is_resolved_and_the_answer_echoes_the_commit() {
    let (env, repo) = stage("ex-ref", |home| {
        let d = home.join("r");
        std::fs::create_dir_all(&d).unwrap();
        forked(&d);
        d
    });
    let tip = git(&repo, &["rev-parse", "refs/heads/main"]);
    let d = success(
        &via_cli(
            &env,
            &excerpt(&repo, "refs/heads/main", "x.rs", "new", (1, 1), 0),
        )
        .doc,
    );
    assert_eq!(d["ref"], tip);
    assert_eq!(d["lines"][0]["text"], "top1");
}

#[test]
fn st206_a_partial_clone_is_refused_with_its_own_id_on_every_surface() {
    let (env, repo) = stage("ex-partial", |home| {
        let d = home.join("r");
        std::fs::create_dir_all(&d).unwrap();
        forked(&d);
        // a complete clone carrying one signal: only the guard can refuse it
        let c = home.join("c");
        git(
            home,
            &["clone", "-q", d.to_str().unwrap(), c.to_str().unwrap()],
        );
        git(
            &c,
            &["config", "remote.origin.partialclonefilter", "blob:none"],
        );
        c
    });
    let tip = git(&repo, &["rev-parse", "HEAD"]);
    for s in all().into_iter().filter(|s| s.name() != "gui") {
        let c = s.call(
            &env,
            "diff.excerpt",
            &excerpt(&repo, &tip, "x.rs", "new", (1, 1), 0),
        );
        assert_eq!(
            failure(&c.doc).2,
            "partial_clone_unsupported",
            "{}",
            s.name()
        );
    }
}
