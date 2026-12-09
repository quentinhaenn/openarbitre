//! ST-120 T-1 red tests: TBox as code and referenced ids (`kg-model.md` 3.1 to 3.3, INV-KG-10/14).
//! Locked: a coder never edits them.

use Class::*;
use arbitre_memory::kg::refs::Ref;
use arbitre_memory::kg::tbox::{Class, Polarity, Rel, allows, signature};

const STORED: [Class; 6] = [Decision, Finding, Hypothesis, Convention, Question, Concept];

/// `kg-model.md` 3.3, stored relations, as `(relation, subjects, objects)` rows.
fn table() -> Vec<(Rel, Vec<Class>, Vec<Class>)> {
    let all = Class::ALL.to_vec();
    vec![
        (Rel::Contradicts, vec![Decision], vec![Decision]),
        (Rel::Complements, vec![Decision], vec![Decision]),
        (Rel::DerivesFrom, vec![Decision], vec![Decision]),
        (Rel::Answers, vec![Decision], vec![Question]),
        (Rel::Raises, vec![Question], all),
        (Rel::Defines, vec![Decision, Convention], vec![Concept]),
        (
            Rel::Uses,
            vec![Decision, Finding, Hypothesis, Convention, Question],
            vec![Concept],
        ),
        (Rel::Motivates, vec![Decision], vec![SpecItem]),
        (Rel::Motivates, vec![Finding], vec![Decision]),
        (Rel::About, vec![Finding], vec![Decision]),
        (
            Rel::About,
            vec![Hypothesis],
            vec![Decision, Convention, Slot],
        ),
        (Rel::Confirms, vec![Finding], vec![Hypothesis]),
        (Rel::Refutes, vec![Finding], vec![Hypothesis]),
        (Rel::Violates, vec![Finding], vec![SpecItem, Convention]),
        (
            Rel::Concerns,
            vec![Decision, Hypothesis, Finding],
            vec![Repository, File, Symbol],
        ),
        (
            Rel::AppliesTo,
            vec![Convention],
            vec![Project, Repository, File, Symbol],
        ),
        (Rel::Realizes, vec![Slot], vec![Decision]),
    ]
}

#[test]
fn allows_exactly_the_rows_of_the_model() {
    let rows = table();
    for rel in Rel::ALL.into_iter().filter(|r| *r != Rel::Supersedes) {
        for from in Class::ALL {
            for to in Class::ALL {
                let want = rows
                    .iter()
                    .any(|(r, s, o)| *r == rel && s.contains(&from) && o.contains(&to));
                assert_eq!(allows(rel, from, to), want, "{rel:?} {from:?} -> {to:?}");
            }
        }
    }
}

#[test]
fn supersedes_joins_two_stored_nodes_of_one_class() {
    for from in Class::ALL {
        for to in Class::ALL {
            let want = from == to && STORED.contains(&from);
            assert_eq!(
                allows(Rel::Supersedes, from, to),
                want,
                "{from:?} -> {to:?}"
            );
        }
    }
}

#[test]
fn characteristics_of_each_relation() {
    // (symmetric, functional, inverse_functional, acyclic, same_class, one_active_in)
    let flags = |r: Rel| {
        let s = signature(r);
        (
            s.symmetric,
            s.functional,
            s.inverse_functional,
            s.acyclic,
            s.same_class,
            s.one_active_in,
        )
    };
    for r in Rel::ALL {
        let want = match r {
            Rel::Contradicts | Rel::Complements => (true, false, false, false, false, false),
            Rel::DerivesFrom => (false, false, false, true, false, false),
            Rel::Answers | Rel::Defines => (false, false, false, false, false, true),
            Rel::Supersedes => (false, true, true, true, true, false),
            _ => (false, false, false, false, false, false),
        };
        assert_eq!(flags(r), want, "{r:?}");
    }
}

#[test]
fn names_are_the_wire_names() {
    let rels = [
        (Rel::Contradicts, "contradicts"),
        (Rel::Complements, "complements"),
        (Rel::DerivesFrom, "derives_from"),
        (Rel::Answers, "answers"),
        (Rel::Raises, "raises"),
        (Rel::Defines, "defines"),
        (Rel::Uses, "uses"),
        (Rel::Motivates, "motivates"),
        (Rel::About, "about"),
        (Rel::Confirms, "confirms"),
        (Rel::Refutes, "refutes"),
        (Rel::Violates, "violates"),
        (Rel::Concerns, "concerns"),
        (Rel::AppliesTo, "applies_to"),
        (Rel::Realizes, "realizes"),
        (Rel::Supersedes, "supersedes"),
    ];
    for (r, n) in rels {
        assert_eq!(r.name(), n);
        assert_eq!(Rel::parse(n), Some(r));
    }
    assert_eq!(
        Rel::parse("refines"),
        None,
        "slot to slot relations belong to the plan"
    );
    assert_eq!(Rel::parse("Contradicts"), None);

    let classes = [
        (Decision, "decision", true),
        (Finding, "finding", true),
        (Hypothesis, "hypothesis", true),
        (Convention, "convention", true),
        (Question, "question", true),
        (Concept, "concept", true),
        (Repository, "repository", false),
        (File, "file", false),
        (Symbol, "symbol", false),
        (Slot, "slot", false),
        (SpecItem, "spec_item", false),
        (Project, "project", false),
    ];
    for (c, n, stored) in classes {
        assert_eq!((c.name(), c.is_stored()), (n, stored));
        assert_eq!(Class::parse(n), Some(c));
    }
    assert_eq!(Class::parse("trap"), None, "a trap is a negative Finding");

    assert_eq!(Polarity::Positive.name(), "positive");
    assert_eq!(Polarity::parse("negative"), Some(Polarity::Negative));
    assert_eq!(Polarity::parse("neutral"), None);
}

#[test]
fn refs_round_trip_and_carry_their_class() {
    let cases = [
        ("sym:r1:rust:arbitre_diff::checkout::read_tree", Symbol),
        ("sym:r1:rust:c::impl Trait for Type", Symbol),
        ("file:r1:src/lib.rs", File),
        ("file:r1:src", File),
        ("repo:r1", Repository),
        ("slot:ST-126", Slot),
        ("spec:INV-KG-4", SpecItem),
        ("project:openarbitre", Project),
    ];
    for (text, class) in cases {
        let r = Ref::parse(text).unwrap_or_else(|| panic!("{text} parses"));
        assert_eq!(r.text(), text);
        assert_eq!(r.class(), class, "{text}");
    }
    assert_eq!(
        Ref::parse("sym:r1:rust:c::impl Trait for Type"),
        Some(Ref::Symbol {
            repo: "r1".into(),
            id: "rust:c::impl Trait for Type".into()
        })
    );
}

#[test]
fn malformed_refs_are_refused() {
    for bad in [
        "sym:",
        "sym:r1",
        "sym::rust:x",
        "file:r1:../x",
        "file:r1:a//b",
        "file:r1:./a",
        "file:r1:a\\b",
        "file::a",
        "repo:",
        "slot:",
        "foo:1",
        "",
        "decision-abc",
    ] {
        assert_eq!(Ref::parse(bad), None, "{bad:?}");
    }
}
