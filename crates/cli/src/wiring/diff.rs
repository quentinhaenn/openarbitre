//! Module `diff`: action `diff.check` (ST-22). Every rule lives in `arbitre-diff`.

use std::collections::BTreeSet;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, LoggedAs, Module, ModuleStore, Output,
    Problem, Schema, Store, StoreError, Value,
};

pub struct Diff;

impl<S: Store> Module<S> for Diff {
    fn id(&self) -> &'static str {
        "diff"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        vec![ActionDescriptor {
            name: "diff.check".into(),
            summary: "Checks the repository's import boundaries (.arbitre/invariants.toml).".into(),
            input: Schema::Object(vec![]),
            output: arbitre_diff::output_schema(),
            mutating: false,
            logged_as: LoggedAs::None,
            requires_network: BTreeSet::new(),
            pilot_only: false,
        }]
    }

    fn execute<'a>(
        &'a self,
        _action: &'a str,
        _input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async {
            let cwd = std::env::current_dir().map_err(|_| {
                arbitre_diff::report::repository_unreadable("cannot read the working directory")
            })?;
            arbitre_diff::check(&cwd)
        })
    }

    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}
