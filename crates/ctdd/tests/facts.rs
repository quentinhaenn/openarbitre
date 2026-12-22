//! ST-209 T-10 and T-11 red tests: facts of a law and the draft check (RG-209-20..27).
mod common;
use anvil_ctdd::check::explore;
use anvil_ctdd::diag::{Pos, Range};
use anvil_ctdd::examples::Mark;
use anvil_ctdd::facts::{Explored, Resolves, draft, explored, rule_facts};
use anvil_ctdd::sort::infer;
use common::{fake::FakeSymbols, law};

const PRICING: &str = include_str!("laws/pricing.law");
const CHANTIER: &str = include_str!("laws/chantier.law");

fn facts_of(src: &str, syms: &FakeSymbols) -> Vec<anvil_ctdd::facts::RuleFacts> {
    let l = law(src);
    let (sorts, _) = infer(&l);
    let exp = explore(&l, &sorts);
    rule_facts(&l, &sorts, syms, &exp)
}

fn explored_of(src: &str) -> Explored {
    let l = law(src);
    let (sorts, _) = infer(&l);
    explored(Some(&l), Some(&explore(&l, &sorts)))
}

#[test]
fn explored_or_not_explored_exactly_one() {
    // invariants and refusals only
    let inv = "\\domain t\n\\refusal REF-01 \"r\"\n\\when a.b > 1\n\\reject \\with x\n";
    assert_eq!(explored_of(inv), Explored::Not("no_state_rules"));
    // a transition law reaching [1, 3] states at lengths 0 and 1
    let l = law(CHANTIER);
    let (sorts, _) = infer(&l);
    let exp = explore(&l, &sorts);
    let want = Explored::Explored {
        states: exp.reached.iter().sum::<usize>() as u64,
        bound: (exp.reached.len() - 1) as u32,
    };
    assert_eq!(explored(Some(&l), Some(&exp)), want);
}

#[test]
fn not_explored_reasons() {
    assert_eq!(
        explored_of("\\domain t\n\\transition TR-01 \"t\"\n\\allow s A \\becomes B\n"),
        Explored::Not("no_initial")
    );
    assert_eq!(explored(None, None), Explored::Not("parse_error"));
}

#[test]
fn explored_counts_states_and_bound_from_a_known_law() {
    let src = "\\domain t\n\\transition TR-01 \"t\"\n\\initial s = A\n\\allow s A \\becomes B\n";
    // A and B, in a law with no list: one explored length, so the bound is 0.
    assert_eq!(
        explored_of(src),
        Explored::Explored {
            states: 2,
            bound: 0
        }
    );
}

#[test]
fn unresolved_term_is_missing() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when request.at >= link.grace_ends\n\\reject \\with x\n";
    let syms = FakeSymbols::new()
        .strukt("rust:t::Request", &[("at", "u32")])
        .strukt("rust:t::Link", &[("ends_at", "u32")]);
    let f = facts_of(src, &syms);
    assert_eq!(f.len(), 1);
    let m = f[0]
        .resolves
        .iter()
        .find(|r| r.term == "link.grace_ends")
        .expect("term");
    assert_eq!(
        *m,
        Resolves {
            term: "link.grace_ends".into(),
            ids: vec![],
            status: "missing"
        }
    );
    let ok = f[0]
        .resolves
        .iter()
        .find(|r| r.term == "request.at")
        .unwrap();
    assert_eq!(
        (ok.status, ok.ids.clone()),
        ("exact", vec!["rust:t::Request::at".to_string()])
    );
}

#[test]
fn two_items_with_one_name_are_ambiguous_and_listed() {
    let src = "\\domain t\n\\refusal REF-01 \"r\"\n\\when request.at >= 1\n\\reject \\with x\n";
    let syms = FakeSymbols::new()
        .strukt("rust:a::Request", &[("at", "u32")])
        .strukt("rust:b::Request", &[("at", "u32")]);
    let f = facts_of(src, &syms);
    let r = f[0].resolves.iter().find(|r| r.term == "request").unwrap();
    assert_eq!(r.status, "ambiguous");
    assert_eq!(r.ids, ["rust:a::Request", "rust:b::Request"]);
}

#[test]
fn rule_facts_carry_hash_range_checks_sorted_and_examples() {
    let f = facts_of(PRICING, &FakeSymbols::pricing());
    let ids: Vec<&str> = f.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "DEG-01", "INV-01", "POL-01", "PROP-01", "REF-01", "TMP-01", "TR-01"
        ]
    );
    let r1 = f.iter().find(|r| r.id == "REF-01").unwrap();
    assert_eq!(
        r1.checks,
        ["rust:pricing::tests::discount_above_half_is_refused"]
    );
    assert_eq!(r1.range.unwrap().start, Pos { line: 9, col: 1 });
    assert_eq!(r1.hash.len(), 64);
    // the first rule's range stops before the next rule's keyword
    let inv = f.iter().find(|r| r.id == "INV-01").unwrap();
    assert!(inv.range.unwrap().end.line < r1.range.unwrap().start.line);
    let marks: Vec<Mark> = r1.examples.iter().map(|e| e.mark).collect();
    assert_eq!(marks, [Mark::Out, Mark::In]);
}

#[test]
fn one_example_of_each_mark_gives_three_rows() {
    // TMP-01 yields a probe, REF-01 an in and an out
    let f = facts_of(PRICING, &FakeSymbols::pricing());
    let all: Vec<Mark> = f
        .iter()
        .flat_map(|r| r.examples.iter().map(|e| e.mark))
        .collect();
    for m in [Mark::In, Mark::Out, Mark::Probe] {
        assert!(all.contains(&m), "{m:?} in {all:?}");
    }
}

#[test]
fn a_rule_tagged_by_two_tests_lists_both_sorted() {
    let syms = FakeSymbols::pricing().test("rust:pricing::tests::a_second", &["REF-01"]);
    let f = facts_of(PRICING, &syms);
    let r1 = f.iter().find(|r| r.id == "REF-01").unwrap();
    assert_eq!(
        r1.checks,
        [
            "rust:pricing::tests::a_second",
            "rust:pricing::tests::discount_above_half_is_refused"
        ]
    );
}

// RG-209-23: the range ends on the last character of the last token of the rule.
#[test]
fn rule_range_ends_on_the_last_character_of_the_last_line() {
    let src = "\\domain t\n\\rigor Full\n\n\\refusal REF-01 \"r\"\n\\when a.b > 1\n\\and a.c < 2\n\\reject \\with x\n\n\\refusal REF-02 \"r\"\n\\when a.b > 3\n\\reject \\with x\n";
    let f = facts_of(src, &FakeSymbols::new());
    assert_eq!(
        f[0].range,
        Some(Range {
            start: Pos { line: 4, col: 1 },
            end: Pos { line: 7, col: 15 }
        })
    );
    assert_eq!(f[1].range.unwrap().start, Pos { line: 9, col: 1 });
    let indented = src.replace("\\refusal REF-02", "  \\refusal REF-02");
    let f = facts_of(&indented, &FakeSymbols::new());
    assert_eq!(f[1].range.unwrap().start, Pos { line: 9, col: 3 });
}

// T-11: the draft check.

const DRAFT: &str = "\\domain pricing\n\\rigor Full\n\n\\refusal REF-01 \"r\"\n\\when discount > 50%\n\\reject \\with authorization_required\n";

fn others() -> Vec<(String, String)> {
    vec![]
}

#[test]
fn draft_of_a_clean_law_has_no_diagnostic_and_no_spec_drift() {
    let d = draft("pricing", PRICING, &FakeSymbols::pricing(), &others());
    assert_eq!(
        d.diagnostics
            .iter()
            .filter(|x| x.severity == anvil_ctdd::check::Severity::Error)
            .count(),
        0,
        "{:?}",
        d.diagnostics
    );
    assert!(d.diagnostics.iter().all(|x| x.code != "spec_drift"));
    assert_eq!(
        d.law_hash,
        anvil_ctdd::revision::sha256_hex(PRICING.as_bytes())
    );
    assert_eq!(d.spec_hash.len(), 64);
}

#[test]
fn draft_domain_mismatch_is_one_parse_error_at_the_domain_term_and_facts_are_still_returned() {
    let d = draft("sharing", DRAFT, &FakeSymbols::pricing(), &others());
    let m: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "domain_mismatch")
        .collect();
    assert_eq!(m.len(), 1, "{:?}", d.diagnostics);
    assert_eq!(
        m[0].range,
        Some(Range {
            start: Pos { line: 1, col: 9 },
            end: Pos { line: 1, col: 15 }
        })
    );
    assert_eq!(m[0].source, anvil_ctdd::diag::Source::Parse);
    assert_eq!(d.rules.len(), 1);
}

#[test]
fn draft_with_a_syntax_error_is_an_answer_with_no_rules_and_no_spec_hash() {
    let d = draft("pricing", "", &FakeSymbols::pricing(), &others());
    assert_eq!(d.diagnostics[0].code, "syntax");
    assert_eq!(d.diagnostics[0].range, Some(Range::point(1, 1)));
    assert_eq!((d.rules.len(), d.spec_hash.as_str()), (0, ""));
    assert_eq!(d.explored, Explored::Not("parse_error"));
}

#[test]
fn draft_duplicating_a_rule_id_of_another_domain_is_duplicate_id_in_the_draft_file() {
    let other = "\\domain chantier\n\n\\refusal REF-01 \"x\"\n\\when a.b > 1\n\\reject \\with y\n"
        .to_string();
    let d = draft(
        "pricing",
        DRAFT,
        &FakeSymbols::pricing(),
        &[("chantier".into(), other)],
    );
    let dup: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "duplicate_id")
        .collect();
    assert_eq!(dup.len(), 1, "{:?}", d.diagnostics);
    assert_eq!(dup[0].file, "laws/pricing.law");
}

#[test]
fn drifted_committed_spec_does_not_leak() {
    // the facts come from the text given, so an edit shows at once
    let a = facts_of(PRICING, &FakeSymbols::pricing());
    let b = facts_of(&PRICING.replace("> 50%", "> 51%"), &FakeSymbols::pricing());
    let h = |f: &[anvil_ctdd::facts::RuleFacts]| {
        f.iter().find(|r| r.id == "REF-01").unwrap().hash.clone()
    };
    assert_ne!(h(&a), h(&b));
}

// Phase 8 review: a duplicate id cannot be looked for in a law that does not parse, so the draft says so.
#[test]
fn draft_reports_another_law_that_does_not_parse_under_its_own_file() {
    let broken = "\\domain chantier\n\\refusal\n".to_string();
    let d = draft(
        "pricing",
        DRAFT,
        &FakeSymbols::pricing(),
        &[("chantier".into(), broken)],
    );
    assert!(
        d.diagnostics
            .iter()
            .any(|x| x.file == "laws/chantier.law" && x.code == "syntax"),
        "{:?}",
        d.diagnostics
    );
    assert_eq!(d.rules.len(), 1);
}
