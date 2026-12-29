//! One proposal for a hand-run phase (ST-250).
use serde_json::Value;

#[derive(Debug)]
pub struct Plan<'a> {
    pub phase: &'a str,
    pub head: &'a str,
    pub mandate: &'a str,
    pub model: &'static str,
}

impl<'a> Plan<'a> {
    pub fn new(phase: &'a str, head: &'a str, mandate: &'a str) -> Result<Self, &'static str> {
        let model = match phase {
            "sheet" | "da" | "review" => "mistral-5-0-flash",
            "skeleton" | "code" => "mistral-5-0-nano",
            _ => return Err("unknown phase"),
        };
        if head.len() != 40
            || !head
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("expected the full commit id");
        }
        if mandate.len() > 65536 || mandate.trim().is_empty() {
            return Err("expected a nonblank mandate of at most 65536 bytes");
        }
        Ok(Self {
            phase,
            head,
            mandate,
            model,
        })
    }

    pub fn accepts(&self, session: &str, export: &Value) -> bool {
        export["schema_version"] == 1
            && export["session_id"] == session
            && export["config"]["active_model"] == self.model
            && export["exit_code"] == 0
            && export["outcome"] == "finished"
            && export.get("error") == Some(&Value::Null)
            && export
                .get("subagents")
                .is_none_or(|a| a.as_array().is_some_and(Vec::is_empty))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn only_known_phases_and_bounded_mandates_on_a_full_head() {
        for phase in ["sheet", "da", "review", "skeleton", "code"] {
            let model = Plan::new(phase, HEAD, "work").unwrap().model;
            let expected = match phase {
                "code" | "skeleton" => "mistral-5-0-nano",
                _ => "mistral-5-0-flash",
            };
            assert_eq!(model, expected);
        }
        let max = "é".repeat(32_768);
        assert_eq!(Plan::new("da", HEAD, &max).unwrap().mandate, max);
        for (phase, head, mandate) in [
            ("--auto-approve", HEAD, "x"),
            ("code", &HEAD[..7], "x"),
            ("code", "0123456789abcdef0123456789abcdef0123456g", "x"),
            ("da", HEAD, " \n"),
            ("da", HEAD, &format!("{max}x")),
        ] {
            assert!(Plan::new(phase, head, mandate).is_err());
        }
    }

    #[test]
    fn an_export_must_confirm_this_exact_request() {
        let plan = Plan::new("da", HEAD, "work").unwrap();
        let good = json!({
            "schema_version": 1, "session_id": "mine", "outcome": "finished",
            "exit_code": 0, "error": null, "config": {"active_model": "mistral-5-0-flash"}
        });
        assert!(plan.accepts("mine", &good));
        for (field, wrong) in [
            ("schema_version", json!(2)),
            ("session_id", json!("other")),
            ("outcome", json!("token_limit")),
            ("exit_code", json!(3)),
            ("error", json!({"message":"interrupted"})),
            ("config", json!({"active_model":"mistral-5-0-nano"})),
            ("subagents", json!([{"status":"idle"}])),
        ] {
            let mut export = good.clone();
            export[field] = wrong;
            assert!(!plan.accepts("mine", &export), "{field}");
        }
        assert!(!plan.accepts("mine", &json!({})));
    }
}
