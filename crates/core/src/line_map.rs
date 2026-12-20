//! Carries a base-side anchor across a base move (ST-199, `.ctdd/stories/ST-199/02_specs.md`).
//! `Unmapped` is never a guess and `Err` never means "unchanged". Canonical git `-U0` diff only,
//! see `docs/contract/ST-199.md`.

use alloc::vec::Vec;

/// A base-side anchor: inclusive 1-based line range, or the gap after a line (0 = top of file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Anchor {
    Range { start: u32, end: u32 },
    After { line: u32 },
}

/// Result of a carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Carried {
    Mapped(Anchor),
    Unmapped,
}

/// `line` is the 1-based diff line of the fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineMapError {
    BadHeader { line: usize },
    BadHunk { line: usize },
    HunkOrder { line: usize },
    BadAnchor,
    Overflow,
}

/// Sections of one parsed diff.
#[derive(Debug, Clone)]
pub struct LineMap {
    sections: Vec<()>,
}

impl LineMap {
    /// Placeholder (T-1 skeleton): always `Err(Overflow)`.
    pub fn parse(diff: &str) -> Result<LineMap, LineMapError> {
        let _ = diff;
        Err(LineMapError::Overflow)
    }

    /// Placeholder (T-1 skeleton): always `Err(Overflow)`.
    pub fn carry(&self, path: &str, anchor: Anchor) -> Result<Carried, LineMapError> {
        let _ = (path, anchor, &self.sections);
        Err(LineMapError::Overflow)
    }
}
