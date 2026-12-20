//! ST-202 T-3: loader of `snapshot.json` into a store and a `SimLauncher` (stub; logic in phase 7).
#![allow(dead_code)]

use anvil_agents::launcher::SimLauncher;
use anvil_core::Store;

/// Repository path written on every planted record (pinned in `expected.json`).
pub const REPO: &str = "/anvil-fixture/app";

/// A live (`active`) session of the profile, as `plant_sim` registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    pub session: String,
    pub name: String,
    pub tool_ref: String,
    pub chantier: String,
    pub copy: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planted {
    pub ok: bool,
    /// `("<profile>/<item>/<key>", value)`: snapshot fields the model cannot hold, in row order.
    pub unmapped: Vec<(String, String)>,
    pub launches: Vec<Live>,
}

/// Writes the profile under `key::scoped(project, name)`.
pub fn plant<S: Store>(_store: &S, _project: &str, _profile: &str) -> Planted {
    todo!("ST-202 T-3")
}

/// Registers the live sessions on a fresh `sim`, same names and references as the records.
pub fn plant_sim(_sim: &SimLauncher, _profile: &str) {
    todo!("ST-202 T-3")
}
