//! The diagnostic shape shared by every pass (ST-209 RG-209-14..18).
use crate::check::Severity;
use alloc::string::{String, ToString};

/// 1-based, counted in Unicode scalar values from the start of the raw line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

/// `end` is inclusive and always set: a point finding has `end == start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: Pos,
    pub end: Pos,
}

impl Range {
    pub fn point(line: u32, col: u32) -> Range {
        let p = Pos { line, col };
        Range { start: p, end: p }
    }
}

/// Exactly eight; `Precheck` and `Lock` have no producer before PR 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Parse,
    Sort,
    Model,
    Resolve,
    Trace,
    Verdict,
    Precheck,
    Lock,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Parse => "parse",
            Source::Sort => "sort",
            Source::Model => "model",
            Source::Resolve => "resolve",
            Source::Trace => "trace",
            Source::Verdict => "verdict",
            Source::Precheck => "precheck",
            Source::Lock => "lock",
        }
    }
}

/// `file` is repo-relative and never empty once a caller has set it; `range: None` is the whole file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: String,
    pub range: Option<Range>,
    pub code: &'static str,
    pub severity: Severity,
    pub source: Source,
    pub message: String,
}

impl Diagnostic {
    /// An error at a point, no file yet (the caller sets it with `in_file`).
    pub fn at(
        source: Source,
        code: &'static str,
        line: u32,
        col: u32,
        message: String,
    ) -> Diagnostic {
        Diagnostic {
            file: String::new(),
            range: Some(Range::point(line, col)),
            code,
            severity: Severity::Error,
            source,
            message,
        }
    }

    pub fn in_file(mut self, file: &str) -> Diagnostic {
        self.file = file.to_string();
        self
    }

    /// Start line, 0 for a whole-file finding (the legacy wire field).
    pub fn line(&self) -> u32 {
        self.range.map_or(0, |r| r.start.line)
    }

    pub fn col(&self) -> u32 {
        self.range.map_or(0, |r| r.start.col)
    }
}
