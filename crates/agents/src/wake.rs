//! Resume and push rules (ST-38b RG-ST38b-2.2, 3.4 to 3.6). Pure: no store, no tool, no clock
//! (`now` is an argument). Why: `docs/decisions/ST-38b-resume-push.md`.

use crate::key::strip_control;
use crate::launcher::Capability;
use crate::session::{Refused, State};

/// Constants of the push (`arbitrations.md` M1): not settings.
pub const D_PUSH_MS: u64 = 600_000;
pub const K_TRIES: u32 = 5;
pub const MSG_MAX: usize = 1000;
pub const NOTE_MAX: usize = 500;
/// A poll leaves a session alone this long after a resume reserved it.
pub const RESUMING_MS: u64 = 120_000;

fn refused(id: &'static str, message: &str) -> Refused {
    Refused {
        id,
        message: message.into(),
    }
}

/// Steps 2 to 4 of RG-ST38b-2.2: the tool can resume, the session is not running, a reference
/// exists. `unknown` counts as running: the tool would start a copy beside it.
pub fn check_resume(state: State, has_ref: bool, caps: &[Capability]) -> Result<(), Refused> {
    if !caps.contains(&Capability::Resume) {
        return Err(refused(
            "launcher_cannot_resume",
            "this tool cannot resume sessions",
        ));
    }
    if state.live() {
        let hint = if state == State::Unknown {
            "its state is not known; wait for the next poll"
        } else {
            "stop it first with agents.session.stop"
        };
        return Err(Refused {
            id: "session_running",
            message: format!("the session is {}: {hint}", state.as_str()),
        });
    }
    if !has_ref {
        return Err(refused(
            "session_no_reference",
            "the session has no tool reference to resume",
        ));
    }
    Ok(())
}

/// A text to send: control characters stripped, 1 to `MSG_MAX` characters; `no_dash` refuses a
/// leading `-` (a prompt could be read as a flag).
pub fn clean_text(raw: &str, id: &'static str, no_dash: bool) -> Result<String, Refused> {
    let t = strip_control(raw);
    let n = t.chars().count();
    if n == 0 || n > MSG_MAX {
        return Err(refused(id, "1 to 1000 characters"));
    }
    if no_dash && t.starts_with('-') {
        return Err(refused(id, "must not start with -"));
    }
    Ok(t)
}

/// True while the stamp of a resume is younger than `RESUMING_MS`.
pub fn resuming(stamp: Option<u64>, now: u64) -> bool {
    stamp.is_some_and(|at| now.saturating_sub(at) < RESUMING_MS)
}

/// What a push says, before the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushKind<'a> {
    Authorized {
        gesture: &'a str,
        next: &'a str,
    },
    Answered {
        gesture: &'a str,
        option: &'a str,
        label: &'a str,
    },
    SentBack {
        gesture: &'a str,
        note: &'a str,
    },
    Pilot {
        text: &'a str,
    },
    /// Closing push of an accepted `submit` (ST-208 RG-208-23).
    Handover,
    /// A continuation push of a run that ended without handing over (ST-252 RG-252-8).
    Continue {
        end: &'a str,
    },
}

impl PushKind<'_> {
    pub fn word(&self) -> &'static str {
        match self {
            PushKind::Authorized { .. } => "authorized",
            PushKind::Answered { .. } => "answered",
            PushKind::SentBack { .. } => "sent_back",
            PushKind::Pilot { .. } => "pilot",
            PushKind::Handover => "handover",
            PushKind::Continue { .. } => "continue",
        }
    }
}

/// One line, `Anvil:` first, ending `[key]`, at most `MSG_MAX` characters (the body is cut,
/// never the key). Control characters stripped.
pub fn push_text(kind: &PushKind, key: &str) -> String {
    let cut = |s: &str, n: usize| strip_control(s).chars().take(n).collect::<String>();
    let body = match kind {
        PushKind::Authorized { gesture, next } => format!(
            "the pilot gave the go on gesture {gesture}. {}",
            cut(next, MSG_MAX)
        ),
        PushKind::Answered {
            gesture,
            option,
            label,
        } => format!(
            "the pilot chose option {} ({}) on gesture {gesture}.",
            cut(option, 8),
            cut(label, NOTE_MAX)
        ),
        PushKind::SentBack { gesture, note } => format!(
            "the pilot sent gesture {gesture} back: {}.",
            cut(note, NOTE_MAX)
        ),
        PushKind::Pilot { text } => format!("message from the pilot: {}", cut(text, MSG_MAX)),
        PushKind::Handover => "handed over; stop".to_string(),
        // RG-252-8: the run ended without handing over; commit, then submit with a verdict
        PushKind::Continue { end } => format!(
            "the run ended {end}: commit your work, then hand over with agents.chantier.submit (verdict and note)"
        ),
    };
    let head = "Anvil: ";
    let tail = format!(" [{key}]");
    let room = MSG_MAX.saturating_sub(head.chars().count() + tail.chars().count());
    let body: String = strip_control(&body).chars().take(room).collect();
    format!("{head}{body}{tail}")
}

/// What one tick does with the oldest pending push (RG-ST38b-3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Wake,
    StopThenWake,
    Wait(State),
}

pub fn plan_delivery(state: State) -> Delivery {
    match state {
        State::Stopped => Delivery::Wake,
        State::Inactive => Delivery::StopThenWake,
        other => Delivery::Wait(other),
    }
}

/// After a failed delivery: the push fails at `K_TRIES` attempts.
pub fn failed_now(attempts: u32) -> bool {
    attempts >= K_TRIES
}

/// A pending push older than `D_PUSH_MS` raises its alert once.
pub fn undelivered(created_at: u64, now: u64, alerted: bool) -> bool {
    !alerted && now.saturating_sub(created_at) >= D_PUSH_MS
}
