//! The W table (ST-208 RG-208-11) as data: one source for `apply`, `submit_as`, the generated
//! test and `laws/cycle.law`.

use crate::chantier::{Chantier, End, State};
use crate::refusal::{
    CHANTIER_ENDED, PHASE_ROLE_REFUSED, PHASE_TRANSITION_REFUSED, PHASE_WAITING, SESSION_FENCED,
};

/// Where a work item stands (rows of the table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordRow {
    InProgress,
    ToValidate,
    AllValidated,
    Final,
}

/// Which move is asked (columns of the table). `Back` is `back-<q>`, `Reopen` is `reopen-<q>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Submit,
    Validate,
    Resume,
    Back,
    Reopen,
    Amend,
    Rebind,
    End,
    Abandon,
    Launch,
    /// ST-252 RG-252-1: the pilot grants or withdraws the delegation.
    Delegate,
}

/// `Ok` is "admitted at the table level": the guards of the cell (idle, `q` reached, `end_for`)
/// stay in the transition. `Refuse` carries the refusal id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Ok,
    Refuse(&'static str),
}

pub fn at_of(c: &Chantier) -> RecordRow {
    if c.end != End::None {
        return RecordRow::Final;
    }
    match c.current().map(|i| c.phases[i].state) {
        None => RecordRow::AllValidated,
        Some(State::ToValidate) => RecordRow::ToValidate,
        Some(_) => RecordRow::InProgress,
    }
}

/// Exhaustive `match` on `(RecordRow, Kind)`: a missing pair does not compile.
pub fn cell(at: RecordRow, k: Kind) -> Cell {
    use Cell::{Ok, Refuse};
    use Kind::*;
    let no = Refuse(PHASE_TRANSITION_REFUSED);
    match (at, k) {
        (RecordRow::Final, Submit) => Refuse(SESSION_FENCED),
        (RecordRow::Final, _) => Refuse(CHANTIER_ENDED),
        (RecordRow::InProgress, Validate | Back | Rebind | Delegate) => no,
        (RecordRow::InProgress, _) => Ok,
        (RecordRow::ToValidate, Submit | Rebind | Delegate) => no,
        (RecordRow::ToValidate, Launch) => Refuse(PHASE_WAITING),
        (RecordRow::ToValidate, _) => Ok,
        (RecordRow::AllValidated, Submit | Validate | Resume | Back | Delegate) => no,
        (RecordRow::AllValidated, Launch) => Refuse(PHASE_ROLE_REFUSED),
        (RecordRow::AllValidated, _) => Ok,
    }
}

/// The 4 x 11 triples, in row-major order.
pub fn all() -> impl Iterator<Item = (RecordRow, Kind, Cell)> {
    use Kind::*;
    const ROWS: [RecordRow; 4] = [
        RecordRow::InProgress,
        RecordRow::ToValidate,
        RecordRow::AllValidated,
        RecordRow::Final,
    ];
    const KINDS: [Kind; 11] = [
        Submit, Validate, Resume, Back, Reopen, Amend, Rebind, End, Abandon, Launch, Delegate,
    ];
    ROWS.into_iter()
        .flat_map(|r| KINDS.into_iter().map(move |k| (r, k, cell(r, k))))
}
