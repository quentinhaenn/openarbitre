//! Finite state model of `\transition` and `\temporal` rules (lang 9.3, L-16, L-23).
use crate::{
    ast::{
        Binder, Call, CmpOp, Count, Expr, Forbidden, Law, Move, Operand, Quant, RuleKind, TrItem,
        When,
    },
    lex::Lit,
    sort::{Sort, Sorts, norm},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

/// One member index (position in the sorted members) per variable, list elements expanded in order;
/// then one armed byte (0 or 1) per `\temporal` rule, in rule order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct State(pub Vec<u8>);

/// One step: `allow` indexes the rule's `\allow` items (forbids not counted); a firing of a temporal rule is its id with `allow` 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub rule: String,
    pub allow: usize,
    /// The list element the `\allow` applies to; `None` without a binder and for a firing.
    pub element: Option<usize>,
}

/// A slot not yet chosen while the initial states are built.
const UNSET: u8 = u8::MAX;

#[derive(Debug, Clone)]
pub(crate) struct Var {
    pub key: String,
    pub list: bool,
    pub base: usize,
    pub members: Vec<String>,
}

#[derive(Debug, Clone)]
enum CMove {
    Set {
        var: usize,
        to: u8,
    },
    Each {
        name: String,
        within: String,
        cond: Option<Expr>,
        var: usize,
        to: u8,
    },
}

#[derive(Debug, Clone)]
struct CAllow {
    var: usize,
    from: u8,
    to: u8,
    moves: Vec<CMove>,
    when: Option<Expr>,
}

#[derive(Debug, Clone)]
struct CTr {
    id: String,
    /// Binder variable and the key of its list.
    binder: Option<(String, String)>,
    initial: Option<Expr>,
    allows: Vec<CAllow>,
}

#[derive(Debug, Clone)]
struct CTmp {
    id: String,
    /// `\when path \becomes value`: the variable and member that arm it; `None`: armed from the start.
    on: Option<(usize, u8)>,
    unless: Option<Expr>,
    var: usize,
    to: u8,
    armed: usize,
}

#[derive(Debug, Clone)]
enum CRule {
    Tr(CTr),
    Tmp(CTmp),
}

#[derive(Debug, Clone)]
struct CInv {
    id: String,
    scope: Vec<Binder>,
    except: Option<Expr>,
    ensure: Expr,
}

#[derive(Debug, Clone)]
pub struct Model {
    len: usize,
    vars: Vec<Var>,
    index: BTreeMap<String, usize>,
    slot_var: Vec<usize>,
    nslots: usize,
    rules: Vec<CRule>,
    invs: Vec<CInv>,
    armed0: Vec<u8>,
}

/// What one expansion yields; `collision`: the variable two moves wrote.
pub(crate) struct Out {
    pub rule: usize,
    pub allow: usize,
    pub element: Option<usize>,
    pub state: Vec<u8>,
    pub guard: Option<String>,
    pub collision: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tri {
    T,
    F,
    U,
}

fn tri(b: bool) -> Tri {
    if b { Tri::T } else { Tri::F }
}

fn not(a: Tri) -> Tri {
    match a {
        Tri::T => Tri::F,
        Tri::F => Tri::T,
        Tri::U => Tri::U,
    }
}

fn and(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::F, _) | (_, Tri::F) => Tri::F,
        (Tri::T, Tri::T) => Tri::T,
        _ => Tri::U,
    }
}

fn or(a: Tri, b: Tri) -> Tri {
    not(and(not(a), not(b)))
}

/// A bound variable: element `elem` of the list `list`.
struct Bind {
    var: String,
    list: String,
    elem: usize,
}

fn key(p: &[String], env: &[(String, String)]) -> String {
    norm(p, env, &BTreeMap::new())
}

fn binder_env(b: &Option<Binder>) -> Vec<(String, String)> {
    match b {
        Some(Binder {
            var,
            within: Some(w),
            ..
        }) => vec![(var.clone(), key(w, &[]))],
        _ => Vec::new(),
    }
}

#[derive(Default)]
struct Collect {
    order: Vec<String>,
    vals: BTreeMap<String, BTreeSet<String>>,
}

impl Collect {
    fn add(&mut self, k: String, v: &str) {
        if !self.vals.contains_key(&k) {
            self.order.push(k.clone());
        }
        self.vals.entry(k).or_default().insert(v.to_string());
    }

    /// Enum comparisons of an `\initial`: their paths are variables.
    fn expr(&mut self, e: &Expr, env: &[(String, String)]) {
        match e {
            Expr::Implies(a, b) => {
                self.expr(a, env);
                self.expr(b, env);
            }
            Expr::Or(v) | Expr::And(v) => v.iter().for_each(|x| self.expr(x, env)),
            Expr::Not(x) => self.expr(x, env),
            Expr::Cmp(l, op, r) => match (l, op, r) {
                (Operand::Path(p), CmpOp::Eq | CmpOp::Ne, Operand::Value(v))
                | (Operand::Value(v), CmpOp::Eq | CmpOp::Ne, Operand::Path(p)) => {
                    self.add(key(p, env), v)
                }
                (Operand::Path(p), CmpOp::In, Operand::Set(items)) => {
                    for it in items {
                        if let Operand::Value(v) = it {
                            self.add(key(p, env), v);
                        }
                    }
                }
                (Operand::Count(c), _, _) | (_, _, Operand::Count(c)) => self.count(c, env),
                _ => {}
            },
            _ => {}
        }
    }

    fn count(&mut self, c: &Count, env: &[(String, String)]) {
        if let Some(cond) = &c.cond {
            let mut e2 = env.to_vec();
            e2.push((c.var.clone(), key(&c.within, env)));
            self.expr(cond, &e2);
        }
    }
}

/// The model for lists of `len` elements; a law with no list ignores `len`.
pub fn build(law: &Law, sorts: &Sorts, len: usize) -> Model {
    let mut c = Collect::default();
    for r in &law.rules {
        match &r.kind {
            RuleKind::Transition {
                binder,
                initial,
                items,
            } => {
                let env = binder_env(binder);
                if let Some(e) = initial {
                    c.expr(e, &env);
                }
                for it in items {
                    match it {
                        TrItem::Allow(a) => {
                            let k = key(&a.path, &env);
                            c.add(k.clone(), &a.from);
                            c.add(k, &a.to);
                            for m in &a.more {
                                match m {
                                    Move::Set { path, to } => c.add(key(path, &env), to),
                                    Move::Each {
                                        var,
                                        within,
                                        path,
                                        to,
                                        ..
                                    } => {
                                        let mut e2 = env.clone();
                                        e2.push((var.clone(), key(within, &env)));
                                        c.add(key(path, &e2), to);
                                    }
                                }
                            }
                        }
                        TrItem::Forbid(f) => {
                            if let Forbidden::Becomes(v) = &f.what {
                                c.add(key(&f.path, &env), v);
                            }
                            if let Some((p, v)) = &f.given {
                                c.add(key(p, &env), v);
                            }
                        }
                    }
                }
            }
            RuleKind::Temporal { when, then, .. } => {
                if let When::Becomes(p, v) = when {
                    c.add(key(p, &[]), v);
                }
                c.add(key(&then.path, &[]), &then.to);
            }
            _ => {}
        }
    }
    let mut vars = Vec::new();
    let mut index = BTreeMap::new();
    let mut slot_var = Vec::new();
    for k in &c.order {
        let mut members = c.vals[k].clone();
        if let Some(Sort::Enum(m)) = sorts.get(k) {
            members.extend(m.iter().cloned());
        }
        let list = k.contains("[]");
        let n = if list { len } else { 1 };
        index.insert(k.clone(), vars.len());
        slot_var.extend(core::iter::repeat_n(vars.len(), n));
        vars.push(Var {
            key: k.clone(),
            list,
            base: slot_var.len() - n,
            members: members.into_iter().collect(),
        });
    }
    let nslots = slot_var.len();
    let mi = |v: usize, m: &str| vars[v].members.iter().position(|x| x == m).unwrap_or(0) as u8;
    let mut rules = Vec::new();
    let mut invs = Vec::new();
    let mut armed0 = Vec::new();
    for r in &law.rules {
        match &r.kind {
            RuleKind::Transition {
                binder,
                initial,
                items,
            } => {
                let env = binder_env(binder);
                let mut allows = Vec::new();
                for it in items {
                    let TrItem::Allow(a) = it else { continue };
                    let var = index[&key(&a.path, &env)];
                    let mut moves = Vec::new();
                    for m in &a.more {
                        moves.push(match m {
                            Move::Set { path, to } => {
                                let v = index[&key(path, &env)];
                                CMove::Set {
                                    var: v,
                                    to: mi(v, to),
                                }
                            }
                            Move::Each {
                                var: name,
                                within,
                                cond,
                                path,
                                to,
                            } => {
                                let mut e2 = env.clone();
                                let wk = key(within, &env);
                                e2.push((name.clone(), wk.clone()));
                                let v = index[&key(path, &e2)];
                                CMove::Each {
                                    name: name.clone(),
                                    within: wk,
                                    cond: cond.clone(),
                                    var: v,
                                    to: mi(v, to),
                                }
                            }
                        });
                    }
                    allows.push(CAllow {
                        var,
                        from: mi(var, &a.from),
                        to: mi(var, &a.to),
                        moves,
                        when: a.when.clone(),
                    });
                }
                let binder = match (binder, env.first()) {
                    (Some(b), Some((_, l))) => Some((b.var.clone(), l.clone())),
                    _ => None,
                };
                rules.push(CRule::Tr(CTr {
                    id: r.id.clone(),
                    binder,
                    initial: initial.clone(),
                    allows,
                }));
            }
            RuleKind::Temporal {
                when, unless, then, ..
            } => {
                let on = match when {
                    When::Becomes(p, v) => {
                        let var = index[&key(p, &[])];
                        Some((var, mi(var, v)))
                    }
                    _ => None,
                };
                let var = index[&key(&then.path, &[])];
                rules.push(CRule::Tmp(CTmp {
                    id: r.id.clone(),
                    on,
                    unless: unless.clone(),
                    var,
                    to: mi(var, &then.to),
                    armed: nslots + armed0.len(),
                }));
                armed0.push(u8::from(on.is_none()));
            }
            RuleKind::Invariant {
                scope,
                except,
                ensure,
            } => invs.push(CInv {
                id: r.id.clone(),
                scope: scope.clone(),
                except: except.clone(),
                ensure: ensure.clone(),
            }),
            _ => {}
        }
    }
    Model {
        len,
        vars,
        index,
        slot_var,
        nslots,
        rules,
        invs,
        armed0,
    }
}

/// Every state where each `\initial` holds for each element, temporal rules armed.
pub fn initial(m: &Model) -> Vec<State> {
    let mut st = vec![UNSET; m.nslots];
    st.extend_from_slice(&m.armed0);
    let mut out = Vec::new();
    m.fill(0, &mut st, &mut out);
    out
}

/// Successors in rule order, then element order, guards read before the step; an unknown guard gives both outcomes.
pub fn next(m: &Model, s: &State) -> Vec<(Step, State)> {
    m.expand(&s.0)
        .into_iter()
        .filter(|o| o.collision.is_none())
        .map(|o| (m.step(&o), State(o.state)))
        .collect()
}

fn call_name(c: &Call) -> String {
    let args: Vec<String> = c.args.iter().map(operand_name).collect();
    format!("{}({})", c.name, args.join(", "))
}

fn operand_name(o: &Operand) -> String {
    match o {
        Operand::Path(p) => p.join("."),
        Operand::Value(v) => v.clone(),
        Operand::Lit(l) => format!("{l:?}"),
        Operand::Call(c) => call_name(c),
        _ => "_".to_string(),
    }
}

fn range_cmp((l1, h1): (i64, i64), op: CmpOp, (l2, h2): (i64, i64)) -> Tri {
    let (can_t, can_f) = match op {
        CmpOp::Lt => (l1 < h2, h1 >= l2),
        CmpOp::Le => (l1 <= h2, h1 > l2),
        CmpOp::Gt => (h1 > l2, l1 <= h2),
        CmpOp::Ge => (h1 >= l2, l1 < h2),
        CmpOp::Eq => (l1 <= h2 && l2 <= h1, !(l1 == h1 && l2 == h2 && l1 == l2)),
        CmpOp::Ne => (!(l1 == h1 && l2 == h2 && l1 == l2), l1 <= h2 && l2 <= h1),
        _ => return Tri::U,
    };
    match (can_t, can_f) {
        (true, false) => Tri::T,
        (false, _) => Tri::F,
        _ => Tri::U,
    }
}

impl Model {
    pub(crate) fn vars(&self) -> &[Var] {
        &self.vars
    }

    pub(crate) fn slot_var(&self, slot: usize) -> Option<usize> {
        self.slot_var.get(slot).copied()
    }

    pub(crate) fn invariants(&self) -> Vec<&str> {
        self.invs.iter().map(|i| i.id.as_str()).collect()
    }

    fn rule_id(&self, i: usize) -> &str {
        match &self.rules[i] {
            CRule::Tr(t) => &t.id,
            CRule::Tmp(t) => &t.id,
        }
    }

    pub(crate) fn step(&self, o: &Out) -> Step {
        self.step_of(o.rule, o.allow, o.element)
    }

    pub(crate) fn step_of(&self, rule: usize, allow: usize, element: Option<usize>) -> Step {
        Step {
            rule: self.rule_id(rule).to_string(),
            allow,
            element,
        }
    }

    /// Variable names in state order, list elements as `path[i]`, then `<rule>.armed`.
    pub(crate) fn slot_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        for v in &self.vars {
            if v.list {
                out.extend((0..self.len).map(|i| v.key.replacen("[]", &format!("[{i}]"), 1)));
            } else {
                out.push(v.key.clone());
            }
        }
        for r in &self.rules {
            if let CRule::Tmp(t) = r {
                out.push(format!("{}.armed", t.id));
            }
        }
        out
    }

    fn fill(&self, k: usize, st: &mut Vec<u8>, out: &mut Vec<State>) {
        if k == self.nslots {
            out.push(State(st.clone()));
            return;
        }
        for mem in 0..self.vars[self.slot_var[k]].members.len() {
            st[k] = mem as u8;
            if !self.pruned(st) {
                self.fill(k + 1, st, out);
            }
        }
        st[k] = UNSET;
    }

    /// An `\initial` already false for some element, whatever the unset slots become.
    fn pruned(&self, st: &[u8]) -> bool {
        for r in &self.rules {
            let CRule::Tr(tr) = r else { continue };
            let Some(init) = &tr.initial else { continue };
            let mut unk = None;
            match &tr.binder {
                Some((var, list)) => {
                    for e in 0..self.len {
                        let mut sc = vec![Bind {
                            var: var.clone(),
                            list: list.clone(),
                            elem: e,
                        }];
                        if self.eval(init, st, &mut sc, &mut unk) == Tri::F {
                            return true;
                        }
                    }
                }
                None => {
                    if self.eval(init, st, &mut Vec::new(), &mut unk) == Tri::F {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn rkey(&self, p: &[String], sc: &[Bind]) -> (String, Option<usize>) {
        match sc.iter().rev().find(|b| b.var == p[0]) {
            Some(b) => {
                let mut k = format!("{}[]", b.list);
                for t in &p[1..] {
                    k.push('.');
                    k.push_str(t);
                }
                (k, Some(b.elem))
            }
            None => (p.join("."), None),
        }
    }

    fn slot_of(&self, p: &[String], sc: &[Bind]) -> Option<(usize, usize)> {
        let (k, elem) = self.rkey(p, sc);
        let vi = *self.index.get(&k)?;
        let v = &self.vars[vi];
        Some((vi, if v.list { v.base + elem? } else { v.base }))
    }

    fn slot(&self, var: usize, elem: Option<usize>) -> usize {
        let v = &self.vars[var];
        if v.list {
            v.base + elem.unwrap_or(0)
        } else {
            v.base
        }
    }

    fn guard(&self, e: &Expr, st: &[u8], sc: &mut Vec<Bind>) -> (Tri, Option<String>) {
        let mut unk = None;
        let t = self.eval(e, st, sc, &mut unk);
        (
            t,
            if t == Tri::U {
                unk.or_else(|| Some("guard".to_string()))
            } else {
                None
            },
        )
    }

    fn eval(&self, e: &Expr, st: &[u8], sc: &mut Vec<Bind>, unk: &mut Option<String>) -> Tri {
        match e {
            Expr::Implies(a, b) => {
                let (x, y) = (self.eval(a, st, sc, unk), self.eval(b, st, sc, unk));
                or(not(x), y)
            }
            Expr::Or(v) => v
                .iter()
                .fold(Tri::F, |acc, x| or(acc, self.eval(x, st, sc, unk))),
            Expr::And(v) => v
                .iter()
                .fold(Tri::T, |acc, x| and(acc, self.eval(x, st, sc, unk))),
            Expr::Not(x) => not(self.eval(x, st, sc, unk)),
            Expr::Cmp(l, op, r) => self.cmp(l, *op, r, st, sc, unk),
            Expr::Call(c) => {
                unk.get_or_insert_with(|| call_name(c));
                Tri::U
            }
            Expr::Path(p) => {
                unk.get_or_insert_with(|| p.join("."));
                Tri::U
            }
        }
    }

    fn cmp(
        &self,
        l: &Operand,
        op: CmpOp,
        r: &Operand,
        st: &[u8],
        sc: &mut Vec<Bind>,
        unk: &mut Option<String>,
    ) -> Tri {
        if op == CmpOp::Precedes {
            if let (Operand::Path(a), Operand::Path(b)) = (l, r) {
                let find =
                    |p: &Vec<String>| sc.iter().rev().find(|x| p.len() == 1 && x.var == p[0]);
                if let (Some(x), Some(y)) = (find(a), find(b))
                    && x.list == y.list
                {
                    return tri(x.elem < y.elem);
                }
            }
            return Tri::U;
        }
        if let Some(t) = self.enum_cmp(l, op, r, st, sc) {
            return t;
        }
        let (a, b) = (self.range(l, st, sc, unk), self.range(r, st, sc, unk));
        if let (Some(a), Some(b)) = (a, b) {
            return range_cmp(a, op, b);
        }
        unk.get_or_insert_with(|| format!("{} {op:?} {}", operand_name(l), operand_name(r)));
        Tri::U
    }

    fn range(
        &self,
        o: &Operand,
        st: &[u8],
        sc: &mut Vec<Bind>,
        unk: &mut Option<String>,
    ) -> Option<(i64, i64)> {
        match o {
            Operand::Count(c) => Some(self.count(c, st, sc, unk)),
            Operand::Lit(Lit::Int(n)) => Some((*n, *n)),
            _ => None,
        }
    }

    fn count(
        &self,
        c: &Count,
        st: &[u8],
        sc: &mut Vec<Bind>,
        unk: &mut Option<String>,
    ) -> (i64, i64) {
        let (list, _) = self.rkey(&c.within, sc);
        let (mut lo, mut hi) = (0, 0);
        for i in 0..self.len {
            sc.push(Bind {
                var: c.var.clone(),
                list: list.clone(),
                elem: i,
            });
            let t = match &c.cond {
                Some(e) => self.eval(e, st, sc, unk),
                None => Tri::T,
            };
            sc.pop();
            match t {
                Tri::T => {
                    lo += 1;
                    hi += 1;
                }
                Tri::U => hi += 1,
                Tri::F => {}
            }
        }
        (lo, hi)
    }

    /// Enum paths against values or each other; `None` when the comparison is not of that kind.
    fn enum_cmp(&self, l: &Operand, op: CmpOp, r: &Operand, st: &[u8], sc: &[Bind]) -> Option<Tri> {
        let eq_op = matches!(op, CmpOp::Eq | CmpOp::Ne);
        let member = |vi: usize, slot: usize| self.vars[vi].members.get(st[slot] as usize);
        match (l, r) {
            (Operand::Path(p), Operand::Value(v)) | (Operand::Value(v), Operand::Path(p))
                if eq_op =>
            {
                let (vi, slot) = self.slot_of(p, sc)?;
                if st[slot] == UNSET {
                    return Some(Tri::U);
                }
                Some(tri((member(vi, slot) == Some(v)) == (op == CmpOp::Eq)))
            }
            (Operand::Path(p), Operand::Set(items)) if op == CmpOp::In => {
                let (vi, slot) = self.slot_of(p, sc)?;
                let vals: Option<Vec<&String>> = items
                    .iter()
                    .map(|i| {
                        if let Operand::Value(v) = i {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect();
                let vals = vals?;
                if st[slot] == UNSET {
                    return Some(Tri::U);
                }
                Some(tri(member(vi, slot).is_some_and(|m| vals.contains(&m))))
            }
            (Operand::Path(a), Operand::Path(b)) if eq_op => {
                let ((va, sa), (vb, sb)) = (self.slot_of(a, sc)?, self.slot_of(b, sc)?);
                if st[sa] == UNSET || st[sb] == UNSET {
                    return Some(Tri::U);
                }
                Some(tri((member(va, sa) == member(vb, sb)) == (op == CmpOp::Eq)))
            }
            _ => None,
        }
    }

    /// A reached state breaks invariant `i`.
    pub(crate) fn broken(&self, i: usize, st: &[u8]) -> bool {
        let inv = &self.invs[i];
        self.inv(inv, 0, st, &mut Vec::new(), &mut None) == Tri::F
    }

    fn inv(
        &self,
        i: &CInv,
        bi: usize,
        st: &[u8],
        sc: &mut Vec<Bind>,
        unk: &mut Option<String>,
    ) -> Tri {
        let Some(b) = i.scope.get(bi) else {
            let ensure = self.eval(&i.ensure, st, sc, unk);
            return match &i.except {
                None => ensure,
                Some(x) => match self.eval(x, st, sc, unk) {
                    Tri::T => Tri::T,
                    Tri::F => ensure,
                    Tri::U => or(Tri::U, ensure),
                },
            };
        };
        let Some(w) = &b.within else {
            return self.inv(i, bi + 1, st, sc, unk);
        };
        let (list, _) = self.rkey(w, sc);
        let (mut nt, mut nu, mut nf) = (0, 0, 0);
        for e in 0..self.len {
            sc.push(Bind {
                var: b.var.clone(),
                list: list.clone(),
                elem: e,
            });
            match self.inv(i, bi + 1, st, sc, unk) {
                Tri::T => nt += 1,
                Tri::U => nu += 1,
                Tri::F => nf += 1,
            }
            sc.pop();
        }
        match b.q {
            Quant::Forall if nf > 0 => Tri::F,
            Quant::Forall if nu > 0 => Tri::U,
            Quant::Forall => Tri::T,
            Quant::Exists if nt > 0 => Tri::T,
            Quant::Exists if nu > 0 => Tri::U,
            Quant::Exists => Tri::F,
            Quant::Unique if nt > 1 || nt + nu < 1 => Tri::F,
            Quant::Unique if nu > 0 => Tri::U,
            Quant::Unique => Tri::T,
        }
    }

    /// All successors in rule order; collisions are returned flagged, not applied.
    pub(crate) fn expand(&self, st: &[u8]) -> Vec<Out> {
        let mut out = Vec::new();
        for (ri, rule) in self.rules.iter().enumerate() {
            match rule {
                CRule::Tr(tr) => {
                    for (ai, a) in tr.allows.iter().enumerate() {
                        if tr.binder.is_some() {
                            for e in 0..self.len {
                                self.apply(ri, tr, ai, a, Some(e), st, &mut out);
                            }
                        } else {
                            self.apply(ri, tr, ai, a, None, st, &mut out);
                        }
                    }
                }
                CRule::Tmp(t) => self.fire(ri, t, st, &mut out),
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn apply(
        &self,
        ri: usize,
        tr: &CTr,
        ai: usize,
        a: &CAllow,
        e: Option<usize>,
        st: &[u8],
        out: &mut Vec<Out>,
    ) {
        let v = &self.vars[a.var];
        if v.list && e.is_none() {
            return;
        }
        let slot = self.slot(a.var, e);
        if st[slot] != a.from {
            return;
        }
        let mut sc = Vec::new();
        if let (Some((var, list)), Some(e)) = (&tr.binder, e) {
            sc.push(Bind {
                var: var.clone(),
                list: list.clone(),
                elem: e,
            });
        }
        let mut when_guard = None;
        if let Some(w) = &a.when {
            let (t, g) = self.guard(w, st, &mut sc);
            if t == Tri::F {
                return;
            }
            when_guard = g;
        }
        let mut fixed = vec![(slot, a.to)];
        let mut unknown: Vec<(usize, u8, String)> = Vec::new();
        for m in &a.moves {
            match m {
                CMove::Set { var, to } => fixed.push((self.slot(*var, e), *to)),
                CMove::Each {
                    name,
                    within,
                    cond,
                    var,
                    to,
                } => {
                    for i in 0..self.len {
                        sc.push(Bind {
                            var: name.clone(),
                            list: within.clone(),
                            elem: i,
                        });
                        let (t, g) = match cond {
                            Some(c) => self.guard(c, st, &mut sc),
                            None => (Tri::T, None),
                        };
                        sc.pop();
                        let w = (self.slot(*var, Some(i)), *to);
                        match t {
                            Tri::T => fixed.push(w),
                            Tri::U => unknown.push((w.0, w.1, g.unwrap_or_default())),
                            Tri::F => {}
                        }
                    }
                }
            }
        }
        let k = unknown.len().min(20);
        for mask in 0u32..(1 << k) {
            let mut writes = fixed.clone();
            let mut guard = when_guard.clone();
            for (j, u) in unknown.iter().enumerate().take(k) {
                if mask >> j & 1 == 1 {
                    writes.push((u.0, u.1));
                    guard = guard.or_else(|| Some(u.2.clone()));
                }
            }
            let mut seen = BTreeSet::new();
            let clash = writes.iter().find(|(s, _)| !seen.insert(*s));
            let (state, collision) = match clash {
                Some((s, _)) => (st.to_vec(), Some(self.vars[self.slot_var[*s]].key.clone())),
                None => {
                    let mut ns = st.to_vec();
                    for (s, x) in &writes {
                        ns[*s] = *x;
                    }
                    self.arm(&mut ns, &writes);
                    (ns, None)
                }
            };
            out.push(Out {
                rule: ri,
                allow: ai,
                element: e,
                state,
                guard,
                collision,
            });
        }
    }

    /// A step that wrote `path \becomes value` arms the temporal rules waiting for it.
    fn arm(&self, ns: &mut [u8], writes: &[(usize, u8)]) {
        for r in &self.rules {
            if let CRule::Tmp(t) = r
                && let Some((var, val)) = t.on
                && writes
                    .iter()
                    .any(|(s, x)| self.slot_var[*s] == var && *x == val)
            {
                ns[t.armed] = 1;
            }
        }
    }

    fn fire(&self, ri: usize, t: &CTmp, st: &[u8], out: &mut Vec<Out>) {
        if st[t.armed] != 1 {
            return;
        }
        let mut guard = None;
        if let Some(u) = &t.unless {
            let (tr, g) = self.guard(u, st, &mut Vec::new());
            if tr == Tri::T {
                return;
            }
            guard = g;
        }
        let targets: Vec<Option<usize>> = if self.vars[t.var].list {
            (0..self.len).map(Some).collect()
        } else {
            vec![None]
        };
        for el in targets {
            let slot = self.slot(t.var, el);
            let mut ns = st.to_vec();
            ns[slot] = t.to;
            ns[t.armed] = 0;
            self.arm(&mut ns, &[(slot, t.to)]);
            out.push(Out {
                rule: ri,
                allow: 0,
                element: None,
                state: ns,
                guard: guard.clone(),
                collision: None,
            });
        }
    }
}
