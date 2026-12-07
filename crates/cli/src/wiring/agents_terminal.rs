//! Terminals: the pilot's actions that say what may run (`open`) and record the facts (`open`,
//! `close`). The pty and the process are `serve`'s (`serve/terminal.rs`). Specs and decisions:
//! `.ctdd/stories/ST-51/`, `docs/decisions/ST-51-terminals.md`.

use arbitre_agents::session::State;
use arbitre_core::{ActionDescriptor, Status};

use super::session::{random_hex, recs_now, refuse};
use super::*;

pub const OPEN: &str = "agents.terminal.open";
pub const CLOSE: &str = "agents.terminal.close";

const TERMINAL: &str = "terminal";
/// Reasons a terminal ends (RG-ST51-1.3); anything else is refused.
pub const REASONS: [&str; 6] = ["closed", "exited", "window", "idle", "shutdown", "failed"];

pub fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |a: ActionDescriptor| ActionDescriptor {
        pilot_only: true,
        ..a
    };
    vec![
        pilot(mutating(action(
            OPEN,
            "Says what opens a live session in a terminal and records the opening.",
            vec![named("session", "Session id.")],
            vec![
                word("terminal", "Terminal id, 32 hex characters.", true),
                word("session", "Session id.", true),
                word("program", "The program to run.", true),
                lines("args", "Its arguments."),
                word("cwd", "The session's working copy.", true),
            ],
        ))),
        pilot(mutating(action(
            CLOSE,
            "Records the end of a terminal.",
            vec![
                named("terminal", "Terminal id."),
                named(
                    "reason",
                    "closed, exited, window, idle, shutdown or failed.",
                ),
            ],
            vec![word("result", "closed.", true)],
        ))),
    ]
}

/// A terminal opens on a live session (`active`, `waiting_permission`, `inactive`) whose launcher
/// can attach and whose tool reference is not an option (RG-ST51-1.1).
pub(super) fn attach_ok(
    state: State,
    attach_offered: bool,
    tool_ref: Option<&str>,
) -> Result<(), String> {
    if !matches!(
        state,
        State::Active | State::WaitingPermission | State::Inactive
    ) {
        return Err(format!("the session is {}", state.as_str()));
    }
    if !attach_offered {
        return Err("this tool cannot be entered".into());
    }
    match tool_ref {
        Some(r) if !r.is_empty() && !r.starts_with('-') => Ok(()),
        _ => Err("the session has no usable tool reference".into()),
    }
}

/// 32 lowercase hex characters: what `open` hands out.
pub fn terminal_id_ok(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn invalid(why: impl Into<String>) -> ActionError {
    refuse("terminal_session_invalid", why)
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// RG-ST51-1.1 (3): the session is checked, the record written, `serve` told what to run.
    pub(super) async fn terminal_open<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = input_text(input, "session").unwrap_or_default();
        let data = self.data()?;
        let all = recs_now(&ctx.store, &data, ctx.clock.now()).await?;
        let (rec, state) = all
            .into_iter()
            .find(|(r, _)| r.id == id && !r.released)
            .ok_or_else(|| invalid(format!("{id} is not a started session")))?;
        let command = rec
            .tool_ref
            .as_deref()
            .and_then(|t| self.launcher.attach(t));
        attach_ok(state, command.is_some(), rec.tool_ref.as_deref()).map_err(invalid)?;
        let (program, args) = command.expect("attach_ok checked the command");
        let terminal = random_hex(16)?;
        let now = ctx.clock.now();
        let w = record(
            TERMINAL,
            &terminal,
            vec![("session", rec.id.clone()), ("opened_at", now.to_string())],
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("terminal", Value::Str(terminal)),
            ("session", Value::Str(rec.id)),
            ("program", Value::Str(program)),
            (
                "args",
                Value::List(args.into_iter().map(Value::Str).collect()),
            ),
            ("cwd", Value::Str(rec.copy)),
        ]))
    }

    /// RG-ST51-1.3: the end is a record; only a terminal that is open can end, once.
    pub(super) async fn terminal_close<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = input_text(input, "terminal").unwrap_or_default();
        let reason = input_text(input, "reason").unwrap_or_default();
        let unknown = || refuse("terminal_unknown", format!("{id} is not an open terminal"));
        if !terminal_id_ok(id) {
            return Err(unknown());
        }
        if !REASONS.contains(&reason) {
            let all = REASONS.join(", ");
            return Err(ActionError::usage(
                "input_invalid",
                format!("reason is one of {all}"),
            ));
        }
        let st = ctx.store.state(TERMINAL, id).await.map_err(map_store)?;
        let open = st
            .as_ref()
            .is_some_and(|s| s.status == Status::Present && s.text("closed_at").is_none());
        if !open {
            return Err(unknown());
        }
        let now = ctx.clock.now();
        let w = record(
            TERMINAL,
            id,
            vec![("closed_at", now.to_string()), ("reason", reason.into())],
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([("result", Value::Str("closed".into()))]))
    }
}

#[cfg(test)]
#[path = "agents_terminal_tests.rs"]
mod tests;
