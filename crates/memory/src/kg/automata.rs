//! Usages as weighted path automata `(Q, Σ, δ, I, F, w, λ)` (`kg-traversal.md` 3), as data.

use alloc::vec;
use alloc::vec::Vec;

use arbitre_core::Dir;

use super::tbox::{Class, Rel};

pub type State = &'static str;

/// One transition: from `from`, follow `rel` in `dir` towards a node of a class in `classes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub from: State,
    pub rel: Rel,
    pub dir: Dir,
    pub classes: Vec<Class>,
    pub cost: u32,
    pub to: State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Automaton {
    pub initial: Vec<State>,
    /// Accepting states and their reason `λ`.
    pub accepting: Vec<(State, &'static str)>,
    pub steps: Vec<Step>,
}

impl Automaton {
    /// `λ(q)`, `None` when `q` is not accepting.
    pub fn reason(&self, q: State) -> Option<&'static str> {
        self.accepting
            .iter()
            .find(|(s, _)| *s == q)
            .map(|(_, r)| *r)
    }
}

/// Initial states of `context`: a symbol seed, a file or repository seed, a project seed.
pub const SEED_SYMBOL: State = "seed_symbol";
pub const SEED_FILE: State = "seed_file";
pub const SEED_PROJECT: State = "seed_project";
/// Initial state of `lineage` and `neighbourhood`.
pub const START: State = "start";

const K1: [Class; 3] = [Class::Decision, Class::Finding, Class::Hypothesis];
const K2: [Class; 2] = [Class::Finding, Class::Hypothesis];
const K3: [Class; 2] = [Class::Decision, Class::Convention];
const ANCHORS: [Class; 2] = [Class::Symbol, Class::File];
/// Hit states, one per reason; they share their outgoing steps.
const HITS: [State; 4] = ["hit_symbol", "hit_file", "hit_about", "hit_motivated"];

fn step(from: State, rel: Rel, dir: Dir, classes: &[Class], cost: u32, to: State) -> Step {
    Step {
        from,
        rel,
        dir,
        classes: classes.to_vec(),
        cost,
        to,
    }
}

/// `context` (`kg-traversal.md` 3.4). Reasons: `symbol`, `file`, `convention`, `about`, `motivated`,
/// `ancestor`, `motive`, `complement`, `conflict`, `violates`, `same_code`, `concept`, `definition`,
/// `same_concept`. Reached from a symbol seed a node is reported `symbol`, from a file seed `file`.
pub fn context() -> Automaton {
    use Dir::{In, Out};
    let mut steps = vec![
        step(SEED_SYMBOL, Rel::Concerns, In, &K1, 0, "hit_symbol"),
        step(SEED_FILE, Rel::Concerns, In, &K1, 1, "hit_file"),
    ];
    for seed in [SEED_SYMBOL, SEED_FILE, SEED_PROJECT] {
        steps.push(step(
            seed,
            Rel::AppliesTo,
            In,
            &[Class::Convention],
            1,
            "applies",
        ));
    }
    let dec = [Class::Decision];
    for h in HITS {
        steps.push(step(h, Rel::About, Out, &dec, 1, "hit_about"));
        steps.push(step(h, Rel::Motivates, Out, &dec, 1, "hit_motivated"));
        steps.push(step(h, Rel::DerivesFrom, Out, &dec, 2, "why"));
        steps.push(step(h, Rel::Complements, Out, &dec, 2, "compl"));
        steps.push(step(h, Rel::Complements, In, &dec, 2, "compl"));
        steps.push(step(h, Rel::Violates, Out, &[Class::SpecItem], 1, "spec"));
        steps.push(step(h, Rel::Concerns, Out, &ANCHORS, 0, "anchor"));
        steps.push(step(h, Rel::Uses, Out, &[Class::Concept], 1, "concept"));
    }
    for h in HITS.into_iter().chain(["why"]) {
        steps.push(step(h, Rel::About, In, &K2, 1, "hit_about"));
        steps.push(step(h, Rel::Motivates, In, &[Class::Finding], 2, "motive"));
        steps.push(step(h, Rel::Contradicts, Out, &dec, 1, "conflict"));
        steps.push(step(h, Rel::Contradicts, In, &dec, 1, "conflict"));
    }
    steps.push(step("why", Rel::DerivesFrom, Out, &dec, 2, "why"));
    steps.push(step("anchor", Rel::Concerns, In, &K1, 3, "sibling_code"));
    steps.push(step("concept", Rel::Defines, In, &K3, 1, "def"));
    steps.push(step(
        "concept",
        Rel::Uses,
        In,
        &Class::ALL,
        3,
        "sibling_concept",
    ));
    Automaton {
        initial: vec![SEED_SYMBOL, SEED_FILE, SEED_PROJECT],
        accepting: vec![
            ("hit_symbol", "symbol"),
            ("hit_file", "file"),
            ("applies", "convention"),
            ("hit_about", "about"),
            ("hit_motivated", "motivated"),
            ("why", "ancestor"),
            ("motive", "motive"),
            ("compl", "complement"),
            ("conflict", "conflict"),
            ("spec", "violates"),
            ("sibling_code", "same_code"),
            ("concept", "concept"),
            ("def", "definition"),
            ("sibling_concept", "same_concept"),
        ],
        steps,
    }
}

/// `lineage` (3.2): `derives_from` out (loop, `ancestor`), then `answers` out (`question`) or
/// `motivates` in (`motive`); every step costs 1.
pub fn lineage() -> Automaton {
    let dec = [Class::Decision];
    let mut steps = vec![step(START, Rel::DerivesFrom, Dir::Out, &dec, 1, "anc")];
    steps.push(step("anc", Rel::DerivesFrom, Dir::Out, &dec, 1, "anc"));
    for from in [START, "anc"] {
        steps.push(step(
            from,
            Rel::Answers,
            Dir::Out,
            &[Class::Question],
            1,
            "q",
        ));
        steps.push(step(
            from,
            Rel::Motivates,
            Dir::In,
            &[Class::Finding],
            1,
            "m",
        ));
    }
    Automaton {
        initial: vec![START],
        accepting: vec![("anc", "ancestor"), ("q", "question"), ("m", "motive")],
        steps,
    }
}

/// `neighbourhood` (3.3): every stored relation, both directions, any class, cost 1 per step, up to
/// `hops` (0 to 3) steps; reason `hop1`, `hop2`, `hop3`. `hops = 0` accepts nothing.
pub fn neighbourhood(hops: u8) -> Automaton {
    const STATES: [State; 4] = [START, "hop1", "hop2", "hop3"];
    const REASONS: [&str; 3] = ["hop1", "hop2", "hop3"];
    let hops = usize::from(hops.min(3));
    let mut steps = Vec::new();
    for i in 0..hops {
        for rel in Rel::ALL {
            for dir in [Dir::Out, Dir::In] {
                steps.push(step(STATES[i], rel, dir, &Class::ALL, 1, STATES[i + 1]));
            }
        }
    }
    Automaton {
        initial: vec![START],
        accepting: (0..hops).map(|i| (STATES[i + 1], REASONS[i])).collect(),
        steps,
    }
}
