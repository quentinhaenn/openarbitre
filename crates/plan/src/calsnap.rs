//! Calendar snapshot (ST-180): the stored events a read answers from. Record
//! `plan/snapshot/calendar`; the fetcher is `wiring/calendar_snapshot.rs`.

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{Clock, Context, Store};

use crate::agenda::{Agenda, AgendaError, Event};

/// Record category and id of the one merged snapshot (both environments).
pub const CATEGORY: &str = "snapshot";
pub const KEY: &str = "calendar";

/// Canonical JSON of the `Event` fields only.
pub fn encode(_events: &[Event]) -> String {
    todo!("ST-180 T-1")
}

/// Inverse of `encode`; `None` when the text is not one.
pub fn decode(_body: &str) -> Option<Vec<Event>> {
    todo!("ST-180 T-1")
}

/// `[start, end)` ms refreshed: local midnight yesterday to local midnight 15 days on.
pub fn window(_clock: &dyn Clock) -> Option<(i64, i64)> {
    todo!("ST-180 T-1")
}

/// Events overlapping `[from, to)`: the live read for a plain agenda, else the stored snapshot
/// (`AgendaError::Empty` when absent, of other accounts or unreadable). Never calls `events` on a
/// snapshotted agenda.
pub(crate) async fn events<S: Store>(
    _ctx: &Context<'_, S>,
    _agenda: &dyn Agenda,
    _from: i64,
    _to: i64,
) -> Result<Vec<Event>, AgendaError> {
    todo!("ST-180 T-2")
}
