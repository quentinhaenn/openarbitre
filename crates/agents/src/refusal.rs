//! Refusal of a deposit: stable error id, field, rule (ST-33 UX refusal wording).

use arbitre_core::{ActionError, Value};

pub const TITLE_UNCLEAR: &str = "gesture_title_unclear";
pub const FORM_INVALID: &str = "gesture_form_invalid";
pub const SCOPE_INVALID: &str = "gesture_scope_invalid";
pub const CATEGORY_INVALID: &str = "gesture_category_invalid";
pub const OBJECT_INVALID: &str = "gesture_object_invalid";
pub const COPY_INVALID: &str = "gesture_copy_invalid";
pub const KEY_COLLISION: &str = "gesture_key_collision";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub id: &'static str,
    pub field: String,
    pub reason: String,
}

impl Refusal {
    pub fn new(id: &'static str, field: &str, reason: impl Into<String>) -> Self {
        Self {
            id,
            field: field.into(),
            reason: reason.into(),
        }
    }

    /// `refused (<id>): <field>: <reason>`, with `data.field`.
    pub fn to_action_error(&self) -> ActionError {
        let message = format!("refused ({}): {}: {}", self.id, self.field, self.reason);
        ActionError::refusal(self.id, message).with_data(Value::Object(
            [("field".to_string(), Value::Str(self.field.clone()))].into(),
        ))
    }
}
