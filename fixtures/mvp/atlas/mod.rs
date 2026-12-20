//! F-ATLAS: the generated "Atlas" repository (ST-201). Skeleton: bodies land in T-3.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// S1 heads: `h1` on `branch`, `h2` the merge of `main_head` into `h1`.
#[derive(Debug, Clone)]
pub struct S1 {
    pub branch: String,
    pub h1: String,
    pub h2: String,
}

/// A pull request: `heads` are SHAs in the order of `expected.json`.
#[derive(Debug, Clone)]
pub struct Pr {
    pub number: u32,
    pub title: String,
    pub branch: String,
    pub base: String,
    pub heads: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Atlas {
    pub dir: PathBuf,
    pub b0: String,
    pub main_head: String,
    pub s1: S1,
    pub pr33_one: Pr,
    pub pr33_two: Pr,
    pub pr37: Pr,
    pub proposed_law: PathBuf,
}

/// Builds the repository into `dest` (must not exist); hermetic and deterministic.
pub fn generate(_dest: &Path) -> Atlas {
    todo!("ST-201 T-3")
}
