//! A result the pilot asked for: awaited, ready, closed (ST-224 RG-224-1, 2, 5, 6, 8). Pure rules;
//! the store and the callers are in `crates/cli/src/wiring/agents_result.rs`.

use crate::chantier::word;
use crate::key::invisible;
use crate::refusal::{
    RESULT_CLOSED, RESULT_INVALID, RESULT_NOT_AWAITED, RESULT_UNKNOWN, REV_STALE, Refusal,
};
use crate::session::valid_name;

/// Results not closed a project may hold (RG-224-7).
pub const OPEN_MAX: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Awaited,
    Ready,
    Closed,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Awaited => "awaited",
            State::Ready => "ready",
            State::Closed => "closed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [State::Awaited, State::Ready, State::Closed]
            .into_iter()
            .find(|x| x.as_str() == s)
    }
}

/// What a delivery says; equal contents are one delivery (RG-224-2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    pub result: String,
    /// `<kind>:<locator>` (RG-224-6).
    pub place: String,
    /// Empty when no decision is expected.
    pub decision: String,
}

/// One stored result. Times in ms, 0 when it has not happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub what: String,
    /// Work item, may be empty.
    pub chantier: String,
    pub asked_by: String,
    pub asked_at: u64,
    pub state: State,
    pub rev: u64,
    pub content: Content,
    pub ready_by: String,
    pub ready_at: u64,
    pub closed_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Await { what: String, chantier: String },
    Deliver(Content),
    Close { rev: u64 },
}

/// The row after `event` sent by `by` at `now`, `None` when it changes nothing (RG-224-2).
/// The texts of `event` are checked first (RG-224-5).
pub fn step(row: Option<&Row>, event: &Event, by: &str, now: u64) -> Result<Option<Row>, Refusal> {
    check_texts(event)?;
    let no = |id, why: &str| Err(Refusal::new(id, "key", why));
    let not_awaited = "nobody recorded this request: call agents.result.await with this key, \
                       then deliver again";
    let Some(row) = row else {
        return match event {
            Event::Await { what, chantier } => Ok(Some(Row {
                what: what.clone(),
                chantier: chantier.clone(),
                asked_by: by.into(),
                asked_at: now,
                state: State::Awaited,
                rev: 0,
                content: Content::default(),
                ready_by: String::new(),
                ready_at: 0,
                closed_at: 0,
            })),
            Event::Deliver(_) => no(RESULT_NOT_AWAITED, not_awaited),
            Event::Close { .. } => no(RESULT_UNKNOWN, "not a result"),
        };
    };
    match event {
        Event::Await { what, .. } => match row.state {
            State::Awaited if *what != row.what => Ok(Some(Row {
                what: what.clone(),
                asked_by: by.into(),
                ..row.clone()
            })),
            State::Awaited | State::Ready => Ok(None),
            State::Closed => no(RESULT_CLOSED, "closed by the pilot: use a new key"),
        },
        Event::Deliver(content) => {
            let mut content = content.clone();
            if content.decision.trim().is_empty() {
                content.decision.clear();
            }
            if row.state == State::Closed && row.rev == 0 {
                no(RESULT_NOT_AWAITED, not_awaited)
            } else if row.state != State::Awaited && content == row.content {
                Ok(None)
            } else {
                Ok(Some(Row {
                    state: State::Ready,
                    rev: row.rev + 1,
                    content,
                    ready_by: by.into(),
                    ready_at: now,
                    closed_at: 0,
                    ..row.clone()
                }))
            }
        }
        Event::Close { .. } if row.state == State::Closed => Ok(None),
        Event::Close { rev } if *rev != row.rev => Err(Refusal::new(
            REV_STALE,
            "rev",
            "the result changed since it was read",
        )),
        Event::Close { .. } => Ok(Some(Row {
            state: State::Closed,
            closed_at: now,
            ..row.clone()
        })),
    }
}

fn invalid(field: &str, why: &str) -> Refusal {
    Refusal::new(RESULT_INVALID, field, why)
}

/// At most `max` characters, none hidden; line feeds only where `breaks`.
fn plain(field: &str, s: &str, max: usize, breaks: bool) -> Result<(), Refusal> {
    let hidden = |c: char| invisible(c) || (c.is_control() && !(breaks && c == '\n'));
    if s.chars().count() > max || s.chars().any(hidden) {
        return Err(invalid(
            field,
            "too long, or a control or invisible character",
        ));
    }
    Ok(())
}

fn check_texts(event: &Event) -> Result<(), Refusal> {
    match event {
        Event::Await { what, chantier } => {
            plain("what", what, 200, false)?;
            if what.trim().is_empty() {
                return Err(invalid("what", "empty"));
            }
            if !chantier.is_empty() && !word(chantier) {
                return Err(invalid("chantier", "[a-z0-9-], 32 characters at most"));
            }
        }
        Event::Deliver(c) => {
            plain("result", &c.result, 600, true)?;
            if c.result.trim().is_empty() || c.result.split('\n').count() > 3 {
                return Err(invalid("result", "empty, or more than three lines"));
            }
            plain("where", &c.place, 500, false)?;
            if !is_place(&c.place) {
                return Err(invalid(
                    "where",
                    "review:<owner/repo#n>, chantier:<name> or file:</absolute/path>",
                ));
            }
            plain("decision", &c.decision, 200, false)?;
        }
        Event::Close { .. } => {}
    }
    Ok(())
}

/// The shape of a place (RG-224-6).
fn is_place(s: &str) -> bool {
    let part = |p: &str| {
        !matches!(p, "" | "." | "..")
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    match s.split_once(':') {
        Some(("review", l)) => l.split_once('#').is_some_and(|(repo, n)| {
            repo.split_once('/')
                .is_some_and(|(o, r)| part(o) && part(r))
                && n.bytes().all(|b| b.is_ascii_digit())
                && !n.starts_with('0')
                && n.parse::<u64>().is_ok()
        }),
        Some(("chantier", name)) => word(name),
        Some(("file", path)) => path.starts_with('/') && path.split('/').all(|p| p != ".."),
        _ => false,
    }
}

/// `[a-z0-9-]`, 1 to 64 characters (RG-224-5).
pub fn check_key(key: &str) -> Result<(), Refusal> {
    if key.len() > 64 || !valid_name(key) {
        return Err(invalid("key", "[a-z0-9-], 1 to 64 characters"));
    }
    Ok(())
}

/// Ready, newest first, then awaited, oldest first; closed ones leave (RG-224-8). `key` orders ties.
pub fn listed<K: Ord>(mut rows: Vec<(K, Row)>) -> Vec<(K, Row)> {
    let rank = |r: &Row| match r.state {
        State::Ready => (0, u64::MAX - r.ready_at),
        _ => (1, r.asked_at),
    };
    rows.retain(|(_, r)| r.state != State::Closed);
    rows.sort_by(|(a, x), (b, y)| rank(x).cmp(&rank(y)).then_with(|| a.cmp(b)));
    rows
}
