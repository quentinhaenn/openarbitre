//! Three-tier difficulty router (ST-137). Pure: no store, no clock, no model. Rules: `.ctdd/stories/ST-137/01_story.md`.

use crate::cycle::Zone;
use crate::limit::Gauge;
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

impl Tiers {
    /// From the stored `(model, effort)` texts of tiers 1 to 3; per field, an absent or invalid text gives the default (RG-138-6).
    pub fn from_texts(_t: &[(Option<&str>, Option<&str>); 3]) -> Tiers {
        todo!()
    }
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

/// Quota mode from the 5-hour and 7-day gauges (RG-138-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Economy,
    Reserve,
}

/// The larger percentage decides: below 75 `Normal`, below 90 `Economy`, else `Reserve`.
pub fn mode(_five_hour: Gauge, _seven_day: Gauge) -> Mode {
    todo!()
}

/// `tier` with the Economy lowering of a closed `codeur`'s base, before escalation (RG-138-2).
pub fn tier_in(_t: &Task, _mode: Mode) -> Result<Tier, Exhausted> {
    todo!()
}

/// Refusal id of a launch the mode forbids: `quota_economy`, `quota_reserved` (RG-138-2, 138-3).
pub fn gate(_mode: Mode, _role: &str, _pilot_gesture: bool) -> Result<(), &'static str> {
    todo!()
}
