//! Foundation `anvil.store.backup` (ST-197 T-14, RG-197-14): a dated copy of the store file,
//! pilot only. Names, dates and pruning: `crate::backup`.

use anvil_core::{ActionDescriptor, ActionError, Value};

use super::memory::{pilot, word};
use super::{Env, action};

pub const NAME: &str = "anvil.store.backup";

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![pilot(action(
        NAME,
        "Writes a dated copy of the store file beside it (`<store>.<YYYY-MM-DD>.bak`).",
        vec![],
        vec![word("path", "The copy written.", true)],
    ))]
}

pub fn execute(_input: Value, _env: &Env<'_>) -> Result<Value, ActionError> {
    todo!("ST-197 T-14: crate::backup::backup(env.store, day_of(env.clock.now()))")
}

#[cfg(test)]
#[path = "anvil_backup_tests.rs"]
mod tests;
