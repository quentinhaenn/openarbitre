//! The W table (ST-208 RG-208-11) as data: one source for `apply`, `submit_as`, the generated
//! test and `laws/cycle.law`. Skeleton: bodies in phase 7.

use crate::chantier::Chantier;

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
}

/// `Ok` is "admitted at the table level": the guards of the cell (idle, `q` reached, `end_for`)
/// stay in the transition. `Refuse` carries the refusal id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Ok,
    Refuse(&'static str),
}

pub fn at_of(_c: &Chantier) -> RecordRow {
    todo!("ST-208 T-1")
}

/// Exhaustive `match` on `(RecordRow, Kind)`: a missing pair does not compile.
pub fn cell(_at: RecordRow, _k: Kind) -> Cell {
    todo!("ST-208 T-1")
}

/// The 4 x 10 triples, in row-major order.
#[allow(unreachable_code, clippy::diverging_sub_expression)]
pub fn all() -> impl Iterator<Item = (RecordRow, Kind, Cell)> {
    let rows: std::vec::IntoIter<(RecordRow, Kind, Cell)> = todo!("ST-208 T-1");
    rows
}
