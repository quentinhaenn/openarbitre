//! ST-244: the pilot's questions reach the session of the change; the session's answer. Stub.

use anvil_core::{ActionDescriptor, ActionError, LoggedAs, Output, Schema};

use crate::modules::foundation::{prop, string};

pub const ANSWER: &str = "agents.request.answer";

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let word = |name: &str, about: &str, required| prop(name, about, required, string(None));
    vec![ActionDescriptor {
        name: ANSWER.into(),
        summary: "Answers a question of the pilot, as the session of the current attempt.".into(),
        input: Schema::Object(vec![
            word("request", "Request id.", true),
            word(
                "event",
                "Id of this answer; a repeated one does nothing.",
                true,
            ),
            word("text", "The answer; or head.", false),
            word("head", "Commit that answers; or text.", false),
        ]),
        output: Schema::Object(vec![
            word("request", "Request id.", true),
            word("result", "recorded or already.", true),
            prop(
                "applicable",
                "Whether the question still applied.",
                true,
                Schema::Boolean,
            ),
        ]),
        mutating: true,
        logged_as: LoggedAs::None,
        requires_network: Default::default(),
        pilot_only: false,
    }]
}

pub(super) fn unserved() -> Result<Output, ActionError> {
    Err(ActionError::tool_error("internal_error", "not served yet"))
}

#[cfg(test)]
#[path = "agents_delivery_tests.rs"]
mod tests;
