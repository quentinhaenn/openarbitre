use crate::diag::Diagnostic;
use alloc::{format, string::String, vec::Vec};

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

/// The 45 keywords of lang 5, named after the keyword in CamelCase (`\expires_in` is `ExpiresIn`).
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
    At,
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

const KEYWORDS: [(&str, Kw); 45] = [
    ("domain", Kw::Domain),
    ("rigor", Kw::Rigor),
    ("bound", Kw::Bound),
    ("invariant", Kw::Invariant),
    ("refusal", Kw::Refusal),
    ("policy", Kw::Policy),
    ("transition", Kw::Transition),
    ("temporal", Kw::Temporal),
    ("property", Kw::Property),
    ("degraded", Kw::Degraded),
    ("forall", Kw::Forall),
    ("exists", Kw::Exists),
    ("unique", Kw::Unique),
    ("except", Kw::Except),
    ("unless", Kw::Unless),
    ("given", Kw::Given),
    ("when", Kw::When),
    ("initial", Kw::Initial),
    ("and", Kw::And),
    ("or", Kw::Or),
    ("not", Kw::Not),
    ("implies", Kw::Implies),
    ("in", Kw::In),
    ("precedes", Kw::Precedes),
    ("only", Kw::Only),
    ("may", Kw::May),
    ("forbid", Kw::Forbid),
    ("from", Kw::From),
    ("within", Kw::Within),
    ("expires_in", Kw::ExpiresIn),
    ("after", Kw::After),
    ("cooldown", Kw::Cooldown),
    ("at", Kw::At),
    ("allow", Kw::Allow),
    ("was", Kw::Was),
    ("becomes", Kw::Becomes),
    ("changes", Kw::Changes),
    ("created", Kw::Created),
    ("then", Kw::Then),
    ("ensure", Kw::Ensure),
    ("reject", Kw::Reject),
    ("with", Kw::With),
    ("unavailable", Kw::Unavailable),
    ("times_out", Kw::TimesOut),
    ("full", Kw::Full),
];

fn diag(code: &'static str, line: u32, col: u32, message: String) -> Diagnostic {
    Diagnostic {
        code,
        line,
        col,
        message,
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Literal of `digits[.frac]` followed by `unit` ("" for none), or an error message.
fn literal(int: &str, frac: &str, unit: &str) -> Result<Lit, String> {
    let all: String = [int, frac].concat();
    let units: i64 = all
        .parse()
        .map_err(|_| format!("number too large: {all}"))?;
    let dec = Decimal {
        units,
        scale: u8::try_from(frac.len()).map_err(|_| String::from("too many digits"))?,
    };
    let per_unit: u64 = match unit {
        "" => {
            return Ok(if frac.is_empty() {
                Lit::Int(units)
            } else {
                Lit::Decimal(dec)
            });
        }
        "%" => return Ok(Lit::Percent(dec)),
        "ms" => 1,
        "s" => 1_000,
        "min" => 60_000,
        "h" => 3_600_000,
        "d" => 86_400_000,
        _ => return Err(format!("unknown unit `{unit}`")),
    };
    if !frac.is_empty() {
        return Err(String::from("a duration is a whole number"));
    }
    u64::try_from(units)
        .ok()
        .and_then(|n| n.checked_mul(per_unit))
        .map(Lit::Duration)
        .ok_or_else(|| String::from("duration too large"))
}

/// Tokens in file order, and the lexical diagnostics (`unknown_keyword`, `title_unclosed`, ...).
pub fn lex(src: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let (mut toks, mut diags) = (Vec::new(), Vec::new());
    for (n, text) in src.lines().enumerate() {
        if text.starts_with('%') {
            continue;
        }
        let line = n as u32 + 1;
        let cs: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            let (c, col) = (cs[i], i as u32 + 1);
            let next = cs.get(i + 1).copied();
            let mut push = |kind: Tok| toks.push(Token { kind, line, col });
            let take = |from: usize, ok: &dyn Fn(char) -> bool| {
                let mut j = from;
                while j < cs.len() && ok(cs[j]) {
                    j += 1;
                }
                j
            };
            if c.is_whitespace() {
                i += 1;
            } else if c == '\\' {
                let j = take(i + 1, &|c| c.is_ascii_alphabetic() || c == '_');
                let word: String = cs[i + 1..j].iter().collect();
                match KEYWORDS.iter().find(|(w, _)| *w == word) {
                    Some((_, kw)) => push(Tok::Keyword(*kw)),
                    None => diags.push(diag(
                        "unknown_keyword",
                        line,
                        col,
                        format!("unknown keyword `\\{word}`"),
                    )),
                }
                i = j;
            } else if c == '"' {
                match cs[i + 1..].iter().position(|&q| q == '"') {
                    Some(len) => {
                        push(Tok::Title(cs[i + 1..i + 1 + len].iter().collect()));
                        i += len + 2;
                    }
                    None => {
                        diags.push(diag(
                            "title_unclosed",
                            line,
                            col,
                            String::from("unclosed title"),
                        ));
                        i = cs.len();
                    }
                }
            } else if c.is_ascii_digit() {
                let j = take(i, &|c| c.is_ascii_digit());
                let int: String = cs[i..j].iter().collect();
                let (mut frac, mut j) = (String::new(), j);
                if cs.get(j) == Some(&'.') && cs.get(j + 1).is_some_and(char::is_ascii_digit) {
                    let k = take(j + 1, &|c| c.is_ascii_digit());
                    frac = cs[j + 1..k].iter().collect();
                    j = k;
                }
                let k = if cs.get(j) == Some(&'%') {
                    j + 1
                } else {
                    take(j, &|c| c.is_ascii_lowercase())
                };
                let unit: String = cs[j..k].iter().collect();
                match literal(&int, &frac, &unit) {
                    Ok(lit) => push(Tok::Literal(lit)),
                    Err(m) => diags.push(diag("bad_literal", line, col, m)),
                }
                i = k;
            } else if c.is_ascii_lowercase() {
                let j = take(i, &is_word);
                let word: String = cs[i..j].iter().collect();
                push(match word.as_str() {
                    "count" => Tok::Builtin(Builtin::Count),
                    "first" => Tok::Builtin(Builtin::First),
                    "length" => Tok::Builtin(Builtin::Length),
                    "empty" => Tok::Builtin(Builtin::Empty),
                    _ => Tok::Term(word),
                });
                i = j;
            } else if c.is_ascii_uppercase() {
                let mut j = take(i, &is_word);
                let mut word: String = cs[i..j].iter().collect();
                let id_tail =
                    cs.get(j) == Some(&'-') && cs.get(j + 1).is_some_and(char::is_ascii_digit);
                if id_tail && word.chars().all(|c| c.is_ascii_uppercase()) {
                    let k = take(j + 1, &|c| c.is_ascii_digit());
                    word.extend(cs[j..k].iter());
                    j = k;
                    push(Tok::Id(word));
                } else {
                    push(Tok::Value(word));
                }
                i = j;
            } else {
                let (op, len) = match (c, next) {
                    ('!', Some('=')) => (Some(Op::Ne), 2),
                    ('<', Some('=')) => (Some(Op::Le), 2),
                    ('>', Some('=')) => (Some(Op::Ge), 2),
                    ('=', _) => (Some(Op::Eq), 1),
                    ('<', _) => (Some(Op::Lt), 1),
                    ('>', _) => (Some(Op::Gt), 1),
                    ('-', _) => (Some(Op::Minus), 1),
                    (':', _) => (Some(Op::Colon), 1),
                    (',', _) => (Some(Op::Comma), 1),
                    ('.', _) => (Some(Op::Dot), 1),
                    ('(', _) => (Some(Op::LParen), 1),
                    (')', _) => (Some(Op::RParen), 1),
                    ('[', _) => (Some(Op::LBracket), 1),
                    (']', _) => (Some(Op::RBracket), 1),
                    _ => (None, 1),
                };
                match op {
                    Some(op) => push(Tok::Op(op)),
                    None => diags.push(diag("bad_char", line, col, format!("unexpected `{c}`"))),
                }
                i += len;
            }
        }
    }
    (toks, diags)
}
