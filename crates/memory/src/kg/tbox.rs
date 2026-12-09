//! The TBox as code (`kg-model.md` 3.1 to 3.3). Slot and SpecItem are abstract here: their
//! subtypes live in their sources (plan, C-TDD specs) and every relation targets the abstract class.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    Decision,
    Finding,
    Hypothesis,
    Convention,
    Question,
    Concept,
    Repository,
    File,
    Symbol,
    Slot,
    SpecItem,
    Project,
}

impl Class {
    pub const ALL: [Class; 12] = [
        Class::Decision,
        Class::Finding,
        Class::Hypothesis,
        Class::Convention,
        Class::Question,
        Class::Concept,
        Class::Repository,
        Class::File,
        Class::Symbol,
        Class::Slot,
        Class::SpecItem,
        Class::Project,
    ];

    /// Stored in the knowledge graph (else referenced, read from its source).
    pub fn is_stored(self) -> bool {
        todo!()
    }

    /// Wire name: `decision`, `finding`, ..., `spec_item`, `project`.
    pub fn name(self) -> &'static str {
        todo!()
    }

    pub fn parse(text: &str) -> Option<Class> {
        let _ = text;
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Polarity {
    Positive,
    Negative,
}

impl Polarity {
    pub fn name(self) -> &'static str {
        todo!()
    }

    pub fn parse(text: &str) -> Option<Polarity> {
        let _ = text;
        todo!()
    }
}

/// Stored relations only; relations read from codegraph or the plan are not triples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rel {
    Contradicts,
    Complements,
    DerivesFrom,
    Answers,
    Raises,
    Defines,
    Uses,
    Motivates,
    About,
    Confirms,
    Refutes,
    Violates,
    Concerns,
    AppliesTo,
    Realizes,
    Supersedes,
}

impl Rel {
    pub const ALL: [Rel; 16] = [
        Rel::Contradicts,
        Rel::Complements,
        Rel::DerivesFrom,
        Rel::Answers,
        Rel::Raises,
        Rel::Defines,
        Rel::Uses,
        Rel::Motivates,
        Rel::About,
        Rel::Confirms,
        Rel::Refutes,
        Rel::Violates,
        Rel::Concerns,
        Rel::AppliesTo,
        Rel::Realizes,
        Rel::Supersedes,
    ];

    /// Wire name, snake case: `derives_from`, `applies_to`, ...
    pub fn name(self) -> &'static str {
        todo!()
    }

    pub fn parse(text: &str) -> Option<Rel> {
        let _ = text;
        todo!()
    }
}

/// Domain, range and characteristics of a relation (`kg-model.md` 3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// Allowed `(subject classes, object classes)` rows; a triple must match one row.
    pub rows: &'static [(&'static [Class], &'static [Class])],
    pub symmetric: bool,
    pub functional: bool,
    pub inverse_functional: bool,
    pub acyclic: bool,
    /// Subject and object of the same class (`supersedes`).
    pub same_class: bool,
    /// At most one active triple into a given object (`answers` per Question, `defines` per Concept).
    pub one_active_in: bool,
}

pub fn signature(rel: Rel) -> Signature {
    let _ = rel;
    todo!()
}

/// Whether `from -rel-> to` matches a row of `signature(rel)` (and `same_class` when set).
pub fn allows(rel: Rel, from: Class, to: Class) -> bool {
    let _ = (rel, from, to);
    todo!()
}
