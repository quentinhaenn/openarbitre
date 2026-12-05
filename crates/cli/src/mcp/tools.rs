//! Tool names and the tool list derived from the catalogue (ST-07 T-3; RG-ST07-1.1, 1.3, 1.4).

use arbitre_core::{ActionDescriptor, Catalog};

/// MCP tool name of an action: `.` becomes `_` (INV-ST07-2; segments never hold `_`).
pub fn tool_name(action: &str) -> String {
    action.replace('.', "_")
}

/// Actions offered to the assistant: every one but the pilot-only (INV-ST07-1).
pub fn listed(catalog: &Catalog) -> Vec<&ActionDescriptor> {
    catalog.actions().iter().filter(|a| !a.pilot_only).collect()
}

/// The action named by `tool` in `catalog`, pilot-only included (P-7, P-11).
pub fn action_of<'a>(catalog: &'a Catalog, tool: &str) -> Option<&'a ActionDescriptor> {
    catalog
        .actions()
        .iter()
        .find(|a| tool_name(&a.name) == tool)
}

#[cfg(all(test, feature = "test-actions"))]
mod tests {
    use super::*;
    use crate::modules;

    fn full() -> Catalog {
        modules::catalog(&modules::all(), |_| true).unwrap()
    }

    #[test]
    fn names_round_trip_and_fit_the_mcp_rule() {
        let c = full();
        for a in c.actions() {
            let t = tool_name(&a.name);
            assert_eq!(t.replace('_', "."), a.name);
            assert_eq!(action_of(&c, &t).map(|x| &x.name), Some(&a.name));
            assert!(
                (1..=64).contains(&t.len())
                    && t.chars().all(|c| c.is_ascii_lowercase()
                        || c.is_ascii_digit()
                        || c == '_'
                        || c == '-'),
                "{t}"
            );
        }
    }

    #[test]
    fn literal_names() {
        assert_eq!(tool_name("fake-a.put"), "fake-a_put");
        assert_eq!(tool_name("arbitre.module.list"), "arbitre_module_list");
    }

    #[test]
    fn listed_hides_pilot_only_and_mcp_is_no_action() {
        let c = full();
        let pilot = c.actions().iter().filter(|a| a.pilot_only).count();
        assert!(pilot > 0, "the build has pilot-only actions");
        assert_eq!(listed(&c).len(), c.actions().len() - pilot);
        assert!(listed(&c).iter().all(|a| !a.pilot_only));
        assert!(action_of(&c, "mcp").is_none());
        assert!(c.actions().iter().all(|a| !a.name.starts_with("mcp")));
    }

    #[test]
    fn pilot_only_is_found_by_name_but_not_listed() {
        let c = full();
        let p = c.actions().iter().find(|a| a.pilot_only).unwrap();
        assert!(action_of(&c, &tool_name(&p.name)).is_some());
        assert!(listed(&c).iter().all(|a| a.name != p.name));
        assert!(action_of(&c, "no_such_tool").is_none());
    }
}
