//! Report points and framing questions: identity and ids (ST-33 RG-ST33-2.1 to 2.3).

use crate::gesture::decision_form;
use crate::key::{canonical, id, strip_control, text};
use crate::refusal::{FORM_INVALID, Refusal};

/// One report point: `identity` is its key, else its normalized title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub identity: String,
    pub title: String,
}

/// Trim, lowercase, collapse whitespace, control characters removed.
pub fn normalize_title(t: &str) -> String {
    let spaced: String = t
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    strip_control(&spaced)
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `KEY=TITLE` (a key has no whitespace) or a bare title.
pub fn parse_point(raw: &str) -> Result<Point, Refusal> {
    let (key, title) = match raw.split_once('=') {
        Some((k, t)) if !k.is_empty() && !k.contains(char::is_whitespace) => (k, t),
        _ => ("", raw),
    };
    let key = strip_control(key);
    let by_title = normalize_title(title);
    let title = strip_control(title).trim().to_string();
    let title = if title.is_empty() { key.clone() } else { title };
    if title.is_empty() {
        return Err(Refusal::new(FORM_INVALID, "point", "neither key nor title"));
    }
    let identity = if key.is_empty() { by_title } else { key };
    Ok(Point { identity, title })
}

/// Item id of a point: only the chantier and the identity (never session, tool or time).
pub fn point_id(chantier: &str, identity: &str) -> String {
    id(
        "p-",
        &canonical(vec![
            ("chantier", text(chantier)),
            ("identity", text(identity)),
        ]),
    )
}

/// Parent of the framing questions of `(chantier, phase)`.
pub fn batch_id(chantier: &str, phase: &str) -> String {
    id(
        "p-",
        &canonical(vec![("batch", text(chantier)), ("phase", text(phase))]),
    )
}

pub fn question_id(chantier: &str, phase: &str, question: &str) -> String {
    id(
        "p-",
        &canonical(vec![
            ("chantier", text(chantier)),
            ("phase", text(phase)),
            ("question", text(&normalize_title(question))),
        ]),
    )
}

/// `QUESTION|a=text|b=text`: the question and its options, validated as a decision.
pub fn parse_question(raw: &str) -> Result<(String, Vec<(String, String)>), Refusal> {
    let mut parts = raw.split('|').map(str::to_string);
    let question = parts.next().unwrap_or_default();
    decision_form(&question, &parts.collect::<Vec<_>>())
}
