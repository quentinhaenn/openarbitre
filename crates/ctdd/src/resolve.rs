//! Name resolution against code, by case conversion only (lang 7.1, L-17, L-19).
use crate::{
    ast::{
        Act, Binder, Call, CmpOp, DeadlineArg, Expr, Forbidden, Given, Law, Move, Operand, Rule,
        RuleKind, TermPos, TrItem, When,
    },
    check::Severity,
    diag::{Diagnostic, Pos, Range, Source},
    sort::{Sort, Sorts},
    symbols::{Report, Sym, SymKind, Symbols},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Exact,
    Ambiguous,
    Missing,
}

/// `term` as the law writes it (`quote`, `quote.final_price`, `Employee`, `price`); `ids` sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub term: String,
    pub status: Status,
    pub ids: Vec<String>,
    pub sym: Option<Sym>,
}

/// `sort_mismatch` by type text: `bool` for a bool path; `i8..i128`, `u8..u128`, `isize`, `usize` or a name ending in `Decimal`/`Money` for a number; else mismatch.
/// Reports: `missing`, `ambiguous`, `enum_mismatch`, `sort_mismatch`; `missing` is a warning when `code_written` is false.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub resolutions: Vec<Resolution>,
    pub reports: Vec<Report>,
}

const BUILTINS: [&str; 4] = ["length", "empty", "count", "first"];

pub fn resolve(law: &Law, sorts: &Sorts, syms: &dyn Symbols, code_written: bool) -> Resolved {
    let mut r = Resolver {
        syms,
        sorts,
        code_written,
        res: BTreeMap::new(),
        reports: Vec::new(),
        seen: BTreeSet::new(),
        bound: Vec::new(),
        line: 1,
        terms: Vec::new(),
    };
    for rule in &law.rules {
        r.rule(rule);
    }
    Resolved {
        resolutions: r.res.into_values().collect(),
        reports: r.reports,
    }
}

fn pascal(t: &str) -> String {
    t.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| {
                f.to_uppercase().chain(c).collect::<String>()
            })
        })
        .collect()
}

fn last(id: &str) -> &str {
    id.rsplit("::").next().unwrap_or(id)
}

fn is_number(ty: &str) -> bool {
    matches!(
        ty,
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
    ) || ty.ends_with("Decimal")
        || ty.ends_with("Money")
}

struct Resolver<'a> {
    syms: &'a dyn Symbols,
    sorts: &'a Sorts,
    code_written: bool,
    res: BTreeMap<String, Resolution>,
    reports: Vec<Report>,
    seen: BTreeSet<String>,
    /// Variables bound to a list (`\in`): their paths are elements, not code names.
    bound: Vec<String>,
    line: u32,
    /// Spans of the current rule's terms.
    terms: Vec<TermPos>,
}

impl Resolver<'_> {
    fn report(&mut self, sev: Severity, code: &'static str, message: String) {
        if !self.seen.insert(format!("{code} {message}")) {
            return;
        }
        self.reports.push(Report {
            severity: sev,
            file: String::new(),
            diag: Diagnostic {
                severity: sev,
                ..Diagnostic::at(Source::Resolve, code, self.line, 1, message)
            },
        });
    }

    /// `report`, the range being the term as written when its position is known.
    fn report_term(&mut self, sev: Severity, code: &'static str, message: String, term: &str) {
        let n = self.reports.len();
        self.report(sev, code, message);
        let span = self.terms.iter().find(|t| t.text == term);
        if let (true, Some(t)) = (self.reports.len() > n, span) {
            self.reports[n].diag.range = Some(Range {
                start: Pos {
                    line: t.start.0,
                    col: t.start.1,
                },
                end: Pos {
                    line: t.end.0,
                    col: t.end.1,
                },
            });
        }
    }

    fn collect(&self, names: &[(&str, &[SymKind])]) -> Vec<Sym> {
        let mut out: BTreeMap<String, Sym> = BTreeMap::new();
        for (name, kinds) in names {
            for s in self.syms.lookup(name) {
                if kinds.contains(&s.kind) {
                    out.insert(s.id.clone(), s);
                }
            }
        }
        out.into_values().collect()
    }

    fn finish(&mut self, term: &str, found: Vec<Sym>) -> Option<Sym> {
        let ids: Vec<String> = found.iter().map(|s| s.id.clone()).collect();
        let (status, sym) = match found.len() {
            0 => (Status::Missing, None),
            1 => (Status::Exact, found.into_iter().next()),
            _ => (Status::Ambiguous, None),
        };
        match status {
            Status::Missing => {
                let sev = if self.code_written {
                    Severity::Error
                } else {
                    Severity::Warning
                };
                self.report_term(
                    sev,
                    "missing",
                    format!("unresolved name `{term}`: not in the code"),
                    term,
                );
            }
            Status::Ambiguous => self.report_term(
                Severity::Error,
                "ambiguous",
                format!("`{term}` is ambiguous: {}", ids.join(", ")),
                term,
            ),
            Status::Exact => {}
        }
        self.res.insert(
            term.to_string(),
            Resolution {
                term: term.to_string(),
                status,
                ids,
                sym: sym.clone(),
            },
        );
        if let Some(s) = &sym {
            self.check_sort(term, s);
        }
        sym
    }

    fn head(&mut self, name: &str) -> Option<Sym> {
        if let Some(r) = self.res.get(name) {
            return r.sym.clone();
        }
        use SymKind::*;
        let (p, up) = (pascal(name), name.to_uppercase());
        let found = self.collect(&[
            (name, &[Type, Enum, Field, Fn, Const]),
            (&p, &[Type, Enum]),
            (&up, &[Const]),
        ]);
        self.finish(name, found)
    }

    /// The symbol of the whole path, when every segment resolved exactly.
    fn path(&mut self, p: &[String]) -> Option<Sym> {
        if p.is_empty() || self.bound.contains(&p[0]) {
            return None;
        }
        let mut cur = self.head(&p[0])?;
        for i in 1..p.len() {
            let term = p[..=i].join(".");
            if let Some(r) = self.res.get(&term) {
                cur = r.sym.clone()?;
                continue;
            }
            let owner = if cur.kind == SymKind::Field && !cur.ty.is_empty() {
                cur.ty.clone()
            } else {
                cur.id.clone()
            };
            let found = self.syms.member(&owner, &p[i]);
            cur = self.finish(&term, found)?;
        }
        Some(cur)
    }

    fn call(&mut self, c: &Call) {
        if !BUILTINS.contains(&c.name.as_str()) && !self.res.contains_key(&c.name) {
            let found = self.collect(&[(&c.name, &[SymKind::Fn])]);
            self.finish(&c.name, found);
        }
        for a in &c.args {
            self.operand(a);
        }
    }

    fn operand(&mut self, o: &Operand) -> Option<Sym> {
        match o {
            Operand::Path(p) => self.path(p),
            Operand::Call(c) => {
                self.call(c);
                None
            }
            Operand::Set(v) => {
                for x in v {
                    self.operand(x);
                }
                None
            }
            Operand::Count(c) => {
                self.path(&c.within);
                self.bound.push(c.var.clone());
                if let Some(e) = &c.cond {
                    self.expr(e);
                }
                self.bound.pop();
                None
            }
            Operand::Diff(a, b) => {
                self.path(a);
                self.path(b);
                None
            }
            Operand::Value(_) | Operand::Lit(_) => None,
        }
    }

    /// `v` resolved as a variant of the enum behind `p`; a value the enum lacks is an `enum_mismatch`, not a `missing`.
    fn value(&mut self, p: &[String], v: &str) {
        if self.res.contains_key(v) {
            self.path(p);
            return;
        }
        let Some(sym) = self.path(p) else { return };
        let Some(en) = self.enum_of(&sym) else { return };
        let found = self.syms.member(&en.id, v);
        if let [s] = found.as_slice() {
            self.res.insert(
                v.to_string(),
                Resolution {
                    term: v.to_string(),
                    status: Status::Exact,
                    ids: alloc::vec![s.id.clone()],
                    sym: Some(s.clone()),
                },
            );
        }
    }

    fn enum_of(&self, s: &Sym) -> Option<Sym> {
        match s.kind {
            SymKind::Enum => Some(s.clone()),
            SymKind::Field if !s.ty.is_empty() => self
                .syms
                .lookup(last(&s.ty))
                .into_iter()
                .find(|e| e.id == s.ty && e.kind == SymKind::Enum),
            _ => None,
        }
    }

    fn check_sort(&mut self, term: &str, s: &Sym) {
        let Some(sort) = self.sorts.get(term) else {
            return;
        };
        match sort {
            Sort::Enum(law) => {
                let known = matches!(s.kind, SymKind::Enum | SymKind::Type)
                    || (s.kind == SymKind::Field && !s.ty.is_empty());
                if !known {
                    return;
                }
                let Some(en) = self.enum_of(s) else {
                    self.report(
                        Severity::Error,
                        "enum_mismatch",
                        format!("`{term}` is an enumeration in the law, not in the code"),
                    );
                    return;
                };
                for m in law.iter().filter(|m| !en.members.contains(m)) {
                    self.report(
                        Severity::Error,
                        "enum_mismatch",
                        format!("`{term}`: `{m}` is in the law only"),
                    );
                }
                for m in en.members.iter().filter(|m| !law.contains(*m)) {
                    self.report(
                        Severity::Error,
                        "enum_mismatch",
                        format!("`{term}`: `{m}` is in the code only"),
                    );
                }
            }
            Sort::Bool if s.kind == SymKind::Field && !s.ty.is_empty() && s.ty != "bool" => {
                let m = format!("`{term}` is a bool in the law, `{}` in the code", s.ty);
                self.report(Severity::Error, "sort_mismatch", m);
            }
            Sort::Int | Sort::Decimal | Sort::Percent | Sort::Numeric
                if s.kind == SymKind::Field && !s.ty.is_empty() && !is_number(&s.ty) =>
            {
                let m = format!("`{term}` is a number in the law, `{}` in the code", s.ty);
                self.report(Severity::Error, "sort_mismatch", m);
            }
            _ => {}
        }
    }

    /// Two paths compared with `numeric` or `from_code` evidence must have compatible code types.
    fn compare(&mut self, a: &[String], b: &[String], sa: Option<Sym>, sb: Option<Sym>) {
        let (Some(x), Some(y)) = (sa, sb) else { return };
        let open = |t: &[String]| {
            matches!(
                self.sorts.get(&t.join(".")),
                Some(Sort::Numeric | Sort::FromCode)
            )
        };
        if !(open(a) || open(b)) || x.ty.is_empty() || y.ty.is_empty() {
            return;
        }
        if x.ty != y.ty && !(is_number(&x.ty) && is_number(&y.ty)) {
            let m = format!(
                "cannot compare `{}` ({}) with `{}` ({})",
                a.join("."),
                x.ty,
                b.join("."),
                y.ty
            );
            self.report(Severity::Error, "sort_mismatch", m);
        }
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Implies(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Or(v) | Expr::And(v) => v.iter().for_each(|x| self.expr(x)),
            Expr::Not(x) => self.expr(x),
            Expr::Call(c) => self.call(c),
            Expr::Path(p) => {
                self.path(p);
            }
            Expr::Cmp(a, op, b) => self.cmp(a, *op, b),
        }
    }

    fn cmp(&mut self, a: &Operand, _op: CmpOp, b: &Operand) {
        if let (Operand::Path(p), other) | (other, Operand::Path(p)) = (a, b) {
            match other {
                Operand::Value(v) => return self.value(p, v),
                Operand::Set(items) => {
                    for it in items {
                        match it {
                            Operand::Value(v) => self.value(p, v),
                            o => {
                                self.operand(o);
                            }
                        }
                    }
                    self.path(p);
                    return;
                }
                _ => {}
            }
        }
        let (sa, sb) = (self.operand(a), self.operand(b));
        if let (Operand::Path(pa), Operand::Path(pb)) = (a, b) {
            self.compare(pa, pb, sa, sb);
        }
    }

    fn scope(&mut self, bs: &[Binder]) -> usize {
        let mut n = 0;
        for b in bs {
            match &b.within {
                Some(w) => {
                    self.path(w);
                    self.bound.push(b.var.clone());
                    n += 1;
                }
                None => {
                    self.path(core::slice::from_ref(&b.var));
                }
            }
        }
        n
    }

    fn unscope(&mut self, n: usize) {
        let k = self.bound.len() - n;
        self.bound.truncate(k);
    }

    fn when(&mut self, w: &When) {
        match w {
            When::Expr(e) => self.expr(e),
            When::Created(p) => {
                self.path(p);
            }
            When::Becomes(p, v) => self.value(p, v),
        }
    }

    fn rule(&mut self, rule: &Rule) {
        self.line = rule.line;
        self.terms.clone_from(&rule.terms);
        match &rule.kind {
            RuleKind::Invariant {
                scope,
                except,
                ensure,
            } => {
                let n = self.scope(scope);
                if let Some(e) = except {
                    self.expr(e);
                }
                self.expr(ensure);
                self.unscope(n);
            }
            RuleKind::Refusal {
                scope,
                when,
                reject,
            } => {
                let n = self.scope(scope);
                self.when(when);
                self.unscope(n);
                self.reject(reject);
            }
            RuleKind::Policy { acts } => {
                for a in acts {
                    match a {
                        Act::Grant { call, when, .. } => {
                            self.call(call);
                            if let Some(e) = when {
                                self.expr(e);
                            }
                        }
                        Act::Forbid { call, .. } => self.call(call),
                    }
                }
            }
            RuleKind::Transition {
                binder,
                initial,
                items,
            } => {
                let n = self.scope(binder.as_slice());
                if let Some(e) = initial {
                    self.expr(e);
                }
                for it in items {
                    self.item(it);
                }
                self.unscope(n);
            }
            RuleKind::Temporal {
                when,
                deadline,
                unless,
                then,
            } => {
                self.when(when);
                if let DeadlineArg::Path(p) = &deadline.arg {
                    self.path(p);
                }
                if let Some(u) = unless {
                    self.expr(u);
                }
                self.value(&then.path, &then.to);
            }
            RuleKind::Property {
                scope,
                given,
                ensure,
            } => {
                let n = self.scope(scope);
                match given {
                    Given::Expr(e) => self.expr(e),
                    Given::Was(p, v) => self.value(p, v),
                }
                self.expr(ensure);
                self.unscope(n);
            }
            RuleKind::Degraded { when, ensure, .. } => {
                self.path(when);
                self.expr(ensure);
            }
        }
    }

    fn item(&mut self, it: &TrItem) {
        match it {
            TrItem::Allow(a) => {
                self.value(&a.path, &a.from);
                self.value(&a.path, &a.to);
                for m in &a.more {
                    match m {
                        Move::Set { path, to } => self.value(path, to),
                        Move::Each {
                            var,
                            within,
                            cond,
                            path,
                            to,
                        } => {
                            self.path(within);
                            self.bound.push(var.clone());
                            if let Some(c) = cond {
                                self.expr(c);
                            }
                            self.value(path, to);
                            self.bound.pop();
                        }
                    }
                }
                if let Some(w) = &a.when {
                    self.expr(w);
                }
            }
            TrItem::Forbid(f) => {
                self.path(&f.path);
                if let Forbidden::Becomes(v) = &f.what {
                    self.value(&f.path, v);
                }
                if let Some((p, v)) = &f.given {
                    self.value(p, v);
                }
            }
        }
    }

    /// A `\reject \with` term: a constant (`AUTHORIZATION_REQUIRED`) or an enum variant (`AuthorizationRequired`).
    fn reject(&mut self, term: &str) {
        use SymKind::*;
        let (p, up) = (pascal(term), term.to_uppercase());
        let found = self.collect(&[(&up, &[Const, Variant]), (&p, &[Const, Variant])]);
        self.finish(term, found);
    }
}
