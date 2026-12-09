//! The one door of a catalogue action, for every surface and every inter-module call (ST-107).
//! Steps: `check_principal`, `fill_defaults`, `conforms`, execution, output check.

use arbitre_core::{
    ActionDescriptor, ActionError, Author, Clock, FillError, Principal, Value, check_principal,
    conforms, fill_defaults,
};
use arbitre_sqlite::SqliteStore;

use crate::call;
use crate::modules::{self, Modules};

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

/// Which rule of the input a caller broke (ST-109); the surface maps it to its own id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    UnknownKey,
    MissingKey,
    InvalidValue,
}

/// Why `prepare` stopped; `DispatchError::from` gives the `call` form (ST-109 skeleton).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrepareError {
    UnknownAction(String),
    /// `check_principal` refused (`pilot_only`, `principal_forbidden`).
    Refused(ActionError),
    NotObject(String),
    Input {
        kind: InputKind,
        field: String,
        message: String,
    },
}

/// The one principal check; callable before the store opens (RG-STA1-9.3). ST-109 skeleton.
pub fn refuse(_action: &ActionDescriptor, _principal: &Principal) -> Result<(), ActionError> {
    unimplemented!("ST-109")
}

/// The one input path: action lookup, `refuse`, `fill_defaults`, `conforms`. ST-109 skeleton.
pub fn prepare(
    _modules: &Modules,
    _principal: &Principal,
    _name: &str,
    _input: Value,
) -> Result<Value, PrepareError> {
    unimplemented!("ST-109")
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
        principal: &Principal,
        name: &str,
        input: Value,
    ) -> Result<Value, DispatchError> {
        let catalog =
            modules::catalog(self.modules, |_| true).expect("a valid build has a valid catalogue");
        let action = catalog
            .actions()
            .iter()
            .find(|a| a.name == name)
            .ok_or_else(|| DispatchError::Unknown(name.to_string()))?;
        check_principal(action, principal).map_err(DispatchError::Pilot)?;
        let input = fill_defaults(action, input).map_err(DispatchError::Fill)?;
        conforms(&action.input, &input).map_err(DispatchError::Input)?;
        call::execute(
            action,
            input,
            self.author,
            principal.clone(),
            self.modules,
            self.store,
            self.clock,
        )
        .map_err(DispatchError::Action)
    }
}
