//! The one door of a catalogue action, for every surface and every inter-module call (ST-107).
//! Steps: `check_principal`, `fill_defaults`, `conforms`, execution, output check.

use arbitre_core::{ActionError, Author, Clock, FillError, Principal, Value};
use arbitre_sqlite::SqliteStore;

use crate::modules::Modules;

/// Why a dispatch did not run the action; each surface maps it to its own ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchError {
    /// No action of that name in the build.
    Unknown(String),
    /// Refused by `check_principal` (`pilot_only`, `principal_forbidden`).
    Pilot(ActionError),
    /// The raw input is not an object.
    Fill(FillError),
    /// The filled input breaks the action's input schema (the `conforms` message).
    Input(String),
    /// The action's own result, including `output_mismatch` and `internal_error`.
    Action(ActionError),
}

#[cfg(all(test, feature = "test-actions"))]
#[path = "dispatch_tests.rs"]
mod tests;

impl DispatchError {
    /// The error an inner (module to module) caller sees; surfaces map by themselves.
    pub fn into_action_error(self) -> ActionError {
        match self {
            Self::Unknown(n) => ActionError::usage("unknown_action", format!("no action {n}")),
            Self::Pilot(e) | Self::Action(e) => e,
            Self::Fill(FillError(m)) | Self::Input(m) => ActionError::usage("input_invalid", m),
        }
    }
}

/// Runs actions of one build on one store, stamping writes with `author`.
pub struct Dispatcher<'a> {
    pub modules: &'a Modules,
    pub store: &'a SqliteStore,
    pub clock: &'a dyn Clock,
    pub author: Author,
}

impl Dispatcher<'_> {
    /// Runs `name` on the raw `input` as `principal`.
    pub fn call(
        &self,
        _principal: &Principal,
        _name: &str,
        _input: Value,
    ) -> Result<Value, DispatchError> {
        todo!("ST-107 T-2: the five steps")
    }
}
