//! The tree of `ast.png` plus L-15 and L-23 (binders, `count`, compound moves).
use crate::lex::Lit;
use alloc::{boxed::Box, string::String, vec::Vec};

/// `a.b.c` as its terms.
pub type Path = Vec<String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Law {
    pub domain: String,
    pub rigor: Rigor,
    /// `\bound`, 8 when absent.
    pub bound: u32,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rigor {
    Full,
    Std,
    #[default]
    Gen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub title: String,
    /// Line of the primitive keyword.
    pub line: u32,
    /// Its column; not part of the canonical form.
    pub col: u32,
    pub kind: RuleKind,
    /// First occurrence of each distinct path term, as written (RG-209-19); not part of the canonical form.
    pub terms: Vec<TermPos>,
    /// Last character of the rule's last token, `(line, col)`, 1-based inclusive (RG-209-23).
    pub end: (u32, u32),
}

/// A term's text (canonical, spaces removed) and its source span: `start` is the first segment token, `end` the last character of the last token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermPos {
    pub text: String,
    pub start: (u32, u32),
    pub end: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleKind {
    Invariant {
        scope: Vec<Binder>,
        except: Option<Expr>,
        ensure: Expr,
    },
    Refusal {
        scope: Vec<Binder>,
        when: When,
        reject: String,
    },
    Policy {
        acts: Vec<Act>,
    },
    Transition {
        binder: Option<Binder>,
        initial: Option<Expr>,
        items: Vec<TrItem>,
    },
    Temporal {
        when: When,
        deadline: Deadline,
        unless: Option<Expr>,
        then: Effect,
    },
    Property {
        scope: Vec<Binder>,
        given: Given,
        ensure: Expr,
    },
    Degraded {
        when: Path,
        outage: Outage,
        ensure: Expr,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quant {
    Forall,
    Exists,
    Unique,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binder {
    pub q: Quant,
    pub var: String,
    pub within: Option<Path>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum When {
    Expr(Expr),
    Created(Path),
    Becomes(Path, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Given {
    Expr(Expr),
    Was(Path, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// `\only actor \may call [\when expr]`
    Grant {
        actor: String,
        call: Call,
        when: Option<Expr>,
    },
    /// `\forbid actor \from call`
    Forbid { actor: String, call: Call },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrItem {
    Allow(Allow),
    Forbid(ForbidTr),
}

/// `\allow path from \becomes to {\and move} [\when expr]`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allow {
    pub path: Path,
    pub from: String,
    pub to: String,
    pub more: Vec<Move>,
    pub when: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    Set {
        path: Path,
        to: String,
    },
    /// `\forall var \in within [\when cond] : path \becomes to`
    Each {
        var: String,
        within: Path,
        cond: Option<Expr>,
        path: Path,
        to: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForbidTr {
    pub path: Path,
    pub what: Forbidden,
    /// `\given path \was Value`
    pub given: Option<(Path, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Forbidden {
    Becomes(String),
    Changes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deadline {
    pub kind: DeadlineKind,
    pub arg: DeadlineArg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineKind {
    Within,
    ExpiresIn,
    After,
    Cooldown,
    /// An absolute deadline: an instant path (L-21).
    At,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeadlineArg {
    /// Milliseconds.
    Duration(u64),
    Path(Path),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    pub path: Path,
    pub to: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outage {
    Unavailable,
    TimesOut,
    Full,
}

/// `\implies` binds loosest, then `\or`, then `\and`; `And` and `Or` hold two or more operands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Implies(Box<Expr>, Box<Expr>),
    Or(Vec<Expr>),
    And(Vec<Expr>),
    Not(Box<Expr>),
    Cmp(Operand, CmpOp, Operand),
    Call(Call),
    /// A bare path: a bool condition (L-18).
    Path(Path),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    Precedes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    Path(Path),
    Value(String),
    Lit(Lit),
    Call(Call),
    Set(Vec<Operand>),
    Count(Box<Count>),
    /// `a - b`, instants only.
    Diff(Path, Path),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub name: String,
    pub args: Vec<Operand>,
}

/// `count(var \in within [: cond])`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    pub var: String,
    pub within: Path,
    pub cond: Option<Expr>,
}
