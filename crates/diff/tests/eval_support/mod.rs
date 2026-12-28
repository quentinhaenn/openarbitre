//! Helpers shared by the `eval_*` tests: temporary directories, the synthetic set, local git.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

pub fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-eval-{}-{}-{}-{tag}",
        // Each file of a program mounts its own copy of this module, with its own `N`.
        module_path!().replace("::", "-"),
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

/// `tests/fixtures`: the synthetic set is `eval/` under it.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A copy of the synthetic set in a new temporary directory, as `<dir>/eval`.
pub fn copy_set(tag: &str) -> PathBuf {
    let dir = tmp(tag);
    let src = fixtures().join("eval");
    for entry in fs::read_dir(src.join("cases")).unwrap() {
        let e = entry.unwrap();
        let name = e.file_name().into_string().unwrap();
        put(
            &dir,
            &format!("eval/cases/{name}"),
            &fs::read_to_string(e.path()).unwrap(),
        );
    }
    for f in ["p0.toml", "p1.toml"] {
        put(
            &dir,
            &format!("eval/{f}"),
            &fs::read_to_string(src.join(f)).unwrap(),
        );
    }
    dir
}

/// Runs local `git`, returns trimmed stdout.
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
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// `(exit code, stdout, stderr)` of `diff-eval args` run in `cwd`, with `PATH` replaced when given.
pub fn eval_with(cwd: &Path, args: &[&str], path: Option<&Path>) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_diff-eval"));
    c.current_dir(cwd).args(args);
    if let Some(p) = path {
        c.env("PATH", p);
    }
    let out = c.output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

pub fn eval(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    eval_with(cwd, args, None)
}
