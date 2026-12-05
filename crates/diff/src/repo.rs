//! I/O shell: repository root, file listing through `git`, disk reads (RG-ST22-2.2, 2.9).

use std::path::{Path, PathBuf};

use arbitre_core::ActionError;

use crate::facts::{FileProblem, Snapshot};

/// `git rev-parse --show-toplevel` from `cwd`.
pub fn root(cwd: &Path) -> Result<PathBuf, ActionError> {
    let _ = cwd;
    todo!("T-8: repo::root, RG-ST22-2.2")
}

/// Files git does not ignore, listed at `root` (INV-ST22-16: hardened `git`).
pub fn list(root: &Path) -> Result<Vec<String>, ActionError> {
    let _ = root;
    todo!("T-8: repo::list, RG-ST22-2.2, 2.9")
}

/// Reads `rel` under `root`; symbolic links are not followed (D-8).
pub fn read_file(root: &Path, rel: &str) -> Result<String, FileProblem> {
    let _ = (root, rel);
    todo!("T-8: repo::read_file, D-8")
}

pub fn snapshot(root: &Path, paths: Vec<String>) -> Snapshot<'_> {
    let root = root.to_path_buf();
    Snapshot::new(paths, move |rel| read_file(&root, rel))
}
