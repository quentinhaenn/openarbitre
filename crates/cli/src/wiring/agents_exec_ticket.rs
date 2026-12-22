//! Single-use run tickets (ST-141): the parent of `exec-envelope` writes one, the envelope redeems it.
//! Design and ceiling: `.ctdd/stories/ST-141/04_plan.md`.

// ponytail: the same Unix user can still write the store directly; Touch ID is the only real boundary.
use anvil_core::{ActionError, Change, ModuleStore, Principal, Status, Store};

use crate::store::{map_apply, map_store};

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
    /// The caller's work item, as `exec::Caller::item`.
    pub item: String,
    pub proven: bool,
    pub expires_at: u64,
}

/// The ticket of a run by `principal`: pilot and session from the call, never the process env.
pub(super) fn for_call(principal: &Principal, gesture: &str, chantier: &str, now: u64) -> Ticket {
    Ticket {
        gesture: gesture.into(),
        pilot: matches!(principal, Principal::Pilot),
        session: principal.session().unwrap_or_default().into(),
        chantier: chantier.into(),
        item: String::new(),
        proven: false,
        expires_at: now + TTL_MS,
    }
}

/// `Ok` only for a present ticket made for `gesture` and live at `now` (`now < expires_at`).
pub(super) fn check(ticket: Option<&Ticket>, gesture: &str, now: u64) -> Result<(), ActionError> {
    match ticket {
        Some(t) if t.gesture == gesture && now < t.expires_at => Ok(()),
        _ => Err(ActionError::refusal(INVALID, "the run ticket is not valid")),
    }
}

/// Writes `ticket` under a random 32-hex id and returns the id.
pub(super) async fn issue<S: Store>(
    store: &ModuleStore<'_, S>,
    ticket: &Ticket,
) -> Result<String, ActionError> {
    let id = super::session::random_hex(16)?;
    let fields = vec![
        ("gesture", ticket.gesture.clone()),
        ("pilot", ticket.pilot.to_string()),
        ("session", ticket.session.clone()),
        ("chantier", ticket.chantier.clone()),
        ("item", ticket.item.clone()),
        ("proven", ticket.proven.to_string()),
        ("expires_at", ticket.expires_at.to_string()),
    ];
    store
        .apply(&super::record(CATEGORY, &id, fields))
        .await
        .map_err(map_apply)?;
    Ok(id)
}

/// Reads ticket `id`, applies `check`, deletes it, returns it. A refusal keeps the ticket.
// ponytail: read then delete, not one atomic compare-and-delete; `agents.take`'s lock absorbs a race.
pub(super) async fn redeem<S: Store>(
    store: &ModuleStore<'_, S>,
    id: &str,
    gesture: &str,
    now: u64,
) -> Result<Ticket, ActionError> {
    let state = store.state(CATEGORY, id).await.map_err(map_store)?;
    let ticket = state.filter(|s| s.status == Status::Present).and_then(|s| {
        Some(Ticket {
            gesture: s.text("gesture")?,
            pilot: s.text("pilot")? == "true",
            session: s.text("session")?,
            chantier: s.text("chantier")?,
            item: s.text("item")?,
            proven: s.text("proven")? == "true",
            expires_at: s.text("expires_at")?.parse().ok()?,
        })
    });
    check(ticket.as_ref(), gesture, now)?;
    let gone = vec![(CATEGORY.to_string(), id.to_string(), Change::Delete)];
    store.apply(&gone).await.map_err(map_apply)?;
    Ok(ticket.expect("checked"))
}
