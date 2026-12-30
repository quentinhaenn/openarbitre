//! Pilot settings read by the agents module: record `agents/settings/pilot` (ST-33 D-1).
//! Written by ST-44 only; absent means empty.

use anvil_core::{Value, decode};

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
    /// Stub: the coder reads the values; the default is returned whatever the texts.
    pub fn from_texts(max_tokens: Option<&str>, time_limit_secs: Option<&str>) -> Self {
        let _ = (max_tokens, time_limit_secs);
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // CTDD: RG-253-1
    #[test]
    fn run_limits_read_the_stored_values() {
        // red against the stub: the stored values are ignored, the default returned
        let l = RunLimits::from_texts(Some("1000"), Some("60"));
        assert_eq!(
            (l.max_tokens, l.time_limit_secs),
            (1000, 60),
            "the setting is read"
        );
    }

    // CTDD: RG-253-1
    #[test]
    fn run_limits_default_on_absent_or_invalid_values() {
        let d = RunLimits::default();
        assert_eq!((d.max_tokens, d.time_limit_secs), (20_000_000, 3600));
        for bad in [None, Some("0"), Some("-1"), Some("x"), Some(""), Some("1.5")] {
            let l = RunLimits::from_texts(bad, bad);
            assert_eq!(
                (l.max_tokens, l.time_limit_secs),
                (20_000_000, 3600),
                "{bad:?}"
            );
        }
        // one valid value, one invalid: each falls back on its own
        let l = RunLimits::from_texts(Some("5"), Some("x"));
        assert_eq!((l.max_tokens, l.time_limit_secs), (5, 3600));
    }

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
