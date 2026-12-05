//! `arbitre diff check`: import boundaries (ST-22). Language-neutral core, one reader per language.

pub mod check;
pub mod facts;
pub mod invariants;
pub mod repo;
pub mod report;
pub mod rust;

use std::path::Path;

pub use check::{check_snapshot, prepare, run};
pub use facts::{Extraction, Location, QName, Reader, Reference, Snapshot, Unreadable};
pub use report::{Report, output_schema};

use arbitre_core::{ActionError, Value};

/// Readers shipped in this build; adding a language is one line here.
pub fn readers() -> Vec<Box<dyn Reader>> {
    vec![Box::new(rust::Rust)]
}

/// The check of the repository containing `cwd` (RG-ST22-2.2, precedence RG-ST22-2.6).
pub fn check(cwd: &Path) -> Result<Value, ActionError> {
    let _ = cwd;
    todo!("T-8: check(cwd), P-9")
}
