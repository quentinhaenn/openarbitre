//! Shared helpers of the `analyzers_*` tests (ST-206 PR 3a): scratch repositories and one engine run.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_codegraph::extract_rust;
use anvil_diff::comparison::{Analyzer, Outcome, build_with};
use anvil_diff::model::{Comparison, Observation};

pub fn git(dir: &Path, args: &[&str]) -> String {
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

/// Writes `files` (a `None` body deletes the path), stages everything, commits, returns the sha.
pub fn commit(d: &Path, files: &[(&str, Option<&[u8]>)]) -> String {
    for (p, b) in files {
        match b {
            Some(b) => {
                if let Some(par) = d.join(p).parent() {
                    fs::create_dir_all(par).unwrap();
                }
                fs::write(d.join(p), b).unwrap();
            }
            None => fs::remove_file(d.join(p)).unwrap(),
        }
    }
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(d, &["rev-parse", "HEAD"])
}

pub fn repo(tag: &str) -> PathBuf {
    let d = crate::eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

/// The comparison of `base..head` under `analyzers`, indexed by `extract_rust`.
pub fn compare(d: &Path, base: &str, head: &str, analyzers: &[&dyn Analyzer]) -> Comparison {
    match build_with(d, base, head, analyzers, &extract_rust).expect("build") {
        Outcome::Built(c) => c,
        other => panic!("{other:?}"),
    }
}

pub fn ids(c: &Comparison) -> Vec<&str> {
    c.observations.iter().map(|o| o.id.as_str()).collect()
}

pub fn obs<'a>(c: &'a Comparison, id: &str) -> &'a Observation {
    c.observations
        .iter()
        .find(|o| o.id == id)
        .unwrap_or_else(|| panic!("no observation {id}; have {:?}", ids(c)))
}

pub fn fragment_ids(c: &Comparison, path: &str) -> Vec<String> {
    c.blocks
        .iter()
        .filter(|b| b.path == path)
        .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
        .collect()
}
