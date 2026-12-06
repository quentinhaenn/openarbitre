//! The end of a work item and its cleanup (ST-39 T-7).

use super::*;

pub const NAMES: [&str; 0] = [];

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![]
}

impl<R: arbitre_core::Repo> Agents<R> {
    pub(super) async fn end_action<S: Store>(
        &self,
        _name: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        unreachable!("no action yet")
    }
}
