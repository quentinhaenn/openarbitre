//! Correspondence of decisions across heads (ST-207 wave 2, `02b_wave2.md` W2-C).

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::{Anchor, Carried, LineMap, Value};

use crate::account::{self, deterministic};
use crate::blocks::{self, canon_diff, segment};
use crate::compose::{
    AFTER, BEFORE, Files, Inputs, RATIONALE, RISK, at, blocks_of, by_model, changed_evidence,
    floor_high, limit, neutral_after, observe, one_line, source_value,
};
use crate::declared::Role;
use crate::model::{
    Block, Comparison, Decision, Evidence, Range, Rationale, ReportLimit, Side, Stmt,
};
use crate::revision;

/// What became of a block since the decision citing it was withdrawn (ST-223 RG-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fate {
    /// Still changed, at these occurrences of the current head.
    Followed(Vec<String>),
    /// Its lines are no longer changed, nor its text elsewhere in the file.
    Gone,
    /// Cannot be told; never read as gone.
    Unmapped,
}

impl Fate {
    pub fn to_value(&self) -> Value {
        match self {
            Fate::Followed(to) => Value::List(to.iter().map(|x| Value::Str(x.clone())).collect()),
            Fate::Gone => Value::Str("gone".into()),
            Fate::Unmapped => Value::Str("unmapped".into()),
        }
    }

    pub fn from_value(v: &Value) -> Result<Self, String> {
        match v {
            Value::Str(x) if x == "gone" => Ok(Fate::Gone),
            Value::Str(x) if x == "unmapped" => Ok(Fate::Unmapped),
            Value::List(l) => l
                .iter()
                .map(|x| match x {
                    Value::Str(x) => Ok(x.clone()),
                    _ => Err("withdrawn.blocks: expected occurrences".to_string()),
                })
                .collect::<Result<_, _>>()
                .map(Fate::Followed),
            _ => Err("withdrawn.blocks: unknown fate".to_string()),
        }
    }
}

/// A decision whose change left or can no longer be followed (C4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawn {
    pub id: String,
    pub last_state: String,
    /// `change_removed` or `ambiguous`.
    pub reason: String,
    pub successors: Vec<String>,
    /// Occurrences of the current head that were candidates.
    pub candidates: Vec<String>,
    /// Each block it cited, and what became of it; empty: not recorded, or no block cited.
    pub blocks: BTreeMap<String, Fate>,
}

impl Withdrawn {
    pub fn to_value(&self) -> Value {
        let s = |x: &str| Value::Str(x.into());
        let list = |x: &[String]| Value::List(x.iter().map(|x| s(x)).collect());
        let blocks = self.blocks.iter().map(|(b, f)| (b.clone(), f.to_value()));
        Value::Object(
            [
                ("id", s(&self.id)),
                ("last_state", s(&self.last_state)),
                ("reason", s(&self.reason)),
                ("successors", list(&self.successors)),
                ("candidates", list(&self.candidates)),
                ("blocks", Value::Object(blocks.collect())),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
        )
    }

    /// Unknown keys are ignored; an absent `blocks` reads as empty.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let Value::Object(m) = v else {
            return Err("withdrawn: expected an object".into());
        };
        let text = |k: &str| match m.get(k) {
            Some(Value::Str(x)) => Ok(x.clone()),
            _ => Err(format!("withdrawn.{k}: expected a string")),
        };
        let list = |k: &str| match m.get(k) {
            Some(Value::List(l)) => l
                .iter()
                .map(|x| match x {
                    Value::Str(x) => Ok(x.clone()),
                    _ => Err(format!("withdrawn.{k}: expected strings")),
                })
                .collect(),
            _ => Err(format!("withdrawn.{k}: expected a list")),
        };
        let blocks = match m.get("blocks") {
            None => BTreeMap::new(),
            Some(Value::Object(b)) => b
                .iter()
                .map(|(k, v)| Ok((k.clone(), Fate::from_value(v)?)))
                .collect::<Result<_, String>>()?,
            Some(_) => return Err("withdrawn.blocks: expected an object".into()),
        };
        Ok(Self {
            id: text("id")?,
            last_state: text("last_state")?,
            reason: text("reason")?,
            successors: list("successors")?,
            candidates: list("candidates")?,
            blocks,
        })
    }
}

/// The last report of the PR with a decision list (C6), with the evidence revision of each decision.
pub struct Previous<'a> {
    pub comparison: &'a Comparison,
    pub decisions: &'a [Decision],
    pub revisions: &'a BTreeMap<String, String>,
    pub withdrawn: &'a [Withdrawn],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carry {
    /// C2: same id, same presented text.
    pub kept: Vec<Decision>,
    /// C3: same id, generated text removed.
    pub changed: Vec<Decision>,
    /// C7: deterministic decisions read again, under their former id and review.
    pub facts: Vec<Decision>,
    pub withdrawn: Vec<Withdrawn>,
    pub limits: Vec<ReportLimit>,
}

/// A block with its base-side anchor and its two texts.
struct Placed<'a> {
    block: &'a Block,
    /// `None`: a pure addition whose insertion point could not be recomputed.
    anchor: Option<Anchor>,
    old: String,
    new: String,
}

fn base_path(b: &Block) -> &str {
    b.old_path.as_deref().unwrap_or(&b.path)
}

/// The blocks of `c`; anchors of pure additions are segmented again, the stored comparison lacks them.
fn placed<'a>(i: &Inputs, files: &mut Files, c: &'a Comparison) -> Vec<Placed<'a>> {
    let again = c
        .blocks
        .iter()
        .any(|b| b.old.is_none())
        .then(|| canon_diff(i.root, &c.base.resolved, &c.head).ok())
        .flatten()
        .and_then(|d| segment(&d).ok())
        .unwrap_or_default();
    c.blocks
        .iter()
        .map(|b| {
            let anchor = if b.old.is_some() {
                Some(b.anchor())
            } else {
                again
                    .iter()
                    .find(|x| x.occurrence == b.occurrence && x.content == b.content)
                    .map(Block::anchor)
            };
            let mut text = |side, range: Option<Range>| {
                let (rev, path) = at(c, b, side);
                range
                    .and_then(|r| files.span(rev, path, r))
                    .unwrap_or_default()
            };
            Placed {
                block: b,
                anchor,
                old: text(Side::Old, b.old),
                new: text(Side::New, b.new),
            }
        })
        .collect()
}

/// The content of each block of the comparison of `i`, by occurrence: its two texts, without path
/// nor place (ST-223 RG-26).
pub fn contents(i: &Inputs) -> BTreeMap<String, String> {
    let blocks = placed(i, &mut Files::new(i.root), i.comparison);
    let content = |p: Placed| {
        let text = if p.old.is_empty() && p.new.is_empty() {
            p.block.content.clone()
        } else {
            let texts = [&p.old, &p.new].map(|t| Value::Str(t.clone()));
            account::digest(Value::List(texts.into()))
        };
        (p.block.occurrence.clone(), text)
    };
    blocks.into_iter().map(content).collect()
}

/// How the base moved between two comparisons.
enum Base {
    Same,
    Moved(LineMap),
    Unknown,
}

impl Base {
    fn between(i: &Inputs, prev: &Comparison) -> Self {
        let (from, to) = (&prev.base.resolved, &i.comparison.base.resolved);
        if from == to {
            return Base::Same;
        }
        canon_diff(i.root, from, to)
            .ok()
            .and_then(|d| LineMap::parse(&String::from_utf8_lossy(&d)).ok())
            .map_or(Base::Unknown, Base::Moved)
    }

    /// The anchor of `p` on the new base; `None` is never "unchanged" (C5).
    fn carry(&self, p: &Placed) -> Option<Anchor> {
        let anchor = p.anchor?;
        match self {
            Base::Same => Some(anchor),
            Base::Unknown => None,
            Base::Moved(map) => {
                let mut b = p.block.clone();
                if let Anchor::After { line } = anchor {
                    b.after = line;
                }
                match blocks::carry(map, &b) {
                    Ok(Carried::Mapped(a)) => Some(a),
                    _ => None,
                }
            }
        }
    }
}

/// The two anchors overlap or name the same insertion point.
fn touches(a: Anchor, b: Anchor) -> bool {
    match (a, b) {
        (Anchor::Range { start: s, end: e }, Anchor::Range { start, end }) => {
            s <= end && start <= e
        }
        (Anchor::After { line: x }, Anchor::After { line: y }) => x == y,
        (Anchor::Range { start, end }, Anchor::After { line })
        | (Anchor::After { line }, Anchor::Range { start, end }) => start <= line && line < end,
    }
}

/// Where one previous block can be found in the new comparison.
struct Found {
    /// `same` blocks, else `moved` ones.
    candidates: Vec<usize>,
    moved: bool,
    /// Blocks changing the same base lines.
    touching: Vec<usize>,
    mapped: bool,
}

fn find(base: &Base, p: &Placed, next: &[Placed]) -> Found {
    let carried = base.carry(p);
    let (mut same, mut moved, mut touching) = (Vec::new(), Vec::new(), Vec::new());
    for (n, b) in next.iter().enumerate() {
        if base_path(p.block) != base_path(b.block) {
            continue;
        }
        // A block without a place may be this one: never read as removed (C5).
        let Some(x) = b.anchor else {
            touching.push(n);
            continue;
        };
        let Some(a) = carried else { continue };
        if !touches(a, x) {
            continue;
        }
        touching.push(n);
        let text = (!p.old.is_empty() && p.old == b.old) || (!p.new.is_empty() && p.new == b.new);
        if p.block.content == b.block.content && a == x {
            same.push(n);
        } else if p.block.symbols == b.block.symbols && text {
            moved.push(n);
        }
    }
    let is_moved = same.is_empty();
    Found {
        candidates: if is_moved { moved } else { same },
        moved: is_moved,
        touching,
        mapped: carried.is_some(),
    }
}

fn occurrences(found: &[&Found], next: &[Placed]) -> Vec<String> {
    let set: BTreeSet<&str> = found
        .iter()
        .flat_map(|f| f.candidates.iter().chain(&f.touching))
        .filter_map(|n| Some(next.get(*n)?.block.occurrence.as_str()))
        .collect();
    set.into_iter().map(String::from).collect()
}

/// What became of the previous block `p` (ST-223 RG-7); `claimed` counts the former blocks each
/// block of `next` matches.
// ponytail: a hunk moved to another file reads as gone, its content hash holds the path; and gone
// is for good, the record holds no hash to know the text if it is put back.
fn fate(p: Option<(&Placed, &Found)>, next: &[Placed], claimed: &[usize]) -> Fate {
    let Some((p, f)) = p.filter(|(_, f)| f.mapped) else {
        return Fate::Unmapped;
    };
    let unplaced = |n: &usize| next.get(*n).is_none_or(|b| b.anchor.is_none());
    let mut twins = next.iter().zip(claimed);
    if f.touching.iter().any(unplaced) {
        Fate::Unmapped
    } else if !f.touching.is_empty() {
        Fate::Followed(occurrences(&[f], next))
    } else if twins.any(|(b, n)| *n == 0 && b.block.content == p.block.content) {
        Fate::Unmapped
    } else {
        Fate::Gone
    }
}

/// The fate of an already withdrawn block, one comparison later.
fn later(was: &Fate, of: impl Fn(&str) -> Fate) -> Fate {
    let Fate::Followed(places) = was else {
        return was.clone();
    };
    let mut union = BTreeSet::new();
    for now in places.iter().map(|p| of(p)) {
        match now {
            Fate::Followed(to) => union.extend(to),
            Fate::Gone => {}
            Fate::Unmapped => return Fate::Unmapped,
        }
    }
    if union.is_empty() {
        Fate::Gone
    } else {
        Fate::Followed(union.into_iter().collect())
    }
}

/// Texts of the fragments of `b` on `side`, with their ids.
fn texts(files: &mut Files, c: &Comparison, b: &Block, side: Side) -> Vec<(String, String)> {
    let (rev, path) = at(c, b, side);
    let of_side = b.fragments.iter().filter(|f| f.side == side);
    of_side
        .filter_map(|f| Some((files.span(rev, path, one_line(f.line))?, f.id.clone())))
        .collect()
}

/// `d`'s fragments in the matched blocks: the whole block if it cited it all, else each cited line by its text.
/// `None` when a cited line is not found exactly once.
fn followed(
    files: &mut Files,
    (prev, next): (&Comparison, &Comparison),
    d: &Decision,
    pairs: &BTreeMap<&str, (&Block, &Block)>,
) -> Option<Vec<String>> {
    let wanted: BTreeSet<&String> = d.fragments.iter().collect();
    let mut out = Vec::new();
    for (old, new) in pairs.values() {
        if old.fragments.iter().all(|f| wanted.contains(&f.id)) {
            out.extend(new.fragments.iter().map(|f| f.id.clone()));
            continue;
        }
        for side in [Side::Old, Side::New] {
            let (was, is) = (texts(files, prev, old, side), texts(files, next, new, side));
            for (n, (text, id)) in was.iter().enumerate() {
                if !wanted.contains(id) {
                    continue;
                }
                let same_place = old.content == new.content;
                let mut hits = is
                    .iter()
                    .enumerate()
                    .filter(|(k, (t, _))| t == text && (!same_place || *k == n));
                let (Some((_, (_, id))), None) = (hits.next(), hits.next()) else {
                    return None;
                };
                out.push(id.clone());
            }
        }
    }
    Some(out)
}

/// `e` at its place in the new revision, found by its text exactly once.
fn relocate(i: &Inputs, files: &mut Files, e: &Evidence) -> Option<Evidence> {
    let c = i.comparison;
    let rev = if e.side == Some(Side::Old) {
        &c.base.resolved
    } else {
        &c.head
    };
    if &e.reference.revision == rev {
        return Some(e.clone());
    }
    let path = e.reference.id.as_str();
    let text = files.span(&e.reference.revision, path, e.range?)?;
    let wanted: Vec<&str> = text.split('\n').collect();
    let mut hits = files
        .lines(rev, path)?
        .windows(wanted.len())
        .enumerate()
        .filter(|(_, w)| w.iter().zip(&wanted).all(|(a, b)| a == b))
        .map(|(n, _)| n);
    let (Some(n), None) = (hits.next(), hits.next()) else {
        return None;
    };
    let start = u32::try_from(n + 1).ok()?;
    let end = u32::try_from(n + wanted.len()).ok()?;
    let mut out = e.clone();
    out.range = Some(Range { start, end });
    out.reference.revision.clone_from(rev);
    Some(out)
}

/// `d` on its new fragments, facts recomputed and its presented text untouched (C2).
fn follow(
    i: &Inputs,
    files: &mut Files,
    d: &Decision,
    fragments: Vec<String>,
    limits: &mut Vec<ReportLimit>,
) -> Decision {
    let c = i.comparison;
    let mut new = d.clone();
    (new.symbols, new.impact) = account::scope(c, &fragments);
    if floor_high(i, &fragments) {
        new.importance = "high".into();
    }
    new.fragments = fragments;
    new.evidence = changed_evidence(c, &new.fragments);
    for e in d.evidence.iter().filter(|e| by_model(e)) {
        match relocate(i, files, e) {
            Some(e) => new.evidence.push(e),
            None => limits.push(limit(
                "evidence_dropped",
                format!("{}: context_not_found", d.id),
            )),
        }
    }
    observe(c, &mut new);
    new
}

/// The current source behind that of `s`: same type, quote and, for a file, path; its role in `roles` if `declared` (C8).
fn current_source(i: &Inputs, s: &Stmt, roles: &[Role]) -> Option<Value> {
    let old = s.source.as_ref()?;
    let Value::Object(m) = old else { return None };
    let declared = s.basis == "declared";
    let text = |k: &str| match m.get(k) {
        Some(Value::Str(x)) => Some(x.as_str()),
        _ => None,
    };
    let (ty, id, quote) = (text("type")?, text("id")?, text("quote")?);
    let same = || {
        let items = i.sources.items.iter();
        items.filter(move |x| {
            x.reference.ty == ty
                && x.text == quote
                && (ty != "git_blob" || x.reference.id == id)
                && (!declared || roles.contains(&x.role))
        })
    };
    if let Some(x) = same()
        .find(|x| x.reference.id == id)
        .or_else(|| same().next())
    {
        return Some(source_value(&x.reference, quote));
    }
    let cut = i.sources.limits.iter().any(|l| l.0 == "declared_truncated");
    let c = i.comparison;
    let in_range = || is_ancestor(i, id, &c.head) && !is_ancestor(i, id, &c.base.resolved);
    (ty == "git_commit" && cut && in_range()).then(|| old.clone())
}

fn is_ancestor(i: &Inputs, commit: &str, of: &str) -> bool {
    let args = [
        "--no-replace-objects",
        "merge-base",
        "--is-ancestor",
        commit,
        of,
    ];
    commit.bytes().all(|b| b.is_ascii_hexdigit())
        && blocks::run_git_output(i.root, &args, 1024).is_ok_and(|o| o.status.success())
}

/// Points every source of `d` at the current one; `false` when one is gone (C8).
fn resourced(i: &Inputs, d: &mut Decision) -> bool {
    let rationale = match &mut d.rationale {
        Rationale::Stmt(x) => Some(x),
        Rationale::Unknown => None,
    };
    [(&mut d.before, BEFORE), (&mut d.after, AFTER)]
        .into_iter()
        .chain(rationale.map(|s| (s, RATIONALE)))
        .chain(d.risks.iter_mut().map(|s| (s, RISK)))
        .filter(|(s, _)| s.source.is_some())
        .all(|(s, roles)| {
            s.source = current_source(i, s, roles);
            s.source.is_some()
        })
}

/// `strip` was applied and no run explained the change since; an `after` emptied by B9 leaves a question.
fn stripped(d: &Decision) -> bool {
    d.questions.is_empty() && d.after.support.iter().any(|q| q.scope == "cited lines")
}

/// Removes what was generated about a change that is no longer the same (C3).
fn strip(c: &Comparison, d: &mut Decision) {
    d.category = "other".into();
    d.before = Stmt {
        text: String::new(),
        basis: "observed".into(),
        source: None,
        support: vec![],
    };
    d.after = neutral_after(c, &d.fragments);
    d.rationale = Rationale::Unknown;
    d.alternatives.clear();
    d.risks.clear();
    d.questions.clear();
    d.evidence = changed_evidence(c, &d.fragments);
    observe(c, d);
}

/// Follows the decisions of `prev` to the comparison of `i` (C1 to C6).
pub fn carry(i: &Inputs, prev: &Previous) -> Carry {
    let mut files = Files::new(i.root);
    let before = placed(i, &mut files, prev.comparison);
    let next = placed(i, &mut files, i.comparison);
    let base = Base::between(i, prev.comparison);
    let found: Vec<Found> = before.iter().map(|p| find(&base, p, &next)).collect();
    let mut claimed = vec![0usize; next.len()];
    for n in found.iter().flat_map(|f| &f.candidates) {
        if let Some(x) = claimed.get_mut(*n) {
            *x += 1;
        }
    }
    let index: BTreeMap<&str, usize> = before
        .iter()
        .enumerate()
        .map(|(n, p)| (p.block.occurrence.as_str(), n))
        .collect();
    let of_block = |o: &str| {
        let n = index.get(o);
        let p = n.and_then(|n| Some((before.get(*n)?, found.get(*n)?)));
        fate(p, &next, &claimed)
    };
    let mut out = Carry::default();
    if matches!(base, Base::Unknown) {
        out.limits.push(limit(
            "correspondence_unavailable",
            "the diff between the two bases cannot be read".into(),
        ));
    }
    for w in prev.withdrawn {
        let of: Vec<&Found> = w
            .candidates
            .iter()
            .filter_map(|o| found.get(*index.get(o.as_str())?))
            .collect();
        let blocks = w
            .blocks
            .iter()
            .map(|(b, f)| (b.clone(), later(f, of_block)));
        out.withdrawn.push(Withdrawn {
            blocks: blocks.collect(),
            candidates: occurrences(&of, &next),
            ..w.clone()
        });
    }
    let facts = deterministic(i.comparison, i.zones);
    for d in prev.decisions {
        let fact = is_fact(d);
        let first = d.observations.first();
        if let Some(now) = facts
            .iter()
            .find(|x| fact && x.observations.first() == first)
        {
            out.facts.push(Decision {
                id: d.id.clone(),
                review: d.review.clone(),
                ..now.clone()
            });
            continue;
        }
        let cited = blocks_of(d);
        if cited.is_empty() {
            out.withdrawn
                .push(withdrawn(d, "change_removed", vec![], BTreeMap::new()));
            continue;
        }
        let of: Vec<&Found> = cited
            .iter()
            .filter_map(|o| found.get(*index.get(o)?))
            .collect();
        let mut pairs = BTreeMap::new();
        let (mut moved, mut shared) = (false, false);
        for occurrence in &cited {
            let Some((p, f)) = index
                .get(occurrence)
                .and_then(|n| Some((before.get(*n)?, found.get(*n)?)))
            else {
                continue;
            };
            let [n] = f.candidates[..] else { continue };
            let (Some(1), Some(b)) = (claimed.get(n), next.get(n)) else {
                continue;
            };
            pairs.insert(*occurrence, (p.block, b.block));
            if f.moved {
                moved = true;
                let others = prev
                    .decisions
                    .iter()
                    .filter(|x| x.id != d.id && !is_fact(x));
                shared |= others
                    .into_iter()
                    .any(|x| blocks_of(x).contains(occurrence));
            }
        }
        let fragments = (!fact && pairs.len() == cited.len() && !shared)
            .then(|| followed(&mut files, (prev.comparison, i.comparison), d, &pairs))
            .flatten();
        let Some(fragments) = fragments else {
            let removed = pairs.is_empty()
                && of.len() == cited.len()
                && of.iter().all(|f| f.mapped && f.touching.is_empty());
            let reason = if removed {
                "change_removed"
            } else {
                "ambiguous"
            };
            let blocks = cited.iter().map(|o| (o.to_string(), of_block(o)));
            let places = occurrences(&of, &next);
            out.withdrawn
                .push(withdrawn(d, reason, places, blocks.collect()));
            continue;
        };
        let mut new = follow(i, &mut files, d, fragments, &mut out.limits);
        let now = revision::evidence(i, &new).ok();
        let same =
            !moved && !stripped(d) && now.is_some() && now.as_ref() == prev.revisions.get(&d.id);
        if same && resourced(i, &mut new) {
            out.kept.push(new);
        } else {
            strip(i.comparison, &mut new);
            out.limits.push(limit(
                "reinterpretation_needed",
                format!("{}: the change or its evidence differs", d.id),
            ));
            out.changed.push(new);
        }
    }
    out
}

/// Gives `out` back what an earlier report of the same analysis held in `kept` (S5).
pub fn restore(out: &mut Carry, earlier: Vec<Decision>) {
    for d in earlier {
        if let Some(n) = out.changed.iter().position(|x| x.id == d.id) {
            out.changed.remove(n);
            let about = format!("{}: ", d.id);
            out.limits
                .retain(|l| l.code != "reinterpretation_needed" || !l.text.starts_with(&about));
        } else if let Some(n) = out.withdrawn.iter().position(|w| w.id == d.id)
            && !out
                .kept
                .iter()
                .any(|k| k.fragments.iter().any(|f| d.fragments.contains(f)))
        {
            out.withdrawn.remove(n);
        } else {
            continue;
        }
        out.kept.push(d);
    }
}

/// A decision an analyzer stated, not a model (C7).
fn is_fact(d: &Decision) -> bool {
    d.after
        .support
        .iter()
        .any(|q| q.scope == "analyzer structural")
}

pub(crate) fn withdrawn(
    d: &Decision,
    reason: &str,
    candidates: Vec<String>,
    blocks: BTreeMap<String, Fate>,
) -> Withdrawn {
    Withdrawn {
        id: d.id.clone(),
        last_state: d.review.state.clone(),
        reason: reason.into(),
        successors: vec![],
        candidates,
        blocks,
    }
}
