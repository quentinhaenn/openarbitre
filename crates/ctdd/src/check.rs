//! Exhaustive exploration and findings (lang 9.3): breadth-first, deterministic.
use crate::{
    ast::{Binder, Forbidden, Law, RuleKind, TrItem},
    model::{Model, State, Step, build, initial},
    sort::{Sorts, norm},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    /// `terminal`: data for the `.spec`.
    Note,
}

/// Codes: `unreachable`, `move_collision`, `contradiction`, `invariant_broken`, `terminal`, `state_space_too_large`, `not_explored`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: &'static str,
    pub severity: Severity,
    pub rule: Option<String>,
    /// The list length the finding was seen at (`invariant_broken`: the first length that breaks).
    pub length: Option<usize>,
    /// `invariant_broken`: the shortest path from an initial state.
    pub path: Vec<Step>,
    /// `invariant_broken`: the unknown guard the path passes (severity Warning).
    pub guard: Option<String>,
    /// `invariant_broken`: the states along `path` (path.len() + 1); `terminal`: the terminal states.
    pub states: Vec<State>,
    /// `unreachable`: the member; `contradiction`, `move_collision`: the move.
    pub detail: String,
}

impl Finding {
    /// `source: model`; the range starts at the rule keyword, `None` when the finding names no rule (RG-209-18).
    pub fn to_diagnostic(&self, law: &Law) -> crate::diag::Diagnostic {
        let range = self
            .rule
            .as_deref()
            .and_then(|id| law.rules.iter().find(|r| r.id == id))
            .map(|r| crate::diag::Range::point(r.line, 1));
        crate::diag::Diagnostic {
            file: alloc::string::String::new(),
            range,
            code: self.code,
            severity: self.severity,
            source: crate::diag::Source::Model,
            message: self.detail.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exploration {
    /// Variable names in `State` order: full paths, then `<rule id>.armed` per temporal rule (skeleton field, ST-132).
    pub vars: Vec<String>,
    /// States reached per explored length, lengths 0 to `bound` in order (one entry for a law with no list).
    pub reached: Vec<usize>,
    pub findings: Vec<Finding>,
}

/// More reached states than this stop the search (lang 9.3).
const CAP: usize = 1_000_000;
const NONE: u32 = u32::MAX;

fn finding(code: &'static str, severity: Severity, rule: Option<String>) -> Finding {
    Finding {
        code,
        severity,
        rule,
        length: None,
        path: Vec::new(),
        guard: None,
        states: Vec::new(),
        detail: String::new(),
    }
}

/// Where a state came from: the BFS tree, for the shortest path.
struct Node {
    parent: u32,
    rule: usize,
    allow: usize,
    element: Option<usize>,
    guard: u32,
}

/// The states of one length, deduplicated by an open-addressing table (no hasher in `alloc`).
struct Level {
    states: Vec<Vec<u8>>,
    nodes: Vec<Node>,
    table: Vec<u32>,
}

impl Level {
    fn new() -> Self {
        Level {
            states: Vec::new(),
            nodes: Vec::new(),
            table: vec![NONE; 1024],
        }
    }

    fn hash(s: &[u8]) -> usize {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for &b in s {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        (h ^ (h >> 29)) as usize
    }

    fn grow(&mut self) {
        let mut table = vec![NONE; self.table.len() * 2];
        let mask = table.len() - 1;
        for (id, s) in self.states.iter().enumerate() {
            let mut i = Self::hash(s) & mask;
            while table[i] != NONE {
                i = (i + 1) & mask;
            }
            table[i] = id as u32;
        }
        self.table = table;
    }

    /// True when `s` is new.
    fn push(&mut self, s: Vec<u8>, node: Node) -> bool {
        if (self.states.len() + 1) * 2 > self.table.len() {
            self.grow();
        }
        let mask = self.table.len() - 1;
        let mut i = Self::hash(&s) & mask;
        while self.table[i] != NONE {
            if self.states[self.table[i] as usize] == s {
                return false;
            }
            i = (i + 1) & mask;
        }
        self.table[i] = self.states.len() as u32;
        self.states.push(s);
        self.nodes.push(node);
        true
    }

    /// Steps, states and the first unknown guard on the way from an initial state to `idx`.
    fn path(
        &self,
        idx: usize,
        m: &Model,
        guards: &[String],
    ) -> (Vec<Step>, Vec<State>, Option<String>) {
        let mut chain = vec![idx];
        while self.nodes[*chain.last().unwrap_or(&0)].parent != NONE {
            let p = self.nodes[*chain.last().unwrap_or(&0)].parent as usize;
            chain.push(p);
        }
        chain.reverse();
        let states = chain
            .iter()
            .map(|&i| State(self.states[i].clone()))
            .collect();
        let mut steps = Vec::new();
        let mut guard = None;
        for &i in &chain[1..] {
            let n = &self.nodes[i];
            steps.push(m.step_of(n.rule, n.allow, n.element));
            if guard.is_none() && n.guard != NONE {
                guard = Some(guards[n.guard as usize].clone());
            }
        }
        (steps, states, guard)
    }
}

/// An `\allow` and a `\forbid` on the same move.
fn contradictions(law: &Law) -> Vec<Finding> {
    let none = BTreeMap::new();
    let mut out = Vec::new();
    for r in &law.rules {
        let RuleKind::Transition { binder, items, .. } = &r.kind else {
            continue;
        };
        let env: Vec<(String, String)> = match binder {
            Some(Binder {
                var,
                within: Some(w),
                ..
            }) => vec![(var.clone(), norm(w, &[], &none))],
            _ => Vec::new(),
        };
        for f in items {
            let TrItem::Forbid(f) = f else { continue };
            let kf = norm(&f.path, &env, &none);
            for a in items {
                let TrItem::Allow(a) = a else { continue };
                let same = match &f.what {
                    Forbidden::Becomes(v) => a.to == *v,
                    Forbidden::Changes => a.from != a.to,
                };
                let given = match &f.given {
                    None => true,
                    Some((p, v)) => norm(p, &env, &none) == kf && a.from == *v,
                };
                if norm(&a.path, &env, &none) == kf && same && given {
                    let mut c = finding("contradiction", Severity::Error, Some(r.id.clone()));
                    c.detail = format!("{kf} {} -> {}", a.from, a.to);
                    out.push(c);
                }
            }
        }
    }
    out
}

pub fn explore(law: &Law, sorts: &Sorts) -> Exploration {
    let mut findings = contradictions(law);
    let m0 = build(law, sorts, 0);
    let has_state = law.rules.iter().any(|r| {
        matches!(
            r.kind,
            RuleKind::Transition { .. } | RuleKind::Temporal { .. }
        )
    });
    let has_initial = law.rules.iter().any(|r| {
        matches!(
            &r.kind,
            RuleKind::Transition {
                initial: Some(_),
                ..
            }
        )
    });
    if !has_state || !has_initial {
        if has_state {
            findings.push(finding("not_explored", Severity::Warning, None));
        }
        return Exploration {
            vars: m0.slot_names(),
            reached: Vec::new(),
            findings,
        };
    }
    let max_len = if m0.vars().iter().any(|v| v.list) {
        law.bound as usize
    } else {
        0
    };
    let inv_ids: Vec<String> = m0.invariants().iter().map(|s| s.to_string()).collect();
    let mut broken: Vec<Option<Finding>> = vec![None; inv_ids.len()];
    let mut seen: Vec<BTreeSet<u8>> = vec![BTreeSet::new(); m0.vars().len()];
    let (mut terminal, mut collisions) = (Vec::new(), Vec::new());
    let mut collided = BTreeSet::new();
    let mut guards: Vec<String> = Vec::new();
    let (mut reached, mut total, mut capped) = (Vec::new(), 0usize, None);
    let mut last = m0.clone();
    for len in 0..=max_len {
        let m = build(law, sorts, len);
        let mut lvl = Level::new();
        let root = |s: Vec<u8>, lvl: &mut Level| {
            lvl.push(
                s,
                Node {
                    parent: NONE,
                    rule: 0,
                    allow: 0,
                    element: None,
                    guard: NONE,
                },
            )
        };
        for s in initial(&m) {
            if root(s.0, &mut lvl) {
                total += 1;
                if total > CAP {
                    capped = Some(len);
                    break;
                }
            }
        }
        let mut head = 0;
        while capped.is_none() && head < lvl.states.len() {
            let cur = lvl.states[head].clone();
            for (slot, &b) in cur.iter().enumerate() {
                if let Some(vi) = m.slot_var(slot) {
                    seen[vi].insert(b);
                }
            }
            for (ii, slot) in broken.iter_mut().enumerate() {
                if slot.is_none() && m.broken(ii, &cur) {
                    let (path, states, guard) = lvl.path(head, &m, &guards);
                    let sev = if guard.is_some() {
                        Severity::Warning
                    } else {
                        Severity::Error
                    };
                    let mut f = finding("invariant_broken", sev, Some(inv_ids[ii].clone()));
                    (f.length, f.path, f.states, f.guard) = (Some(len), path, states, guard);
                    *slot = Some(f);
                }
            }
            let mut any = false;
            for o in m.expand(&cur) {
                if let Some(var) = o.collision {
                    if collided.insert((o.rule, o.allow)) {
                        let mut f = finding(
                            "move_collision",
                            Severity::Error,
                            Some(m.step_of(o.rule, o.allow, None).rule),
                        );
                        f.length = Some(len);
                        f.detail = var;
                        collisions.push(f);
                    }
                    continue;
                }
                any = true;
                let guard = match o.guard {
                    None => NONE,
                    Some(g) => guards.iter().position(|x| *x == g).unwrap_or_else(|| {
                        guards.push(g);
                        guards.len() - 1
                    }) as u32,
                };
                let node = Node {
                    parent: head as u32,
                    rule: o.rule,
                    allow: o.allow,
                    element: o.element,
                    guard,
                };
                if lvl.push(o.state, node) {
                    total += 1;
                    if total > CAP {
                        capped = Some(len);
                        break;
                    }
                }
            }
            if !any {
                terminal.push(State(cur));
            }
            head += 1;
        }
        reached.push(lvl.states.len());
        last = m;
        if capped.is_some() {
            break;
        }
    }
    findings.extend(collisions);
    findings.extend(broken.into_iter().flatten());
    if let Some(len) = capped {
        let mut f = finding("state_space_too_large", Severity::Error, None);
        f.length = Some(len);
        findings.push(f);
    } else {
        for (vi, v) in m0.vars().iter().enumerate() {
            for (mi, name) in v.members.iter().enumerate() {
                if !seen[vi].contains(&(mi as u8)) {
                    let mut f = finding("unreachable", Severity::Error, None);
                    f.detail = format!("{} {name}", v.key);
                    findings.push(f);
                }
            }
        }
    }
    if !terminal.is_empty() {
        let mut f = finding("terminal", Severity::Note, None);
        f.states = terminal;
        findings.push(f);
    }
    Exploration {
        vars: last.slot_names(),
        reached,
        findings,
    }
}
