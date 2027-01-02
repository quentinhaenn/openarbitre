//! Pilot settings read by the agents module: record `agents/settings/pilot` (ST-33 D-1).
//! Written by ST-44 only; absent means empty.

use anvil_core::{Value, decode};

use crate::provider::Provider;

/// The providers a project's code may be sent to (ST-253 RG-253-8): the pilot's setting,
/// record `settings` keyed `key::scoped(project, "providers")`, field `allowed`. Not set:
/// as today, both allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllowedProviders {
    pub claude: bool,
    pub vibe: bool,
}

impl Default for AllowedProviders {
    fn default() -> Self {
        Self {
            claude: true,
            vibe: true,
        }
    }
}

impl AllowedProviders {
    /// From the stored canonical-JSON list of provider words; an absent or invalid value
    /// reads as both allowed (RG-253-8).
    pub fn from_text(text: Option<&str>) -> Self {
        let Some(t) = text else {
            return Self::default();
        };
        let Some(Value::List(items)) = decode(t) else {
            return Self::default();
        };
        let mut out = Self {
            claude: false,
            vibe: false,
        };
        for v in items {
            let Value::Str(word) = v else {
                return Self::default();
            };
            match word.as_str() {
                "claude" if !out.claude => out.claude = true,
                "vibe" if !out.vibe => out.vibe = true,
                _ => return Self::default(),
            }
        }
        out
    }

    /// Whether the project's code may go to `p` (RG-253-8).
    pub fn allows(&self, p: Provider) -> bool {
        match p {
            Provider::ClaudeCode => self.claude,
            Provider::Vibe => self.vibe,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub critical_targets: Vec<String>,
}

impl Settings {
    /// From the stored canonical-JSON list of `critical_targets` (`None` if the field is absent).
    /// `Err` carries why a stored value is not a list of strings.
    pub fn from_text(critical_targets: Option<&str>) -> Result<Self, String> {
        let Some(t) = critical_targets else {
            return Ok(Self::default());
        };
        let bad = || format!("critical_targets is not a list of strings: {t:?}");
        let Some(Value::List(items)) = decode(t) else {
            return Err(bad());
        };
        let critical_targets = items
            .into_iter()
            .map(|v| match v {
                Value::Str(s) => Ok(s),
                _ => Err(bad()),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { critical_targets })
    }
}

/// Session settings of the same record (ST-38a); a missing or invalid value gives the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionSettings {
    pub n_sessions: usize,
    pub a_session_ms: u64,
    pub default_sandbox: bool,
}

impl Default for SessionSettings {
    fn default() -> Self {
        Self {
            n_sessions: crate::session::N_SESSIONS,
            a_session_ms: crate::session::A_SESSION_MS,
            default_sandbox: false,
        }
    }
}

impl SessionSettings {
    /// From the stored texts of `n_sessions`, `a_session_secs` (whole, at least 1) and
    /// `default_sandbox` (`1` or `0`).
    pub fn from_texts(n: Option<&str>, a_secs: Option<&str>, sandbox: Option<&str>) -> Self {
        let d = Self::default();
        let whole = |t: Option<&str>| t.and_then(|t| t.parse::<u64>().ok()).filter(|n| *n >= 1);
        Self {
            n_sessions: whole(n).map_or(d.n_sessions, |n| n as usize),
            a_session_ms: whole(a_secs).map_or(d.a_session_ms, |s| s * 1000),
            default_sandbox: sandbox == Some("1"),
        }
    }
}

/// The limits of one run (ST-253 RG-253-1): the pilot's setting, read at each launch and
/// each resume. The default is today's constants of the Vibe adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    pub max_tokens: u64,
    pub time_limit_secs: u64,
}

impl Default for RunLimits {
    fn default() -> Self {
        Self {
            max_tokens: 20_000_000,
            time_limit_secs: 3600,
        }
    }
}

impl RunLimits {
    /// From the stored texts of `run_max_tokens` and `run_time_limit_secs` of the pilot
    /// settings record; an absent or invalid value reads as the default (RG-253-1).
    pub fn from_texts(max_tokens: Option<&str>, time_limit_secs: Option<&str>) -> Self {
        let d = Self::default();
        let whole = |t: Option<&str>| t.and_then(|t| t.parse::<u64>().ok()).filter(|n| *n >= 1);
        Self {
            max_tokens: whole(max_tokens).unwrap_or(d.max_tokens),
            time_limit_secs: whole(time_limit_secs).unwrap_or(d.time_limit_secs),
        }
    }
}

/// The turn lanes of the pilot settings record (ST-254 RG-254-1): how many heavy commands
/// may hold a turn at once across the sessions of one store (da A4). Written by the
/// pilot-only action `agents.settings.turn-lanes` only; absent or invalid reads as the
/// default 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnSettings {
    pub turn_lanes: usize,
}

impl Default for TurnSettings {
    fn default() -> Self {
        Self { turn_lanes: 1 }
    }
}

impl TurnSettings {
    /// From the stored text of `turn_lanes` (whole, at least 1); an absent or invalid value
    /// reads as the default (RG-254-1).
    pub fn from_texts(turn_lanes: Option<&str>) -> Self {
        let d = Self::default();
        let whole = turn_lanes
            .and_then(|t| t.parse::<usize>().ok())
            .filter(|n| *n >= 1);
        Self {
            turn_lanes: whole.unwrap_or(d.turn_lanes),
        }
    }
}

impl crate::room::MachineLimits {
    /// From the stored texts of `memory_share_pct`, `session_memory_gb`, `disk_free_floor_gb`,
    /// `load_per_core_max` and `pressure_max` of the pilot settings record; an absent or
    /// invalid value reads as the default (RG-254-20). The bounds are those of the action
    /// `agents.settings.machine-limits`: the share 1 to 100, the session estimate at least 1,
    /// the disk floor at least 0, the load ceiling a finite non-negative number.
    pub fn from_texts(
        memory_share_pct: Option<&str>,
        session_memory_gb: Option<&str>,
        disk_free_floor_gb: Option<&str>,
        load_per_core_max: Option<&str>,
        pressure_max: Option<&str>,
    ) -> Self {
        let d = Self::default();
        let int = |t: Option<&str>, min: u64, max: Option<u64>, dflt: u64| {
            t.and_then(|s| s.parse::<u64>().ok())
                .filter(|v| *v >= min && max.is_none_or(|m| *v <= m))
                .unwrap_or(dflt)
        };
        Self {
            memory_share_pct: int(memory_share_pct, 1, Some(100), d.memory_share_pct),
            session_memory_gb: int(session_memory_gb, 1, None, d.session_memory_gb),
            disk_free_floor_gb: int(disk_free_floor_gb, 0, None, d.disk_free_floor_gb),
            load_per_core_max: load_per_core_max
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or(d.load_per_core_max),
            pressure_max: pressure_max
                .and_then(crate::room::Pressure::parse)
                .unwrap_or(d.pressure_max),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The RG-253-1 red tests of `RunLimits` live in `crates/agents/tests/cost.rs`, with the
    // other tests of the story: the seal runs them in the integration target.

    #[test]
    fn session_settings_read_whole_values_and_fall_back_on_anything_else() {
        let s = SessionSettings::from_texts(Some("6"), Some("45"), Some("1"));
        assert_eq!(
            (s.n_sessions, s.a_session_ms, s.default_sandbox),
            (6, 45_000, true)
        );
        for bad in [None, Some("0"), Some("-1"), Some("x"), Some("")] {
            let s = SessionSettings::from_texts(bad, bad, bad);
            assert_eq!(
                (s.n_sessions, s.a_session_ms, s.default_sandbox),
                (4, 30_000, false)
            );
        }
    }
}

// At the top level of the file, not inside `mod tests`: the seal attributes a run by the
// test's last name segment, and an inline module would prefix the symbol (`tests::`).
#[cfg(test)]
// CTDD: RG-253-8
#[test]
fn allowed_providers_read_the_stored_list_and_fail_open_on_anything_else() {
    // not set: as today, both allowed
    let d = AllowedProviders::from_text(None);
    assert!(d.allows(Provider::ClaudeCode) && d.allows(Provider::Vibe));
    // a stored list bounds the project to its words
    let only_claude = AllowedProviders::from_text(Some("[\"claude\"]"));
    assert!(only_claude.allows(Provider::ClaudeCode));
    assert!(!only_claude.allows(Provider::Vibe), "vibe is not allowed");
    let only_vibe = AllowedProviders::from_text(Some("[\"vibe\"]"));
    assert!(!only_vibe.allows(Provider::ClaudeCode));
    assert!(only_vibe.allows(Provider::Vibe));
    let both = AllowedProviders::from_text(Some("[\"claude\",\"vibe\"]"));
    assert!(both.allows(Provider::ClaudeCode) && both.allows(Provider::Vibe));
    // empty allowed: no provider is allowed
    let none = AllowedProviders::from_text(Some("[]"));
    assert!(!none.allows(Provider::ClaudeCode) && !none.allows(Provider::Vibe));
    // an absent or invalid value reads as both allowed
    for bad in [
        "not json",
        "{\"claude\":true}",
        "[\"claude\",\"x\"]",
        "[\"claude\",\"claude\"]",
        "42",
    ] {
        let a = AllowedProviders::from_text(Some(bad));
        assert!(
            a.allows(Provider::ClaudeCode) && a.allows(Provider::Vibe),
            "{bad:?} reads as both allowed"
        );
    }
}
