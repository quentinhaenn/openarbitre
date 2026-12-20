//! F-476 scratch repository (ST-200). T-1 skeleton: `git` helper is real, the generator is T-2.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

pub struct F476 {
    pub dir: PathBuf,
    pub base: String,
    pub heads: [String; 3],
}

/// Hermetic `git` (no inherited `GIT_*`, no system/global config) plus `envs`; trimmed stdout.
pub fn git_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut c = Command::new("git");
    c.current_dir(dir).args(args);
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("GIT_") {
            c.env_remove(k);
        }
    }
    c.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs(envs.iter().copied());
    let out = c.output().expect("f476: git did not start");
    assert!(
        out.status.success(),
        "f476: git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    git_env(dir, args, &[])
}

/// `Err` (one line: missing sha and `git fetch --unshallow --tags`) if a commit is absent.
pub fn require_commits(_repo: &Path, _shas: &[&str]) -> Result<(), String> {
    todo!("ST-200 T-2: require_commits")
}

pub fn build(tag: &str) -> F476 {
    build_ambient(tag, &[])
}

/// `ambient` is applied to the generator's git runs before the sanitisation.
pub fn build_ambient(_tag: &str, _ambient: &[(&str, &str)]) -> F476 {
    todo!("ST-200 T-2: build_ambient")
}

/// Writes the hostile configuration into the scratch repository's `.git/config`.
pub fn make_hostile(_f: &F476) {
    todo!("ST-200 T-2: make_hostile")
}
