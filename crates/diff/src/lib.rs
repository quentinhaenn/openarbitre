//! `arbitre diff check`: import boundaries (ST-22). Language-neutral core, one reader per language.

pub mod check;
pub mod checkout;
pub mod eval;
pub mod facts;
pub mod hook;
pub mod invariants;
pub mod repo;
pub mod report;
pub mod rust;
pub mod summary;
pub mod zones;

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
    let root = repo::root(cwd)?;
    let text = repo::read_invariants(&root).map_err(|i| report::refused(&[i]))?;
    let owned = readers();
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let prepared = prepare(text.as_deref(), &readers).map_err(|p| report::refused(&p))?;
    let Some(invariants) = prepared else {
        return check::nothing_declared().into_result();
    };
    let paths = repo::list(&root)?;
    run(&invariants, &repo::snapshot(&root, paths), &readers).into_result()
}
