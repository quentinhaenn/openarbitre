//! Foundation `anvil.store.backup` (ST-197 T-14, RG-197-14): a dated copy of the store file,
//! pilot only. Names, dates and pruning: `crate::backup`.

use anvil_core::{ActionDescriptor, ActionError, Value};

use super::memory::{pilot, word};
use super::{Env, action, object};

pub const NAME: &str = "anvil.store.backup";

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![pilot(action(
        NAME,
        "Writes a dated copy of the store file beside it (`<store>.<YYYY-MM-DD>.bak`).",
        vec![],
        vec![word("path", "The copy written.", true)],
    ))]
}

pub fn execute(_input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let path = crate::backup::backup(env.store, crate::backup::day_of(env.clock.now()))?;
    Ok(object([("path", Value::Str(path.display().to_string()))]))
}

#[cfg(test)]
#[path = "anvil_backup_tests.rs"]
mod tests;
