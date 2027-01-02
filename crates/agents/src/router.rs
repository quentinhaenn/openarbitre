//! Three-tier difficulty router (ST-137). Pure: no store, no clock, no model. Rules: `.ctdd/stories/ST-137/01_story.md`.

use crate::cycle::Zone;
use crate::limit::Gauge;
use crate::role::{Declaration, ModelSource, validate_effort, validate_model};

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
pub fn base_tier(t: &Task) -> Tier {
    match t.role.as_str() {
        "devil-advocate" | "reviewer" if t.zone == Some(Zone::Full) => Tier::Three,
        "inbox-triager" => Tier::One,
        "codeur" if t.has_skeleton && t.zone != Some(Zone::Full) && t.fan_in == Some(0) => {
            Tier::One
        }
        _ => Tier::Two,
    }
}

/// Base tier plus one per 3 failed passes of a `codeur` (RG-137-3).
pub fn tier(t: &Task) -> Result<Tier, Exhausted> {
    let base = base_tier(t);
    if t.role != "codeur" {
        return Ok(base);
    }
    match base as u32 + t.failed_passes / 3 {
        0 => Ok(Tier::One),
        1 => Ok(Tier::Two),
        2 => Ok(Tier::Three),
        _ => Err(Exhausted),
    }
}

/// `(model, effort)` of each tier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiers {
    pub one: Declaration,
    pub two: Declaration,
    pub three: Declaration,
    /// Tiers the pilot left without a model by setting the word `-` (RG-253-10).
    pub none: [bool; 3],
}

impl Tiers {
    /// From the stored `(model, effort)` texts of tiers 1 to 3; per field, an absent or invalid text gives the default (RG-138-6).
    /// The single word `-` leaves the tier without a model (RG-253-10); any other invalid text still gives the default.
    pub fn from_texts(t: &[(Option<&str>, Option<&str>); 3]) -> Tiers {
        let d = Tiers::default();
        let mut none = [false; 3];
        let mut one = |(m, e): (Option<&str>, Option<&str>), d: Declaration, i: usize| {
            if m == Some("-") {
                none[i] = true;
                return d;
            }
            Declaration {
                model: m
                    .filter(|m| validate_model(m).is_ok())
                    .map_or(d.model, str::to_string),
                effort: e
                    .filter(|e| validate_effort(e).is_ok())
                    .map(str::to_string)
                    .or(d.effort),
            }
        };
        Tiers {
            one: one(t[0], d.one.clone(), 0),
            two: one(t[1], d.two.clone(), 1),
            three: one(t[2], d.three.clone(), 2),
            none,
        }
    }
}

impl Default for Tiers {
    fn default() -> Self {
        let medium = |model: &str| Declaration {
            model: model.into(),
            effort: Some("medium".into()),
        };
        Tiers {
            one: medium("haiku"),
            two: medium("sonnet"),
            three: medium("opus"),
            none: [false; 3],
        }
    }
}

/// The declaration of `tier`; `None` when the pilot left the tier without a model (RG-253-10).
pub fn declaration_of(tiers: &Tiers, tier: Tier) -> Option<Declaration> {
    if tiers.none[tier as usize] {
        return None;
    }
    Some(match tier {
        Tier::One => tiers.one.clone(),
        Tier::Two => tiers.two.clone(),
        Tier::Three => tiers.three.clone(),
    })
}

/// A pin keeps its model and source `Role`, its effort else the tier's; no pin: the tier, source `Router` (RG-137-4).
pub fn choose(tier: Tier, pin: Option<&Declaration>, tiers: &Tiers) -> (Declaration, ModelSource) {
    let by_tier = match tier {
        Tier::One => &tiers.one,
        Tier::Two => &tiers.two,
        Tier::Three => &tiers.three,
    };
    match pin {
        Some(p) => (
            Declaration {
                model: p.model.clone(),
                effort: p.effort.clone().or_else(|| by_tier.effort.clone()),
            },
            ModelSource::Role,
        ),
        None => (by_tier.clone(), ModelSource::Router),
    }
}

/// Quota mode from the 5-hour and 7-day gauges (RG-138-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Economy,
    Reserve,
}

/// The larger percentage decides: below 75 `Normal`, below 90 `Economy`, else `Reserve`.
pub fn mode(five_hour: Gauge, seven_day: Gauge) -> Mode {
    let pct = |g: Gauge| match g {
        Gauge::Value { pct, .. } => pct,
        _ => 0.0,
    };
    let p = pct(five_hour).max(pct(seven_day));
    if p >= 90.0 {
        Mode::Reserve
    } else if p >= 75.0 {
        Mode::Economy
    } else {
        Mode::Normal
    }
}

/// `tier` with the Economy lowering of a closed `codeur`'s base, before escalation (RG-138-2).
pub fn tier_in(t: &Task, mode: Mode) -> Result<Tier, Exhausted> {
    let mut base = base_tier(t);
    if mode == Mode::Economy && t.role == "codeur" && t.has_skeleton && t.zone != Some(Zone::Full) {
        base = Tier::One;
    }
    if t.role != "codeur" {
        return Ok(base);
    }
    match base as u32 + t.failed_passes / 3 {
        0 => Ok(Tier::One),
        1 => Ok(Tier::Two),
        2 => Ok(Tier::Three),
        _ => Err(Exhausted),
    }
}

/// Refusal id of a launch the mode forbids: `quota_economy`, `quota_reserved` (RG-138-2, 138-3).
pub fn gate(mode: Mode, role: &str, pilot_gesture: bool) -> Result<(), &'static str> {
    if pilot_gesture {
        return Ok(());
    }
    match mode {
        Mode::Reserve => Err("quota_reserved"),
        Mode::Economy if role == "setup" || role == "inbox-triager" => Err("quota_economy"),
        _ => Ok(()),
    }
}

/// The one line of facts why a launch has its model (RG-253-9): role, zone, tests sealed or
/// not, callers (fan-in), failed passes, quota mode, and the pin or the routed tier and its
/// source. Facts only: the line never re-decides the choice.
pub fn why_line(
    t: &Task,
    mode: Mode,
    pin: Option<&Declaration>,
    tier: Tier,
    source: ModelSource,
) -> String {
    let zone = match t.zone {
        Some(Zone::Gen) => "gen",
        Some(Zone::Std) => "std",
        Some(Zone::Full) => "full",
        None => "none",
    };
    let tests = if t.has_skeleton {
        "sealed"
    } else {
        "not sealed"
    };
    let callers = t
        .fan_in
        .map_or_else(|| "unknown".to_string(), |n| n.to_string());
    let quota = match mode {
        Mode::Normal => "normal",
        Mode::Economy => "economy",
        Mode::Reserve => "reserve",
    };
    let choice = match pin {
        Some(p) => format!("pin {}", p.model),
        None => format!("tier {} {}", tier as u8 + 1, source.as_str()),
    };
    format!(
        "role {}, zone {}, tests {}, callers {}, failed passes {}, quota {}, {}",
        t.role, zone, tests, callers, t.failed_passes, quota, choice
    )
}
