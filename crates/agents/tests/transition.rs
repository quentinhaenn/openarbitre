//! ST-208 T-1: the W table as data (RG-208-11, 14, 15). Red until phase 7.

use anvil_agents::chantier::{Chantier, End, builtin_light};
use anvil_agents::refusal::*;
use anvil_agents::transition::{At, Cell, Kind, all, at_of, cell};

/// `sheet` in progress.
fn in_progress() -> Chantier {
    Chantier::create(&builtin_light(), "system", 1)
}

/// `sheet` handed over.
fn to_validate() -> Chantier {
    in_progress().submit("planner", "s-1", 2).unwrap().next
}

/// Every phase validated.
fn all_validated() -> Chantier {
    let mut c = in_progress();
    for role in ["planner", "codeur", "reviewer"] {
        c = c.submit(role, "s-1", 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c
}

fn ended() -> Chantier {
    all_validated().finish(End::Ended, "system", 9)
}

const KINDS: [Kind; 10] = [
    Kind::Submit,
    Kind::Validate,
    Kind::Resume,
    Kind::Back,
    Kind::Reopen,
    Kind::Amend,
    Kind::Rebind,
    Kind::End,
    Kind::Abandon,
    Kind::Launch,
];

#[test]
fn at_of_reads_the_row_of_the_record() {
    assert_eq!(at_of(&in_progress()), At::InProgress);
    assert_eq!(at_of(&to_validate()), At::ToValidate);
    assert_eq!(at_of(&all_validated()), At::AllValidated);
    assert_eq!(at_of(&ended()), At::Final);
}

#[test]
fn launch_on_to_validate_is_phase_waiting() {
    assert_eq!(
        cell(At::ToValidate, Kind::Launch),
        Cell::Refuse(PHASE_WAITING)
    );
    assert_eq!(cell(At::InProgress, Kind::Launch), Cell::Ok);
    assert_eq!(
        cell(At::AllValidated, Kind::Launch),
        Cell::Refuse(PHASE_ROLE_REFUSED)
    );
}

#[test]
fn final_row_keeps_chantier_ended_and_session_fenced() {
    assert_eq!(cell(At::Final, Kind::Submit), Cell::Refuse(SESSION_FENCED));
    for k in KINDS.into_iter().filter(|k| *k != Kind::Submit) {
        assert_eq!(cell(At::Final, k), Cell::Refuse(CHANTIER_ENDED), "{k:?}");
    }
}

#[test]
fn end_on_all_validated_is_ok() {
    assert_eq!(cell(At::AllValidated, Kind::End), Cell::Ok);
    assert_eq!(cell(At::ToValidate, Kind::End), Cell::Ok);
    assert_eq!(cell(At::InProgress, Kind::End), Cell::Ok);
}

#[test]
fn rebind_on_in_progress_is_refused() {
    let no = Cell::Refuse(PHASE_TRANSITION_REFUSED);
    assert_eq!(cell(At::InProgress, Kind::Rebind), no);
    assert_eq!(cell(At::ToValidate, Kind::Rebind), no);
    assert_eq!(cell(At::AllValidated, Kind::Rebind), Cell::Ok);
}

/// RG-208-11 read literally (`Back` is `back-q`, admitted on `to_validate` only: RG-208-12).
#[test]
fn table_cells_match_rg_208_11() {
    use Cell::{Ok as O, Refuse as R};
    let ptr = R(PHASE_TRANSITION_REFUSED);
    let rows: [(At, [Cell; 10]); 4] = [
        (At::InProgress, [O, ptr, O, ptr, O, O, ptr, O, O, O]),
        (
            At::ToValidate,
            [ptr, O, O, O, O, O, ptr, O, O, R(PHASE_WAITING)],
        ),
        (
            At::AllValidated,
            [ptr, ptr, ptr, ptr, O, O, O, O, O, R(PHASE_ROLE_REFUSED)],
        ),
        (
            At::Final,
            [
                R(SESSION_FENCED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
                R(CHANTIER_ENDED),
            ],
        ),
    ];
    for (at, cells) in rows {
        for (k, want) in KINDS.into_iter().zip(cells) {
            assert_eq!(cell(at, k), want, "{at:?} x {k:?}");
        }
    }
}

#[test]
fn all_yields_the_cells_of_cell_for_every_pair() {
    let rows: Vec<_> = all().collect();
    assert!(!rows.is_empty());
    for (at, k, c) in rows {
        assert_eq!(cell(at, k), c, "{at:?} x {k:?}");
    }
}
