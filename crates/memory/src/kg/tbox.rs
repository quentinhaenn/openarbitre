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
        matches!(
            self,
            Class::Decision
                | Class::Finding
                | Class::Hypothesis
                | Class::Convention
                | Class::Question
                | Class::Concept
        )
    }

    /// Wire name: `decision`, `finding`, ..., `spec_item`, `project`.
    pub fn name(self) -> &'static str {
        match self {
            Class::Decision => "decision",
            Class::Finding => "finding",
            Class::Hypothesis => "hypothesis",
            Class::Convention => "convention",
            Class::Question => "question",
            Class::Concept => "concept",
            Class::Repository => "repository",
            Class::File => "file",
            Class::Symbol => "symbol",
            Class::Slot => "slot",
            Class::SpecItem => "spec_item",
            Class::Project => "project",
        }
    }

    pub fn parse(text: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.name() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Polarity {
    Positive,
    Negative,
}

impl Polarity {
    pub fn name(self) -> &'static str {
        match self {
            Polarity::Positive => "positive",
            Polarity::Negative => "negative",
        }
    }

    pub fn parse(text: &str) -> Option<Polarity> {
        match text {
            "positive" => Some(Polarity::Positive),
            "negative" => Some(Polarity::Negative),
            _ => None,
        }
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
        match self {
            Rel::Contradicts => "contradicts",
            Rel::Complements => "complements",
            Rel::DerivesFrom => "derives_from",
            Rel::Answers => "answers",
            Rel::Raises => "raises",
            Rel::Defines => "defines",
            Rel::Uses => "uses",
            Rel::Motivates => "motivates",
            Rel::About => "about",
            Rel::Confirms => "confirms",
            Rel::Refutes => "refutes",
            Rel::Violates => "violates",
            Rel::Concerns => "concerns",
            Rel::AppliesTo => "applies_to",
            Rel::Realizes => "realizes",
            Rel::Supersedes => "supersedes",
        }
    }

    pub fn parse(text: &str) -> Option<Rel> {
        Rel::ALL.into_iter().find(|r| r.name() == text)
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

type Rows = &'static [(&'static [Class], &'static [Class])];

const ANCHORS: &[Class] = &[Class::Repository, Class::File, Class::Symbol];

const fn flags(
    rows: Rows,
    symmetric: bool,
    functional: bool,
    inverse_functional: bool,
    acyclic: bool,
    same_class: bool,
    one_active_in: bool,
) -> Signature {
    Signature {
        rows,
        symmetric,
        functional,
        inverse_functional,
        acyclic,
        same_class,
        one_active_in,
    }
}

const fn plain(rows: Rows) -> Signature {
    flags(rows, false, false, false, false, false, false)
}

pub fn signature(rel: Rel) -> Signature {
    use Class::*;
    match rel {
        Rel::Contradicts | Rel::Complements => flags(
            &[(&[Decision], &[Decision])],
            true,
            false,
            false,
            false,
            false,
            false,
        ),
        Rel::DerivesFrom => flags(
            &[(&[Decision], &[Decision])],
            false,
            false,
            false,
            true,
            false,
            false,
        ),
        Rel::Answers => flags(
            &[(&[Decision], &[Question])],
            false,
            false,
            false,
            false,
            false,
            true,
        ),
        Rel::Raises => plain(&[(&[Question], &Class::ALL)]),
        Rel::Defines => flags(
            &[(&[Decision, Convention], &[Concept])],
            false,
            false,
            false,
            false,
            false,
            true,
        ),
        Rel::Uses => plain(&[(
            &[Decision, Finding, Hypothesis, Convention, Question],
            &[Concept],
        )]),
        Rel::Motivates => plain(&[(&[Decision], &[SpecItem]), (&[Finding], &[Decision])]),
        Rel::About => plain(&[
            (&[Finding], &[Decision]),
            (&[Hypothesis], &[Decision, Convention, Slot]),
        ]),
        Rel::Confirms | Rel::Refutes => plain(&[(&[Finding], &[Hypothesis])]),
        Rel::Violates => plain(&[(&[Finding], &[SpecItem, Convention])]),
        Rel::Concerns => plain(&[(&[Decision, Hypothesis, Finding], ANCHORS)]),
        Rel::AppliesTo => plain(&[(&[Convention], &[Project, Repository, File, Symbol])]),
        Rel::Realizes => plain(&[(&[Slot], &[Decision])]),
        Rel::Supersedes => flags(
            &[
                (&[Decision], &[Decision]),
                (&[Finding], &[Finding]),
                (&[Hypothesis], &[Hypothesis]),
                (&[Convention], &[Convention]),
                (&[Question], &[Question]),
                (&[Concept], &[Concept]),
            ],
            false,
            true,
            true,
            true,
            true,
            false,
        ),
    }
}

/// Whether `from -rel-> to` matches a row of `signature(rel)` (and `same_class` when set).
pub fn allows(rel: Rel, from: Class, to: Class) -> bool {
    let sig = signature(rel);
    (!sig.same_class || from == to)
        && sig
            .rows
            .iter()
            .any(|(s, o)| s.contains(&from) && o.contains(&to))
}
