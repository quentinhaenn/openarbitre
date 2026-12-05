//! Current gesture, pinned question, announcement (ST-06 RG-ST06-4, 5).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};

use crate::stack::Ranked;

/// First item of the stack that is eligible (playable, not an open question). T-7, INV-ST06-11.
pub fn current<'a>(order: &'a [Ranked], eligible: &BTreeSet<String>) -> Option<&'a str> {
    order
        .iter()
        .find(|r| eligible.contains(&r.id))
        .map(|r| r.id.as_str())
}

/// First open question in stack order (Q2 (b)). T-7, INV-ST06-13.
pub fn pinned_question<'a>(order: &'a [Ranked], questions: &BTreeSet<String>) -> Option<&'a str> {
    current(order, questions)
}

/// First urgent open question other than the pinned one. T-7, RG-ST06-5.2.
pub fn urgent_question<'a>(
    order: &'a [Ranked],
    questions: &BTreeSet<String>,
    urgent: &BTreeSet<String>,
    pinned: Option<&str>,
) -> Option<&'a str> {
    order
        .iter()
        .find(|r| {
            questions.contains(&r.id) && urgent.contains(&r.id) && pinned != Some(r.id.as_str())
        })
        .map(|r| r.id.as_str())
}

/// What became of the gesture last shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    LeftStack,
    NotPlayable,
    Active,
}

#[derive(Debug, Clone, Copy)]
pub struct Before<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub urgent: bool,
    pub state: State,
}

#[derive(Debug, Clone, Copy)]
pub struct Now<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub urgent: bool,
}

/// The announcement sentence, or `None` (RG-ST06-5.3). T-7, PROP-ST06-3.
pub fn announce(before: Option<Before<'_>>, now: Option<Now<'_>>) -> Option<String> {
    let b = before?;
    if now.is_some_and(|n| n.id == b.id) {
        return None;
    }
    let was = clean(b.title);
    let reason = match (now, b.state) {
        (Some(n), _) if n.urgent && !b.urgent => "it is marked urgent".to_string(),
        (_, State::Closed) => format!("\"{was}\" is closed"),
        (_, State::LeftStack) => format!("\"{was}\" left your stack"),
        (_, State::NotPlayable) => format!("\"{was}\" is no longer playable"),
        (_, State::Active) => "the order changed".to_string(),
    };
    let now_part = match now {
        Some(n) => format!("\"{}\" is now first", clean(n.title)),
        None => "nothing is playable now".to_string(),
    };
    Some(format!(
        "the current gesture changed: \"{was}\" was first; {now_part} because {reason}"
    ))
}

/// A title on one line: control characters become spaces (a title cannot forge a key).
fn clean(title: &str) -> String {
    title
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
