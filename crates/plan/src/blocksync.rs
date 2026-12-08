//! The loop around `reconcile`: read, diff, write (ST-15a, `.ctdd/stories/ST-15a/`).

use alloc::vec::Vec;

use crate::agenda::{Agenda, AgendaError, Block};
use crate::reconcile::{Op, ReconcileError, reconcile};

/// What `apply` did. A later `sync` finishes whatever `stopped` left.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    pub done: Vec<Op>,
    /// Refused by the calendar (gone since the read, key already created): not retried.
    pub skipped: Vec<Op>,
    /// `Unreachable` or `CredentialsUnavailable`: the rest was not tried.
    pub stopped: Option<AgendaError>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SyncError {
    Agenda(AgendaError),
    Reconcile(ReconcileError),
}

/// Runs `ops` in order; stops on an outage, skips a refusal.
pub async fn apply(agenda: &dyn Agenda, ops: Vec<Op>) -> Applied {
    let mut out = Applied::default();
    for op in ops {
        let r = match &op {
            Op::Create(b) => agenda.create(b).await.map(drop),
            Op::Update { id, patch } => agenda.update(id, patch).await,
            Op::Delete { id } => agenda.delete(id).await,
        };
        match r {
            Ok(()) => out.done.push(op),
            Err(AgendaError::Refused) => out.skipped.push(op),
            Err(e) => {
                out.stopped = Some(e);
                break;
            }
        }
    }
    out
}

/// Reads the own blocks of `window`, reconciles with `wanted`, applies. Nothing is written when the
/// read or the rule fails. `wanted` must be drawn on a calendar that was really read, over whole days.
pub async fn sync(
    agenda: &dyn Agenda,
    window: (i64, i64),
    wanted: &[Block],
) -> Result<Applied, SyncError> {
    let own = agenda
        .own_blocks(window.0, window.1)
        .await
        .map_err(SyncError::Agenda)?;
    let ops = reconcile(window, wanted, &own).map_err(SyncError::Reconcile)?;
    Ok(apply(agenda, ops).await)
}
