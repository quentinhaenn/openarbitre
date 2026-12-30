//! Role declarations and the model gap (ST-38b RG-ST38b-1.x). Pure: no store, no tool.
//! Why: `docs/decisions/ST-38b-resume-push.md`.

use crate::chantier::word;
use crate::session::{Alert, Refused};

/// The tool's own effort words (`claude --help`).
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
const MODEL_MAX: usize = 64;

/// What a role is declared with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub model: String,
    pub effort: Option<String>,
}

/// Where a session's model came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelSource {
    Role,
    ToolDefault,
    /// Chosen by the difficulty router (ST-137).
    Router,
    /// Given at the launch, with `effort` (ST-251 RG-2).
    Launch,
}

impl ModelSource {
    pub fn as_str(self) -> &'static str {
        match self {
            ModelSource::Role => "role",
            ModelSource::ToolDefault => "tool_default",
            ModelSource::Router => "router",
            ModelSource::Launch => todo!("ST-251"),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        // ST-251 skeleton: `as_str` of `Launch` is todo!() until T-1 lands, so the words are
        // matched directly here; an unknown word reads as absent, as before ST-251.
        match s {
            "role" => Some(ModelSource::Role),
            "tool_default" => Some(ModelSource::ToolDefault),
            "router" => Some(ModelSource::Router),
            "launch" => Some(ModelSource::Launch),
            _ => None,
        }
    }
}

fn bad(id: &'static str, what: &str, rule: &str) -> Refused {
    Refused {
        id,
        message: format!("{what}: {rule}"),
    }
}

pub fn validate_role(s: &str) -> Result<(), Refused> {
    if word(s) {
        return Ok(());
    }
    Err(bad("role_invalid", "role", "[a-z0-9-], 1 to 32 characters"))
}

/// First character alphanumeric (never read as a flag), then `[A-Za-z0-9._:-]`, 64 at most.
pub fn validate_model(s: &str) -> Result<(), Refused> {
    let mut b = s.bytes();
    let ok = b.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.len() <= MODEL_MAX
        && b.all(|c| c.is_ascii_alphanumeric() || b"._:-".contains(&c));
    if ok {
        return Ok(());
    }
    Err(bad(
        "model_invalid",
        "model",
        "1 to 64 characters of [A-Za-z0-9._:-], starting with a letter or digit",
    ))
}

pub fn validate_effort(s: &str) -> Result<(), Refused> {
    if EFFORTS.contains(&s) {
        return Ok(());
    }
    Err(bad(
        "effort_invalid",
        "effort",
        "one of low, medium, high, xhigh, max",
    ))
}

/// The model passed at launch and its source: the declaration's, else the tool default.
pub fn assigned(d: Option<&Declaration>) -> (Option<String>, ModelSource) {
    match d {
        Some(d) => (Some(d.model.clone()), ModelSource::Role),
        None => (None, ModelSource::ToolDefault),
    }
}

/// The launch's effort, else the declaration's, else none.
pub fn effort_of(input: Option<&str>, d: Option<&Declaration>) -> Option<String> {
    input
        .map(String::from)
        .or_else(|| d.and_then(|d| d.effort.clone()))
}

fn bare(s: &str) -> &str {
    match (s.ends_with(']'), s.rfind('[')) {
        (true, Some(i)) => &s[..i],
        _ => s,
    }
}

/// `effective` is `assigned`, `claude-<assigned>`, or starts with `claude-<assigned>-`; a trailing
/// `[...]` suffix is ignored on both.
pub fn model_matches(assigned: &str, effective: &str) -> bool {
    let (a, e) = (bare(assigned), bare(effective));
    if a.is_empty() {
        return false;
    }
    let full = format!("claude-{a}");
    e == a || e == full || e.starts_with(&format!("{full}-"))
}

/// One alert per entry into the gap; leaving it re-arms (as `session::alert_transition`).
pub fn gap_alert(was: bool, now: bool) -> Option<Alert> {
    (now && !was).then_some(Alert::ModelGap)
}

/// A gap needs a model chosen by the role, a model read, and a mismatch (INV-ST38b-3). An old
/// session without a source counts when it stored a model.
pub fn gap(source: Option<ModelSource>, assigned: &str, effective: Option<&str>) -> bool {
    source != Some(ModelSource::ToolDefault)
        && !assigned.is_empty()
        && effective.is_some_and(|e| !model_matches(assigned, e))
}

#[cfg(test)]
mod tests {
    use super::ModelSource;

    #[test]
    fn the_launch_source_word() {
        assert_eq!(ModelSource::Launch.as_str(), "launch");
        assert_eq!(ModelSource::parse("launch"), Some(ModelSource::Launch));
    }
}
