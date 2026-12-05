//! Tool list and tool call over the shared `call::call` (ST-07 T-4; RG-ST07-1.1, 2.1 to 2.5, 3.1, 4.1).

use arbitre_core::{ActionDescriptor, ActionError, Value};
use serde_json::Value as Json;

use crate::cli::Outcome;
use crate::modules::Modules;

/// Conforming input of `action` from the client's `arguments`: defaults for absent booleans
/// and lists; unknown key `unknown_option`, absent required `missing_option`, any other
/// mismatch `invalid_value` (INV-ST07-3).
pub fn arguments(_action: &ActionDescriptor, _args: Option<&Json>) -> Result<Value, ActionError> {
    todo!("T-4: RG-ST07-2.1, 2.2; INV-ST07-3")
}

/// The `tools/list` entries for the current enabled state; never creates the store (P-12).
pub fn list(_modules: &Modules, _store_flag: Option<&str>) -> Result<Vec<Json>, ActionError> {
    todo!("T-4: RG-ST07-1.1; P-12")
}

/// Runs tool `tool` as the assistant; `None` when no build action has that name (protocol
/// error). Order of refusals P-11; a panic is `internal_error` (PROP-ST07-6); signals untouched.
pub fn call(
    _modules: &Modules,
    _store_flag: Option<&str>,
    _tool: &str,
    _args: Option<&Json>,
) -> Option<Outcome> {
    todo!("T-4: RG-ST07-2.3, 2.5, 3.1, 4.1; INV-ST07-4, 5")
}
