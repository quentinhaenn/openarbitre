//! Module `code`: `code.map`, `code.slice`, `code.impact`, `code.symbol` over `arbitre_codegraph`
//! (ST-114; `.ctdd/stories/ST-114/`). Read-only, run in the repository of the working directory.

use std::path::Path;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Store, StoreError, Value,
};

pub struct Code;

/// Runs `action` on a filled input from `cwd`, indexing through the cache at `db`.
/// Input is checked before the repository is read (`code_path_invalid`, `code_input_invalid`).
pub(super) fn run(
    _action: &str,
    _input: &Value,
    _cwd: &Path,
    _db: &Path,
) -> Result<Value, ActionError> {
    todo!("ST-114 T-2, T-3")
}

impl<S: Store> Module<S> for Code {
    fn id(&self) -> &'static str {
        "code"
    }

    /// The four read-only descriptors, ids sorted: impact, map, slice, symbol.
    fn actions(&self) -> Vec<ActionDescriptor> {
        vec![]
    }

    /// `run` in the working directory, cache `code-index.sqlite` in the store's data directory.
    fn execute<'a>(
        &'a self,
        _action: &'a str,
        _input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move { todo!("ST-114 T-1") })
    }

    /// No records: nothing to revalidate.
    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(vec![]) })
    }
}

#[cfg(test)]
#[path = "code_tests.rs"]
mod tests;
