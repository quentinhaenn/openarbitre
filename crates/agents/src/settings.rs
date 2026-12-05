//! Pilot settings read by the agents module: record `agents/settings/pilot` (ST-33 D-1).
//! Written by ST-44 only; absent means empty.

use arbitre_core::{Value, decode};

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
