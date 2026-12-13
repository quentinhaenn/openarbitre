//! The one door of a catalogue action, for every surface and every inter-module call (ST-107).
//! Steps: `check_principal`, `fill_defaults`, `conforms`, execution, output check.

use anvil_agents::card::{card_allows, check_action, role_has_no_card};
use anvil_agents::refusal::PERMISSIONS_NOT_ACCEPTED;
use anvil_agents::session::Refused;
use anvil_core::{
    ActionDescriptor, ActionError, Author, Clock, FillError, ModuleStore, Principal, Value,
    check_principal, conforms, fill_defaults,
};
use anvil_sqlite::SqliteStore;

use crate::call;
use crate::modules::{self, Modules, Who};
use crate::store;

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

/// The one principal check; callable before the store opens (RG-STA1-9.3).
pub fn refuse(action: &ActionDescriptor, principal: &Principal) -> Result<(), ActionError> {
    check_principal(action, principal)
}

/// The one input path: action lookup, `refuse`, `fill_defaults`, `conforms`.
pub fn prepare(
    modules: &Modules,
    principal: &Principal,
    name: &str,
    input: Value,
) -> Result<Value, PrepareError> {
    let catalog = modules::catalog(modules, |_| true).expect("a valid build has a valid catalogue");
    let action = catalog
        .actions()
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| PrepareError::UnknownAction(name.to_string()))?;
    prepare_action(action, principal, input)
}

fn prepare_action(
    action: &ActionDescriptor,
    principal: &Principal,
    input: Value,
) -> Result<Value, PrepareError> {
    refuse(action, principal).map_err(PrepareError::Refused)?;
    let input = fill_defaults(action, input).map_err(|e| PrepareError::NotObject(e.0))?;
    conforms(&action.input, &input).map_err(input_error)?;
    Ok(input)
}

/// Names the rule from the `conforms` message.
fn input_error(message: String) -> PrepareError {
    let quoted = |p: &str| {
        message
            .strip_prefix(p)
            .map(|k| k.trim_matches('"').to_string())
    };
    let (kind, field) = if let Some(k) = quoted("undeclared key ") {
        (InputKind::UnknownKey, k)
    } else if let Some(k) = quoted("missing key ") {
        (InputKind::MissingKey, k)
    } else {
        let field = message.split_once(": ").map_or("", |(f, _)| f);
        (InputKind::InvalidValue, field.to_string())
    };
    PrepareError::Input {
        kind,
        field,
        message,
    }
}

impl From<PrepareError> for DispatchError {
    fn from(e: PrepareError) -> Self {
        match e {
            PrepareError::UnknownAction(n) => Self::Unknown(n),
            PrepareError::Refused(e) => Self::Pilot(e),
            PrepareError::NotObject(m) => Self::Fill(FillError(m)),
            PrepareError::Input { message, .. } => Self::Input(message),
        }
    }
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
        let input = prepare_action(action, principal, input)?;
        self.confined(&action.name, principal)?;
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

    /// A proven session meets its role card: stamp, then action (RG-192-6, 7, 17).
    fn confined(&self, action: &str, principal: &Principal) -> Result<(), DispatchError> {
        let Some(me) = principal.session().map(String::from) else {
            return Ok(());
        };
        if !modules::ids(self.modules).contains(&"agents") {
            return Ok(());
        }
        let refused = |r: Refused| DispatchError::Action(ActionError::refusal(r.id, r.message));
        let view = ModuleStore::new(self.store, "agents", Author::Assistant, self.clock);
        let act = DispatchError::Action;
        let who = store::block_on(modules::who(&view, Some(&me)))
            .map_err(act)?
            .map_err(act)?;
        match who {
            Who::Unproven => Ok(()),
            // agents.* handlers verify the claim and record the refusal themselves
            Who::Mismatch(Some(card), _)
                if action.starts_with("agents.") && card_allows(card, action) =>
            {
                Ok(())
            }
            Who::Mismatch(_, e) => Err(DispatchError::Action(e)),
            Who::NoCard(role) => Err(refused(role_has_no_card(&role))),
            Who::Stale(card) => Err(refused(Refused {
                id: PERMISSIONS_NOT_ACCEPTED,
                message: format!(
                    "the {} card changed since this session started: relaunch after accepting in Settings > Agents",
                    card.role
                ),
            })),
            Who::Card(card) => check_action(card, action).map_err(refused),
        }
    }
}
