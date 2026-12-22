//! ST-209 T-3b red tests: per-term spans and the hash pins (RG-209-19, RG-209-23).
//! The pins are literals: a before/after comparison by one build can pass when both sides shift.
mod common;
use anvil_ctdd::canon::{law_hash, rule_hash};
use anvil_ctdd::diag::{Pos, Range};
use anvil_ctdd::resolve::resolve;
use anvil_ctdd::sort::infer;
use common::{fake::FakeSymbols, law};

const AGENTS: &str = include_str!("../../../laws/agents.law");
const SHARING: &str = include_str!("../../../fixtures/mvp/atlas/tree/base/laws/sharing.law");

fn symbols() -> FakeSymbols {
    FakeSymbols::new()
        .strukt("rust:t::Request", &[("opened_at", "u32")])
        .strukt("rust:t::Link", &[("ends_at", "u32")])
        .strukt("rust:t::A", &[("c", "u32")])
}

fn missing_range(src: &str, term: &str) -> Range {
    let l = law(src);
    let (sorts, _) = infer(&l);
    let r = resolve(&l, &sorts, &symbols(), true);
    let hit: Vec<_> = r
        .reports
        .iter()
        .filter(|x| x.diag.code == "missing" && x.diag.message.contains(&format!("`{term}`")))
        .collect();
    assert_eq!(hit.len(), 1, "{:?}", r.reports);
    hit[0].diag.range.expect("a range")
}

fn slice(src: &str, r: Range) -> String {
    assert_eq!(r.start.line, r.end.line);
    src.lines()
        .nth(r.start.line as usize - 1)
        .unwrap()
        .chars()
        .skip(r.start.col as usize - 1)
        .take((r.end.col - r.start.col + 1) as usize)
        .collect()
}

#[test]
fn missing_term_range_covers_exactly_the_term() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when request.at >= link.grace_ends\n\\reject \\with x\n";
    let r = missing_range(src, "link.grace_ends");
    assert_eq!(
        r,
        Range {
            start: Pos { line: 3, col: 21 },
            end: Pos { line: 3, col: 35 }
        }
    );
    assert_eq!(slice(src, r), "link.grace_ends");
}

#[test]
fn term_at_the_end_of_a_line_ends_on_its_last_column_not_one_past() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when a.b\n\\reject \\with x\n";
    let r = missing_range(src, "a.b");
    assert_eq!((r.start.col, r.end.col), (7, 9));
}

#[test]
fn columns_count_scalar_values_not_bytes() {
    let src = "\\domain t\n\\refusal REF-01 \"é\"\n\\when a.b\n\\reject \\with x\n";
    assert_eq!(missing_range(src, "a.b").start.col, 7);
    // a non-ASCII title on the same line as the term
    let src = "\\domain t\n\\refusal REF-01 \"é\" \\when a.b\n\\reject \\with x\n";
    let r = missing_range(src, "a.b");
    assert_eq!(slice(src, r), "a.b");
}

#[test]
fn spaced_path_range_covers_source_text() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when request .  at >= 3\n\\reject \\with x\n";
    let r = missing_range(src, "request.at");
    assert_eq!(
        r,
        Range {
            start: Pos { line: 3, col: 7 },
            end: Pos { line: 3, col: 19 }
        }
    );
    assert_eq!(slice(src, r), "request .  at");
}

#[test]
fn a_term_that_occurs_twice_reports_its_first_occurrence() {
    let src =
        "\\domain t\n\\refusal REF-01 \"r\"\n\\when a.b > 1 \\and a.b < 9\n\\reject \\with x\n";
    assert_eq!(missing_range(src, "a.b").start, Pos { line: 3, col: 7 });
}

#[test]
fn rule_terms_and_end_are_recorded_outside_the_canonical_form() {
    let l = law(
        "\\domain t\n\\refusal REF-01 \"r\"\n\\when a.b > 1 \\and a.b < 9\n\\reject \\with x\n",
    );
    let r = &l.rules[0];
    assert_eq!(r.terms.iter().filter(|t| t.text == "a.b").count(), 1);
    let t = r.terms.iter().find(|t| t.text == "a.b").unwrap();
    assert_eq!((t.start, t.end), ((3, 7), (3, 9)));
    assert_eq!(r.end, (4, 15));
}

#[test]
fn agents_law_rule_hashes_byte_identical_before_after() {
    let l = law(AGENTS);
    let got: Vec<(String, String)> = l
        .rules
        .iter()
        .map(|r| (r.id.clone(), rule_hash(r)))
        .collect();
    let want = [
        (
            "INV-01",
            "d0287f48718b41242598beb1cddbf4ab7c801b9bf7049c99ced4e3fd558c8b90",
        ),
        (
            "INV-02",
            "b6f2d6c524fb92b6f679debb50c708f01a721be278566e927c531ab5512e91ec",
        ),
        (
            "INV-03",
            "ed3424fc9376774e8b10c629b5c63df4fb9a0e04d691b72ed600edfa82a6104a",
        ),
        (
            "REF-01",
            "75017f417e1fbb9da78ccb33cb26b7bd4bf120a517d826c7a3ef41abbd66e9dd",
        ),
        (
            "REF-02",
            "f0a79e5a5fb0d7d7e11b973fa4c3843e66ad78a0cbf448d8277aac92152ace43",
        ),
        (
            "REF-03",
            "8aaf8d649f5a60614b83d9a1f6d7a8490590aa8270669f9083182d67cdc612d0",
        ),
    ];
    assert_eq!(
        got,
        want.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn law_hash_headers_pinned() {
    assert_eq!(
        law_hash(&law(AGENTS)),
        "e2ce3b4786e35d163800b1131d3f9acdd768fa949835b8e806df33d8432feb16"
    );
    let sharing = law(SHARING);
    assert_eq!(
        rule_hash(&sharing.rules[0]),
        "8acd23f4b089e2cd30c351c42ddd4e8e4d835b895a79306cd4355e5385c9f1ef"
    );
    assert_eq!(
        law_hash(&sharing),
        "6a044d6b1c264307e1c6ce983ee8a55b9565f594e5defe1ac86f480f445c97ff"
    );
}

#[test]
fn missing_message_says_unresolved_name() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when request.at >= link.grace_ends\n\\reject \\with x\n";
    let l = law(src);
    let (sorts, _) = infer(&l);
    let r = resolve(&l, &sorts, &symbols(), true);
    let m = r
        .reports
        .iter()
        .find(|x| x.diag.code == "missing" && x.diag.message.contains("`link.grace_ends`"))
        .expect("missing link.grace_ends");
    assert_eq!(
        m.diag.message,
        "unresolved name `link.grace_ends`: not in the code"
    );
}

// Phase 8 review: every name the resolver reports has its own range, not only the paths.
#[test]
fn a_called_name_a_reject_term_and_a_binder_have_their_range() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when \\not has_cardd(a.c)\n\\reject \\with no_such_const\n";
    for (term, start, end) in [
        ("has_cardd", (3, 12), (3, 20)),
        ("no_such_const", (4, 15), (4, 27)),
    ] {
        let r = missing_range(src, term);
        assert_eq!(slice(src, r), term);
        assert_eq!(
            ((r.start.line, r.start.col), (r.end.line, r.end.col)),
            (start, end)
        );
    }
    let src = "\\domain t\n\\invariant INV-01 \"i\"\n\\forall ghost\n\\ensure ghost.mode > 1\n";
    assert_eq!(missing_range(src, "ghost").start, Pos { line: 3, col: 9 });
}
