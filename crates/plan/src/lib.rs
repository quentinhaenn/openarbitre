//! Planning extension of the item: module `plan` (ST-05, `.ctdd/stories/ST-05/`).

#![no_std]
#[macro_use]
extern crate alloc;

mod item;

use alloc::vec::Vec;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Store, StoreError, Value,
};

pub use item::*;

/// The module `plan`.
pub struct Plan;

impl<S: Store> Module<S> for Plan {
    fn id(&self) -> &'static str {
        "plan"
    }

    /// `add`, `edit`, `done`, `delete` (logged as delete), `reopen`, `list`, `show`.
    fn actions(&self) -> Vec<ActionDescriptor> {
        todo!("T-3: UX section 3")
    }

    fn execute<'a>(
        &'a self,
        _action: &'a str,
        _input: Value,
        _ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        todo!("T-3: RG-ST05-1.1 to 7.5")
    }

    fn revalidate<'a>(
        &'a self,
        _records: &'a [(alloc::string::String, alloc::string::String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        todo!("T-3: RG-ST05-G.2")
    }
}
