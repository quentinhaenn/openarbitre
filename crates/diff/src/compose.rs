//! From a validated answer to report decisions (ST-207 wave 2, `02b_wave2.md` W2-B): pure over git objects, no `Ai`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anvil_core::Value;

use crate::account::{self, PrContext};
use crate::analyzers::rules::rule_ids;
use crate::blobs::Blobs;
use crate::carry::{Carry, Fate, withdrawn as withdraw};
use crate::declared::{Declared, Role, Sources};
use crate::evidence::filter;
use crate::interpret::{
    Answer, Basis, Built, Candidate, Evidence as Cite, Importance, Kind, Statement, apply_floor,
};
use crate::model::{
    Block, Comparison, Decision, Evidence, Fragment, Observation, Qualification, Range, Rationale,
    Ref, Report, ReportLimit, Review, Side, Stmt, parse_fragment_id,
};
use crate::revision;
use crate::zones::{Zone, Zones, zone_of};

/// Lines of context sent around a block.
const CONTEXT: u32 = 10;
/// Words that make a text a performance claim (B9).
const PERF: [&str; 13] = [
    "faster",
    "slower",
    "speed",
    "speedup",
    "performance",
    "performant",
    "latency",
    "throughput",
    "quicker",
    "optimised",
    "optimized",
    "optimises",
    "optimizes",
];

/// Words that make `<number> times` a performance claim (B9).
const COMPARATIVES: [&str; 10] = [
    "faster", "slower", "quicker", "less", "more", "fewer", "better", "smaller", "larger",
    "cheaper",
];

/// Roles whose passages may be `declared` in each slot (B3).
pub(crate) const BEFORE: &[Role] = &[Role::Prior];
pub(crate) const AFTER: &[Role] = &[Role::Target];
pub(crate) const RATIONALE: &[Role] = &[Role::Justification, Role::Unsorted];
pub(crate) const RISK: &[Role] = &[Role::Unknown];

/// What every wave 2 function reads.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    pub root: &'a Path,
    pub comparison: &'a Comparison,
    pub zones: &'a Zones,
    pub sources: &'a Sources,
    /// `owner/repo`.
    pub repo: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Composed {
    pub decisions: Vec<Decision>,
    pub limits: Vec<ReportLimit>,
}

/// Files read once per `(revision, path)`.
pub(crate) struct Files<'a> {
    blobs: Blobs<'a>,
    read: BTreeMap<(String, String), Option<Vec<String>>>,
}

impl<'a> Files<'a> {
    pub(crate) fn new(root: &'a Path) -> Self {
        Self {
            blobs: Blobs::new(root),
            read: BTreeMap::new(),
        }
    }

    /// Lines of `path` at `rev`; `None` when unreadable.
    pub(crate) fn lines(&mut self, rev: &str, path: &str) -> Option<&[String]> {
        let blobs = &self.blobs;
        self.read
            .entry((rev.into(), path.into()))
            .or_insert_with(|| {
                let text = blobs.commit(rev).and_then(|oid| blobs.text(&oid, path))?;
                Some(text.lines().map(String::from).collect())
            })
            .as_deref()
    }

    /// Text of the 1-based inclusive `range`; `None` when unreadable or past the end.
    pub(crate) fn span(&mut self, rev: &str, path: &str, r: Range) -> Option<String> {
        let start = (r.start as usize).checked_sub(1)?;
        Some(
            self.lines(rev, path)?
                .get(start..r.end as usize)?
                .join("\n"),
        )
    }
}

/// Commit and path read for `side` of `b`.
pub(crate) fn at<'a>(c: &'a Comparison, b: &'a Block, side: Side) -> (&'a str, &'a str) {
    match side {
        Side::Old => (&c.base.resolved, b.old_path.as_deref().unwrap_or(&b.path)),
        Side::New => (&c.head, &b.path),
    }
}

pub(crate) fn fragment<'a>(c: &'a Comparison, id: &str) -> Option<(&'a Block, &'a Fragment)> {
    let (occurrence, side, line) = parse_fragment_id(id)?;
    let b = c.blocks.iter().find(|b| b.occurrence == occurrence)?;
    let same = |f: &&Fragment| f.line == line && f.side == side;
    Some((b, b.fragments.iter().find(same)?))
}

/// The range of line `n` alone.
pub(crate) fn one_line(n: u32) -> Range {
    Range { start: n, end: n }
}

fn side_name(s: Side) -> &'static str {
    if s == Side::Old { "old" } else { "new" }
}

fn blob(path: &str, rev: &str) -> Ref {
    Ref {
        ty: "git_blob".into(),
        id: path.into(),
        revision: rev.into(),
    }
}

pub(crate) fn reference_value(r: &Ref) -> [(String, Value); 3] {
    [
        ("type".into(), Value::Str(r.ty.clone())),
        ("id".into(), Value::Str(r.id.clone())),
        ("revision".into(), Value::Str(r.revision.clone())),
    ]
}

/// The `source` of a statement: a reference and the whole passage (B3).
pub(crate) fn source_value(r: &Ref, quote: &str) -> Value {
    let mut m: BTreeMap<String, Value> = reference_value(r).into_iter().collect();
    m.insert("quote".into(), Value::Str(quote.into()));
    Value::Object(m)
}

fn qualification(kind: &str, scope: &str) -> Qualification {
    Qualification {
        kind: kind.into(),
        scope: scope.into(),
        reference: None,
    }
}

/// An excerpt candidate; `None` when its lines cannot be read.
fn excerpt(
    i: &Inputs,
    files: &mut Files,
    n: usize,
    (rev, path): (&str, &str),
    side: Side,
    range: Range,
) -> Option<Candidate> {
    Some(Candidate {
        kind: if path.starts_with(".ctdd/") {
            Kind::CycleDoc
        } else {
            Kind::ContextExcerpt
        },
        repo: i.repo.into(),
        path: Some(path.into()),
        id: format!("excerpt:{n}"),
        text: files.span(rev, path, range)?,
        side: Some(side_name(side).into()),
        line: None,
        range: Some((range.start.into(), range.end.into())),
        source: None,
        reference: Some(Value::Object(
            reference_value(&blob(path, rev)).into_iter().collect(),
        )),
    })
}

fn declared_candidate(i: &Inputs, d: &Declared) -> Candidate {
    let cycle = d.source == "cycle_doc" || d.path.as_ref().is_some_and(|p| p.starts_with(".ctdd/"));
    Candidate {
        kind: if cycle {
            Kind::CycleDoc
        } else {
            Kind::DeclaredRationale
        },
        repo: i.repo.into(),
        path: d.path.clone(),
        id: d.id.clone(),
        text: d.text.clone(),
        side: None,
        line: None,
        range: d.range.map(|r| (r.start.into(), r.end.into())),
        source: Some(d.source.into()),
        reference: Some(Value::Object(
            reference_value(&d.reference).into_iter().collect(),
        )),
    }
}

/// What may be sent (B1); fragments of `skip` are covered by kept decisions.
pub fn candidates(i: &Inputs, skip: &BTreeSet<String>) -> Vec<Candidate> {
    let c = i.comparison;
    let mut files = Files::new(i.root);
    let mut out = Vec::new();
    let mut n = 0;
    for b in c.blocks.iter().filter(|b| b.mechanical.is_none()) {
        let mut any = false;
        for f in b.fragments.iter().filter(|f| !skip.contains(&f.id)) {
            let (rev, path) = at(c, b, f.side);
            let Some(text) = files.span(rev, path, one_line(f.line)) else {
                continue;
            };
            any = true;
            out.push(Candidate {
                kind: Kind::Fragment,
                repo: i.repo.into(),
                path: Some(path.into()),
                id: f.id.clone(),
                text,
                side: Some(side_name(f.side).into()),
                line: Some(f.line.into()),
                range: None,
                source: None,
                reference: None,
            });
        }
        let side = match (b.new, b.old) {
            _ if !any => continue,
            (Some(r), _) => Some((Side::New, r)),
            (None, r) => r.map(|r| (Side::Old, r)),
        };
        let Some((side, r)) = side else { continue };
        let (rev, path) = at(c, b, side);
        let len = files.lines(rev, path).map_or(0, <[String]>::len);
        let range = Range {
            start: r.start.saturating_sub(CONTEXT).max(1),
            end: r
                .end
                .saturating_add(CONTEXT)
                .min(u32::try_from(len).unwrap_or(u32::MAX)),
        };
        n += 1;
        out.extend(excerpt(i, &mut files, n, (rev, path), side, range));
    }
    for e in c.observations.iter().flat_map(|o| &o.evidence) {
        let (Some(range), Some(path)) = (e.range, e.path.as_deref()) else {
            continue;
        };
        let side = e.side.unwrap_or(Side::New);
        n += 1;
        let from = (e.reference.revision.as_str(), path);
        out.extend(excerpt(i, &mut files, n, from, side, range));
    }
    let declared = i.sources.items.iter().filter(|d| d.source != "pr_title");
    out.extend(declared.map(|d| declared_candidate(i, d)));
    out
}

/// White space folded.
fn fold(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` is the whole passage (B3).
fn quoted(passage: &str, text: &str) -> bool {
    let t = fold(text);
    !t.is_empty() && fold(passage) == t
}

/// A performance claim (B9, closed list).
fn performance(text: &str) -> bool {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let number = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    words
        .iter()
        .any(|w| PERF.contains(w) || w.strip_suffix('x').is_some_and(number))
        || words
            .windows(3)
            .any(|w| number(w[0]) && w[1] == "times" && COMPARATIVES.contains(&w[2]))
        || words.windows(4).any(|w| {
            number(w[0]) && w[1..3] == ["times", "as"] && ["fast", "slow", "quick"].contains(&w[3])
        })
}

fn ask(questions: &mut Vec<String>, text: &str) {
    let q = format!("Is this measured? No run is attached: \"{text}\"");
    if !questions.contains(&q) {
        questions.push(q);
    }
}

fn observed(text: String, support: Vec<Qualification>) -> Stmt {
    Stmt {
        text,
        basis: "observed".into(),
        source: None,
        support,
    }
}

/// `Changed: <paths>` of the cited fragments (B9, C3).
pub(crate) fn neutral_after(c: &Comparison, fragments: &[String]) -> Stmt {
    let paths: BTreeSet<&str> = fragments
        .iter()
        .filter_map(|id| Some(fragment(c, id)?.0.path.as_str()))
        .collect();
    let paths: Vec<&str> = paths.into_iter().collect();
    observed(
        format!("Changed: {}", paths.join(", ")),
        vec![qualification("observed", "cited lines")],
    )
}

/// One `changed` evidence per contiguous run of cited lines, side and block, old before new (B5).
pub(crate) fn changed_evidence(c: &Comparison, fragments: &[String]) -> Vec<Evidence> {
    let wanted: BTreeSet<&String> = fragments.iter().collect();
    let mut out: Vec<Evidence> = Vec::new();
    for b in &c.blocks {
        for (side, claim) in [(Side::Old, "before"), (Side::New, "after")] {
            let mut runs: Vec<(Range, Option<String>)> = Vec::new();
            let cited = b.fragments.iter().filter(|f| f.side == side);
            for f in cited.filter(|f| wanted.contains(&f.id)) {
                match runs.last_mut() {
                    Some((r, _)) if r.end.checked_add(1) == Some(f.line) => r.end = f.line,
                    _ => runs.push((one_line(f.line), f.symbol.clone())),
                }
            }
            let (rev, path) = at(c, b, side);
            out.extend(runs.into_iter().map(|(range, symbol)| Evidence {
                kind: "changed".into(),
                reference: blob(path, rev),
                path: Some(path.into()),
                side: Some(side),
                range: Some(range),
                symbol,
                role: "supports".into(),
                claim: claim.into(),
                support: vec![qualification("resolved", "excerpt")],
            }));
        }
    }
    out
}

/// Evidence a model wrote the claim of.
pub(crate) fn by_model(e: &Evidence) -> bool {
    e.support.iter().any(|q| q.scope == "model")
}

fn overlaps(a: &Evidence, b: &Evidence) -> bool {
    matches!((a.range, b.range), (Some(x), Some(y)) if x.start <= y.end && y.start <= x.end)
        && a.path == b.path
        && a.side == b.side
}

/// Joins contradicting evidence and names the observations `d` addresses (B7, B8).
pub(crate) fn observe(c: &Comparison, d: &mut Decision) {
    d.observations.clear();
    let fragments: BTreeSet<String> = d.fragments.iter().cloned().collect();
    for o in &c.observations {
        let cited = |f: &String| fragments.contains(f);
        let all = !o.fragments.is_empty() && o.fragments.iter().all(cited);
        let any = o.fragments.iter().any(cited);
        let against: Vec<&Evidence> = o
            .evidence
            .iter()
            .filter(|e| e.role == "contradicts")
            .collect();
        let addressed = all
            && (o.analyzer == "structural"
                || !against.is_empty()
                    && against
                        .iter()
                        .all(|e| d.evidence.iter().any(|m| by_model(m) && overlaps(m, e))));
        if any {
            for e in against {
                if !d.evidence.contains(e) {
                    d.evidence.push(e.clone());
                }
            }
        }
        if addressed {
            d.observations.push(o.id.clone());
        }
    }
}

fn in_full_zone(i: &Inputs) -> BTreeSet<String> {
    i.comparison
        .blocks
        .iter()
        .filter(|b| zone_of(&b.path, i.zones) == Zone::Full)
        .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
        .collect()
}

/// A cited fragment is in a `Full` zone.
pub(crate) fn floor_high(i: &Inputs, fragments: &[String]) -> bool {
    fragments.iter().any(|id| {
        fragment(i.comparison, id).is_some_and(|(b, _)| zone_of(&b.path, i.zones) == Zone::Full)
    })
}

/// `id`, or `id-2`, `id-3`... when `used` (B2).
fn unique(id: &str, used: &BTreeSet<String>) -> String {
    let mut out = id.to_string();
    let mut n = 1;
    while used.contains(&out) {
        n += 1;
        out = format!("{id}-{n}");
    }
    out
}

/// The request as the model saw it.
struct Sent<'a> {
    i: &'a Inputs<'a>,
    built: &'a Built,
    items: BTreeMap<&'a str, &'a BTreeMap<String, Value>>,
}

impl<'a> Sent<'a> {
    fn new(i: &'a Inputs<'a>, built: &'a Built) -> Self {
        let list = match &built.request {
            Value::Object(m) => m.get("items"),
            _ => None,
        };
        let items = match list {
            Some(Value::List(l)) => l.as_slice(),
            _ => &[],
        };
        let items = items
            .iter()
            .filter_map(|x| match x {
                Value::Object(m) => match m.get("id") {
                    Some(Value::Str(id)) => Some((id.as_str(), m)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        Self { i, built, items }
    }

    /// The declared item behind a sent id.
    fn declared(&self, id: &str) -> Option<&'a Declared> {
        let origin = self.built.origin.get(id)?;
        self.i.sources.items.iter().find(|d| {
            if origin == "pr_title" {
                d.source == "pr_title"
            } else {
                &d.id == origin
            }
        })
    }

    /// Where a sent excerpt was read.
    fn excerpt(&self, id: &str) -> Option<(Ref, Side, Range)> {
        if !self.built.origin.get(id)?.starts_with("excerpt:") {
            return None;
        }
        let item = self.items.get(id)?;
        let (Some(Value::Object(r)), Some(Value::Object(at))) =
            (item.get("ref"), item.get("range"))
        else {
            return None;
        };
        let text = |k: &str| match r.get(k) {
            Some(Value::Str(x)) => Some(x.as_str()),
            _ => None,
        };
        let line = |k: &str| match at.get(k) {
            Some(Value::Int(x)) => u32::try_from(*x).ok(),
            _ => None,
        };
        let side = if item.get("side") == Some(&Value::Str("old".into())) {
            Side::Old
        } else {
            Side::New
        };
        let range = Range {
            start: line("start")?,
            end: line("end")?,
        };
        Some((blob(text("id")?, text("revision")?), side, range))
    }

    /// A statement as published: `declared` only when quoted in its role (B3, B4).
    fn statement(&self, s: &Statement, roles: &[Role]) -> Stmt {
        let item = s.source.as_deref().and_then(|id| self.declared(id));
        let declared = s.basis == Basis::Declared
            && item.is_some_and(|d| roles.contains(&d.role) && quoted(&d.text, &s.text));
        let (basis, kind, scope) = if declared {
            ("declared", "resolved", "quote")
        } else {
            ("inferred", "inferred", "model")
        };
        Stmt {
            text: s.text.clone(),
            basis: basis.into(),
            source: item.map(|d| source_value(&d.reference, &d.text)),
            support: vec![qualification(kind, scope)],
        }
    }

    /// `statement`, or `None` and a question when it claims performance (B9).
    fn claim(&self, s: &Statement, roles: &[Role], q: &mut Vec<String>) -> Option<Stmt> {
        if performance(&s.text) {
            ask(q, &s.text);
            return None;
        }
        Some(self.statement(s, roles))
    }

    /// The evidence a citation publishes; `Ok(None)` for a cited fragment, `Err` for an item without a path (B6).
    fn evidence(&self, e: &Cite, cited: &[String]) -> Result<Option<Evidence>, ()> {
        let c = self.i.comparison;
        let narrowed = e.range.and_then(|(a, b)| {
            Some(Range {
                start: u32::try_from(a).ok()?,
                end: u32::try_from(b).ok()?,
            })
        });
        let (kind, reference, side, range) = if let Some((b, f)) = fragment(c, &e.item) {
            if cited.contains(&f.id) && e.role != "contradicts" {
                return Ok(None);
            }
            let (rev, path) = at(c, b, f.side);
            ("context", blob(path, rev), f.side, one_line(f.line))
        } else if let Some((reference, side, range)) = self.excerpt(&e.item) {
            ("context", reference, side, narrowed.unwrap_or(range))
        } else {
            let d = self.declared(&e.item).ok_or(())?;
            let (Some(path), Some(range)) = (&d.path, d.range) else {
                return Err(());
            };
            let reference = blob(path, &d.reference.revision);
            ("rationale", reference, Side::New, narrowed.unwrap_or(range))
        };
        Ok(Some(Evidence {
            kind: kind.into(),
            path: Some(reference.id.clone()),
            reference,
            side: Some(side),
            range: Some(range),
            symbol: None,
            role: e.role.clone(),
            claim: e.claim.clone(),
            support: vec![
                qualification("resolved", "excerpt"),
                qualification("inferred", "model"),
            ],
        }))
    }
}

/// `s` stands in `text` as a whole word.
fn has_word(text: &str, s: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w == s)
}

/// `s` stands in `text` without being cut out of a longer identifier.
fn stands(text: &str, s: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(s).any(|(at, _)| {
        let cut = |a: Option<char>, b: Option<char>| a.is_some_and(ident) && b.is_some_and(ident);
        !cut(text[..at].chars().next_back(), s.chars().next())
            && !cut(s.chars().next_back(), text[at + s.len()..].chars().next())
    })
}

/// Every rule id, back-quoted name and symbol of `claim` occurs in `text` (B10).
fn named_in(c: &Comparison, claim: &str, text: &str) -> bool {
    let ids: BTreeSet<&str> = text
        .lines()
        .flat_map(|l| rule_ids(l).into_iter().map(|(id, _)| id))
        .collect();
    let parts: Vec<&str> = claim.split('`').collect();
    let quoted = parts
        .iter()
        .enumerate()
        .filter(|(n, _)| n % 2 == 1 && n + 1 < parts.len());
    let mut symbols = c
        .blocks
        .iter()
        .flat_map(|b| &b.fragments)
        .filter_map(|f| f.symbol.as_deref())
        .filter_map(|s| s.rsplit("::").next())
        // A plain lowercase word is English, not a symbol.
        .filter(|s| s.contains(|c: char| c == '_' || c.is_uppercase()));
    claim
        .lines()
        .flat_map(rule_ids)
        .all(|(id, _)| ids.contains(id))
        && quoted.into_iter().all(|(_, q)| stands(text, q))
        && symbols.all(|s| !has_word(claim, s) || has_word(text, s))
}

pub(crate) fn limit(code: &str, text: String) -> ReportLimit {
    ReportLimit {
        analyzer: None,
        code: code.into(),
        text,
    }
}

/// The evidence of `found` that verifies and contains what it names (B10).
fn verified(
    i: &Inputs,
    files: &mut Files,
    id: &str,
    found: Vec<Evidence>,
    limits: &mut Vec<ReportLimit>,
) -> Vec<Evidence> {
    let c = i.comparison;
    let mut holder = [Observation {
        id: id.into(),
        analyzer: String::new(),
        kind: String::new(),
        fragments: vec![],
        text: String::new(),
        evidence: found,
    }];
    let dropped = filter(i.root, (&c.base.resolved, &c.head), &mut holder, &|_| {
        Ok(false)
    });
    limits.extend(dropped.into_iter().map(|(_, l)| limit(&l.code, l.text)));
    let [holder] = holder;
    let mut out = holder.evidence;
    out.retain(|e| {
        let text = e
            .range
            .and_then(|r| files.span(&e.reference.revision, &e.reference.id, r));
        let ok = text.is_some_and(|t| named_in(c, &e.claim, &t));
        if !ok {
            limits.push(limit(
                "evidence_dropped",
                format!("{id}: identifier_absent"),
            ));
        }
        ok
    });
    out
}

/// B2 to B7, B9, B10. `taken`: every decision id already used in this PR.
pub fn compose(i: &Inputs, a: &Answer, b: &Built, taken: &BTreeSet<String>) -> Composed {
    let c = i.comparison;
    let sent = Sent::new(i, b);
    let mut files = Files::new(i.root);
    let mut used = taken.clone();
    let mut out = Composed::default();
    for m in apply_floor(a.decisions.clone(), &in_full_zone(i)) {
        let id = unique(&m.id, &used);
        used.insert(id.clone());
        let mut questions = m.questions.clone();
        let before = sent
            .claim(&m.before, BEFORE, &mut questions)
            .unwrap_or_else(|| observed(String::new(), vec![]));
        let after = sent
            .claim(&m.after, AFTER, &mut questions)
            .unwrap_or_else(|| neutral_after(c, &m.fragments));
        let rationale = m.rationale.as_ref().and_then(|s| {
            let st = sent.statement(s, RATIONALE);
            if performance(&s.text) {
                ask(&mut questions, &s.text);
                if st.basis != "declared" {
                    return None;
                }
            }
            Some(st)
        });
        let risks = m
            .risks
            .iter()
            .filter_map(|s| sent.claim(s, RISK, &mut questions))
            .collect();
        let mut alternatives = Vec::new();
        for x in &m.alternatives {
            if performance(x) {
                ask(&mut questions, x);
            } else {
                alternatives.push(Value::Str(x.clone()));
            }
        }
        let mut found = Vec::new();
        for e in &m.evidence {
            if performance(&e.claim) {
                ask(&mut questions, &e.claim);
                continue;
            }
            match sent.evidence(e, &m.fragments) {
                Ok(x) => found.extend(x),
                Err(()) => out.limits.push(limit(
                    "evidence_without_excerpt",
                    format!("{id}: {}", e.item),
                )),
            }
        }
        let mut evidence = changed_evidence(c, &m.fragments);
        evidence.extend(verified(i, &mut files, &id, found, &mut out.limits));
        let (symbols, impact) = account::scope(c, &m.fragments);
        let mut d = Decision {
            id,
            evidence_revision: None,
            review_revision: None,
            category: m.category,
            importance: match m.importance {
                Importance::High => "high",
                Importance::Normal => "normal",
                Importance::Low => "low",
            }
            .into(),
            before,
            after,
            rationale: rationale.map_or(Rationale::Unknown, Rationale::Stmt),
            alternatives,
            risks,
            questions,
            symbols,
            users: None,
            fragments: m.fragments,
            observations: vec![],
            evidence,
            guarantees: vec![],
            impact,
            review: Review {
                state: "to_review".into(),
                rest: BTreeMap::new(),
            },
        };
        observe(c, &mut d);
        out.decisions.push(d);
    }
    out
}

/// An interpretation run: its id and what it gave, `Err` being `offline` or an error id.
pub struct Run<'a> {
    pub id: &'a str,
    pub outcome: Result<Composed, &'a str>,
}

/// Block occurrences `d` cites.
pub(crate) fn blocks_of(d: &Decision) -> BTreeSet<&str> {
    d.fragments
        .iter()
        .filter_map(|f| Some(parse_fragment_id(f)?.0))
        .collect()
}

fn fragments_of(d: &Decision) -> BTreeSet<&str> {
    d.fragments.iter().map(String::as_str).collect()
}

/// Gives `d` the id `id`, in its limits too.
fn rename(d: &mut Decision, id: &str, limits: &mut [ReportLimit]) {
    let prefix = format!("{}: ", d.id);
    for l in limits {
        if let Some(rest) = l.text.strip_prefix(&prefix) {
            l.text = format!("{id}: {rest}");
        }
    }
    d.id = id.into();
}

/// A composed decision citing the lines, else alone the blocks, of a changed one takes its id and review (C3);
/// returns the ids inherited.
fn inherit(
    changed: &mut [Decision],
    composed: &mut Composed,
    limits: &mut Vec<ReportLimit>,
) -> BTreeSet<String> {
    let mut done = BTreeSet::new();
    let mut take = |old: &mut Decision, composed: &mut Composed, n: usize| {
        let mut new = composed.decisions.remove(n);
        let about = format!("{}: ", old.id);
        limits.retain(|l| l.code != "reinterpretation_needed" || !l.text.starts_with(&about));
        rename(&mut new, &old.id, &mut composed.limits);
        new.review = old.review.clone();
        *old = new;
    };
    for old in changed.iter_mut() {
        let lines = fragments_of(old);
        let found = composed
            .decisions
            .iter()
            .position(|d| fragments_of(d) == lines);
        if let Some(n) = found {
            take(old, composed, n);
            done.insert(old.id.clone());
        }
    }
    for k in 0..changed.len() {
        let found = changed.get(k).and_then(|old| {
            let blocks = blocks_of(old);
            let rivals = changed
                .iter()
                .filter(|x| !done.contains(&x.id) && blocks_of(x) == blocks)
                .count();
            let mut hits = composed
                .decisions
                .iter()
                .enumerate()
                .filter(|(_, d)| blocks_of(d) == blocks);
            let common = |n: &usize| {
                let new = composed.decisions.get(*n).map(fragments_of);
                new.is_some_and(|x| !x.is_disjoint(&fragments_of(old)))
            };
            match (done.contains(&old.id), rivals, hits.next(), hits.next()) {
                (false, 1, Some((n, _)), None) => Some(n).filter(common),
                _ => None,
            }
        });
        if let (Some(n), Some(old)) = (found, changed.get_mut(k)) {
            take(old, composed, n);
            done.insert(old.id.clone());
        }
    }
    done
}

/// The report of `i` (B8, B11, C3 inheritance, C4 successors, D3): profile `enriched` iff `run` is given.
pub fn report(i: &Inputs, p: &PrContext, carry: Carry, run: Option<Run>) -> Report {
    let c = i.comparison;
    let mut r = account::report(c, p, i.zones);
    let Carry {
        kept,
        mut changed,
        mut withdrawn,
        mut facts,
        limits: mut carried,
    } = carry;
    let run_id = run.as_ref().map(|x| x.id);
    let (mut composed, failed) = match run.map(|x| x.outcome) {
        Some(Ok(x)) => (x, None),
        Some(Err(e)) => (Composed::default(), Some(e)),
        None => (Composed::default(), None),
    };
    let inherited = inherit(&mut changed, &mut composed, &mut carried);
    let observed: BTreeSet<String> = facts
        .iter()
        .filter_map(|f| f.observations.first().cloned())
        .collect();
    // A composed decision citing exactly a fact's lines is that fact, better told (C7).
    let mut told = BTreeSet::new();
    facts.retain(|f| {
        let lines = fragments_of(f);
        let found = composed
            .decisions
            .iter()
            .enumerate()
            .position(|(n, d)| !told.contains(&n) && fragments_of(d) == lines);
        let Some((n, d)) = found.and_then(|n| Some((n, composed.decisions.get_mut(n)?))) else {
            return true;
        };
        if lines.is_empty() {
            return true;
        }
        rename(d, &f.id, &mut composed.limits);
        d.review = f.review.clone();
        told.insert(n);
        false
    });
    // What covers a fact's lines: a stripped decision does not (B8).
    let covering: Vec<&Decision> = kept
        .iter()
        .chain(changed.iter().filter(|d| inherited.contains(&d.id)))
        .chain(&composed.decisions)
        .collect();
    let cites_all = |x: &Decision, f: &Decision| {
        !f.fragments.is_empty() && fragments_of(f).is_subset(&fragments_of(x))
    };
    facts.retain(|f| {
        let replaced = covering
            .iter()
            .any(|x| cites_all(x, f) && fragments_of(x) != fragments_of(f));
        if replaced {
            let places: Vec<String> = blocks_of(f).into_iter().map(String::from).collect();
            let here = |b: &String| (b.clone(), Fate::Followed(vec![b.clone()]));
            let blocks = places.iter().map(here).collect();
            withdrawn.push(withdraw(f, "superseded", places, blocks));
        }
        !replaced
    });
    // Facts and fresh decisions, in the analyzer's order; `true` marks a fact.
    let mut rest = Vec::new();
    for d in r.decisions.take().unwrap_or_default() {
        let first = d.observations.first();
        if let Some(n) = facts.iter().position(|f| f.observations.first() == first) {
            rest.push((true, facts.remove(n)));
        } else if !first.is_some_and(|o| observed.contains(o))
            && !covering.iter().any(|x| cites_all(x, &d))
        {
            rest.push((false, d));
        }
    }
    let mut decisions = kept;
    decisions.extend(changed);
    decisions.extend(composed.decisions);
    let mut used: BTreeSet<String> = decisions
        .iter()
        .chain(rest.iter().filter(|x| x.0).map(|x| &x.1))
        .map(|d| d.id.clone())
        .chain(withdrawn.iter().map(|w| w.id.clone()))
        .collect();
    for (fact, mut d) in rest {
        if !fact {
            d.id = unique(&d.id, &used);
            used.insert(d.id.clone());
        }
        decisions.push(d);
    }
    for w in &mut withdrawn {
        w.successors = decisions
            .iter()
            .filter(|d| {
                blocks_of(d)
                    .iter()
                    .any(|b| w.candidates.iter().any(|x| x == b))
            })
            .map(|d| d.id.clone())
            .collect();
    }
    let a = account::account(c, &decisions);
    // The review marker of the deterministic report stays last.
    let marker = r.limits.pop();
    r.limits.extend(
        i.sources
            .limits
            .iter()
            .map(|(code, text)| limit(code, text.clone())),
    );
    r.limits.extend(carried);
    r.limits.extend(composed.limits);
    if let Some(e) = failed {
        r.status = "partial".into();
        r.reason = Some("interpret_failed".into());
        r.limits.push(limit(
            "interpret_failed",
            format!("interpret: failed ({e})"),
        ));
    }
    r.limits.extend(marker);
    if let Some(id) = run_id {
        r.profile = "enriched".into();
        r.interpretation = Some(Value::Object(BTreeMap::from([(
            "run".to_string(),
            Value::Str(id.into()),
        )])));
    }
    let declared: Vec<Value> = i.sources.items.iter().map(Declared::to_value).collect();
    r.declared = (!declared.is_empty()).then_some(Value::List(declared));
    r.context_revision = account::context_revision_with(
        &p.requested_ref,
        &r.profile,
        revision::sources(&i.sources.items),
        run_id,
    );
    r.key = account::report_key(&c.key, &r.context_revision, &p.repo, p.pr);
    r.decisions = Some(decisions);
    r.attributions = a.attributions;
    r.block_states = a.block_states;
    r.residuals = Some(a.residuals);
    r.unaddressed = a.unaddressed;
    r.withdrawn = withdrawn.iter().map(|w| w.to_value()).collect();
    r
}
