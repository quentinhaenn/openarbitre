//! Risk of a decision: the strictest zone of its files (ST-26 RG-ST26-9, A-2).

use crate::extract::{Decision, Risk};
use crate::zones::{Zone, Zones, summarize};

const INVARIANTS_FILE: &str = ".arbitre/invariants.toml";

/// `zones` is `base.strictest(head)`, so a PR cannot lower its own zone; none declared gives `Unrated`.
pub fn risk(decisions: Vec<Decision>, zones: &Zones) -> Vec<Decision> {
    decisions
        .into_iter()
        .map(|d| Decision {
            risk: if d.files.iter().any(|f| f == INVARIANTS_FILE) {
                Risk::High
            } else {
                match summarize(zones, &d.files).first() {
                    Some(Zone::Full) => Risk::High,
                    Some(Zone::Std) => Risk::Medium,
                    Some(Zone::Gen) => Risk::Low,
                    None => Risk::Unrated,
                }
            },
            ..d
        })
        .collect()
}
