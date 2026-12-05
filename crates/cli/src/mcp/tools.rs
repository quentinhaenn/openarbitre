//! Tool names and the tool list derived from the catalogue (ST-07 T-3; RG-ST07-1.1, 1.3, 1.4).

use arbitre_core::{ActionDescriptor, Catalog};

/// MCP tool name of an action: `.` becomes `_` (INV-ST07-2).
pub fn tool_name(_action: &str) -> String {
    todo!("T-3: INV-ST07-2")
}

/// Actions offered to the assistant: every one but the pilot-only (INV-ST07-1).
pub fn listed(_catalog: &Catalog) -> Vec<&ActionDescriptor> {
    todo!("T-3: INV-ST07-1, RG-ST07-1.3")
}

/// The action named by `tool` in `catalog`, pilot-only included (P-7, P-11).
pub fn action_of<'a>(_catalog: &'a Catalog, _tool: &str) -> Option<&'a ActionDescriptor> {
    todo!("T-3: P-7")
}
