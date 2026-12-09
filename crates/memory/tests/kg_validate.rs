//! ST-120 T-3 red tests: single-fact validation (`kg-model.md` 3, 7; INV-KG-1, 3, 5 to 7, 8 class
//! part, 10, 12, 13 name part, 14). Each refusal sits beside the same batch made valid.
//! Locked: a coder never edits them.

use std::collections::{BTreeMap, BTreeSet};

use arbitre_memory::kg::Scope;
use arbitre_memory::kg::fact::{By, Fact, NodeFact, TripleFact};
use arbitre_memory::kg::tbox::{Class, Polarity, Rel};
use arbitre_memory::kg::validate::{Facts, ids, validate};

#[derive(Default)]
struct Mem {
    nodes: BTreeMap<String, NodeFact>,
    triples: BTreeSet<(String, Rel, String)>,
    names: BTreeSet<(Scope, String)>,
    concerns: BTreeMap<String, usize>,
}

impl Facts for Mem {
    fn node(&self, id: &str) -> Option<NodeFact> {
        self.nodes.get(id).cloned()
    }
    fn has_triple(&self, s: &str, p: Rel, o: &str) -> bool {
        self.triples.contains(&(s.into(), p, o.into()))
    }
    fn concept_name_active(&self, scope: &Scope, name: &str) -> bool {
        self.names.contains(&(scope.clone(), name.into()))
    }
    fn concerns_count(&self, id: &str) -> usize {
        self.concerns.get(id).copied().unwrap_or(0)
    }
}

fn sp() -> Scope {
    Scope::project("employer", "P")
}

fn node(id: &str, class: Class, scope: Scope) -> NodeFact {
    let polarity =
        matches!(class, Class::Finding | Class::Hypothesis).then_some(Polarity::Negative);
    let name = (class == Class::Concept).then(|| "presence window".to_string());
    NodeFact {
        id: id.into(),
        class,
        scope,
        statement: "a statement".into(),
        polarity,
        name,
        by: By::Pilot,
    }
}

fn triple(s: &str, p: Rel, o: &str) -> TripleFact {
    TripleFact {
        s: s.into(),
        p,
        o: o.into(),
        scope_s: None,
        scope_o: None,
        revision: BTreeMap::new(),
        by: By::Pilot,
    }
}

fn n(f: NodeFact) -> Fact {
    Fact::Node(f)
}

fn t(s: &str, p: Rel, o: &str) -> Fact {
    Fact::Triple(triple(s, p, o))
}

/// Stored facts: decisions `a`, `b` in P, `e` at environment level, `q` in Q, `x` in personal.
fn stored() -> Mem {
    let mut m = Mem::default();
    for (id, scope) in [
        ("a", sp()),
        ("b", sp()),
        ("e", Scope::env("employer")),
        ("q", Scope::project("employer", "Q")),
        ("x", Scope::env("personal")),
    ] {
        m.nodes.insert(id.into(), node(id, Class::Decision, scope));
    }
    m
}

fn refused(batch: &[Fact], m: &Mem) -> &'static str {
    validate(batch, m).expect_err("refused").id
}

fn ok(batch: &[Fact], m: &Mem) {
    if let Err(e) = validate(batch, m) {
        panic!("expected valid, got {} ({})", e.id, e.detail);
    }
}

const SYM: &str = "sym:r1:rust:c::f";

#[test]
fn statement_bounds() {
    let m = Mem::default();
    let mut d = node("d", Class::Decision, sp());
    d.statement = "é".repeat(2_000);
    ok(&[n(d.clone())], &m);
    d.statement = "é".repeat(2_001);
    assert_eq!(refused(&[n(d.clone())], &m), ids::STATEMENT);
    d.statement = "   ".into();
    assert_eq!(refused(&[n(d)], &m), ids::STATEMENT);
}

#[test]
fn concept_name_required_and_bounded() {
    let m = Mem::default();
    let mut c = node("c", Class::Concept, sp());
    ok(&[n(c.clone())], &m);
    c.name = None;
    assert_eq!(refused(&[n(c.clone())], &m), ids::NAME);
    c.name = Some("x".repeat(65));
    assert_eq!(refused(&[n(c.clone())], &m), ids::NAME);
    let mut d = node("d", Class::Decision, sp());
    d.name = Some("x".into());
    assert_eq!(refused(&[n(d)], &m), ids::NAME, "only a Concept has a name");
}

#[test]
fn polarity_on_finding_and_hypothesis_only() {
    let m = Mem::default();
    let mut h = node("h", Class::Hypothesis, sp());
    ok(&[n(h.clone())], &m);
    h.polarity = None;
    assert_eq!(refused(&[n(h)], &m), ids::POLARITY);
    let mut d = node("d", Class::Decision, sp());
    d.polarity = Some(Polarity::Positive);
    assert_eq!(refused(&[n(d)], &m), ids::POLARITY);
}

#[test]
fn class_of_both_ends_must_match_the_relation() {
    let m = stored();
    ok(&[t("a", Rel::Contradicts, "b")], &m);
    let f = node("f", Class::Finding, sp());
    assert_eq!(
        refused(
            &[
                n(f),
                t("f", Rel::Concerns, SYM),
                t("a", Rel::Contradicts, "f")
            ],
            &m
        ),
        ids::CLASS
    );
    assert_eq!(refused(&[t("a", Rel::Concerns, "slot:1")], &m), ids::CLASS);
    ok(&[t("a", Rel::Concerns, "file:r1:src")], &m);
}

#[test]
fn an_unknown_stored_end_is_refused() {
    let m = stored();
    assert_eq!(
        refused(&[t("a", Rel::Contradicts, "zz")], &m),
        ids::UNKNOWN_END
    );
    assert_eq!(
        refused(&[t("a", Rel::Concerns, "foo:1")], &m),
        ids::UNKNOWN_END
    );
}

#[test]
fn violates_needs_a_negative_finding() {
    let m = Mem::default();
    let mut f = node("f", Class::Finding, sp());
    ok(
        &[
            n(f.clone()),
            t("f", Rel::Concerns, SYM),
            t("f", Rel::Violates, "spec:INV-KG-4"),
        ],
        &m,
    );
    f.polarity = Some(Polarity::Positive);
    assert_eq!(
        refused(
            &[
                n(f),
                t("f", Rel::Concerns, SYM),
                t("f", Rel::Violates, "spec:INV-KG-4")
            ],
            &m
        ),
        ids::VIOLATES_POSITIVE
    );
}

#[test]
fn a_finding_keeps_at_least_one_concerns() {
    let mut m = Mem::default();
    let f = node("f", Class::Finding, sp());
    assert_eq!(refused(&[n(f.clone())], &m), ids::NO_CONCERNS);
    ok(&[n(f.clone()), t("f", Rel::Concerns, SYM)], &m);

    m.nodes.insert("f".into(), f);
    m.triples.insert(("f".into(), Rel::Concerns, SYM.into()));
    m.concerns.insert("f".into(), 1);
    let unlink = Fact::Unlink {
        s: "f".into(),
        p: Rel::Concerns,
        o: SYM.into(),
    };
    assert_eq!(refused(std::slice::from_ref(&unlink), &m), ids::NO_CONCERNS);
    m.concerns.insert("f".into(), 2);
    ok(&[unlink], &m);
}

#[test]
fn scopes_never_cross_environments_or_projects() {
    let m = stored();
    assert_eq!(
        refused(&[t("a", Rel::DerivesFrom, "x")], &m),
        ids::CROSS_ENVIRONMENT
    );
    assert_eq!(
        refused(&[t("a", Rel::DerivesFrom, "q")], &m),
        ids::CROSS_PROJECT
    );
    ok(&[t("a", Rel::DerivesFrom, "e")], &m);
    ok(&[t("e", Rel::DerivesFrom, "a")], &m);
}

#[test]
fn supersedes_joins_one_class() {
    let m = stored();
    ok(&[t("b", Rel::Supersedes, "a")], &m);
    let h = node("h", Class::Hypothesis, sp());
    assert_eq!(
        refused(&[n(h), t("h", Rel::Supersedes, "a")], &m),
        ids::SUPERSEDES_CLASS
    );
}

#[test]
fn a_symmetric_triple_is_in_canonical_order() {
    let m = stored();
    ok(&[t("a", Rel::Complements, "b")], &m);
    assert_eq!(
        refused(&[t("b", Rel::Complements, "a")], &m),
        ids::SYMMETRIC_ORDER
    );
}

#[test]
fn duplicates_are_refused() {
    let mut m = stored();
    ok(&[t("a", Rel::DerivesFrom, "b")], &m);
    assert_eq!(
        refused(
            &[t("a", Rel::DerivesFrom, "b"), t("a", Rel::DerivesFrom, "b")],
            &m
        ),
        ids::DUPLICATE
    );
    m.triples.insert(("a".into(), Rel::DerivesFrom, "b".into()));
    assert_eq!(
        refused(&[t("a", Rel::DerivesFrom, "b")], &m),
        ids::DUPLICATE
    );
}

#[test]
fn a_triple_needs_a_stored_end() {
    let m = Mem::default();
    assert_eq!(
        refused(&[t("slot:1", Rel::Realizes, "slot:2")], &m),
        ids::NO_STORED_END
    );
}

#[test]
fn a_concept_name_is_unique_in_its_scope() {
    let mut m = Mem::default();
    m.names.insert((sp(), "presence window".into()));
    assert_eq!(
        refused(&[n(node("c", Class::Concept, sp()))], &m),
        ids::CONCEPT_NAME_TAKEN
    );
    ok(
        &[n(node(
            "c",
            Class::Concept,
            Scope::project("employer", "Q"),
        ))],
        &m,
    );
    let empty = Mem::default();
    assert_eq!(
        refused(
            &[
                n(node("c1", Class::Concept, sp())),
                n(node("c2", Class::Concept, sp()))
            ],
            &empty
        ),
        ids::CONCEPT_NAME_TAKEN
    );
}
