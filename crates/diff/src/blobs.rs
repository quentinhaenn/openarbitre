//! What one comparison reads from git: each tree listed once, each file read once (ST-225).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use crate::facts::Snapshot;

/// Reads of one build over the clone at `root`; dropped with it, never kept across builds.
pub struct Blobs<'a> {
    root: &'a Path,
    commits: RefCell<BTreeMap<String, Option<String>>>,
    trees: RefCell<BTreeMap<String, Result<Rc<Snapshot<'static>>, String>>>,
    texts: RefCell<BTreeMap<(String, String), Option<Rc<str>>>>,
}

impl<'a> Blobs<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            commits: RefCell::default(),
            trees: RefCell::default(),
            texts: RefCell::default(),
        }
    }

    /// `checkout::resolve_commit`, once per revision.
    pub fn commit(&self, rev: &str) -> Option<String> {
        let _ = (rev, self.root, &self.commits);
        todo!("ST-225 T-4")
    }

    /// `checkout::read_tree_capped`, once per commit.
    pub fn tree(&self, oid: &str) -> Result<Rc<Snapshot<'static>>, String> {
        let _ = (oid, &self.trees);
        todo!("ST-225 T-4")
    }

    /// Whether `checkout::entry_at` finds the regular file `path` in the tree of `oid`.
    pub fn regular(&self, oid: &str, path: &str) -> bool {
        let _ = (oid, path);
        todo!("ST-225 T-4")
    }

    /// UTF-8 text of the regular file `path` at `oid`, at most `MAX_READ` bytes; else `None`.
    pub fn text(&self, oid: &str, path: &str) -> Option<Rc<str>> {
        let _ = (oid, path, &self.texts);
        todo!("ST-225 T-4")
    }
}
