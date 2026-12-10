//! Boundary examples of a rule (lang 8, L-24).
use crate::{
    ast::{
        Act, CmpOp, DeadlineArg, DeadlineKind, Expr, Given, Move, Operand, Rule, RuleKind, TrItem,
        When,
    },
    lex::Lit,
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The comparison holds.
    In,
    Out,
    /// A deadline probe.
    Probe,
}

/// `subject` is the path or call text (`discount`, `length(note)`) or the deadline keyword (`expires_in`); `value` is printed (`51%`, `1.49`, `7199999ms`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub mark: Mark,
    pub subject: String,
    pub value: String,
}

/// Ascending by value per comparison, in rule order.
pub fn of_rule(rule: &Rule) -> Vec<Example> {
    let mut out = Vec::new();
    match &rule.kind {
        RuleKind::Invariant { except, ensure, .. } => {
            opt(&mut out, except);
            expr(&mut out, ensure);
        }
        RuleKind::Refusal { when, .. } => when_of(&mut out, when),
        RuleKind::Policy { acts } => {
            for a in acts {
                if let Act::Grant { when, .. } = a {
                    opt(&mut out, when);
                }
            }
        }
        RuleKind::Transition { initial, items, .. } => {
            opt(&mut out, initial);
            for it in items {
                if let TrItem::Allow(a) = it {
                    for m in &a.more {
                        if let Move::Each { cond, .. } = m {
                            opt(&mut out, cond);
                        }
                    }
                    opt(&mut out, &a.when);
                }
            }
        }
        RuleKind::Temporal {
            when,
            deadline,
            unless,
            ..
        } => {
            when_of(&mut out, when);
            if let DeadlineArg::Duration(ms) = deadline.arg {
                let subject = match deadline.kind {
                    DeadlineKind::Within => "within",
                    DeadlineKind::ExpiresIn => "expires_in",
                    DeadlineKind::After => "after",
                    DeadlineKind::Cooldown => "cooldown",
                    DeadlineKind::At => todo!("ST-132 follow-up: \\at"),
                };
                for d in [-1, 0, 1] {
                    out.push(Example {
                        mark: Mark::Probe,
                        subject: subject.to_string(),
                        value: format!("{}ms", i128::from(ms) + d),
                    });
                }
            }
            opt(&mut out, unless);
        }
        RuleKind::Property { given, ensure, .. } => {
            if let Given::Expr(e) = given {
                expr(&mut out, e);
            }
            expr(&mut out, ensure);
        }
        RuleKind::Degraded { ensure, .. } => expr(&mut out, ensure),
    }
    out
}

fn opt(out: &mut Vec<Example>, e: &Option<Expr>) {
    if let Some(e) = e {
        expr(out, e);
    }
}

fn when_of(out: &mut Vec<Example>, w: &When) {
    if let When::Expr(e) = w {
        expr(out, e);
    }
}

fn expr(out: &mut Vec<Example>, e: &Expr) {
    match e {
        Expr::Implies(a, b) => {
            expr(out, a);
            expr(out, b);
        }
        Expr::Or(v) | Expr::And(v) => v.iter().for_each(|x| expr(out, x)),
        Expr::Not(x) => expr(out, x),
        Expr::Cmp(a, op, b) => cmp(out, a, *op, b),
        Expr::Call(_) | Expr::Path(_) => {}
    }
}

fn subject(o: &Operand) -> Option<String> {
    match o {
        Operand::Path(p) => Some(p.join(".")),
        Operand::Call(c) => {
            let args: Vec<String> = c.args.iter().filter_map(subject).collect();
            Some(format!("{}({})", c.name, args.join(", ")))
        }
        Operand::Value(v) => Some(v.clone()),
        _ => None,
    }
}

fn flip(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Lt => CmpOp::Gt,
        CmpOp::Le => CmpOp::Ge,
        CmpOp::Gt => CmpOp::Lt,
        CmpOp::Ge => CmpOp::Le,
        o => o,
    }
}

fn cmp(out: &mut Vec<Example>, a: &Operand, op: CmpOp, b: &Operand) {
    let (subj, lit, op) = match (a, b) {
        (Operand::Path(_) | Operand::Call(_), Operand::Lit(l)) => (a, l, op),
        (Operand::Lit(l), Operand::Path(_) | Operand::Call(_)) => (b, l, flip(op)),
        _ => return,
    };
    let Some(subj) = subject(subj) else { return };
    use CmpOp::*;
    use Mark::{In, Out};
    let rows: &[(Mark, i8)] = match op {
        Gt => &[(Out, 0), (In, 1)],
        Ge => &[(Out, -1), (In, 0)],
        Lt => &[(In, -1), (Out, 0)],
        Le => &[(In, 0), (Out, 1)],
        Eq => &[(Out, -1), (In, 0), (Out, 1)],
        Ne => &[(In, -1), (Out, 0), (In, 1)],
        _ => return,
    };
    for &(mark, d) in rows {
        out.push(Example {
            mark,
            subject: subj.clone(),
            value: shift(lit, d),
        });
    }
}

/// The literal moved by `d` steps: int 1, decimal one unit of its scale, percent 1%, duration 1 ms.
fn shift(l: &Lit, d: i8) -> String {
    let d = i128::from(d);
    match l {
        Lit::Int(n) => format!("{}", i128::from(*n) + d),
        Lit::Decimal(x) => decimal(i128::from(x.units) + d, x.scale),
        Lit::Percent(x) => {
            let step = 10i128.pow(u32::from(x.scale));
            format!("{}%", decimal(i128::from(x.units) + d * step, x.scale))
        }
        Lit::Duration(ms) => format!("{}ms", i128::from(*ms) + d),
    }
}

fn decimal(units: i128, scale: u8) -> String {
    let sign = if units < 0 { "-" } else { "" };
    let s = format!("{:0>w$}", units.unsigned_abs(), w = usize::from(scale) + 1);
    let cut = s.len() - usize::from(scale);
    if scale == 0 {
        format!("{sign}{s}")
    } else {
        format!("{sign}{}.{}", &s[..cut], &s[cut..])
    }
}
