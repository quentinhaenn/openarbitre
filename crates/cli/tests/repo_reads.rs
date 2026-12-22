//! ST-206 PR 1, T-4 (AC-9; RG-ST206-8, 9, 13, 43): `repo.files` and `repo.file` through the real
//! binary on the CLI, serve and MCP surfaces, on a scratch repository of a declared project.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_agents::card::{CARDS, check_action};
use anvil_core::{Author, SimClock, ready};
use anvil_memory::ops::{self, Ctx as MemCtx};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::{Value as Json, json};
use support::surfaces::{Env, all};
use support::*;

const PNG: [u8; 4] = [0x89, 0x50, 0x4E, 0x47];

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

struct Fx {
    env: Env,
    repo: PathBuf,
    sha: String,
}

/// A declared project whose repository holds text, an image, a binary, an empty file and a big one.
fn fx(tag: &str, enabled: &[&str]) -> Fx {
    let home = tmp(tag).canonicalize().unwrap();
    let env = Env {
        store: home.join("anvil.db"),
        vars: vec![],
    };
    let repo = home.join("r");
    std::fs::create_dir_all(repo.join("dir/sub")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    for (p, b) in [
        ("AGENTS.md", b"hello\nworld\n".as_slice()),
        ("pic.png", &PNG),
        ("bin.dat", &[0xFF, 0xFE, 0x41]),
        ("empty.txt", b""),
        ("dir/b.rs", b"b\n"),
        ("dir/sub/c.rs", b"c\n"),
        ("big.txt", &vec![b'a'; 1_048_577]),
    ] {
        std::fs::write(repo.join(p), b).unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "c"]);
    let sha = git(&repo, &["rev-parse", "HEAD"]);
    for m in enabled {
        let r = run(&mut on(
            &env.store,
            &env.vars,
            &["module", "enable", "--module", m],
        ));
        assert_eq!(r.code, 0, "{m}: {}", r.stderr);
    }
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
    Fx { env, repo, sha }
}

impl Fx {
    fn input(&self, rev: &str, extra: Json) -> Json {
        let mut v = json!({"repo": self.repo.display().to_string(), "rev": rev});
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        v
    }
}

#[test]
fn st206_repo_file_returns_text_and_images_on_every_surface() {
    let f = fx("rr-file", &["repo"]);
    for s in all() {
        let c = s.call(
            &f.env,
            "repo.file",
            &f.input(&f.sha, json!({"path": "AGENTS.md"})),
        );
        assert_eq!(
            success(&c.doc),
            json!({"kind": "text", "path": "AGENTS.md", "rev": f.sha, "size": 12, "text": "hello\nworld\n"}),
            "{}",
            s.name()
        );
        let c = s.call(
            &f.env,
            "repo.file",
            &f.input("refs/heads/main", json!({"path": "pic.png"})),
        );
        assert_eq!(
            success(&c.doc),
            json!({"kind": "image", "path": "pic.png", "rev": f.sha, "size": 4, "mime": "image/png", "bytes": "iVBORw=="}),
            "{}",
            s.name()
        );
    }
}

#[test]
fn st206_repo_file_refuses_with_the_contract_ids() {
    let f = fx("rr-refuse", &["repo"]);
    let cases = [
        (f.sha.as_str(), "bin.dat", "not_text"),
        (f.sha.as_str(), "big.txt", "too_large"),
        (f.sha.as_str(), "../x", "path_absent"),
        (f.sha.as_str(), "dir", "path_absent"),
        (f.sha.as_str(), "nope.txt", "path_absent"),
        ("HEAD", "AGENTS.md", "invalid_rev"),
        ("main", "AGENTS.md", "invalid_rev"),
        ("-x", "AGENTS.md", "invalid_rev"),
    ];
    for s in all() {
        for (rev, path, id) in cases {
            let c = s.call(&f.env, "repo.file", &f.input(rev, json!({"path": path})));
            assert_eq!(failure(&c.doc).2, id, "{} {rev} {path}", s.name());
        }
    }
    let empty = run(&mut on(
        &f.env.store,
        &f.env.vars,
        &[
            "repo",
            "file",
            "--repo",
            &f.repo.display().to_string(),
            "--rev",
            &f.sha,
            "--path",
            "empty.txt",
            "--json",
        ],
    ));
    assert_eq!(success(&doc(&empty))["text"], "");
}

#[test]
fn st206_repo_files_lists_regular_files_under_a_directory() {
    let f = fx("rr-files", &["repo"]);
    let all_files = [
        "AGENTS.md",
        "big.txt",
        "bin.dat",
        "dir/b.rs",
        "dir/sub/c.rs",
        "empty.txt",
        "pic.png",
    ];
    for s in all() {
        let c = s.call(&f.env, "repo.files", &f.input(&f.sha, json!({"under": ""})));
        assert_eq!(
            success(&c.doc),
            json!({"rev": f.sha, "files": all_files}),
            "{}",
            s.name()
        );
        let c = s.call(
            &f.env,
            "repo.files",
            &f.input(&f.sha, json!({"under": "dir"})),
        );
        assert_eq!(
            success(&c.doc)["files"],
            json!(["dir/b.rs", "dir/sub/c.rs"]),
            "{}",
            s.name()
        );
        for under in ["dir/", "AGENTS.md", "nope", ".."] {
            let c = s.call(
                &f.env,
                "repo.files",
                &f.input(&f.sha, json!({"under": under})),
            );
            assert_eq!(failure(&c.doc).2, "path_absent", "{} {under:?}", s.name());
        }
    }
}

#[test]
fn st206_the_reads_are_in_the_catalogue_of_every_surface_when_their_module_is_on() {
    let f = fx("rr-cat", &["repo", "diff"]);
    for s in all() {
        let names = s.actions(&f.env);
        for n in ["repo.files", "repo.file", "diff.excerpt"] {
            assert!(names.contains(n), "{} lacks {n}", s.name());
        }
    }
}

#[test]
fn st206_a_disabled_module_gives_module_not_enabled() {
    let f = fx("rr-off", &[]);
    for s in all() {
        let c = s.call(
            &f.env,
            "repo.file",
            &f.input(&f.sha, json!({"path": "AGENTS.md"})),
        );
        assert_eq!(failure(&c.doc).2, "module_not_enabled", "{}", s.name());
    }
}

#[test]
fn st206_the_reads_are_read_only_and_not_pilot_only() {
    let f = fx("rr-flags", &["repo", "diff"]);
    let server = support::surfaces::gui::Server::start(&f.env, &[]);
    let d = support::surfaces::gui::page(server.port, "GET", "/api/actions", "").json();
    for n in ["repo.files", "repo.file", "diff.excerpt"] {
        let a = d["data"]["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == n)
            .unwrap_or_else(|| panic!("{n}"));
        assert_eq!(
            (&a["mutating"], &a["pilot_only"]),
            (&json!(false), &json!(false)),
            "{n}"
        );
    }
}

#[test]
fn st206_no_session_role_card_lists_a_read() {
    for card in CARDS.iter() {
        for name in ["repo.files", "repo.file", "diff.excerpt", "diff.report"] {
            assert!(
                check_action(card, name).is_err(),
                "{} lists {name}",
                card.role
            );
        }
    }
}

#[test]
fn st239_repo_files_since_lists_every_change_on_every_surface() {
    let f = fx("rr-since", &["repo"]);
    std::fs::remove_file(f.repo.join("empty.txt")).unwrap();
    git(&f.repo, &["mv", "AGENTS.md", "dir/AGENTS.md"]);
    std::fs::write(f.repo.join("dir/b.rs"), "changed\n").unwrap();
    std::fs::write(f.repo.join("new.rs"), "new\n").unwrap();
    git(&f.repo, &["add", "-A"]);
    git(&f.repo, &["commit", "-q", "-m", "d"]);
    let rev = git(&f.repo, &["rev-parse", "HEAD"]);
    for s in all() {
        let ask = |rev: &str, since: &str| {
            let input = f.input(rev, json!({"under": "", "since": since}));
            s.call(&f.env, "repo.files", &input).doc
        };
        assert_eq!(
            success(&ask(&rev, &f.sha)),
            json!({
                "rev": rev,
                "since": f.sha,
                "files": ["dir/AGENTS.md", "dir/b.rs", "empty.txt", "new.rs"],
                "changes": [
                    {"path": "dir/AGENTS.md", "kind": "renamed", "old_path": "AGENTS.md", "file": true},
                    {"path": "dir/b.rs", "kind": "modified", "file": true},
                    {"path": "empty.txt", "kind": "deleted", "file": true},
                    {"path": "new.rs", "kind": "added", "file": true},
                ],
            }),
            "{}",
            s.name()
        );
        for (rev, since) in [
            ("refs/heads/main", f.sha.as_str()),
            (rev.as_str(), "refs/heads/main"),
            (rev.as_str(), ""),
            (rev.as_str(), "dddddddddddddddddddddddddddddddddddddddd"),
        ] {
            let d = ask(rev, since);
            assert_eq!(failure(&d).2, "invalid_rev", "{} {rev} {since}", s.name());
        }
    }
}
