//! Sort inference (lang 4.3, 4.4): from the tree alone, never declared.
use crate::{
    ast::{
        Binder, Call, CmpOp, DeadlineArg, Expr, Forbidden, Given, Law, Move, Operand, RuleKind,
        TrItem, When,
    },
    diag::Diagnostic,
    lex::Lit,
};
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Int,
    Decimal,
    Percent,
    Duration,
    Bool,
    /// The members the law names for the path.
    Enum(BTreeSet<String>),
    Instant,
    List(Box<Sort>),
    Entity,
    Text,
    Numeric,
    /// Two paths tested for equality with nothing else known: one sort, fixed by the code (lang 4.3).
    FromCode,
}

/// Key: a path (`quote.final_price`, a bound variable normalized to `work_item.phases[].state`) or a call (`length(note)`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sorts(pub BTreeMap<String, Sort>);

impl Sorts {
    pub fn get(&self, key: &str) -> Option<&Sort> {
        self.0.get(key)
    }
}

/// Key of a path: its head, when a bound variable, becomes `list[]` (lang 4.4).
pub(crate) fn norm(
    p: &[String],
    env: &[(String, String)],
    global: &BTreeMap<String, String>,
) -> String {
    let list = env
        .iter()
        .rev()
        .find(|(v, _)| *v == p[0])
        .map(|(_, l)| l)
        .or_else(|| global.get(&p[0]));
    match list {
        Some(l) => {
            let mut s = format!("{l}[]");
            for t in &p[1..] {
                s.push('.');
                s.push_str(t);
            }
            s
        }
        None => p.join("."),
    }
}

fn name(s: &Sort) -> &'static str {
    match s {
        Sort::Int => "int",
        Sort::Decimal => "decimal",
        Sort::Percent => "percent",
        Sort::Duration => "duration",
        Sort::Bool => "bool",
        Sort::Enum(_) => "enum",
        Sort::Instant => "instant",
        Sort::List(_) => "list",
        Sort::Entity => "entity",
        Sort::Text => "text",
        Sort::Numeric => "numeric",
        Sort::FromCode => "from_code",
    }
}

/// The sort holding both, `int` with `decimal` allowed.
fn join(a: &Sort, b: &Sort) -> Option<Sort> {
    match (a, b) {
        (Sort::Enum(x), Sort::Enum(y)) => Some(Sort::Enum(x.union(y).cloned().collect())),
        (Sort::Int, Sort::Decimal) | (Sort::Decimal, Sort::Int) => Some(Sort::Decimal),
        _ if a == b => Some(a.clone()),
        _ => None,
    }
}

fn enum_of(v: &str) -> Sort {
    Sort::Enum(BTreeSet::from([v.to_string()]))
}

#[derive(Clone)]
enum T {
    Key(String),
    S(Sort),
    Diff(usize),
    Skip,
}

struct Pending {
    a: String,
    b: String,
    line: u32,
    other: T,
}

#[derive(Default)]
struct Inf {
    global: BTreeMap<String, String>,
    env: Vec<(String, String)>,
    line: u32,
    res: BTreeMap<String, (Sort, u32)>,
    bad: BTreeSet<String>,
    weak: BTreeMap<String, Sort>,
    links: Vec<(String, String, CmpOp, u32)>,
    diffs: Vec<Pending>,
    firsts: Vec<(String, String)>,
    diags: Vec<Diagnostic>,
}

impl Inf {
    fn diag(&mut self, code: &'static str, line: u32, message: String) {
        self.diags.push(Diagnostic {
            code,
            line,
            col: 1,
            message,
        });
    }

    fn key(&self, p: &[String]) -> String {
        norm(p, &self.env, &self.global)
    }

    fn mismatch(&mut self, a: &Sort, b: &Sort) {
        let m = format!("cannot compare {} with {}", name(a), name(b));
        self.diag("sort_mismatch", self.line, m);
    }

    fn add(&mut self, key: &str, s: Sort) {
        if self.bad.contains(key) {
            return;
        }
        let line = self.line;
        match self.res.get(key).cloned() {
            None => {
                self.res.insert(key.to_string(), (s, line));
            }
            Some((old, ol)) => match join(&old, &s) {
                Some(j) => {
                    self.res.insert(key.to_string(), (j, ol));
                }
                None => {
                    let m = format!(
                        "`{key}` is {} (line {ol}) and {} (line {line})",
                        name(&old),
                        name(&s)
                    );
                    self.diag("sort_conflict", line, m);
                    self.bad.insert(key.to_string());
                }
            },
        }
    }

    fn enum_val(&mut self, p: &[String], v: &str) {
        let k = self.key(p);
        self.add(&k, enum_of(v));
    }

    /// Binds the scope; returns how many variables were pushed.
    fn bind(&mut self, bs: &[Binder]) -> usize {
        let mut n = 0;
        for b in bs {
            if let Some(w) = &b.within {
                let list = self.key(w);
                self.add(&list, Sort::List(Box::new(Sort::Entity)));
                self.global
                    .entry(b.var.clone())
                    .or_insert_with(|| list.clone());
                self.env.push((b.var.clone(), list));
                n += 1;
            }
        }
        n
    }

    fn unbind(&mut self, n: usize) {
        let k = self.env.len() - n;
        self.env.truncate(k);
    }

    fn rule(&mut self, kind: &RuleKind) {
        match kind {
            RuleKind::Invariant {
                scope,
                except,
                ensure,
            } => {
                let n = self.bind(scope);
                if let Some(e) = except {
                    self.expr(e);
                }
                self.expr(ensure);
                self.unbind(n);
            }
            RuleKind::Refusal { scope, when, .. } => {
                let n = self.bind(scope);
                self.when(when);
                self.unbind(n);
            }
            RuleKind::Policy { acts } => {
                for a in acts {
                    if let crate::ast::Act::Grant { when: Some(e), .. } = a {
                        self.expr(e);
                    }
                }
            }
            RuleKind::Transition {
                binder,
                initial,
                items,
            } => {
                let n = self.bind(binder.as_slice_ref());
                if let Some(e) = initial {
                    self.expr(e);
                }
                for it in items {
                    self.item(it);
                }
                self.unbind(n);
            }
            RuleKind::Temporal {
                when,
                deadline,
                unless,
                then,
            } => {
                self.when(when);
                if let DeadlineArg::Path(p) = &deadline.arg {
                    let k = self.key(p);
                    let instant = p.last().is_some_and(|t| t.ends_with("_at"));
                    self.add(
                        &k,
                        if instant {
                            Sort::Instant
                        } else {
                            Sort::Duration
                        },
                    );
                }
                if let Some(u) = unless {
                    self.expr(u);
                }
                self.enum_val(&then.path, &then.to);
            }
            RuleKind::Property {
                scope,
                given,
                ensure,
            } => {
                let n = self.bind(scope);
                match given {
                    Given::Expr(e) => self.expr(e),
                    Given::Was(p, v) => self.enum_val(p, v),
                }
                self.expr(ensure);
                self.unbind(n);
            }
            RuleKind::Degraded { ensure, .. } => self.expr(ensure),
        }
    }

    fn item(&mut self, it: &TrItem) {
        match it {
            TrItem::Allow(a) => {
                self.enum_val(&a.path, &a.from);
                self.enum_val(&a.path, &a.to);
                for m in &a.more {
                    match m {
                        Move::Set { path, to } => self.enum_val(path, to),
                        Move::Each {
                            var,
                            within,
                            cond,
                            path,
                            to,
                        } => {
                            let b = Binder {
                                q: crate::ast::Quant::Forall,
                                var: var.clone(),
                                within: Some(within.clone()),
                            };
                            let n = self.bind(core::slice::from_ref(&b));
                            if let Some(c) = cond {
                                self.expr(c);
                            }
                            self.enum_val(path, to);
                            self.unbind(n);
                        }
                    }
                }
                if let Some(w) = &a.when {
                    self.expr(w);
                }
            }
            TrItem::Forbid(f) => {
                if let Forbidden::Becomes(v) = &f.what {
                    self.enum_val(&f.path, v);
                }
                if let Some((p, v)) = &f.given {
                    self.enum_val(p, v);
                }
            }
        }
    }

    fn when(&mut self, w: &When) {
        match w {
            When::Expr(e) => self.expr(e),
            When::Created(_) => {}
            When::Becomes(p, v) => self.enum_val(p, v),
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
            Expr::Cmp(l, op, r) => {
                if *op == CmpOp::Precedes {
                    return;
                }
                let (tl, tr) = (self.term(l), self.term(r));
                self.cmp(tl, *op, tr);
            }
            Expr::Call(c) => {
                if let T::Key(k) = self.call(c) {
                    self.add(&k, Sort::Bool);
                }
            }
            Expr::Path(p) => {
                let k = self.key(p);
                self.add(&k, Sort::Bool);
            }
        }
    }

    fn cmp(&mut self, l: T, op: CmpOp, r: T) {
        match (l, r) {
            (T::Diff(i), T::Diff(_)) => self.diffs[i].other = T::Skip,
            (T::Diff(i), o) | (o, T::Diff(i)) => self.diffs[i].other = o,
            (T::Key(a), T::S(s)) | (T::S(s), T::Key(a)) => self.add(&a, s),
            (T::S(a), T::S(b)) => {
                if join(&a, &b).is_none() {
                    self.mismatch(&a, &b);
                }
            }
            (T::Key(a), T::Key(b)) => {
                if matches!(
                    op,
                    CmpOp::Eq | CmpOp::Ne | CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge
                ) {
                    self.links.push((a, b, op, self.line));
                }
            }
            _ => {}
        }
    }

    fn term(&mut self, o: &Operand) -> T {
        match o {
            Operand::Path(p) => T::Key(self.key(p)),
            Operand::Value(v) => T::S(enum_of(v)),
            Operand::Lit(l) => T::S(match l {
                Lit::Int(_) => Sort::Int,
                Lit::Decimal(_) => Sort::Decimal,
                Lit::Percent(_) => Sort::Percent,
                Lit::Duration(_) => Sort::Duration,
            }),
            Operand::Call(c) => self.call(c),
            Operand::Set(items) => {
                let mut acc: Option<Sort> = None;
                for it in items {
                    let T::S(s) = self.term(it) else {
                        return T::Skip;
                    };
                    acc = match acc {
                        None => Some(s),
                        Some(a) => match join(&a, &s) {
                            Some(j) => Some(j),
                            None => return T::Skip,
                        },
                    };
                }
                acc.map_or(T::Skip, T::S)
            }
            Operand::Count(c) => {
                let b = Binder {
                    q: crate::ast::Quant::Forall,
                    var: c.var.clone(),
                    within: Some(c.within.clone()),
                };
                let n = self.bind(core::slice::from_ref(&b));
                if let Some(e) = &c.cond {
                    self.expr(e);
                }
                self.unbind(n);
                T::S(Sort::Int)
            }
            Operand::Diff(a, b) => {
                let (a, b) = (self.key(a), self.key(b));
                self.diffs.push(Pending {
                    a,
                    b,
                    line: self.line,
                    other: T::Skip,
                });
                T::Diff(self.diffs.len() - 1)
            }
        }
    }

    fn arg(&mut self, o: &Operand) -> String {
        match o {
            Operand::Value(v) => v.clone(),
            Operand::Lit(l) => format!("{l:?}"),
            _ => match self.term(o) {
                T::Key(k) => k,
                _ => "_".to_string(),
            },
        }
    }

    fn call(&mut self, c: &Call) -> T {
        let args: Vec<String> = c.args.iter().map(|a| self.arg(a)).collect();
        let key = format!("{}({})", c.name, args.join(","));
        let first_arg = args.first().cloned();
        match c.name.as_str() {
            "length" | "empty" => {
                let s = if c.name == "length" {
                    Sort::Int
                } else {
                    Sort::Bool
                };
                self.add(&key, s);
                if let Some(a) = first_arg {
                    self.weak.entry(a).or_insert(Sort::Text);
                }
            }
            "first" => {
                if let Some(a) = first_arg {
                    self.add(&a, Sort::List(Box::new(Sort::Entity)));
                    self.firsts.push((key.clone(), a));
                }
            }
            _ => {}
        }
        T::Key(key)
    }

    fn finish(mut self) -> (Sorts, Vec<Diagnostic>) {
        for d in core::mem::take(&mut self.diffs) {
            self.line = d.line;
            let refused = [&d.a, &d.b]
                .iter()
                .any(|k| matches!(self.res.get(*k), Some((s, _)) if *s != Sort::Instant));
            if refused {
                let m = format!("`-` is for two instants: `{}` - `{}`", d.a, d.b);
                self.diag("arithmetic_refused", d.line, m);
                continue;
            }
            self.add(&d.a, Sort::Instant);
            self.add(&d.b, Sort::Instant);
            match d.other {
                T::Key(k) => self.add(&k, Sort::Duration),
                T::S(s) if join(&s, &Sort::Duration).is_none() => {
                    self.mismatch(&s, &Sort::Duration)
                }
                _ => {}
            }
        }
        self.propagate();
        let mut out: BTreeMap<String, Sort> = self
            .res
            .iter()
            .map(|(k, (s, _))| (k.clone(), s.clone()))
            .collect();
        for (k, s) in &self.weak {
            out.entry(k.clone()).or_insert_with(|| s.clone());
        }
        for (k, arg) in &self.firsts {
            if let Some(Sort::List(e)) = out.get(arg).cloned() {
                out.entry(k.clone()).or_insert(*e);
            }
        }
        let keys: Vec<String> = out.keys().filter(|k| !k.contains('(')).cloned().collect();
        for k in keys {
            let parts: Vec<&str> = k.split('.').collect();
            for i in 1..parts.len() {
                let prefix = parts[..i].join(".");
                if !prefix.ends_with("[]") {
                    out.entry(prefix).or_insert(Sort::Entity);
                }
            }
        }
        (Sorts(out), self.diags)
    }

    /// Equalities and orderings carry a sort from one side to the other; the rest gets a kind.
    fn propagate(&mut self) {
        let links = core::mem::take(&mut self.links);
        loop {
            let mut changed = false;
            for (a, b, _, line) in &links {
                let (ra, rb) = (
                    self.res.get(a).map(|x| x.0.clone()),
                    self.res.get(b).map(|x| x.0.clone()),
                );
                self.line = *line;
                match (ra, rb) {
                    (Some(s), None) if !self.bad.contains(b) => {
                        self.add(b, s);
                        changed = true;
                    }
                    (None, Some(s)) if !self.bad.contains(a) => {
                        self.add(a, s);
                        changed = true;
                    }
                    _ => {}
                }
            }
            if !changed {
                break;
            }
        }
        for (a, b, op, line) in links {
            self.line = line;
            match (
                self.res.get(&a).map(|x| x.0.clone()),
                self.res.get(&b).map(|x| x.0.clone()),
            ) {
                (Some(x), Some(y)) => {
                    if !self.bad.contains(&a) && !self.bad.contains(&b) && join(&x, &y).is_none() {
                        self.mismatch(&x, &y);
                    }
                }
                (None, None) => {
                    for k in [a, b] {
                        if matches!(op, CmpOp::Eq | CmpOp::Ne) {
                            self.weak.entry(k).or_insert(Sort::FromCode);
                        } else {
                            self.weak.insert(k, Sort::Numeric);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

trait AsSliceRef {
    fn as_slice_ref(&self) -> &[Binder];
}

impl AsSliceRef for Option<Binder> {
    fn as_slice_ref(&self) -> &[Binder] {
        self.as_ref().map_or(&[], core::slice::from_ref)
    }
}

fn run(law: &Law, global: BTreeMap<String, String>) -> Inf {
    let mut inf = Inf {
        global,
        ..Inf::default()
    };
    for r in &law.rules {
        inf.line = r.line;
        inf.rule(&r.kind);
    }
    inf
}

/// Sorts of every term and the diagnostics (`sort_unknown`, `sort_conflict`, `sort_mismatch`, `arithmetic_refused`).
pub fn infer(law: &Law) -> (Sorts, Vec<Diagnostic>) {
    // Pass 1 learns which variable names are list elements; pass 2 uses them for free names too.
    let global = run(law, BTreeMap::new()).global;
    run(law, global).finish()
}
