use crate::ast::*;
use crate::lex::{Decimal, Lit};
use alloc::{format, string::String, vec::Vec};
use core::fmt::Write;
use sha2::{Digest, Sha256};

fn path(p: &Path) -> String {
    p.join(".")
}

fn decimal(d: Decimal) -> String {
    let s = format!("{:0>w$}", d.units, w = usize::from(d.scale) + 1);
    let cut = s.len() - usize::from(d.scale);
    if d.scale == 0 {
        s
    } else {
        format!("{}.{}", &s[..cut], &s[cut..])
    }
}

fn lit(l: &Lit) -> String {
    match l {
        Lit::Int(n) => format!("{n}"),
        Lit::Decimal(d) => decimal(*d),
        Lit::Percent(d) => format!("{}%", decimal(*d)),
        Lit::Duration(ms) => format!("{ms}ms"),
    }
}

fn call(c: &Call) -> String {
    let args: Vec<String> = c.args.iter().map(operand).collect();
    format!("{}({})", c.name, args.join(", "))
}

fn operand(o: &Operand) -> String {
    match o {
        Operand::Path(p) => path(p),
        Operand::Value(v) => v.clone(),
        Operand::Lit(l) => lit(l),
        Operand::Call(c) => call(c),
        Operand::Set(v) => {
            let items: Vec<String> = v.iter().map(operand).collect();
            format!("[{}]", items.join(", "))
        }
        Operand::Count(c) => match &c.cond {
            Some(e) => format!("count({} \\in {} : {})", c.var, path(&c.within), expr(e, 0)),
            None => format!("count({} \\in {})", c.var, path(&c.within)),
        },
        Operand::Diff(a, b) => format!("{} - {}", path(a), path(b)),
    }
}

fn level(e: &Expr) -> u8 {
    match e {
        Expr::Implies(..) => 0,
        Expr::Or(_) => 1,
        Expr::And(_) => 2,
        _ => 3,
    }
}

/// `e` printed, in parentheses when it binds looser than `min`.
fn expr(e: &Expr, min: u8) -> String {
    let join = |v: &[Expr], sep: &str, m: u8| {
        let parts: Vec<String> = v.iter().map(|x| expr(x, m)).collect();
        parts.join(sep)
    };
    let s = match e {
        Expr::Implies(l, r) => format!("{} \\implies {}", expr(l, 1), expr(r, 1)),
        Expr::Or(v) => join(v, " \\or ", 1),
        Expr::And(v) => join(v, " \\and ", 2),
        Expr::Not(x) => match **x {
            Expr::Cmp(..) | Expr::Call(_) | Expr::Path(_) => format!("\\not {}", expr(x, 3)),
            _ => format!("\\not ({})", expr(x, 0)),
        },
        Expr::Cmp(l, op, r) => {
            let op = match op {
                CmpOp::Eq => "=",
                CmpOp::Ne => "!=",
                CmpOp::Lt => "<",
                CmpOp::Le => "<=",
                CmpOp::Gt => ">",
                CmpOp::Ge => ">=",
                CmpOp::In => "\\in",
                CmpOp::Precedes => "\\precedes",
            };
            format!("{} {op} {}", operand(l), operand(r))
        }
        Expr::Call(c) => call(c),
        Expr::Path(p) => path(p),
    };
    if level(e) < min { format!("({s})") } else { s }
}

fn binders(out: &mut String, scope: &[Binder]) {
    for b in scope {
        let q = match b.q {
            Quant::Forall => "\\forall",
            Quant::Exists => "\\exists",
            Quant::Unique => "\\unique",
        };
        let _ = write!(out, " {q} {}", b.var);
        if let Some(w) = &b.within {
            let _ = write!(out, " \\in {}", path(w));
        }
    }
}

fn opt_expr(out: &mut String, kw: &str, e: &Option<Expr>) {
    if let Some(e) = e {
        let _ = write!(out, " {kw} {}", expr(e, 0));
    }
}

fn when(out: &mut String, w: &When) {
    match w {
        When::Expr(e) => opt_expr(out, "\\when", &Some(e.clone())),
        When::Created(p) => {
            let _ = write!(out, " \\when {} \\created", path(p));
        }
        When::Becomes(p, v) => {
            let _ = write!(out, " \\when {} \\becomes {v}", path(p));
        }
    }
}

/// Tokens in grammar order, one space, no title, durations in ms (lang 6).
pub fn canonical(rule: &Rule) -> String {
    let mut o = String::new();
    let (kw, id) = match &rule.kind {
        RuleKind::Invariant { .. } => ("\\invariant", &rule.id),
        RuleKind::Refusal { .. } => ("\\refusal", &rule.id),
        RuleKind::Policy { .. } => ("\\policy", &rule.id),
        RuleKind::Transition { .. } => ("\\transition", &rule.id),
        RuleKind::Temporal { .. } => ("\\temporal", &rule.id),
        RuleKind::Property { .. } => ("\\property", &rule.id),
        RuleKind::Degraded { .. } => ("\\degraded", &rule.id),
    };
    let _ = write!(o, "{kw} {id}");
    match &rule.kind {
        RuleKind::Invariant {
            scope,
            except,
            ensure,
        } => {
            binders(&mut o, scope);
            opt_expr(&mut o, "\\except", except);
            opt_expr(&mut o, "\\ensure", &Some(ensure.clone()));
        }
        RuleKind::Refusal {
            scope,
            when: w,
            reject,
        } => {
            binders(&mut o, scope);
            when(&mut o, w);
            let _ = write!(o, " \\reject \\with {reject}");
        }
        RuleKind::Policy { acts } => {
            for a in acts {
                match a {
                    Act::Grant {
                        actor,
                        call: c,
                        when,
                    } => {
                        let _ = write!(o, " \\only {actor} \\may {}", call(c));
                        opt_expr(&mut o, "\\when", when);
                    }
                    Act::Forbid { actor, call: c } => {
                        let _ = write!(o, " \\forbid {actor} \\from {}", call(c));
                    }
                }
            }
        }
        RuleKind::Transition {
            binder,
            initial,
            items,
        } => {
            binders(&mut o, binder.as_slice());
            opt_expr(&mut o, "\\initial", initial);
            for item in items {
                tr_item(&mut o, item);
            }
        }
        RuleKind::Temporal {
            when: w,
            deadline,
            unless,
            then,
        } => {
            when(&mut o, w);
            let kw = match deadline.kind {
                DeadlineKind::Within => "\\within",
                DeadlineKind::ExpiresIn => "\\expires_in",
                DeadlineKind::After => "\\after",
                DeadlineKind::Cooldown => "\\cooldown",
                DeadlineKind::At => todo!("ST-130 follow-up: \\at"),
            };
            let arg = match &deadline.arg {
                DeadlineArg::Duration(ms) => format!("{ms}ms"),
                DeadlineArg::Path(p) => path(p),
            };
            let _ = write!(o, " {kw} {arg}");
            opt_expr(&mut o, "\\unless", unless);
            let _ = write!(o, " \\then {} \\becomes {}", path(&then.path), then.to);
        }
        RuleKind::Property {
            scope,
            given,
            ensure,
        } => {
            binders(&mut o, scope);
            match given {
                Given::Expr(e) => opt_expr(&mut o, "\\given", &Some(e.clone())),
                Given::Was(p, v) => {
                    let _ = write!(o, " \\given {} \\was {v}", path(p));
                }
            }
            opt_expr(&mut o, "\\ensure", &Some(ensure.clone()));
        }
        RuleKind::Degraded {
            when,
            outage,
            ensure,
        } => {
            let out = match outage {
                Outage::Unavailable => "\\unavailable",
                Outage::TimesOut => "\\times_out",
                Outage::Full => "\\full",
            };
            let _ = write!(o, " \\when {} {out}", path(when));
            opt_expr(&mut o, "\\ensure", &Some(ensure.clone()));
        }
    }
    o
}

fn tr_item(o: &mut String, item: &TrItem) {
    match item {
        TrItem::Allow(a) => {
            let _ = write!(
                o,
                " \\allow {} {} \\becomes {}",
                path(&a.path),
                a.from,
                a.to
            );
            for m in &a.more {
                match m {
                    Move::Set { path: p, to } => {
                        let _ = write!(o, " \\and {} \\becomes {to}", path(p));
                    }
                    Move::Each {
                        var,
                        within,
                        cond,
                        path: p,
                        to,
                    } => {
                        let _ = write!(o, " \\and \\forall {var} \\in {}", path(within));
                        opt_expr(o, "\\when", cond);
                        let _ = write!(o, " : {} \\becomes {to}", path(p));
                    }
                }
            }
            opt_expr(o, "\\when", &a.when);
        }
        TrItem::Forbid(f) => {
            let _ = write!(o, " \\forbid {}", path(&f.path));
            match &f.what {
                Forbidden::Becomes(v) => {
                    let _ = write!(o, " \\becomes {v}");
                }
                Forbidden::Changes => o.push_str(" \\changes"),
            }
            if let Some((p, v)) = &f.given {
                let _ = write!(o, " \\given {} \\was {v}", path(p));
            }
        }
    }
}

fn sha_hex(text: &str) -> String {
    let mut hex = String::new();
    for b in Sha256::digest(text.as_bytes()) {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// Lowercase sha256 hex of the canonical text.
pub fn rule_hash(rule: &Rule) -> String {
    sha_hex(&canonical(rule))
}

/// Lowercase sha256 hex of the rule hashes, sorted and joined by `\n`.
pub fn law_hash(law: &Law) -> String {
    let mut hashes: Vec<String> = law.rules.iter().map(rule_hash).collect();
    hashes.sort();
    sha_hex(&hashes.join("\n"))
}
