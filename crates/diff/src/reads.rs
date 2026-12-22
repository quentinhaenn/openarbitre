//! Repository reads at a revision: `repo.files`, `repo.file`, `diff.excerpt` (ST-206 PR 1, RG-ST206-1 to 11).

use std::fmt;
use std::path::Path;

use crate::checkout::{entry_at, list_files_under, read_at, resolve_commit};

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
    /// A partial clone (promisor remote, filter or `.promisor` pack): refused before any read (RG-49).
    PartialCloneUnsupported,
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
            Self::PartialCloneUnsupported => "partial_clone_unsupported",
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
pub fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 4096
        && !path.contains('\0')
        && path.split('/').all(|c| !matches!(c, "" | "." | ".."))
}

/// RG-6: image by lower-cased extension, else text iff UTF-8 without NUL, else `NotText`.
pub fn classify(path: &str, bytes: Vec<u8>) -> Result<Content, ReadError> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let mime = match ext.as_deref() {
        Some("png") => Some("image/png"),
        Some("jpg" | "jpeg") => Some("image/jpeg"),
        Some("svg") => Some("image/svg+xml"),
        _ => None,
    };
    if let Some(mime) = mime {
        return Ok(Content::Image { mime, bytes });
    }
    match String::from_utf8(bytes) {
        Ok(t) if !t.contains('\0') => Ok(Content::Text(t)),
        _ => Err(ReadError::NotText),
    }
}

/// RG-7: standard padded base64.
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= c.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// RG-10: lines `[start, end]` of `text` plus `context` lines each side, clamped to the file.
pub fn excerpt(text: &str, start: u64, end: u64, context: u64) -> Result<Excerpt, ReadError> {
    let mut all: Vec<&str> = text.split('\n').collect();
    if all.last() == Some(&"") {
        all.pop();
    }
    let count = all.len() as u64;
    if start < 1 || start > end || end > count {
        return Err(ReadError::RangeInvalid);
    }
    let (lo, hi) = (
        start.saturating_sub(context).max(1),
        end.saturating_add(context).min(count),
    );
    if hi - lo + 1 > MAX_WINDOW {
        return Err(ReadError::RangeInvalid);
    }
    let lines = (lo..=hi)
        .map(|line| ExcerptLine {
            line,
            text: all[(line - 1) as usize].into(),
            in_range: (start..=end).contains(&line),
        })
        .collect();
    Ok(Excerpt {
        window: (lo, hi),
        lines,
    })
}

/// The one read path of `repo.file` and `diff.excerpt` (RG-1 to 6): `rev` safe, resolved, entry, bytes.
pub fn read_file(root: &Path, rev: &str, path: &str) -> Result<FileRead, ReadError> {
    if !valid_path(path) {
        return Err(ReadError::PathAbsent);
    }
    let commit = resolve_commit(root, rev)?;
    let bytes = read_at(root, &entry_at(root, &commit, path)?)?;
    let size = bytes.len() as u64;
    Ok(FileRead {
        rev: commit,
        path: path.into(),
        size,
        content: classify(path, bytes)?,
    })
}

/// RG-9: the readable files under `under` (`""` = whole tree), byte-sorted.
pub fn list_under(root: &Path, rev: &str, under: &str) -> Result<Listing, ReadError> {
    if !under.is_empty() && !valid_path(under) {
        return Err(ReadError::PathAbsent);
    }
    let commit = resolve_commit(root, rev)?;
    let files = list_files_under(root, &commit, under)?;
    if !under.is_empty() && files.is_empty() {
        return Err(ReadError::PathAbsent);
    }
    Ok(Listing { rev: commit, files })
}
