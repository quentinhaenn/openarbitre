//! Single-use run tickets (ST-141): the parent of `exec-envelope` writes one, the envelope redeems it.
//! Design and ceiling: `.ctdd/stories/ST-141/04_plan.md`. Skeleton: bodies are `todo!`.
#![allow(dead_code)]

use arbitre_core::{ActionError, ModuleStore, Store};

/// How long a ticket lives.
pub(super) const TTL_MS: u64 = 30_000;
/// Record category under module `agents`.
pub(super) const CATEGORY: &str = "exec_ticket";
/// Refusal id: missing, unknown, expired, spent or other-gesture ticket.
pub(super) const INVALID: &str = "exec_ticket_invalid";

/// What the envelope runs as: taken from the ticket, never from its own flags or environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ticket {
    pub gesture: String,
    pub pilot: bool,
    pub session: String,
    pub chantier: String,
    pub expires_at: u64,
}

/// `Ok` only for a present ticket made for `gesture` and live at `now` (`now < expires_at`).
pub(super) fn check(ticket: Option<&Ticket>, gesture: &str, now: u64) -> Result<(), ActionError> {
    todo!("ST-141: check")
}

/// Writes `ticket` under a random 32-hex id and returns the id.
pub(super) async fn issue<S: Store>(
    store: &ModuleStore<'_, S>,
    ticket: &Ticket,
) -> Result<String, ActionError> {
    todo!("ST-141: issue")
}

/// Reads ticket `id`, applies `check`, deletes it, returns it. A refusal keeps the ticket.
pub(super) async fn redeem<S: Store>(
    store: &ModuleStore<'_, S>,
    id: &str,
    gesture: &str,
    now: u64,
) -> Result<Ticket, ActionError> {
    todo!("ST-141: redeem")
}
