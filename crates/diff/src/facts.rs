//! The port between languages and the check: facts a reader extracts (ST-22 archi, RG-ST22-4.3, 4.4).

use std::collections::BTreeMap;
use std::fmt;

/// Why a file could not be read; fixed neutral texts, no OS message (RG-ST22-3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileProblem {
    CannotRead,
    NotUtf8,
    Symlink,
}

impl FileProblem {
    /// Reader detail shown in `unreadable` entries.
    pub fn detail(self) -> &'static str {
        match self {
            Self::CannotRead => "the file cannot be read",
            Self::NotUtf8 => "the file is not valid UTF-8",
            Self::Symlink => "symbolic link, not followed",
        }
    }
}

type ReadFn<'a> = Box<dyn Fn(&str) -> Result<String, FileProblem> + 'a>;

/// The repository as a reader sees it: paths, and file contents on demand.
pub struct Snapshot<'a> {
    /// Repository-relative, `/` separators; order is not significant.
    pub paths: Vec<String>,
    read: ReadFn<'a>,
}

impl<'a> Snapshot<'a> {
    pub fn new(
        paths: Vec<String>,
        read: impl Fn(&str) -> Result<String, FileProblem> + 'a,
    ) -> Self {
        Self {
            paths,
            read: Box::new(read),
        }
    }

    /// In-memory snapshot (tests, probes).
    pub fn from_files(files: &[(&str, &str)]) -> Snapshot<'static> {
        let map: BTreeMap<String, String> = files
            .iter()
            .map(|(p, t)| ((*p).to_string(), (*t).to_string()))
            .collect();
        let paths = files.iter().map(|(p, _)| (*p).to_string()).collect();
        Snapshot::new(paths, move |p| {
            map.get(p).cloned().ok_or(FileProblem::CannotRead)
        })
    }

    pub fn read(&self, path: &str) -> Result<String, FileProblem> {
        (self.read)(path)
    }
}

/// A module or item, in a language. `covers` is by whole segments (RG-ST22-2.4).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct QName {
    pub lang: &'static str,
    pub sep: &'static str,
    pub segments: Vec<String>,
}

impl QName {
    pub fn new(lang: &'static str, sep: &'static str, segments: &[&str]) -> Self {
        Self {
            lang,
            sep,
            segments: segments.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    /// Same language and `self.segments` is a prefix of `other.segments`.
    pub fn covers(&self, other: &QName) -> bool {
        self.lang == other.lang && other.segments.starts_with(&self.segments)
    }
}

impl fmt::Display for QName {
    /// `lang:seg1<sep>seg2`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.lang, self.segments.join(self.sep))
    }
}

/// `path:line:column`, from 1; column in Unicode scalars, tab = 1 (RG-ST22-4.3, D-13).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Location {
    pub path: String,
    pub line: u32,
    pub column: u32,
}

impl Location {
    /// The one byte-offset conversion every reader and the invariants parser use.
    pub fn at(path: &str, text: &str, byte_offset: usize) -> Self {
        let before = &text[..byte_offset];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        Self {
            path: path.to_string(),
            line: u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX),
            column: u32::try_from(before[line_start..].chars().count() + 1).unwrap_or(u32::MAX),
        }
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.path, self.line, self.column)
    }
}

/// `from` named `target` at `at` (a `use` leaf, `extern crate`, or code path), resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub at: Location,
    pub from: QName,
    pub target: QName,
}

/// A type leaf of a binding's declared type; `ty` as written, `name` the binding's identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    pub at: Location,
    pub from: QName,
    pub name: String,
    pub ty: QName,
}

/// Which invariants an unreadable file may concern (RG-ST22-3.3, D-11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    Module(QName),
    /// Every invariant of this language.
    AnyOfLanguage(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    pub path: String,
    pub at: Location,
    pub detail: String,
    pub scope: Scope,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extraction {
    /// Every module found, unreadable files included.
    pub modules: Vec<QName>,
    pub references: Vec<Reference>,
    /// Resolved calls of functions and macros (ST-23).
    pub calls: Vec<Reference>,
    pub typed: Vec<Typed>,
    pub unreadable: Vec<Unreadable>,
    /// Handled extension but no identity (no package, custom target path).
    pub not_checked: Vec<String>,
    /// Files this reader handled, with the modules they may hold (counts `checked_files`).
    pub checked: Vec<(String, Scope)>,
}

/// A dependency of a manifest: every `section=spec` it appears under, sorted (ST-26 RG-ST26-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub manifest: String,
    pub name: String,
    pub specs: Vec<String>,
    pub line: u32,
}

/// A bare-`pub` item of a library crate's file; `module` is the file's module name (ST-26 RG-ST26-4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicItem {
    pub file: String,
    pub module: String,
    pub kind: &'static str,
    pub path: String,
    pub signature: String,
    pub line: u32,
}

/// A file module and its file (ST-26 RG-ST26-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: QName,
    pub file: String,
}

/// A manifest read; `settings` is its canonical tree minus dependency tables, `None` when it does not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub path: String,
    pub settings: Option<String>,
}

/// What a reader says about a snapshot's structure, for the decisions extractor (ST-26).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Structure {
    pub dependencies: Vec<Dependency>,
    pub public_items: Vec<PublicItem>,
    pub modules: Vec<Module>,
    pub manifests: Vec<Manifest>,
}

/// One per language; registered in `readers()`.
pub trait Reader {
    /// Tag used in module names: `rust`.
    fn language(&self) -> &'static str;
    /// Path separator in module names: `::`.
    fn separator(&self) -> &'static str;
    /// Whether `segment` may appear in a rule's module name.
    fn segment_ok(&self, segment: &str) -> bool;
    /// A well-formed module name, for messages: `crate::module`.
    fn example(&self) -> &'static str;
    fn handles(&self, path: &str) -> bool;
    fn read(&self, snapshot: &Snapshot) -> Extraction;
    /// Dependencies, public items and manifests of `files`, and every file module (ST-26); a language without it adds nothing.
    fn structure(&self, _snapshot: &Snapshot, _files: &[String]) -> Structure {
        Structure::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(segs: &[&str]) -> QName {
        QName::new("rust", "::", segs)
    }

    #[test]
    fn covers_by_segment() {
        assert!(q(&["std"]).covers(&q(&["std", "fmt"])));
        assert!(q(&["std"]).covers(&q(&["std"])));
        assert!(!q(&["std"]).covers(&q(&["stdx"])));
        assert!(!q(&["std", "fmt"]).covers(&q(&["std"])));
        assert!(!q(&["std"]).covers(&QName::new("fake", "/", &["std", "fmt"])));
    }

    #[test]
    fn qname_display() {
        assert_eq!(q(&["std", "fmt"]).to_string(), "rust:std::fmt");
        assert_eq!(QName::new("fake", "/", &["b", "c"]).to_string(), "fake:b/c");
    }

    #[test]
    fn location_columns_count_scalars_and_tabs_once() {
        let text = "a\n\té=std\nlast";
        // 'é' is 2 bytes: byte offset of 's' = 2 + 1 + 1 + 2 + 1 = 6 + ... computed literally below.
        let off = text.find("std").unwrap();
        let l = Location::at("x.rs", text, off);
        assert_eq!((l.line, l.column), (2, 4));
        assert_eq!(l.to_string(), "x.rs:2:4");
        let first = Location::at("x.rs", text, 0);
        assert_eq!((first.line, first.column), (1, 1));
        let last = Location::at("x.rs", text, text.find("last").unwrap());
        assert_eq!((last.line, last.column), (3, 1));
    }

    #[test]
    fn file_problem_details_are_fixed() {
        assert_eq!(FileProblem::CannotRead.detail(), "the file cannot be read");
        assert_eq!(FileProblem::NotUtf8.detail(), "the file is not valid UTF-8");
        assert_eq!(FileProblem::Symlink.detail(), "symbolic link, not followed");
    }

    #[test]
    fn in_memory_snapshot_reads_and_fails() {
        let s = Snapshot::from_files(&[("a/x.rs", "fn f() {}")]);
        assert_eq!(s.paths, vec!["a/x.rs".to_string()]);
        assert_eq!(s.read("a/x.rs"), Ok("fn f() {}".to_string()));
        assert_eq!(s.read("nope"), Err(FileProblem::CannotRead));
    }
}
