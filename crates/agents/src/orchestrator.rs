//! Orchestrator per project: names, bounds, the thread merge (ST-50). Pure: no store, no tool.
//! Specs: `.ctdd/stories/ST-50/02_specs.md`; why: `docs/decisions/ST-50-orchestrator.md`.

use crate::key::{id, strip_control};
use crate::refusal::{
    NOT_ORCHESTRATOR, ORCHESTRATOR_EXISTS, PROJECT_INVALID, SAY_INVALID, USE_ORCHESTRATOR_START,
};
use crate::session::{Refused, State};
use crate::wake::{PushKind, push_text};

/// The role word of an orchestrator; only `agents.orchestrator.start` takes it.
pub const ROLE: &str = "orchestrator";
/// Prefix of the pseudo work item; reserved to the start.
pub const RESERVED: &str = "orch-";
pub const PROJECT_MAX: usize = 64;
pub const SAY_MAX: usize = 4000;
pub const DOING_MAX: usize = 140;
pub const THREAD_LAST: usize = 200;
const PROMPT_MAX: usize = 1000;
/// The label of the pilot's cross-project agent; no declared project can carry it (`:`).
pub const MY_AGENT: &str = "my:agent";
pub const CITES_MAX: usize = 5;
pub const CITE_ID_MAX: usize = 128;
pub const RELAY_MAX: usize = 900;

fn refused(id: &'static str, message: impl Into<String>) -> Refused {
    Refused {
        id,
        message: message.into(),
    }
}

/// Trimmed, 1 to `PROJECT_MAX` characters, no control character.
pub fn validate_project(raw: &str) -> Result<String, Refused> {
    let p = raw.trim();
    let n = p.chars().count();
    if n == 0 || n > PROJECT_MAX || p.chars().any(char::is_control) {
        return Err(refused(
            PROJECT_INVALID,
            "project: 1 to 64 characters, no control character",
        ));
    }
    Ok(p.to_string())
}

/// The pseudo work item of a project: `orch-` and 12 hex characters of its FNV-1a hash.
pub fn chantier_of(project: &str) -> String {
    format!("{RESERVED}{}", &id("", project)[..12])
}

/// A work item name only the start may use.
pub fn reserved(name: &str) -> bool {
    name.starts_with(RESERVED)
}

/// The plain launch refuses the role (`use_orchestrator_start`).
pub fn check_plain_role(role: &str) -> Result<(), Refused> {
    if role == ROLE {
        return Err(refused(
            USE_ORCHESTRATOR_START,
            "the role orchestrator is taken with agents.orchestrator.start",
        ));
    }
    Ok(())
}

/// What `say` stores: each part only when given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Say {
    pub text: Option<String>,
    pub doing: Option<String>,
}

/// At least one part; `text` 1 to `SAY_MAX` characters (lines kept), `doing` 1 to `DOING_MAX`
/// on one line. Control characters are removed first; one id for every failure.
pub fn validate_say(text: Option<&str>, doing: Option<&str>) -> Result<Say, Refused> {
    let bad = |what: &str| refused(SAY_INVALID, what.to_string());
    if text.is_none() && doing.is_none() {
        return Err(bad("text or doing is required"));
    }
    let text = match text {
        Some(t) => {
            let t = t
                .split('\n')
                .map(strip_control)
                .collect::<Vec<_>>()
                .join("\n");
            let n = t.chars().count();
            if n == 0 || n > SAY_MAX {
                return Err(bad("text: 1 to 4000 characters"));
            }
            Some(t)
        }
        None => None,
    };
    let doing = match doing {
        Some(d) => {
            let d = strip_control(&d.split_whitespace().collect::<Vec<_>>().join(" "));
            let n = d.chars().count();
            if n == 0 || n > DOING_MAX {
                return Err(bad("doing: 1 to 140 characters"));
            }
            Some(d)
        }
        None => None,
    };
    Ok(Say { text, doing })
}

/// The stored `doing` while the session lives, else empty.
pub fn doing_shown(state: State, stored: &str) -> String {
    if state.live() { stored } else { "" }.to_string()
}

const MY_AGENT_PROMPT: &str = "You are the pilot's agent: you belong to no project. The pilot's \
    messages reach you as `OpenArbitre: message from the pilot: ...`. Read the memory one scope at \
    a time: arbitre.memory.project.list, then arbitre.kg.search or arbitre.kg.read with project set to a project name, \
    global:employer or global:personal. Answer with agents.orchestrator.say (text, doing, cites as \
    <id>@<scope>, and at most one relay_project with relay_text). A relay is only a proposal the \
    pilot passes. Ask decisions through gestures; write no note; never merge and never authorize.";

/// The first instruction (RG-ST50-1.4; RG-ST71-1.2 for `MY_AGENT`).
pub fn prompt(project: &str) -> String {
    if project == MY_AGENT {
        return MY_AGENT_PROMPT.chars().take(PROMPT_MAX).collect();
    }
    let name: String = project.chars().filter(|c| !c.is_control()).collect();
    format!(
        "You are the orchestrator of the project {name}. The pilot's messages reach you as \
         `OpenArbitre: message from the pilot: ...`. Answer, and say what you are doing now, \
         with the action agents.orchestrator.say (text for the pilot, doing for one line of \
         activity). Ask the pilot for anything that needs a decision through gestures; never \
         merge and never authorize."
    )
    .chars()
    .take(PROMPT_MAX)
    .collect()
}

/// At most one non-released orchestrator per project: `existing` = `(session, state now)`.
pub fn check_unique(existing: &[(String, State)]) -> Result<(), Refused> {
    match existing.first() {
        Some((id, state)) => Err(refused(
            ORCHESTRATOR_EXISTS,
            format!(
                "{id} already orchestrates this project ({})",
                state.as_str()
            ),
        )),
        None => Ok(()),
    }
}

/// Only a proven orchestrator says (`not_orchestrator`).
pub fn not_orchestrator() -> Refused {
    refused(NOT_ORCHESTRATOR, "only the orchestrator of a project says")
}

/// The pilot's words, out of the line a push stores (`push_text`); the line whole when it does
/// not match.
pub fn pilot_text(stored: &str, push_id: &str) -> String {
    let empty = push_text(&PushKind::Pilot { text: "" }, push_id);
    let tail = format!(" [{push_id}]");
    let head = empty.strip_suffix(tail.as_str()).unwrap_or(&empty);
    stored
        .strip_prefix(head)
        .and_then(|s| s.strip_suffix(tail.as_str()))
        .unwrap_or(stored)
        .to_string()
}

/// Who wrote a thread message; the pilot sorts first on equal time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Pilot,
    Orchestrator,
}

/// One message of a thread (RG-ST50-3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Msg {
    pub at: u64,
    pub side: Side,
    pub id: String,
    pub session: String,
    pub text: String,
    pub state: String,
    pub attempts: u32,
    pub error: String,
    pub waiting_on: String,
}

/// Both sources merged by `(at, side, id)`, the last `THREAD_LAST` kept, oldest first.
pub fn thread(pilot: Vec<Msg>, chat: Vec<Msg>) -> Vec<Msg> {
    let mut all: Vec<Msg> = pilot.into_iter().chain(chat).collect();
    all.sort_by(|a, b| (a.at, a.side, &a.id).cmp(&(b.at, b.side, &b.id)));
    all.split_off(all.len().saturating_sub(THREAD_LAST))
}

/// At most `CITES_MAX` entries `<id>@<scope>` (RG-ST71-3.1), only with `text`; duplicates dropped.
pub fn validate_cites(cites: &[String], has_text: bool) -> Result<Vec<String>, Refused> {
    let bad = |what: &str| refused(SAY_INVALID, format!("cites: {what}"));
    if cites.is_empty() {
        return Ok(Vec::new());
    }
    if !has_text {
        return Err(bad("needs text"));
    }
    if cites.len() > CITES_MAX {
        return Err(bad("at most 5"));
    }
    let mut out: Vec<String> = Vec::new();
    for c in cites {
        if c.chars().any(char::is_control) || strip_control(c) != *c {
            return Err(bad("no control character"));
        }
        let Some((id, scope)) = split_cite(c) else {
            return Err(bad("each is <id>@<scope>"));
        };
        if id.chars().count() > CITE_ID_MAX || scope.chars().count() > PROJECT_MAX {
            return Err(bad("id 128 and scope 64 characters at most"));
        }
        if !out.contains(c) {
            out.push(c.clone());
        }
    }
    Ok(out)
}

/// A cite split at its first `@`; both parts non-empty.
pub fn split_cite(entry: &str) -> Option<(&str, &str)> {
    entry
        .split_once('@')
        .filter(|(id, scope)| !id.is_empty() && !scope.is_empty())
}

/// One proposed message for a project's orchestrator (RG-ST71-4.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relay {
    pub project: String,
    pub text: String,
}

/// Both parts or none; only my agent, with `text`; the text is one line of 1 to `RELAY_MAX`
/// characters (the push strips newlines, so the card must show one line).
pub fn validate_relay(
    project: Option<&str>,
    text: Option<&str>,
    has_text: bool,
    my_agent: bool,
) -> Result<Option<Relay>, Refused> {
    let bad = |what: &str| refused(SAY_INVALID, format!("relay: {what}"));
    let (project, text) = match (project, text) {
        (None, None) => return Ok(None),
        (Some(p), Some(t)) => (p, t),
        _ => return Err(bad("relay_project and relay_text go together")),
    };
    if !my_agent {
        return Err(bad("only my agent proposes a relay"));
    }
    if !has_text {
        return Err(bad("needs text"));
    }
    let project = validate_project(project).map_err(|e| bad(&e.message))?;
    if project == MY_AGENT {
        return Err(bad("project: not my agent"));
    }
    let text = strip_control(&text.split_whitespace().collect::<Vec<_>>().join(" "));
    let n = text.chars().count();
    if n == 0 || n > RELAY_MAX {
        return Err(bad("relay_text: 1 to 900 characters"));
    }
    Ok(Some(Relay { project, text }))
}

/// The pilot message a passed relay carries.
pub fn relay_body(text: &str) -> String {
    format!("via my agent: {text}")
}
