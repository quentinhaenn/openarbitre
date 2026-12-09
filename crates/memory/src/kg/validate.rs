//! Single-fact validation before a write (`kg-model.md` 7). Graph constraints (cycles, functional,
//! one active) are checked by the store inside the write's transaction (ST-121).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;

use arbitre_core::normal_form;

use super::fact::{Fact, NodeFact, TripleFact};
use super::refs::Ref;
use super::tbox::{Class, Polarity, Rel, allows, signature};
use super::{Refusal, Scope};

pub const STATEMENT_MAX: usize = 2_000;
pub const NAME_MAX: usize = 64;

/// What validation reads of the facts already stored.
pub trait Facts {
    fn node(&self, id: &str) -> Option<NodeFact>;
    fn has_triple(&self, s: &str, p: Rel, o: &str) -> bool;
    /// An active Concept of `scope` has this name (normal form).
    fn concept_name_active(&self, scope: &Scope, name: &str) -> bool;
    /// Active `concerns` triples of node `id`.
    fn concerns_count(&self, id: &str) -> usize;
}

/// Refusal ids, one per rule.
pub mod ids {
    pub const STATEMENT: &str = "kg_statement_invalid";
    pub const NAME: &str = "kg_name_invalid";
    pub const UNKNOWN_END: &str = "kg_unknown_end";
    pub const CLASS: &str = "kg_class_mismatch";
    pub const POLARITY: &str = "kg_polarity";
    pub const VIOLATES_POSITIVE: &str = "kg_violates_positive";
    pub const NO_CONCERNS: &str = "kg_finding_without_concerns";
    pub const CROSS_ENVIRONMENT: &str = "kg_cross_environment";
    pub const CROSS_PROJECT: &str = "kg_cross_project";
    pub const SUPERSEDES_CLASS: &str = "kg_supersedes_class";
    pub const SYMMETRIC_ORDER: &str = "kg_symmetric_order";
    pub const DUPLICATE: &str = "kg_duplicate";
    pub const NO_STORED_END: &str = "kg_no_stored_end";
    pub const CONCEPT_NAME_TAKEN: &str = "kg_concept_name_taken";
}

fn refuse(id: &'static str, detail: String) -> Refusal {
    Refusal { id, detail }
}

/// A resolved end of a triple.
enum End {
    Stored(Class, Scope, Option<Polarity>),
    Ref(Class),
}

fn resolve(id: &str, batch: &[Fact], facts: &dyn Facts) -> Option<End> {
    let stored = batch
        .iter()
        .find_map(|f| match f {
            Fact::Node(n) if n.id == id => Some(n.clone()),
            _ => None,
        })
        .or_else(|| facts.node(id));
    match stored {
        Some(n) => Some(End::Stored(n.class, n.scope, n.polarity)),
        None => Ref::parse(id).map(|r| End::Ref(r.class())),
    }
}

fn check_node(n: &NodeFact) -> Result<(), Refusal> {
    let len = n.statement.trim().chars().count();
    if !(1..=STATEMENT_MAX).contains(&len) {
        return Err(refuse(
            ids::STATEMENT,
            format!("{}: statement of {len} characters", n.id),
        ));
    }
    match (&n.name, n.class) {
        (Some(name), Class::Concept) => {
            let len = normal_form(name).chars().count();
            if !(1..=NAME_MAX).contains(&len) {
                return Err(refuse(
                    ids::NAME,
                    format!("{}: name of {len} characters", n.id),
                ));
            }
        }
        (None, Class::Concept) => {
            return Err(refuse(
                ids::NAME,
                format!("{}: a Concept needs a name", n.id),
            ));
        }
        (Some(_), _) => {
            return Err(refuse(
                ids::NAME,
                format!("{}: only a Concept has a name", n.id),
            ));
        }
        (None, _) => {}
    }
    let needs = matches!(n.class, Class::Finding | Class::Hypothesis);
    if needs != n.polarity.is_some() {
        return Err(refuse(
            ids::POLARITY,
            format!(
                "{}: polarity {}",
                n.id,
                if needs { "missing" } else { "not allowed" }
            ),
        ));
    }
    Ok(())
}

fn check_triple(
    t: &TripleFact,
    batch: &[Fact],
    facts: &dyn Facts,
    seen: &mut BTreeSet<(String, Rel, String)>,
) -> Result<(), Refusal> {
    let key = || format!("{} {} {}", t.s, t.p.name(), t.o);
    let (s, o) = (resolve(&t.s, batch, facts), resolve(&t.o, batch, facts));
    if let (Some(End::Ref(_)), Some(End::Ref(_))) = (&s, &o) {
        return Err(refuse(ids::NO_STORED_END, key()));
    }
    let (Some(s), Some(o)) = (s, o) else {
        return Err(refuse(ids::UNKNOWN_END, key()));
    };
    let class = |e: &End| match e {
        End::Stored(c, ..) | End::Ref(c) => *c,
    };
    let (cs, co) = (class(&s), class(&o));
    if t.p == Rel::Supersedes && cs != co {
        return Err(refuse(ids::SUPERSEDES_CLASS, key()));
    }
    if !allows(t.p, cs, co) {
        return Err(refuse(
            ids::CLASS,
            format!("{}: {} -> {}", key(), cs.name(), co.name()),
        ));
    }
    if signature(t.p).symmetric && t.s > t.o {
        return Err(refuse(ids::SYMMETRIC_ORDER, key()));
    }
    if let End::Stored(_, _, pol) = &s
        && t.p == Rel::Violates
        && *pol != Some(Polarity::Negative)
    {
        return Err(refuse(ids::VIOLATES_POSITIVE, key()));
    }
    if let (End::Stored(_, a, _), End::Stored(_, b, _)) = (&s, &o) {
        if a.environment != b.environment {
            return Err(refuse(ids::CROSS_ENVIRONMENT, key()));
        }
        if let (Some(pa), Some(pb)) = (&a.project, &b.project)
            && pa != pb
        {
            return Err(refuse(ids::CROSS_PROJECT, key()));
        }
    }
    if !seen.insert((t.s.clone(), t.p, t.o.clone())) || facts.has_triple(&t.s, t.p, &t.o) {
        return Err(refuse(ids::DUPLICATE, key()));
    }
    Ok(())
}

/// Refuses the first rule `batch` breaks, given the stored `facts`; the batch's own nodes count.
pub fn validate(batch: &[Fact], facts: &dyn Facts) -> Result<(), Refusal> {
    for f in batch {
        if let Fact::Node(n) = f {
            check_node(n)?;
        }
    }
    let mut seen = BTreeSet::new();
    for f in batch {
        if let Fact::Triple(t) = f {
            check_triple(t, batch, facts, &mut seen)?;
        }
    }
    let mut names = BTreeSet::new();
    for f in batch {
        if let Fact::Node(n) = f
            && n.class == Class::Concept
        {
            let name = normal_form(n.name.as_deref().unwrap_or_default());
            if facts.concept_name_active(&n.scope, &name) || !names.insert((n.scope.clone(), name))
            {
                return Err(refuse(
                    ids::CONCEPT_NAME_TAKEN,
                    format!("{}: name already active", n.id),
                ));
            }
        }
    }
    let adds = |id: &str| {
        batch
            .iter()
            .any(|f| matches!(f, Fact::Triple(t) if t.p == Rel::Concerns && t.s == id))
    };
    for f in batch {
        match f {
            Fact::Node(n)
                if n.class == Class::Finding
                    && !adds(&n.id)
                    && facts.concerns_count(&n.id) == 0 =>
            {
                return Err(refuse(ids::NO_CONCERNS, n.id.clone()));
            }
            Fact::Unlink {
                s,
                p: Rel::Concerns,
                ..
            } if matches!(
                resolve(s, batch, facts),
                Some(End::Stored(Class::Finding, ..))
            ) && facts.concerns_count(s) == 1
                && !adds(s) =>
            {
                return Err(refuse(
                    ids::NO_CONCERNS,
                    format!("{s}: unlink of its last concerns"),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}
