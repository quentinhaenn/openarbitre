//! ST-167 RG-167-5: every call the UI makes (`crates/web/ui/ui-inputs.json`) conforms to the catalogue.

use arbitre_core::{Principal, decode};

use crate::dispatch::prepare;
use crate::modules;

/// UI calls with no action in the catalogue yet; the test fails when one starts to conform (shrink this list).
const KNOWN_UNKNOWN: [&str; 1] = ["arbitre.memory.assert"];

#[test]
fn ui_inputs_conform_to_the_catalogue() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/ui/ui-inputs.json");
    let calls: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).expect("ui-inputs.json")).unwrap();
    assert!(!calls.is_empty(), "the dump is empty");
    let modules = modules::all();
    let mut failures = Vec::new();
    for c in &calls {
        let action = c["action"].as_str().expect("action");
        let input = decode(&c["input"].to_string()).expect("canonical input");
        let known = KNOWN_UNKNOWN.contains(&action);
        match prepare(&modules, &Principal::Pilot, action, input) {
            Err(e) if !known => failures.push(format!("{action} {}: {e:?}", c["input"])),
            Ok(_) if known => failures.push(format!(
                "{action}: now conforms, drop it from KNOWN_UNKNOWN"
            )),
            _ => {}
        }
    }
    assert!(
        failures.is_empty(),
        "{} failing:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
