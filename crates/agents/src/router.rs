//! Three-tier difficulty router (ST-137). Pure: no store, no clock, no model. Rules: `.ctdd/stories/ST-137/01_story.md`.

use crate::cycle::Zone;
use crate::role::{Declaration, ModelSource};

/// Difficulty tier; `One` is the cheapest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    One,
    Two,
    Three,
}

/// A `codeur` already failed 3 times at Tier 3: no further launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Exhausted;

/// What the router reads about a launch; `zone` is `None` when the launch names no files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub role: String,
    pub has_skeleton: bool,
    pub zone: Option<Zone>,
    pub fan_in: Option<u32>,
    pub failed_passes: u32,
}

/// Tier by role and inputs, before escalation (RG-137-2).
pub fn base_tier(_t: &Task) -> Tier {
    todo!()
}

/// Base tier plus one per 3 failed passes of a `codeur` (RG-137-3).
pub fn tier(_t: &Task) -> Result<Tier, Exhausted> {
    todo!()
}

/// `(model, effort)` of each tier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiers {
    pub one: Declaration,
    pub two: Declaration,
    pub three: Declaration,
}

impl Default for Tiers {
    fn default() -> Self {
        todo!()
    }
}

/// A pin keeps its model and source `Role`, its effort else the tier's; no pin: the tier, source `Router` (RG-137-4).
pub fn choose(
    _tier: Tier,
    _pin: Option<&Declaration>,
    _tiers: &Tiers,
) -> (Declaration, ModelSource) {
    todo!()
}
