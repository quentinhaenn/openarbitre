//! ST-208 T-1: the W table as data (RG-208-11, 14, 15). Red until phase 7.

use anvil_agents::chantier::{Chantier, End, builtin_light};
use anvil_agents::refusal::*;
use anvil_agents::transition::{Cell, Kind, RecordRow, all, at_of, cell};
use anvil_ctdd::rt::{case, when};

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
    assert_eq!(at_of(&in_progress()), RecordRow::InProgress);
    assert_eq!(at_of(&to_validate()), RecordRow::ToValidate);
    assert_eq!(at_of(&all_validated()), RecordRow::AllValidated);
    assert_eq!(at_of(&ended()), RecordRow::Final);
}

#[test]
fn launch_on_to_validate_is_phase_waiting() {
    assert_eq!(
        cell(RecordRow::ToValidate, Kind::Launch),
        Cell::Refuse(PHASE_WAITING)
    );
    assert_eq!(cell(RecordRow::InProgress, Kind::Launch), Cell::Ok);
    assert_eq!(
        cell(RecordRow::AllValidated, Kind::Launch),
        Cell::Refuse(PHASE_ROLE_REFUSED)
    );
}

#[test]
fn final_row_keeps_chantier_ended_and_session_fenced() {
    assert_eq!(
        cell(RecordRow::Final, Kind::Submit),
        Cell::Refuse(SESSION_FENCED)
    );
    for k in KINDS.into_iter().filter(|k| *k != Kind::Submit) {
        assert_eq!(
            cell(RecordRow::Final, k),
            Cell::Refuse(CHANTIER_ENDED),
            "{k:?}"
        );
    }
}

#[test]
fn end_on_all_validated_is_ok() {
    assert_eq!(cell(RecordRow::AllValidated, Kind::End), Cell::Ok);
    assert_eq!(cell(RecordRow::ToValidate, Kind::End), Cell::Ok);
    assert_eq!(cell(RecordRow::InProgress, Kind::End), Cell::Ok);
}

#[test]
fn rebind_on_in_progress_is_refused() {
    let no = Cell::Refuse(PHASE_TRANSITION_REFUSED);
    assert_eq!(cell(RecordRow::InProgress, Kind::Rebind), no);
    assert_eq!(cell(RecordRow::ToValidate, Kind::Rebind), no);
    assert_eq!(cell(RecordRow::AllValidated, Kind::Rebind), Cell::Ok);
}

/// RG-208-11 read literally (`Back` is `back-q`, admitted on `to_validate` only: RG-208-12).
// CTDD: TR-04, RG-208-11
#[test]
fn table_cells_match_rg_208_11() {
    use Cell::{Ok as O, Refuse as R};
    let ptr = R(PHASE_TRANSITION_REFUSED);
    let rows: [(RecordRow, [Cell; 10]); 4] = [
        (RecordRow::InProgress, [O, ptr, O, ptr, O, O, ptr, O, O, O]),
        (
            RecordRow::ToValidate,
            [ptr, O, O, O, O, O, ptr, O, O, R(PHASE_WAITING)],
        ),
        (
            RecordRow::AllValidated,
            [ptr, ptr, ptr, ptr, O, O, O, O, O, R(PHASE_ROLE_REFUSED)],
        ),
        (
            RecordRow::Final,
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
            let got = cell(at, k);
            assert_eq!(got, want, "{at:?} x {k:?}");
            // TR-04: production answers what the table above says, move or refusal
            when("TR-04", case(&(at, k)), got == want);
        }
    }
}

// CTDD: TR-04, RG-208-11
#[test]
fn all_yields_the_cells_of_cell_for_every_pair() {
    let rows: Vec<_> = all().collect();
    assert!(!rows.is_empty());
    for (at, k, c) in rows {
        assert_eq!(cell(at, k), c, "{at:?} x {k:?}");
    }
}

/// The `\allow` lines of `laws/cycle.law` are the moves the table admits (TR-04, RG-208-11).
// CTDD: TR-04, RG-208-11
#[test]
fn cycle_law_allowed_moves_equal_table_all() {
    let law = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../laws/cycle.law"))
        .unwrap();
    let mut from_law: Vec<String> = law
        .lines()
        .filter_map(|l| l.strip_prefix("\\allow record_row "))
        .map(|l| l.replace(" \\becomes ", ">"))
        .collect();
    from_law.sort();
    let row = |r: RecordRow| format!("{r:?}");
    let mut from_table: Vec<String> = Vec::new();
    for (r, k, c) in all() {
        let to: &[&str] = match (r, k, c) {
            // the last phase may be a session phase, so a submit can leave no phase current
            (RecordRow::InProgress, Kind::Submit, Cell::Ok) => &["ToValidate", "AllValidated"],
            // an amend that leaves every phase validated
            (RecordRow::InProgress, Kind::Amend, Cell::Ok) => &["AllValidated"],
            (RecordRow::ToValidate, Kind::Validate, Cell::Ok) => &["AllValidated"],
            (RecordRow::ToValidate, Kind::Resume | Kind::Reopen, Cell::Ok) => &["InProgress"],
            (RecordRow::AllValidated, Kind::Reopen, Cell::Ok) => &["InProgress"],
            (_, Kind::End | Kind::Abandon, Cell::Ok) if r != RecordRow::Final => &["Final"],
            _ => continue,
        };
        from_table.extend(to.iter().map(|to| format!("{}>{to}", row(r))));
    }
    from_table.sort();
    from_table.dedup();
    assert_eq!(from_law, from_table);
    assert_eq!(from_law.len(), 8);
}
