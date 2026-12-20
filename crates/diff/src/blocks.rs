//! Canonical diff, segmentation into blocks and fragments, content hash, anchors (ST-206 T-8,
//! RG-ST206-15 to 24, 47, 48, 50). `CANON_ARGS` is ST-199's `canon-2`; B.1 never edits it alone.

use std::path::Path;

use anvil_core::{Anchor, Carried, LineMap, LineMapError};

use crate::model::Block;

/// Tokens of `canon-2` between `git` and `<old> <new> --` (`docs/contract/ST-199.md`, parity test).
pub const CANON_ARGS: [&str; 37] = [
    "--no-replace-objects",
    "--no-lazy-fetch",
    "--attr-source=4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    "-c",
    "core.quotepath=off",
    "-c",
    "core.attributesFile=/dev/null",
    "-c",
    "core.bigFileThreshold=2g",
    "-c",
    "diff.renames=true",
    "-c",
    "diff.renameLimit=1000",
    "-c",
    "diff.relative=",
    "-c",
    "diff.noprefix=false",
    "-c",
    "diff.external=",
    "-c",
    "diff.mnemonicPrefix=false",
    "diff",
    "-U0",
    "--inter-hunk-context=0",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--full-index",
    "--submodule=short",
    "--ignore-submodules=none",
    "-O/dev/null",
    "--diff-algorithm=histogram",
    "--indent-heuristic",
    "--find-renames=50%",
    "--no-relative",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// More sections than this: `change_too_large` (RG-28).
pub const MAX_SECTIONS: usize = 300;
/// More fragments than this, counted from hunk headers: `too_many_fragments` (RG-50).
pub const MAX_FRAGMENTS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegError {
    /// Git failed or could not run (first stderr line).
    Git(String),
    /// Git below 2.45.0 or unparseable (RG-54), with the binary's path and version.
    GitUnsupported(String),
    /// `info/attributes` of the common git dir is non-empty or unreadable (RG-55).
    UnsafeAttributes,
    /// Malformed diff structure (bad hunk header, truncated section).
    Malformed(String),
    TooManyFragments,
}

impl SegError {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Git(_) => "segmentation_failed",
            Self::GitUnsupported(_) => "git_unsupported",
            Self::UnsafeAttributes => "unsafe_attributes",
            Self::Malformed(_) => "segmentation_failed",
            Self::TooManyFragments => "too_many_fragments",
        }
    }
}

/// Refuses when the common git dir's `info/attributes` is non-empty or cannot be checked; never writes (RG-55).
pub fn attributes_guard(root: &Path) -> Result<(), SegError> {
    let _ = root;
    unimplemented!("ST-206 T-19")
}

/// Raw bytes of `CANON` between two 40-hex commits, run from `root` (RG-15, 48, 49, 54, 55).
pub fn canon_diff(root: &Path, base: &str, head: &str) -> Result<Vec<u8>, SegError> {
    let _ = (root, base, head);
    unimplemented!("ST-206 T-8")
}

/// Sections of `CANON` between the commits, from `--raw -z`, before the text is read (RG-28).
pub fn section_count(root: &Path, base: &str, head: &str) -> Result<usize, SegError> {
    let _ = (root, base, head);
    unimplemented!("ST-206 T-8")
}

/// Blocks of a canonical diff: sorted by block path, occurrences numbered after the sort, fragments counted
/// from hunk headers first (RG-16 to 21, 24, 48, 50). Symbols are added by a later step (RG-22).
pub fn segment(diff: &[u8]) -> Result<Vec<Block>, SegError> {
    let _ = diff;
    unimplemented!("ST-206 T-8")
}

impl Block {
    /// `Range{old}` when the block has an old side, else `After{A}` (RG-18; a created file is `After{0}`).
    pub fn anchor(&self) -> Anchor {
        unimplemented!("ST-206 T-8")
    }
}

/// Carries a block's anchor over `map` (path = `old_path.unwrap_or(path)`); a `not_utf8` block is `Unmapped`.
pub fn carry(map: &LineMap, b: &Block) -> Result<Carried, LineMapError> {
    let _ = (map, b);
    unimplemented!("ST-206 T-8")
}
