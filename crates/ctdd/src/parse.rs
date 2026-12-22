use crate::ast::*;
use crate::lex::{Builtin, Kw, Lit, Op, Tok, Token, lex};
use crate::{
    ast::Law,
    diag::{Diagnostic, Source},
};
use alloc::{boxed::Box, collections::BTreeMap, string::String, vec, vec::Vec};

type R<T> = Result<T, Diagnostic>;

struct P<'a> {
    t: &'a [Token],
    i: usize,
    soft: Vec<Diagnostic>,
    /// Every path prefix, called name, reject term and binder variable, first occurrence only (RG-209-19).
    terms: Vec<TermPos>,
}

fn is_primitive(k: Kw) -> bool {
    use Kw::*;
    matches!(
        k,
        Invariant | Refusal | Policy | Transition | Temporal | Property | Degraded
    )
}

fn prefix(k: Kw) -> &'static str {
    match k {
        Kw::Invariant => "INV",
        Kw::Refusal => "REF",
        Kw::Policy => "POL",
        Kw::Transition => "TR",
        Kw::Temporal => "TMP",
        Kw::Property => "PROP",
        _ => "DEG",
    }
}

fn syntax(t: &Token, message: &str) -> Diagnostic {
    Diagnostic::at(Source::Parse, "syntax", t.line, t.col, message.into())
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i).map(|t| &t.kind)
    }

    fn peek_at(&self, n: usize) -> Option<&Tok> {
        self.t.get(self.i + n).map(|t| &t.kind)
    }

    /// Error at token `idx`, or at the last token of the block when past the end.
    fn err_at(&self, idx: usize, message: &str) -> Diagnostic {
        let t = self.t.get(idx).or(self.t.last()).expect("block has tokens");
        syntax(t, message)
    }

    fn err(&self, message: &str) -> Diagnostic {
        self.err_at(self.i, message)
    }

    fn kw(&self, k: Kw) -> bool {
        self.peek() == Some(&Tok::Keyword(k))
    }

    fn op(&self, o: Op) -> bool {
        self.peek() == Some(&Tok::Op(o))
    }

    fn eat_kw(&mut self, k: Kw) -> bool {
        let hit = self.kw(k);
        self.i += usize::from(hit);
        hit
    }

    fn eat_op(&mut self, o: Op) -> bool {
        let hit = self.op(o);
        self.i += usize::from(hit);
        hit
    }

    fn expect_kw(&mut self, k: Kw) -> R<()> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            Err(self.err(&alloc::format!("expected {k:?}")))
        }
    }

    fn expect_op(&mut self, o: Op) -> R<()> {
        if self.eat_op(o) {
            Ok(())
        } else {
            Err(self.err(&alloc::format!("expected {o:?}")))
        }
    }

    fn term(&mut self) -> R<String> {
        if let Some(Tok::Term(s)) = self.peek() {
            let s = s.clone();
            self.i += 1;
            Ok(s)
        } else {
            Err(self.err("expected a term"))
        }
    }

    fn value(&mut self) -> R<String> {
        if let Some(Tok::Value(s)) = self.peek() {
            let s = s.clone();
            self.i += 1;
            Ok(s)
        } else {
            Err(self.err("expected a value"))
        }
    }

    /// Records the path `p` read from token `first` to the last token consumed.
    fn note_term(&mut self, first: usize, p: &[String]) {
        let text = p.join(".");
        if self.terms.iter().any(|t| t.text == text) {
            return;
        }
        let (a, z) = (&self.t[first], &self.t[self.i - 1]);
        let width = p.last().map_or(0, |s| s.chars().count() as u32);
        self.terms.push(TermPos {
            text,
            start: (a.line, a.col),
            end: (z.line, z.col + width - 1),
        });
    }

    fn path(&mut self) -> R<Path> {
        let first = self.i;
        let mut p = vec![self.term()?];
        self.note_term(first, &p);
        while self.eat_op(Op::Dot) {
            p.push(self.term()?);
            self.note_term(first, &p);
        }
        Ok(p)
    }

    fn at_end(&self) -> R<()> {
        if self.i == self.t.len() {
            Ok(())
        } else {
            Err(self.err("unexpected token"))
        }
    }

    fn binder(&mut self) -> R<Option<Binder>> {
        let q = match self.peek() {
            Some(Tok::Keyword(Kw::Forall)) => Quant::Forall,
            Some(Tok::Keyword(Kw::Exists)) => Quant::Exists,
            Some(Tok::Keyword(Kw::Unique)) => Quant::Unique,
            _ => return Ok(None),
        };
        self.i += 1;
        let var = self.term()?;
        self.note_term(self.i - 1, core::slice::from_ref(&var));
        let within = if self.eat_kw(Kw::In) {
            Some(self.path()?)
        } else {
            None
        };
        Ok(Some(Binder { q, var, within }))
    }

    fn scope(&mut self) -> R<Vec<Binder>> {
        let mut v = Vec::new();
        while let Some(b) = self.binder()? {
            v.push(b);
        }
        Ok(v)
    }

    fn expr(&mut self) -> R<Expr> {
        let d = self.disj()?;
        self.expr_from(d)
    }

    /// Continues `expr` from a disjunction already read.
    fn expr_from(&mut self, first: Expr) -> R<Expr> {
        if self.eat_kw(Kw::Implies) {
            let r = self.disj()?;
            return Ok(Expr::Implies(Box::new(first), Box::new(r)));
        }
        Ok(first)
    }

    fn disj(&mut self) -> R<Expr> {
        let c = self.conj()?;
        self.disj_from(c)
    }

    /// Continues `disj` from a conjunction already read.
    fn disj_from(&mut self, first: Expr) -> R<Expr> {
        let mut v = vec![first];
        while self.eat_kw(Kw::Or) {
            v.push(self.conj()?);
        }
        Ok(if v.len() == 1 {
            v.remove(0)
        } else {
            Expr::Or(v)
        })
    }

    fn conj(&mut self) -> R<Expr> {
        let u = self.unary()?;
        self.conj_from(u)
    }

    /// Continues `conj` from a unary already read.
    fn conj_from(&mut self, first: Expr) -> R<Expr> {
        let mut v = vec![first];
        while self.eat_kw(Kw::And) {
            v.push(self.unary()?);
        }
        Ok(if v.len() == 1 {
            v.remove(0)
        } else {
            Expr::And(v)
        })
    }

    fn unary(&mut self) -> R<Expr> {
        if self.eat_kw(Kw::Not) {
            return Ok(Expr::Not(Box::new(self.atom()?)));
        }
        self.atom()
    }

    fn cmp_op(&mut self) -> Option<CmpOp> {
        let op = match self.peek()? {
            Tok::Op(Op::Eq) => CmpOp::Eq,
            Tok::Op(Op::Ne) => CmpOp::Ne,
            Tok::Op(Op::Lt) => CmpOp::Lt,
            Tok::Op(Op::Le) => CmpOp::Le,
            Tok::Op(Op::Gt) => CmpOp::Gt,
            Tok::Op(Op::Ge) => CmpOp::Ge,
            Tok::Keyword(Kw::In) => CmpOp::In,
            Tok::Keyword(Kw::Precedes) => CmpOp::Precedes,
            _ => return None,
        };
        self.i += 1;
        Some(op)
    }

    fn atom(&mut self) -> R<Expr> {
        if self.eat_op(Op::LParen) {
            let e = self.expr()?;
            self.expect_op(Op::RParen)?;
            return Ok(e);
        }
        let start = self.i;
        let l = self.operand()?;
        self.atom_from(l, start)
    }

    /// Continues `atom` from an operand read at token index `start`.
    fn atom_from(&mut self, l: Operand, start: usize) -> R<Expr> {
        if let Some(op) = self.cmp_op() {
            return Ok(Expr::Cmp(l, op, self.operand()?));
        }
        match l {
            Operand::Path(p) => Ok(Expr::Path(p)),
            Operand::Call(c) => Ok(Expr::Call(c)),
            _ => Err(self.err_at(start, "expected a condition")),
        }
    }

    /// Whether the next token starts a path (a term not followed by `(`).
    fn at_path(&self) -> bool {
        matches!(self.peek(), Some(Tok::Term(_))) && self.peek_at(1) != Some(&Tok::Op(Op::LParen))
    }

    /// Continues `expr` from an operand already read, through `atom`, `conj`, `disj`.
    fn expr_from_operand(&mut self, l: Operand, start: usize) -> R<Expr> {
        let a = self.atom_from(l, start)?;
        let c = self.conj_from(a)?;
        let d = self.disj_from(c)?;
        self.expr_from(d)
    }

    fn call(&mut self, name: String) -> R<Call> {
        self.expect_op(Op::LParen)?;
        let mut args = Vec::new();
        if !self.eat_op(Op::RParen) {
            args.push(self.operand()?);
            while self.eat_op(Op::Comma) {
                args.push(self.operand()?);
            }
            self.expect_op(Op::RParen)?;
        }
        Ok(Call { name, args })
    }

    fn operand(&mut self) -> R<Operand> {
        let Some(tok) = self.peek().cloned() else {
            return Err(self.err("expected an operand"));
        };
        match tok {
            Tok::Builtin(Builtin::Count) => {
                self.i += 1;
                self.expect_op(Op::LParen)?;
                let var = self.term()?;
                self.expect_kw(Kw::In)?;
                let within = self.path()?;
                let cond = if self.eat_op(Op::Colon) {
                    Some(self.expr()?)
                } else {
                    None
                };
                self.expect_op(Op::RParen)?;
                Ok(Operand::Count(Box::new(Count { var, within, cond })))
            }
            Tok::Builtin(b) => {
                self.i += 1;
                let name = match b {
                    Builtin::First => "first",
                    Builtin::Length => "length",
                    _ => "empty",
                };
                Ok(Operand::Call(self.call(name.into())?))
            }
            Tok::Term(name) if self.peek_at(1) == Some(&Tok::Op(Op::LParen)) => {
                self.i += 1;
                self.note_term(self.i - 1, core::slice::from_ref(&name));
                Ok(Operand::Call(self.call(name)?))
            }
            Tok::Term(_) => self.path_operand(),
            Tok::Value(v) => {
                self.i += 1;
                Ok(Operand::Value(v))
            }
            Tok::Literal(l) => {
                self.i += 1;
                Ok(Operand::Lit(l))
            }
            Tok::Op(Op::LBracket) => {
                self.i += 1;
                let mut v = vec![self.operand()?];
                while self.eat_op(Op::Comma) {
                    v.push(self.operand()?);
                }
                self.expect_op(Op::RBracket)?;
                Ok(Operand::Set(v))
            }
            _ => Err(self.err("expected an operand")),
        }
    }

    /// A path, or a difference of two paths (`Operand::Diff`, `-` is instants only).
    fn path_operand(&mut self) -> R<Operand> {
        let a = self.path()?;
        if self.eat_op(Op::Minus) {
            return Ok(Operand::Diff(a, self.path()?));
        }
        Ok(Operand::Path(a))
    }

    fn becomes(&mut self) -> R<(Path, String)> {
        let p = self.path()?;
        self.expect_kw(Kw::Becomes)?;
        Ok((p, self.value()?))
    }

    fn opt_when(&mut self) -> R<Option<Expr>> {
        if self.eat_kw(Kw::When) {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    fn when(&mut self) -> R<When> {
        self.expect_kw(Kw::When)?;
        if !self.at_path() {
            return Ok(When::Expr(self.expr()?));
        }
        let start = self.i;
        match self.path_operand()? {
            Operand::Path(p) => {
                if self.eat_kw(Kw::Created) {
                    return Ok(When::Created(p));
                }
                if self.eat_kw(Kw::Becomes) {
                    return Ok(When::Becomes(p, self.value()?));
                }
                Ok(When::Expr(self.expr_from_operand(Operand::Path(p), start)?))
            }
            l => Ok(When::Expr(self.expr_from_operand(l, start)?)),
        }
    }

    fn given(&mut self) -> R<Given> {
        self.expect_kw(Kw::Given)?;
        if !self.at_path() {
            return Ok(Given::Expr(self.expr()?));
        }
        let start = self.i;
        match self.path_operand()? {
            Operand::Path(p) => {
                if self.eat_kw(Kw::Was) {
                    return Ok(Given::Was(p, self.value()?));
                }
                Ok(Given::Expr(
                    self.expr_from_operand(Operand::Path(p), start)?,
                ))
            }
            l => Ok(Given::Expr(self.expr_from_operand(l, start)?)),
        }
    }

    fn ensure(&mut self) -> R<Expr> {
        self.expect_kw(Kw::Ensure)?;
        self.expr()
    }

    fn call_term(&mut self) -> R<Call> {
        let name = self.term()?;
        self.note_term(self.i - 1, core::slice::from_ref(&name));
        self.call(name)
    }

    fn acts(&mut self) -> R<Vec<Act>> {
        let mut acts = Vec::new();
        loop {
            if self.eat_kw(Kw::Only) {
                let actor = self.value()?;
                self.expect_kw(Kw::May)?;
                let call = self.call_term()?;
                let when = self.opt_when()?;
                acts.push(Act::Grant { actor, call, when });
            } else if self.eat_kw(Kw::Forbid) {
                let actor = self.value()?;
                self.expect_kw(Kw::From)?;
                acts.push(Act::Forbid {
                    actor,
                    call: self.call_term()?,
                });
            } else {
                return Ok(acts);
            }
        }
    }

    fn mv(&mut self) -> R<Move> {
        if self.eat_kw(Kw::Forall) {
            let var = self.term()?;
            self.expect_kw(Kw::In)?;
            let within = self.path()?;
            let cond = self.opt_when()?;
            self.expect_op(Op::Colon)?;
            let (path, to) = self.becomes()?;
            return Ok(Move::Each {
                var,
                within,
                cond,
                path,
                to,
            });
        }
        let (path, to) = self.becomes()?;
        Ok(Move::Set { path, to })
    }

    fn tr_item(&mut self) -> R<Option<TrItem>> {
        if self.eat_kw(Kw::Allow) {
            let path = self.path()?;
            let from = self.value()?;
            self.expect_kw(Kw::Becomes)?;
            let to = self.value()?;
            let mut more = Vec::new();
            while self.eat_kw(Kw::And) {
                more.push(self.mv()?);
            }
            let when = self.opt_when()?;
            return Ok(Some(TrItem::Allow(Allow {
                path,
                from,
                to,
                more,
                when,
            })));
        }
        if self.eat_kw(Kw::Forbid) {
            let path = self.path()?;
            let what = if self.eat_kw(Kw::Changes) {
                Forbidden::Changes
            } else {
                self.expect_kw(Kw::Becomes)?;
                Forbidden::Becomes(self.value()?)
            };
            let given = if self.eat_kw(Kw::Given) {
                let p = self.path()?;
                self.expect_kw(Kw::Was)?;
                Some((p, self.value()?))
            } else {
                None
            };
            return Ok(Some(TrItem::Forbid(ForbidTr { path, what, given })));
        }
        Ok(None)
    }

    fn deadline(&mut self) -> R<Deadline> {
        let kind = match self.peek() {
            Some(Tok::Keyword(Kw::Within)) => DeadlineKind::Within,
            Some(Tok::Keyword(Kw::ExpiresIn)) => DeadlineKind::ExpiresIn,
            Some(Tok::Keyword(Kw::After)) => DeadlineKind::After,
            Some(Tok::Keyword(Kw::Cooldown)) => DeadlineKind::Cooldown,
            Some(Tok::Keyword(Kw::At)) => DeadlineKind::At,
            _ => return Err(self.err("expected a deadline")),
        };
        self.i += 1;
        let arg = if kind == DeadlineKind::At {
            if !matches!(self.peek(), Some(Tok::Term(_))) {
                return Err(self.err("expected an instant path after \\at"));
            }
            DeadlineArg::Path(self.path()?)
        } else if let Some(Tok::Literal(Lit::Duration(ms))) = self.peek() {
            let ms = *ms;
            self.i += 1;
            DeadlineArg::Duration(ms)
        } else if matches!(self.peek(), Some(Tok::Term(_))) {
            DeadlineArg::Path(self.path()?)
        } else {
            return Err(self.err("expected a duration or a path"));
        };
        Ok(Deadline { kind, arg })
    }

    fn kind(&mut self, k: Kw) -> R<RuleKind> {
        let kind = match k {
            Kw::Invariant => {
                let scope = self.scope()?;
                if scope.is_empty() {
                    return Err(self.err("expected a binder"));
                }
                let except = if self.eat_kw(Kw::Except) || self.eat_kw(Kw::Unless) {
                    Some(self.expr()?)
                } else {
                    None
                };
                RuleKind::Invariant {
                    scope,
                    except,
                    ensure: self.ensure()?,
                }
            }
            Kw::Refusal => {
                let scope = self.scope()?;
                let when = self.when()?;
                self.expect_kw(Kw::Reject)?;
                self.expect_kw(Kw::With)?;
                let reject = self.term()?;
                self.note_term(self.i - 1, core::slice::from_ref(&reject));
                RuleKind::Refusal {
                    scope,
                    when,
                    reject,
                }
            }
            Kw::Policy => RuleKind::Policy { acts: self.acts()? },
            Kw::Transition => {
                let binder = self.binder()?;
                let initial = if self.eat_kw(Kw::Initial) {
                    Some(self.expr()?)
                } else {
                    None
                };
                let mut items = Vec::new();
                while let Some(item) = self.tr_item()? {
                    items.push(item);
                }
                RuleKind::Transition {
                    binder,
                    initial,
                    items,
                }
            }
            Kw::Temporal => {
                let when = self.when()?;
                let deadline = self.deadline()?;
                let unless = if self.eat_kw(Kw::Unless) {
                    Some(self.expr()?)
                } else {
                    None
                };
                self.expect_kw(Kw::Then)?;
                let (path, to) = self.becomes()?;
                RuleKind::Temporal {
                    when,
                    deadline,
                    unless,
                    then: Effect { path, to },
                }
            }
            Kw::Property => {
                let scope = self.scope()?;
                if scope.is_empty() {
                    return Err(self.err("expected a binder"));
                }
                let given = self.given()?;
                RuleKind::Property {
                    scope,
                    given,
                    ensure: self.ensure()?,
                }
            }
            _ => {
                self.expect_kw(Kw::When)?;
                let when = self.path()?;
                let outage = match self.peek() {
                    Some(Tok::Keyword(Kw::Unavailable)) => Outage::Unavailable,
                    Some(Tok::Keyword(Kw::TimesOut)) => Outage::TimesOut,
                    Some(Tok::Keyword(Kw::Full)) => Outage::Full,
                    _ => return Err(self.err("expected an outage")),
                };
                self.i += 1;
                RuleKind::Degraded {
                    when,
                    outage,
                    ensure: self.ensure()?,
                }
            }
        };
        self.at_end()?;
        Ok(kind)
    }

    /// One block: primitive, id, title, body. Returns the rule and its id position.
    fn rule(&mut self) -> R<(Rule, u32, u32)> {
        let Some(&Tok::Keyword(k)) = self.peek() else {
            return Err(self.err("expected a primitive"));
        };
        let (line, col) = (self.t[0].line, self.t[0].col);
        self.i = 1;
        let (id, id_line, id_col) = match self.peek() {
            Some(Tok::Id(s)) => (s.clone(), self.t[1].line, self.t[1].col),
            _ => return Err(self.err("expected an id")),
        };
        self.i += 1;
        if id.split('-').next() != Some(prefix(k)) {
            self.soft.push(Diagnostic::at(
                Source::Parse,
                "id_prefix",
                id_line,
                id_col,
                alloc::format!("id of a {k:?} starts with {}", prefix(k)),
            ));
        }
        let Some(Tok::Title(title)) = self.peek() else {
            return Err(self.err("expected a title"));
        };
        let title = title.clone();
        self.i += 1;
        let kind = self.kind(k)?;
        let rule = Rule {
            id,
            title,
            line,
            col,
            kind,
            terms: core::mem::take(&mut self.terms),
            end: (0, 0),
        };
        Ok((rule, id_line, id_col))
    }
}

fn header(toks: &[Token]) -> R<(String, Rigor, u32)> {
    let mut p = P {
        t: toks,
        i: 0,
        soft: Vec::new(),
        terms: Vec::new(),
    };
    if toks.is_empty() {
        return Err(Diagnostic::at(
            Source::Parse,
            "syntax",
            1,
            1,
            "expected \\domain".into(),
        ));
    }
    p.expect_kw(Kw::Domain)?;
    let domain = p.term()?;
    let (mut rigor, mut bound) = (Rigor::Gen, 8);
    loop {
        if p.eat_kw(Kw::Rigor) {
            rigor = match p.value()?.as_str() {
                "Full" => Rigor::Full,
                "Std" => Rigor::Std,
                "Gen" => Rigor::Gen,
                _ => return Err(p.err_at(p.i - 1, "rigor is Full, Std or Gen")),
            };
        } else if p.eat_kw(Kw::Bound) {
            bound = match p.peek() {
                Some(Tok::Literal(Lit::Int(n))) => u32::try_from(*n).ok(),
                _ => None,
            }
            .ok_or_else(|| p.err("expected a whole number"))?;
            p.i += 1;
        } else {
            break;
        }
    }
    p.at_end()?;
    Ok((domain, rigor, bound))
}

/// Last character of the line of `last`, the block's last token: nothing else can follow it there.
fn block_end(src: &str, last: &Token) -> (u32, u32) {
    let line = src.lines().nth(last.line as usize - 1).unwrap_or("");
    (last.line, line.trim_end().chars().count() as u32)
}

/// The rules that parsed and every diagnostic, sorted by `(line, col)`; an error skips to the next primitive.
pub fn parse(src: &str) -> (Law, Vec<Diagnostic>) {
    let (toks, mut diags) = lex(src);
    // A block starts at a primitive keyword that opens its line.
    let starts: Vec<usize> = (0..toks.len())
        .filter(|&i| {
            matches!(toks[i].kind, Tok::Keyword(k) if is_primitive(k))
                && (i == 0 || toks[i - 1].line != toks[i].line)
        })
        .collect();
    let head_end = starts.first().copied().unwrap_or(toks.len());
    let mut law = Law {
        domain: String::new(),
        rigor: Rigor::default(),
        bound: 8,
        rules: Vec::new(),
    };
    match header(&toks[..head_end]) {
        Ok((domain, rigor, bound)) => (law.domain, law.rigor, law.bound) = (domain, rigor, bound),
        Err(d) => diags.push(d),
    }
    let mut first_line: BTreeMap<String, u32> = BTreeMap::new();
    for (n, &s) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(toks.len());
        let mut p = P {
            t: &toks[s..end],
            i: 0,
            soft: Vec::new(),
            terms: Vec::new(),
        };
        let res = p.rule();
        diags.append(&mut p.soft);
        match res {
            Ok((mut rule, id_line, id_col)) => {
                rule.end = block_end(src, &toks[end - 1]);
                if let Some(first) = first_line.get(&rule.id) {
                    diags.push(Diagnostic::at(
                        Source::Parse,
                        "duplicate_id",
                        id_line,
                        id_col,
                        alloc::format!("{} already defined at line {first}", rule.id),
                    ));
                } else {
                    first_line.insert(rule.id.clone(), rule.line);
                }
                law.rules.push(rule);
            }
            Err(d) => diags.push(d),
        }
    }
    diags.sort_by_key(|d| (d.line(), d.col()));
    (law, diags)
}
