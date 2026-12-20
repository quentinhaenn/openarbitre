//! ST-206 PR 1, T-4 (RG-ST206-12, P-10): the three reads run on a declared repository on every
//! caller path: serve (GUI), MCP without a session, CLI. The refusal comes before `rev` is read.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{Author, SimClock, ready};
use anvil_memory::ops::{self, Ctx as MemCtx};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::{Value as Json, json};
use support::surfaces::{Env, all};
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

/// A repository with `AGENTS.md` committed at `home/<name>`; `(dir, commit)`.
fn repo_in(home: &Path, name: &str) -> (PathBuf, String) {
    let d = home.join(name);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    std::fs::write(d.join("AGENTS.md"), "hello\nworld\n").unwrap();
    std::fs::write(d.join("sub/x.txt"), "x\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "c"]);
    (d.clone(), git(&d, &["rev-parse", "HEAD"]))
}

/// A store with `repo` and `diff` enabled in its own home; `(home, env)`.
fn stage(tag: &str) -> (PathBuf, Env) {
    let home = tmp(tag).canonicalize().unwrap();
    let env = Env {
        store: home.join("anvil.db"),
        vars: vec![],
    };
    for m in ["repo", "diff"] {
        let r = run(&mut on(
            &env.store,
            &env.vars,
            &["module", "enable", "--module", m],
        ));
        assert_eq!(r.code, 0, "{m}: {}", r.stderr);
    }
    (home, env)
}

fn declare(env: &Env, project: &str, repos: &[&Path]) {
    let s = SqliteStore::open(&env.store, &Options::default()).unwrap();
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
    let repos: Vec<String> = repos.iter().map(|r| r.display().to_string()).collect();
    ready(ops::set_project(&s, &ctx, project, "employer", &repos)).unwrap();
}

/// The three reads on `repo` at `rev`, with a range that is valid for `AGENTS.md`.
fn reads(repo: &str, rev: &str) -> [(&'static str, Json); 3] {
    [
        ("repo.files", json!({"repo": repo, "rev": rev, "under": ""})),
        (
            "repo.file",
            json!({"repo": repo, "rev": rev, "path": "AGENTS.md"}),
        ),
        (
            "diff.excerpt",
            json!({"repo": repo, "ref": rev, "path": "AGENTS.md", "side": "new", "start": 1, "end": 1, "context": 0}),
        ),
    ]
}

#[track_caller]
fn refusal_id(called: &support::surfaces::Called) -> String {
    failure(&called.doc).2
}

#[test]
fn st206_an_undeclared_repository_is_refused_on_every_path_before_rev_is_read() {
    let (home, env) = stage("gate-undeclared");
    let (declared, _) = repo_in(&home, "declared");
    let (other, other_sha) = repo_in(&home, "other");
    declare(&env, "p", &[&declared]);
    let nowhere = "/definitely/not/a/declared/repo".to_string();
    for s in all() {
        for (repo, rev) in [
            (other.display().to_string(), other_sha.as_str()),
            // `rev` is junk: the gate must answer first.
            (other.display().to_string(), "-x"),
            (nowhere.clone(), "HEAD"),
            ("relative/path".into(), "HEAD"),
            (String::new(), "HEAD"),
        ] {
            for (name, input) in reads(&repo, rev) {
                let c = s.call(&env, name, &input);
                assert_eq!(
                    refusal_id(&c),
                    "repo_not_declared",
                    "{} {name} {repo:?} {rev}",
                    s.name()
                );
            }
        }
    }
}

#[test]
fn st206_no_declared_project_at_all_refuses_every_read_fail_closed() {
    let (home, env) = stage("gate-none");
    let (r, sha) = repo_in(&home, "r");
    for s in all() {
        for (name, input) in reads(&r.display().to_string(), &sha) {
            let c = s.call(&env, name, &input);
            assert_eq!(refusal_id(&c), "repo_not_declared", "{} {name}", s.name());
        }
    }
}

#[test]
fn st206_a_declared_repository_passes_the_gate_on_every_path_with_a_trailing_slash_too() {
    let (home, env) = stage("gate-declared");
    let (r, sha) = repo_in(&home, "r");
    declare(&env, "p", &[&r]);
    for s in all() {
        for repo in [r.display().to_string(), format!("{}/", r.display())] {
            for (name, input) in reads(&repo, &sha) {
                let c = s.call(&env, name, &input);
                let data = success(&c.doc);
                assert!(
                    data.get("rev").is_some() || data.get("ref").is_some(),
                    "{} {name}: {data}",
                    s.name()
                );
            }
        }
    }
}

#[test]
fn st206_a_declared_directory_that_is_not_a_top_level_is_not_a_repository() {
    let (home, env) = stage("gate-sub");
    let (r, sha) = repo_in(&home, "r");
    let sub = r.join("sub");
    declare(&env, "p", &[&sub]);
    for s in all() {
        for (name, input) in reads(&sub.display().to_string(), &sha) {
            let c = s.call(&env, name, &input);
            assert_eq!(refusal_id(&c), "not_a_repository", "{} {name}", s.name());
        }
    }
}

#[test]
fn st206_declaring_a_repository_does_not_open_a_sibling() {
    let (home, env) = stage("gate-sibling");
    let (a, _) = repo_in(&home, "a");
    let (b, sha_b) = repo_in(&home, "b");
    declare(&env, "p", &[&a]);
    for s in all() {
        for (name, input) in reads(&b.display().to_string(), &sha_b) {
            let c = s.call(&env, name, &input);
            assert_eq!(refusal_id(&c), "repo_not_declared", "{} {name}", s.name());
        }
    }
}
