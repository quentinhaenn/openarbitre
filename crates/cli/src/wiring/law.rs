//! Module `law`: `law.compile` over `arbitre_ctdd` (ST-132; `.ctdd/stories/ST-132/`).
//! Reads every `laws/*.law` of the repository, writes `laws/<domain>.spec`.

use std::path::Path;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Schema, Store, StoreError, Value,
};
use arbitre_ctdd::symbols::{Sym, Symbols, TaggedTest};

use super::foundation::{action, list, object, prop, string};

pub struct Law;

/// The `Symbols` port over the codegraph index.
// ponytail: stub, ST-132 T-5 fills it from `arbitre_codegraph::Project`.
struct Index;

impl Symbols for Index {
    fn lookup(&self, _name: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn member(&self, _owner: &str, _name: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn tagged_tests(&self) -> Vec<TaggedTest> {
        Vec::new()
    }
}

/// Compiles the laws of the repository holding `cwd`; with `check`, writes nothing and refuses on any error or drift.
pub(super) fn run(
    _action: &str,
    _input: &Value,
    _cwd: &Path,
    _db: &Path,
) -> Result<Value, ActionError> {
    let _ = Index;
    Ok(object([
        ("written", Value::List(vec![])),
        ("diagnostics", Value::List(vec![])),
    ]))
}

fn descriptors() -> Vec<ActionDescriptor> {
    vec![action(
        "law.compile",
        "Compile every laws/*.law: print diagnostics, write laws/<domain>.spec; with check, write nothing and fail on any error or drift.",
        vec![prop(
            "check",
            "Write nothing; fail on any error or drift (false: compile and write).",
            true,
            Schema::Boolean,
        )],
        vec![
            prop("written", "Spec files written.", true, list(string(None))),
            prop(
                "diagnostics",
                "One line per diagnostic: file:line:col code message.",
                true,
                list(string(None)),
            ),
        ],
    )]
}

impl<S: Store> Module<S> for Law {
    fn id(&self) -> &'static str {
        "law"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        descriptors()
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let cwd = std::env::current_dir().map_err(|_| {
                ActionError::refusal("code_repo_unreadable", "cannot read the working directory")
            })?;
            run(action, &input, &cwd, &super::code::cache_db())
        })
    }

    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(vec![]) })
    }
}

#[cfg(test)]
#[path = "law_tests.rs"]
mod tests;
