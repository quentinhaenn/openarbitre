//! What one comparison reads from git: each tree listed once, each file read once (ST-225).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use crate::checkout;
use crate::facts::{FileProblem, Snapshot};
use crate::reads::ReadError;

/// A regular file of a tree: its text, `None` when too large, not UTF-8 or unreadable.
type File = Option<Rc<str>>;

/// Reads of one build over the clone at `root`; dropped with it, never kept across builds.
pub struct Blobs<'a> {
    root: &'a Path,
    commits: RefCell<BTreeMap<String, Option<String>>>,
    trees: RefCell<BTreeMap<String, Rc<Snapshot<'static>>>>,
    /// By `(oid, path)`; `None` when the path is not a regular file.
    // ponytail: every text read stays until the build ends, about 600 MB at worst (300 sections, two sides, 1 MiB
    // each); drop the texts of a step that is over if a real change comes near it.
    files: RefCell<BTreeMap<(String, String), Option<File>>>,
    /// Raised when a git read of this build failed; shared with the readers of its trees.
    failed: Rc<Cell<bool>>,
}

impl<'a> Blobs<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            commits: RefCell::default(),
            trees: RefCell::default(),
            files: RefCell::default(),
            failed: Rc::default(),
        }
    }

    pub(crate) fn failed(&self) -> bool {
        self.failed.get()
    }

    fn fail(&self) {
        self.failed.set(true);
    }

    /// `checkout::has_commit`; a commit this build resolved and no longer finds is a failed read.
    pub(crate) fn has_commit(&self, oid: &str) -> bool {
        let found = checkout::has_commit(self.root, oid);
        if !found && self.commits.borrow().contains_key(oid) {
            self.fail();
        }
        found
    }

    /// `checkout::resolve_commit`, once per revision.
    pub fn commit(&self, rev: &str) -> Option<String> {
        self.commits
            .borrow_mut()
            .entry(rev.into())
            .or_insert_with(|| {
                let found = checkout::resolve_commit(self.root, rev);
                if found.is_err() && checkout::rev_safe(rev).is_ok() {
                    self.fail();
                }
                found.ok()
            })
            .clone()
    }

    /// Records `oid` as already a commit id: `commit` answers it without git.
    pub(crate) fn known(&self, oid: &str) {
        self.commits
            .borrow_mut()
            .insert(oid.into(), Some(oid.into()));
    }

    /// `checkout::read_tree_capped`, once per commit; a failure is not kept.
    pub fn tree(&self, oid: &str) -> Result<Rc<Snapshot<'static>>, String> {
        if let Some(tree) = self.trees.borrow().get(oid) {
            return Ok(tree.clone());
        }
        let read = checkout::read_tree_flagged(self.root, oid, self.failed.clone());
        let tree = Rc::new(read.inspect_err(|_| self.fail())?);
        self.trees.borrow_mut().insert(oid.into(), tree.clone());
        Ok(tree)
    }

    /// Whether `checkout::entry_at` finds the regular file `path` in the tree of `oid`.
    pub fn regular(&self, oid: &str, path: &str) -> bool {
        self.file(oid, path).is_some()
    }

    /// UTF-8 text of the regular file `path` at `oid`, at most `MAX_READ` bytes; else `None`.
    pub fn text(&self, oid: &str, path: &str) -> Option<Rc<str>> {
        self.file(oid, path).flatten()
    }

    fn file(&self, oid: &str, path: &str) -> Option<File> {
        self.files
            .borrow_mut()
            .entry((oid.into(), path.into()))
            .or_insert_with(|| self.load(oid, path))
            .clone()
    }

    fn load(&self, oid: &str, path: &str) -> Option<File> {
        // the listing answers ASCII paths; the rest, and its failures, go to the single reads (R-3, ST-225 02_plan.md)
        if path.is_ascii()
            && let Ok(tree) = self.tree(oid)
        {
            // `read_tree` lists its paths sorted
            tree.paths.binary_search_by(|p| p.as_str().cmp(path)).ok()?;
            match tree.read(path) {
                Ok(text) => return Some(Some(text.into())),
                Err(FileProblem::NotUtf8) => return Some(None),
                Err(FileProblem::Symlink) => return None,
                Err(FileProblem::CannotRead) => {}
            }
        }
        let blob = checkout::entry_at(self.root, oid, path)
            .inspect_err(|e| {
                if *e != ReadError::PathAbsent {
                    self.fail();
                }
            })
            .ok()?;
        let bytes = checkout::read_at(self.root, &blob)
            .inspect_err(|e| {
                if *e != ReadError::TooLarge {
                    self.fail();
                }
            })
            .ok();
        Some(bytes.and_then(|b| String::from_utf8(b).ok()).map(Rc::from))
    }
}
