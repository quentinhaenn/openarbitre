use crate::diag::Diagnostic;
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Tok,
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Keyword(Kw),
    Term(String),
    Value(String),
    Literal(Lit),
    Id(String),
    /// Text between the quotes.
    Title(String),
    Builtin(Builtin),
    Op(Op),
}

/// The 44 keywords of lang 5, named after the keyword in CamelCase (`\expires_in` is `ExpiresIn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kw {
    Domain,
    Rigor,
    Bound,
    Invariant,
    Refusal,
    Policy,
    Transition,
    Temporal,
    Property,
    Degraded,
    Forall,
    Exists,
    Unique,
    Except,
    Unless,
    Given,
    When,
    Initial,
    And,
    Or,
    Not,
    Implies,
    In,
    Precedes,
    Only,
    May,
    Forbid,
    From,
    Within,
    ExpiresIn,
    After,
    Cooldown,
    Allow,
    Was,
    Becomes,
    Changes,
    Created,
    Then,
    Ensure,
    Reject,
    With,
    Unavailable,
    TimesOut,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Count,
    First,
    Length,
    Empty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Minus,
    Colon,
    Comma,
    Dot,
    LParen,
    RParen,
    LBracket,
    RBracket,
}

/// `value = units / 10^scale`; the scale is kept (`0.50` is not `0.5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub units: i64,
    pub scale: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lit {
    Int(i64),
    Decimal(Decimal),
    Percent(Decimal),
    /// Milliseconds.
    Duration(u64),
}

/// Tokens in file order, and the lexical diagnostics (`unknown_keyword`, `title_unclosed`, ...).
pub fn lex(_src: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    todo!()
}
