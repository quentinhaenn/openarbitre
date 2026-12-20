//! Repository reads at a revision: `repo.files`, `repo.file`, `diff.excerpt` (ST-206 PR 1, RG-ST206-1 to 11).
//! Skeleton: bodies are `unimplemented!()` until the coder makes the red tests green.

use std::fmt;
use std::path::Path;

/// Window cap of an excerpt, in lines (RG-10).
pub const MAX_WINDOW: u64 = 2000;

/// Why a read was refused; `id` is the refusal id the surfaces show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    InvalidRev,
    PathAbsent,
    TooLarge,
    NotText,
    RangeInvalid,
    ListTooLarge,
    /// A needed object is not in the local object store; nothing is fetched (RG-49).
    ObjectNotLocal,
    /// Git below 2.45.0 or unparseable; the detail names the binary path and version (RG-54).
    GitUnsupported(String),
    /// Any other git failure, first stderr line.
    Git(String),
}

impl ReadError {
    pub fn id(&self) -> &'static str {
        match self {
            Self::InvalidRev => "invalid_rev",
            Self::PathAbsent => "path_absent",
            Self::TooLarge => "too_large",
            Self::NotText => "not_text",
            Self::RangeInvalid => "range_invalid",
            Self::ListTooLarge => "list_too_large",
            Self::ObjectNotLocal => "object_not_local",
            Self::GitUnsupported(_) => "git_unsupported",
            Self::Git(_) => "repository_unreadable",
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GitUnsupported(d) | Self::Git(d) => write!(f, "{}: {d}", self.id()),
            _ => f.write_str(self.id()),
        }
    }
}

/// What a file is, by extension then content (RG-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Image { mime: &'static str, bytes: Vec<u8> },
}

/// One `repo.file` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRead {
    /// The resolved 40-hex commit.
    pub rev: String,
    pub path: String,
    pub size: u64,
    pub content: Content,
}

/// One `repo.files` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    pub rev: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcerptLine {
    pub line: u64,
    pub text: String,
    pub in_range: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt {
    /// `(start, end)` of the window, inclusive.
    pub window: (u64, u64),
    pub lines: Vec<ExcerptLine>,
}

/// RG-2: the shape of a `path` (the literal lookup is the caller's).
pub fn valid_path(_path: &str) -> bool {
    unimplemented!("ST-206 T-3")
}

/// RG-6: image by lower-cased extension, else text iff UTF-8 without NUL, else `NotText`.
pub fn classify(_path: &str, _bytes: Vec<u8>) -> Result<Content, ReadError> {
    unimplemented!("ST-206 T-3")
}

/// RG-7: standard padded base64.
pub fn base64(_bytes: &[u8]) -> String {
    unimplemented!("ST-206 T-3")
}

/// RG-10: lines `[start, end]` of `text` plus `context` lines each side, clamped to the file.
pub fn excerpt(_text: &str, _start: u64, _end: u64, _context: u64) -> Result<Excerpt, ReadError> {
    unimplemented!("ST-206 T-3")
}

/// The one read path of `repo.file` and `diff.excerpt` (RG-1 to 6): `rev` safe, resolved, entry, bytes.
pub fn read_file(_root: &Path, _rev: &str, _path: &str) -> Result<FileRead, ReadError> {
    unimplemented!("ST-206 T-3")
}

/// RG-9: the readable files under `under` (`""` = whole tree), byte-sorted.
pub fn list_under(_root: &Path, _rev: &str, _under: &str) -> Result<Listing, ReadError> {
    unimplemented!("ST-206 T-3")
}
