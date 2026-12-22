//! ST-197 T-8: the pure document rules (RG-197-2, 3, 9, 17, 21, 22, 28).

use anvil_agents::chantier::{Chantier, State, Step, builtin_full};
use anvil_agents::refusal::Refusal;
use anvil_agents::work::{
    DocKind, DocRef, DocState, doc_state, doc_text, docs_preimage, next_revision,
};
use anvil_ctdd::rt::{case, when};

const OWNERS: [State; 4] = [
    State::InProgress,
    State::ToValidate,
    State::Validated,
    State::Closed,
];

fn refused<T: std::fmt::Debug>(r: Result<T, Refusal>) -> &'static str {
    r.expect_err("refused").id
}

fn doc(story: &str, kind: DocKind, n: u32, digest: &str) -> DocRef {
    DocRef {
        story: story.into(),
        kind,
        n,
        digest: digest.into(),
    }
}

// ---- the state of a document ----

// CTDD: TR-02, RG-197-17
#[test]
fn a_document_with_a_revision_follows_its_owner_phase() {
    let cases = [
        (State::InProgress, DocState::Open),
        (State::ToValidate, DocState::Waiting),
        (State::Validated, DocState::Approved),
        (State::Closed, DocState::Closed),
    ];
    for (owner, want) in cases {
        assert_eq!(doc_state(7, owner), want, "{owner:?}");
        let got = doc_state(1, owner);
        assert_eq!(got, want, "{owner:?}");
        // TR-02: absent, the initial state, exactly when there is no revision
        assert!(when("TR-02", case(&(1u32, owner)), got != DocState::Absent));
    }
}

// CTDD: TR-02
#[test]
fn a_document_with_no_revision_is_absent_in_every_phase_state() {
    for owner in OWNERS {
        let got = doc_state(0, owner);
        assert_eq!(got, DocState::Absent, "{owner:?}");
        assert!(when("TR-02", case(&(0u32, owner)), got == DocState::Absent));
    }
}

// ---- the moves of a document ----

/// The moves `laws/document.law` allows (TR-02), read from its text.
fn allowed() -> Vec<(DocState, DocState)> {
    let state = |word: &str| {
        [
            DocState::Absent,
            DocState::Open,
            DocState::Waiting,
            DocState::Approved,
            DocState::Closed,
        ]
        .into_iter()
        .find(|s| format!("{s:?}") == word)
        .expect("a document state")
    };
    let moves: Vec<_> = include_str!("../../../laws/document.law")
        .lines()
        .filter_map(|l| l.strip_prefix("\\allow work_doc.state "))
        .map(|l| l.split_once(" \\becomes ").expect("A \\becomes B"))
        .map(|(from, to)| (state(from), state(to)))
        .collect();
    assert_eq!(moves.len(), 9, "{moves:?}");
    moves
}

/// The `da` document of one work item of the full cycle, and the moves it has made.
struct Item {
    chantier: Chantier,
    last_n: u32,
    moves: Vec<(DocState, DocState)>,
}

impl Item {
    fn state(&self) -> DocState {
        let phase = self.chantier.phases.iter().find(|p| p.name == "da");
        doc_state(self.last_n, phase.expect("da").state)
    }

    fn moved(&mut self, from: DocState) {
        let to = self.state();
        if from == to {
            return;
        }
        let allowed = allowed().contains(&(from, to));
        assert!(
            when("TR-02", case(&(from, to)), allowed),
            "{from:?} -> {to:?}"
        );
        if !self.moves.contains(&(from, to)) {
            self.moves.push((from, to));
        }
    }

    fn step(&mut self, f: impl FnOnce(&Chantier) -> Result<Step, Refusal>) {
        let from = self.state();
        self.chantier = f(&self.chantier).expect("the machine takes the step").next;
        self.moved(from);
    }

    fn revise(&mut self) {
        let from = self.state();
        self.last_n = next_revision(from, self.last_n).expect("takes a revision");
        self.moved(from);
    }

    fn submit(&mut self, role: &str) {
        self.step(|c| c.submit(role, "s-1", 1));
    }

    fn decide(&mut self, option: &str) {
        self.step(|c| c.decide(option, 1));
    }

    fn reopen(&mut self, phase: &str) {
        self.step(|c| c.reopen(phase, 1));
    }

    /// `sheet` handed over and validated: the `da` phase starts.
    fn pass_sheet(&mut self) {
        self.submit("planner");
        self.decide("validate");
    }
}

// CTDD: TR-02
#[test]
fn the_phase_machine_moves_a_document_only_as_allowed() {
    let mut item = Item {
        chantier: Chantier::create(&builtin_full(), "pilot", 1),
        last_n: 0,
        moves: Vec::new(),
    };
    item.pass_sheet();
    item.revise();
    item.submit("devil-advocate");
    item.decide("validate");
    item.reopen("da");
    item.submit("devil-advocate");
    item.decide("resume");
    item.reopen("sheet");
    item.pass_sheet();
    item.submit("devil-advocate");
    item.decide("back-sheet");
    item.pass_sheet();
    item.submit("devil-advocate");
    item.decide("validate");
    item.reopen("sheet");

    for m in allowed() {
        assert!(item.moves.contains(&m), "never produced: {m:?}");
    }
    assert_eq!(item.moves.len(), allowed().len());
}

// ---- revision numbers ----

// CTDD: INV-05, RG-197-3
#[test]
fn the_first_revision_is_one_and_the_next_is_the_last_plus_one() {
    assert_eq!(next_revision(DocState::Absent, 0).unwrap(), 1);
    assert_eq!(next_revision(DocState::Open, 1).unwrap(), 2);
    assert_eq!(next_revision(DocState::Open, 9).unwrap(), 10);
    let rows = [
        (DocState::Absent, 0, 1),
        (DocState::Open, 1, 2),
        (DocState::Open, 2, 3),
        (DocState::Open, 3, 4),
        (DocState::Open, 4, 5),
        (DocState::Open, 5, 6),
        (DocState::Open, 9, 10),
        (DocState::Open, 10, 11),
        (DocState::Open, 99, 100),
        (DocState::Open, 1000, 1001),
    ];
    for (state, last_n, want) in rows {
        let got = next_revision(state, last_n).unwrap();
        assert_eq!(got, want, "{state:?} {last_n}");
        // INV-05: the new revision's number is its rank
        assert!(when("INV-05", case(&(state, last_n)), got == last_n + 1));
    }
}

// CTDD: REF-05, RG-197-2
#[test]
fn a_waiting_approved_or_closed_document_takes_no_revision() {
    for state in [DocState::Waiting, DocState::Approved, DocState::Closed] {
        for last_n in [1u32, 2, 7, 40] {
            assert!(when(
                "REF-05",
                case(&state),
                matches!(
                    state,
                    DocState::Waiting | DocState::Approved | DocState::Closed
                )
            ));
            assert_eq!(
                refused(next_revision(state, last_n)),
                "doc_not_open",
                "{state:?} {last_n}"
            );
        }
    }
}

// ---- the text ----

// CTDD: RG-197-2
#[test]
fn a_text_is_kept_as_written_with_its_newlines_and_tabs() {
    let raw = "  # \"Title\" 'x' \\ é 漢 🎉\n\n\tindented\n";
    assert_eq!(doc_text(raw).unwrap(), raw);
}

// CTDD: RG-197-2
#[test]
fn control_characters_other_than_newline_and_tab_are_removed() {
    let raw = "a\u{0}b\r\nc\u{7}\td\u{1b}e\u{7f}f\u{85}g";
    assert_eq!(doc_text(raw).unwrap(), "ab\nc\tdefg");
}

// CTDD: RG-197-2
#[test]
fn a_blank_text_is_empty() {
    for raw in ["", " ", " \n\t \n", "\u{0}\u{7}\r"] {
        assert_eq!(refused(doc_text(raw)), "doc_empty", "{raw:?}");
    }
}

// CTDD: RG-197-2
#[test]
fn a_text_of_262144_bytes_is_accepted_and_one_more_is_refused() {
    let max = "a".repeat(262_144);
    assert_eq!(doc_text(&max).unwrap().len(), 262_144);
    assert_eq!(refused(doc_text(&"a".repeat(262_145))), "doc_too_large");
}

// CTDD: RG-197-2 (the limit is on the text that is stored)
#[test]
fn removed_characters_do_not_count_in_the_size() {
    let raw = format!("{}\u{0}\r", "a".repeat(262_144));
    assert_eq!(doc_text(&raw).unwrap().len(), 262_144);
}

// CTDD: RG-197-2
#[test]
fn the_size_of_a_text_counts_bytes_not_characters() {
    // `é` is two bytes
    assert!(doc_text(&"é".repeat(131_072)).is_ok());
    assert_eq!(refused(doc_text(&"é".repeat(131_073))), "doc_too_large");
}

// ---- kinds, refs, digest input ----

// CTDD: RG-197-2, RG-197-22
#[test]
fn the_kinds_are_sheet_da_and_review_only() {
    assert_eq!(DocKind::parse("sheet"), Some(DocKind::Sheet));
    assert_eq!(DocKind::parse("da"), Some(DocKind::Da));
    assert_eq!(DocKind::parse("review"), Some(DocKind::Review));
    for bad in ["", "Sheet", "zones", "mutants_equivalents", "arbitrations"] {
        assert_eq!(DocKind::parse(bad), None, "{bad:?}");
    }
}

// CTDD: RG-197-21
#[test]
fn a_ref_id_is_story_kind_and_number() {
    assert_eq!(doc("st-9", DocKind::Sheet, 1, "d").id(), "st-9.sheet.1");
    assert_eq!(doc("st-12", DocKind::Da, 10, "d").id(), "st-12.da.10");
    assert_eq!(doc("st-9", DocKind::Review, 2, "d").id(), "st-9.review.2");
}

// CTDD: RG-197-9
#[test]
fn the_digest_input_is_kind_and_digest_in_kind_order_whatever_the_input_order() {
    let sheet = doc("st-9", DocKind::Sheet, 3, "aaa");
    let da = doc("st-9", DocKind::Da, 1, "bbb");
    let review = doc("st-9", DocKind::Review, 2, "ccc");
    let want = "sheet\0aaa\0da\0bbb\0review\0ccc\0";
    let sorted = [sheet.clone(), da.clone(), review.clone()];
    assert_eq!(docs_preimage(&sorted), want);
    assert_eq!(docs_preimage(&[review.clone(), sheet, da]), want);
    assert_eq!(docs_preimage(&[review]), "review\0ccc\0");
}

// CTDD: RG-197-9
#[test]
fn no_revision_gives_an_empty_digest_input() {
    assert_eq!(docs_preimage(&[]), "");
}
