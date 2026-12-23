//! The pilot's review of a pull request report: verdicts, questions, answers, objections
//! (`.ctdd/stories/ST-223/04b_remaining.md`). The rules are in `anvil_diff`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::Path;

use anvil_agents::delivery::{Asked, Reply};
use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{
    ActionDescriptor, ActionError, Change, Context, ModuleStore, Output, Schema, Store, Value,
    decode, encode,
};
use anvil_diff::carry::Fate;
use anvil_diff::lineage::{
    self, Carrier, Lineage, Objection, Outstanding, Resolution, Resolved, objections,
};
use anvil_diff::merge::{Bound, Override};
use anvil_diff::model::{Decision, Fields, parse_fragment_id};
use anvil_diff::request::{self, Answer, Body, Pointed, Request, Target};
use anvil_diff::review::{self, Entry, State, Verdict};
use anvil_diff::stored::{self, Stored};
use anvil_diff::{revision, verdict as old_review};

use super::diff_current::{self, CURRENT, REPORT_LOCK};
use super::diff_read::Analysis;
use super::{REVIEW, head_ok, present, refusal};

#[path = "merge_verdict.rs"]
pub(crate) mod merge_verdict;
use crate::modules::foundation::{action, list, object, prop, string, text};
use crate::modules::repo::int;
use crate::modules::review_port::OfPr;
use crate::store::{map_apply, map_store};

const LOG: &str = "review-log";
const LINEAGE: &str = "lineage";
const REQUEST: &str = "request";
const ANSWER: &str = "answer";
const RESOLUTION: &str = "objection-resolution";
const OVERRIDE: &str = "override";
/// The record categories of this file, each with one field `body`.
pub(super) const RECORDS: [&str; 6] = [LOG, LINEAGE, REQUEST, ANSWER, RESOLUTION, OVERRIDE];

type RecordWrite = (String, String, Change);

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn texts<'a>(xs: impl IntoIterator<Item = &'a String>) -> Value {
    Value::List(xs.into_iter().map(|x| s(x)).collect())
}

const VERDICTS: [(Verdict, &str); 4] = [
    (Verdict::Accepted, "accepted"),
    (Verdict::Rejected, "rejected"),
    (Verdict::ClarificationRequested, "clarification_requested"),
    (Verdict::Acknowledged, "acknowledged"),
];

fn verdict_word(v: Verdict) -> &'static str {
    VERDICTS.iter().find(|x| x.0 == v).map_or("", |x| x.1)
}

fn verdict_of(word: &str) -> Option<Verdict> {
    VERDICTS.iter().find(|x| x.1 == word).map(|x| x.0)
}

fn state_word(state: State) -> &'static str {
    match state {
        State::ToReview => "to_review",
        State::Accepted => "accepted",
        State::Rejected => "rejected",
        State::ClarificationRequested => "clarification_requested",
        State::Stale => "stale",
    }
}

fn record(category: &str, id: String, body: Value) -> RecordWrite {
    let change = Change::field("body", encode(&body).as_bytes());
    (category.into(), id, change)
}

// ---- codecs: strict, an unknown or missing key does not decode ----

struct Logged {
    entry: Entry,
    reason: Option<String>,
    snapshot: BTreeMap<String, Value>,
}

enum Record {
    Log(Logged),
    Lineage(Lineage),
    Request(Request),
    Answer(Answer),
    Resolution(Resolution),
    Override(Override),
}

fn number(m: &mut Fields, k: &str) -> Result<i64, String> {
    match m.take(k)? {
        Value::Int(n) => Ok(n),
        _ => Err(format!("{k}: expected an integer")),
    }
}

fn strings(m: &mut Fields, k: &str) -> Result<Vec<String>, String> {
    let wrong = || format!("{k}: expected strings");
    let Value::List(l) = m.take(k)? else {
        return Err(wrong());
    };
    let text = |x| match x {
        Value::Str(x) => Ok(x),
        _ => Err(wrong()),
    };
    l.into_iter().map(text).collect()
}

fn entries_of(m: &mut Fields, k: &str) -> Result<BTreeMap<String, Value>, String> {
    match m.take(k)? {
        Value::Object(o) => Ok(o),
        _ => Err(format!("{k}: expected an object")),
    }
}

fn target_value(t: &Target) -> Value {
    match t {
        Target::Decision {
            decision,
            review_revision,
        } => object([
            ("decision", s(decision)),
            ("review_revision", s(review_revision)),
        ]),
        Target::Lines {
            report,
            block,
            fragments,
        } => object([
            ("report", s(report)),
            ("block", s(block)),
            ("fragments", texts(fragments)),
        ]),
    }
}

fn target_of(v: &Value) -> Result<Target, String> {
    let mut m = Fields::new(v, "target")?;
    let target = match m.opt_text("decision")? {
        Some(decision) => Target::Decision {
            decision,
            review_revision: m.text("review_revision")?,
        },
        None => Target::Lines {
            report: m.text("report")?,
            block: m.text("block")?,
            fragments: strings(&mut m, "fragments")?,
        },
    };
    m.finish()?;
    Ok(target)
}

/// The record `rest` (its id without the pull request) and its time.
fn parse(category: &str, rest: &str, body: &str) -> Result<(Record, i64), String> {
    let mut m = Fields::new(&decode(body).ok_or("not a value")?, "record")?;
    let at = number(&mut m, "at")?;
    let out = match category {
        LOG => {
            m.text("head")?;
            m.text("report")?;
            Record::Log(Logged {
                entry: Entry {
                    decision: m.text("decision")?,
                    verdict: verdict_of(&m.text("verdict")?).ok_or("verdict: unknown")?,
                    review_revision: m.text("review_revision")?,
                    at,
                    contents: strings(&mut m, "contents")?.into_iter().collect(),
                },
                reason: m.opt_text("reason")?,
                snapshot: entries_of(&mut m, "snapshot")?,
            })
        }
        LINEAGE => {
            m.text("reason")?;
            let fate = |(k, v): (String, Value)| Ok((k, Fate::from_value(&v)?));
            let blocks = entries_of(&mut m, "blocks")?.into_iter().map(fate);
            Record::Lineage(Lineage {
                decision: m.text("decision")?,
                at,
                review_revision: m.text("review_revision")?,
                successors: strings(&mut m, "successors")?,
                blocks: blocks.collect::<Result<_, String>>()?,
            })
        }
        REQUEST => Record::Request(Request {
            id: rest.into(),
            pr: m.text("pr")?,
            target: target_of(&m.take("target")?)?,
            question: m.text("question")?,
            at,
        }),
        ANSWER => {
            let applicable = match m.take("applicable")? {
                Value::Bool(b) => b,
                _ => return Err("applicable: expected a boolean".into()),
            };
            let body = match m.opt_text("text")? {
                Some(t) => Body::Text(t),
                None => Body::Head(m.text("answer_head")?),
            };
            Record::Answer(Answer {
                request: m.text("request")?,
                event: m.text("event")?,
                responder: m.text("responder")?,
                body,
                applicable,
                at,
            })
        }
        RESOLUTION => {
            let outcome = match (m.text("outcome")?.as_str(), m.opt_text("decision")?) {
                ("settled", None) => Resolved::Settled,
                ("moved", Some(d)) => Resolved::Moved(d),
                _ => return Err("outcome: unknown".into()),
            };
            Record::Resolution(Resolution {
                objection: m.text("objection")?,
                at: number(&mut m, "of")?,
                outcome,
                reason: m.text("reason")?,
            })
        }
        OVERRIDE => {
            let (head, report, reason) = (m.text("head")?, m.text("report")?, m.text("reason")?);
            let version = number(&mut m, "version")?;
            let codes = strings(&mut m, "codes")?;
            let bound = Bound {
                head,
                report,
                version,
            };
            Record::Override(Override {
                bound,
                codes,
                reason,
            })
        }
        _ => return Err("unknown category".into()),
    };
    m.finish()?;
    Ok((out, at))
}

/// `true` when the record of `category` with `body` does not decode.
pub(super) fn unreadable(category: &str, body: Option<&str>) -> bool {
    body.is_none_or(|b| parse(category, "", b).is_err())
}

// ---- what the rules read of one pull request ----

#[derive(Default)]
pub(crate) struct Facts {
    pr: String,
    current: Option<(String, Stored)>,
    /// The last report with a decision list, when the current one has none.
    decided: Option<(String, Stored)>,
    log: Vec<Logged>,
    lineages: Vec<Lineage>,
    requests: Vec<Request>,
    answers: Vec<Answer>,
    resolutions: Vec<Resolution>,
    /// The overrides, by time.
    overrides: Vec<(i64, Override)>,
    /// The `diff.review` records, id and body.
    old: Vec<(String, Vec<u8>)>,
    /// Content of the block each question on lines was asked on, by report and block.
    asked: BTreeMap<(String, String), String>,
    /// Why one record of the pull request cannot be read.
    pub(crate) unreadable: Option<String>,
    pub(crate) version: i64,
    /// The latest `at` of the records.
    latest: i64,
}

/// Everything the rules read of the pull request `pr` (lower case key).
pub(crate) async fn load<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<Facts, ActionError> {
    let mut f = Facts {
        pr: pr.into(),
        ..Facts::default()
    };
    if let Some(now) = diff_current::current(view, pr).await? {
        let stored = diff_current::read(view, pr, &now.report).await?;
        if stored.report.decisions.is_none()
            && let Some(id) = now.decided
        {
            let decided = diff_current::read(view, pr, &id).await?;
            f.decided = Some((id, decided));
        }
        f.current = Some((now.report, stored));
    }
    let prefix = format!("{pr}/");
    for category in RECORDS {
        for (id, st) in view.records(category).await.map_err(map_store)? {
            let Some((rest, st)) = id.strip_prefix(&prefix).zip(present(Some(st))) else {
                continue;
            };
            let body = st.text("body").unwrap_or_default();
            let Ok((record, at)) = parse(category, rest, &body) else {
                let why = format!("the {category} record {rest} cannot be read");
                f.unreadable.get_or_insert(why);
                continue;
            };
            f.latest = f.latest.max(at);
            let counted = !matches!(record, Record::Lineage(_) | Record::Override(_));
            f.version += i64::from(counted);
            match record {
                Record::Log(x) => f.log.push(x),
                Record::Lineage(x) => f.lineages.push(x),
                Record::Request(x) => f.requests.push(x),
                Record::Answer(x) => f.answers.push(x),
                Record::Resolution(x) => f.resolutions.push(x),
                Record::Override(x) => f.overrides.push((at, x)),
            }
        }
    }
    f.log.sort_by_key(|x| x.entry.at);
    f.requests.sort_by_key(|x| x.at);
    f.answers.sort_by_key(|x| x.at);
    f.overrides.sort_by_key(|x| x.0);
    let old = old_review::prefix(pr);
    for (id, st) in view.records(REVIEW).await.map_err(map_store)? {
        if let Some(st) = present(Some(st)).filter(|_| id.starts_with(&old)) {
            let body = st.text("body").unwrap_or_default().into_bytes();
            f.old.push((id, body));
        }
    }
    if let Err(why) = objections(&f.old, &[]) {
        f.unreadable.get_or_insert(why);
    }
    for write in view.writes_of(CURRENT, pr).await.map_err(map_store)? {
        let moved = matches!(&write.change, Change::Field { name, .. } if name.0 == "report");
        f.version += i64::from(moved);
    }
    for r in &f.requests {
        let Target::Lines { report, block, .. } = &r.target else {
            continue;
        };
        // An unreadable old report leaves the question open.
        let held = diff_current::read(view, pr, report).await.ok();
        if let Some(c) = held.and_then(|s| s.contents?.remove(block)) {
            f.asked.insert((report.clone(), block.clone()), c);
        }
    }
    Ok(f)
}

/// Every pull request with a report or a review record.
pub(crate) async fn known_prs<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<Vec<String>, ActionError> {
    let mut out = BTreeSet::new();
    for (id, st) in view.records(CURRENT).await.map_err(map_store)? {
        out.extend(present(Some(st)).map(|_| id));
    }
    for category in RECORDS.into_iter().chain([REVIEW]) {
        for (id, st) in view.records(category).await.map_err(map_store)? {
            let pr = anvil_diff::verdict::parse_key(&id).map(|k| k.0.to_string());
            out.extend(present(Some(st)).and(pr));
        }
    }
    Ok(out.into_iter().collect())
}

/// What the delivery chain reads of `pr` (ST-244).
pub(crate) async fn delivered<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<OfPr, ActionError> {
    let Some(pr) = diff_current::pr_key(pr) else {
        return Ok(OfPr::default());
    };
    let f = load(view, &pr).await?;
    let open = request::open(&f.requests, &f.answers, |t| f.applies(t));
    let replies = f.answers.iter().filter(|a| a.responder == "pilot");
    let replies = replies.filter_map(|a| match &a.body {
        Body::Text(t) => Some(Reply {
            pr: pr.clone(),
            request: a.request.clone(),
            event: a.event.clone(),
            text: t.clone(),
        }),
        Body::Head(_) => None,
    });
    let mut revisions = f.revisions();
    let rejections = match outstanding(&f) {
        Outstanding::Unknown(why) => Err(why),
        Outstanding::Known(carriers) => {
            let mut ids = BTreeSet::new();
            for c in carriers {
                if let Carrier::Withdrawn(id) = &c {
                    revisions.insert(id.clone(), f.revision_of(id));
                }
                let (Carrier::Decision(id) | Carrier::Withdrawn(id) | Carrier::Objection(id)) = c;
                ids.insert(id);
            }
            let since = f.first_refusal(&ids);
            Ok((ids.into_iter().collect(), since))
        }
    };
    let summary = |d: &Decision| (d.id.clone(), d.after.text.clone());
    Ok(OfPr {
        asked: open.into_iter().map(|r| f.asked_of(r)).collect(),
        replies: replies.collect(),
        known: f.requests.iter().map(|r| r.id.clone()).collect(),
        rejections,
        revisions,
        summaries: f.live().iter().map(summary).collect(),
        head: f
            .current
            .as_ref()
            .map_or(String::new(), |c| c.1.report.head.clone()),
    })
}

/// The rejections still owed, or why they are unknown (RG-10).
pub(crate) fn outstanding(f: &Facts) -> Outstanding {
    let carriers = f.unreadable.clone().map_or_else(|| Ok(f.carriers()), Err);
    lineage::outstanding(carriers, objections(&f.old, &f.resolutions))
}

fn path_of(occurrence: &str) -> &str {
    occurrence.rsplit_once('#').map_or(occurrence, |x| x.0)
}

impl Facts {
    /// The question `r` with what it points at and the files it touches.
    fn asked_of(&self, r: &Request) -> Asked {
        let (about, files): (String, BTreeSet<&str>) = match &r.target {
            Target::Decision { decision, .. } => {
                let cited = self.live().iter().filter(|d| &d.id == decision);
                let cited = cited.flat_map(|d| &d.fragments);
                let cited = cited.filter_map(|f| parse_fragment_id(f));
                let files = cited.map(|x| path_of(x.0)).collect();
                (format!("decision {decision}"), files)
            }
            Target::Lines { block, .. } => (format!("lines of {block}"), [path_of(block)].into()),
        };
        Asked {
            pr: self.pr.clone(),
            id: r.id.clone(),
            question: r.question.clone(),
            about,
            files: files.into_iter().map(String::from).collect(),
            at: u64::try_from(r.at).unwrap_or(0),
        }
    }

    /// When the first of the refusals `ids` was made.
    fn first_refusal(&self, ids: &BTreeSet<String>) -> Option<u64> {
        let logged = self.log.iter().map(|x| &x.entry);
        let logged = logged
            .filter(|e| e.verdict == Verdict::Rejected && ids.contains(&e.decision))
            .map(|e| e.at);
        let old = objections(&self.old, &self.resolutions).unwrap_or_default();
        let old = old.iter().filter(|o| ids.contains(&o.id)).map(|o| o.at);
        logged
            .chain(old)
            .min()
            .and_then(|at| u64::try_from(at).ok())
    }

    /// The report whose decisions carry: the current one, else the last with a list.
    fn base(&self) -> Option<&(String, Stored)> {
        let current = self.current.as_ref();
        current
            .filter(|c| c.1.report.decisions.is_some())
            .or(self.decided.as_ref())
    }

    fn analysed(&self) -> bool {
        let current = self.current.as_ref();
        current.is_some_and(|c| c.1.report.decisions.is_some())
    }

    fn live(&self) -> &[Decision] {
        let decisions = self.base().and_then(|b| b.1.report.decisions.as_deref());
        decisions.unwrap_or_default()
    }

    fn revisions(&self) -> BTreeMap<String, String> {
        let Some((_, base)) = self.base() else {
            return BTreeMap::new();
        };
        let of = |d: &Decision| (d.id.clone(), base.review_revision(d));
        self.live().iter().map(of).collect()
    }

    fn contents(&self) -> BTreeMap<String, String> {
        let held = self.base().and_then(|b| b.1.contents.clone());
        held.unwrap_or_default()
    }

    fn entries(&self) -> Vec<Entry> {
        self.log.iter().map(|x| x.entry.clone()).collect()
    }

    fn carriers(&self) -> Vec<Carrier> {
        lineage::carriers(
            self.live(),
            &self.revisions(),
            &self.contents(),
            &self.entries(),
            &self.lineages,
        )
    }

    fn revision_of(&self, id: &str) -> String {
        let live = self.revisions().remove(id);
        live.unwrap_or_else(|| lineage::last_revision(id, &self.entries(), &self.lineages))
    }

    fn latest_on(&self, id: &str) -> Option<&Logged> {
        self.log.iter().rev().find(|x| x.entry.decision == id)
    }

    /// The current report as `allowed_actions` needs it.
    fn now(&self) -> Option<request::Now> {
        let (_, current) = self.current.as_ref()?;
        let analysed = self.analysed();
        let (carriers, entries) = (self.carriers(), self.entries());
        let state = |id: &str, revision: &str| {
            let answered = request::answered(id, revision, &self.requests, &self.answers);
            let state = review::state(id, revision, &entries, answered);
            let owes = carriers.contains(&Carrier::Decision(id.into()));
            // owes only through a refused content (RG-26)
            if state == State::Accepted && owes {
                State::Stale
            } else {
                state
            }
        };
        let decisions = self.revisions().into_iter().filter(|_| analysed);
        let decisions = decisions.map(|(id, r)| {
            let state = state(&id, &r);
            (id, (r, state))
        });
        let owed = carriers.iter().filter_map(|c| match c {
            Carrier::Withdrawn(id) => Some(id),
            Carrier::Decision(id) if !analysed => Some(id),
            _ => None,
        });
        Some(request::Now {
            head: current.report.head.clone(),
            analysed,
            decisions: decisions.collect(),
            owed: owed.map(|id| (id.clone(), self.revision_of(id))).collect(),
            blocks: current.report.block_states.clone(),
        })
    }

    /// What became of the block a question was asked on.
    fn fate(&self, report: &str, block: &str) -> Fate {
        let Some((id, current)) = &self.current else {
            return Fate::Unmapped;
        };
        let Some(now) = current.contents.as_ref().filter(|_| self.analysed()) else {
            return Fate::Unmapped;
        };
        if id == report && now.contains_key(block) {
            return Fate::Followed(vec![block.into()]);
        }
        let Some(was) = self.asked.get(&(report.into(), block.into())) else {
            return Fate::Unmapped;
        };
        if now.values().any(|c| c == was) {
            Fate::Followed(vec![])
        } else if now.keys().any(|o| path_of(o) == path_of(block)) {
            // ponytail: any block in the same file keeps the question open; follow lines if it nags.
            Fate::Unmapped
        } else {
            Fate::Gone
        }
    }

    fn applies(&self, target: &Target) -> bool {
        let fates = match target {
            Target::Lines { report, block, .. } => {
                BTreeMap::from([(block.clone(), self.fate(report, block))])
            }
            Target::Decision { .. } => BTreeMap::new(),
        };
        request::applies(target, &self.revisions(), &fates)
    }

    /// The time of the next record: two records never tie.
    fn at(&self, clock: u64) -> i64 {
        let clock = i64::try_from(clock).unwrap_or(i64::MAX);
        clock.max(self.latest.saturating_add(1))
    }

    /// The analysis of the base report, when the clone can still give it.
    async fn analysis<S: Store>(&self, view: &ModuleStore<'_, S>) -> Option<Analysis> {
        let (id, base) = self.base()?;
        diff_current::analysis_of(view, id, base).await.ok()
    }

    /// The log record of a verdict on `decision`, as shown now.
    async fn log_write<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        decision: &str,
        (verdict, reason): (Verdict, Option<&str>),
        review_revision: &str,
        at: i64,
    ) -> RecordWrite {
        let shown = self.live().iter().find(|d| d.id == decision);
        let snapshot = match shown {
            Some(d) => snapshot_of(d, self.analysis(view).await.as_ref()),
            None => BTreeMap::new(),
        };
        let held = self.contents();
        let cited = shown.into_iter().flat_map(|d| &d.fragments);
        let cited = cited.filter_map(|f| held.get(parse_fragment_id(f)?.0));
        let mut contents: BTreeSet<&String> = BTreeSet::new();
        // an acknowledgement clears its own rejections, and what it cites when not analysed
        if verdict == Verdict::Acknowledged {
            let own = self.log.iter().map(|x| &x.entry);
            let own = own.filter(|e| e.decision == decision && e.verdict == Verdict::Rejected);
            contents.extend(own.flat_map(|e| &e.contents));
        }
        if verdict != Verdict::Acknowledged || !self.analysed() {
            contents.extend(cited);
        }
        let current = self.current.as_ref();
        let mut body = vec![
            ("decision", s(decision)),
            ("verdict", s(verdict_word(verdict))),
            ("head", s(current.map_or("", |c| &c.1.report.head))),
            ("report", s(current.map_or("", |c| &c.0))),
            ("review_revision", s(review_revision)),
            ("snapshot", Value::Object(snapshot)),
            ("contents", texts(contents)),
            ("at", Value::Int(at)),
        ];
        body.extend(reason.map(|r| ("reason", s(r))));
        let id = format!("{}/{decision}/{at}", self.pr);
        record(LOG, id, object(body))
    }
}

fn snapshot_of(d: &Decision, analysis: Option<&Analysis>) -> BTreeMap<String, Value> {
    let parts = analysis.and_then(|a| revision::parts(&a.inputs(), d).ok());
    review::snapshot(d, parts.unwrap_or_default())
}

/// The lineage records of `report` which becomes current, for the same `apply` (RG-7). The caller
/// holds the report lock.
pub(super) async fn lineage_writes<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
    report: &Stored,
    previous: Option<&Stored>,
    clock: i64,
) -> Result<Vec<RecordWrite>, ActionError> {
    if report.report.withdrawn.is_empty() {
        return Ok(vec![]);
    }
    let f = load(view, pr).await?;
    let at = f.at(u64::try_from(clock).unwrap_or(0));
    let records = stored::lineages(&report.report, previous, &f.entries(), &f.lineages, at)
        .map_err(|e| ActionError::tool_error("report_unreadable", e))?;
    let id = report.id();
    let write = |(reason, l): (String, Lineage)| {
        let blocks = l.blocks.iter().map(|(b, f)| (b.clone(), f.to_value()));
        let body = object([
            ("decision", s(&l.decision)),
            ("reason", s(&reason)),
            ("successors", texts(&l.successors)),
            ("review_revision", s(&l.review_revision)),
            ("blocks", Value::Object(blocks.collect())),
            ("at", Value::Int(l.at)),
        ]);
        record(LINEAGE, format!("{pr}/{}/{id}", l.decision), body)
    };
    Ok(records.into_iter().map(write).collect())
}

// ---- refusals and input grammar ----

fn no(id: &str) -> ActionError {
    let why = match id {
        "review_input_invalid" => "the input does not have the expected form",
        "review_stale_head" => "not the head of the current report; read diff.reviews again",
        "review_stale_revision" => "the decision changed; read diff.reviews again",
        "review_not_allowed" => "this is not allowed on what you point at now",
        "report_not_current" => {
            "the report or the review version is no longer the one you saw; read it again"
        }
        "override_not_allowed" => "an override names refusals that exist and that allow it",
        "review_reason_invalid" => {
            "a reason is one line of at most 200 characters, required to reject"
        }
        "request_not_found" => "no such request",
        "request_other_pr" => "the request belongs to another pull request",
        "objection_not_found" => "no open objection of that id",
        "objection_target_invalid" => {
            "moved needs a decision you rejected at its current content, settled takes none"
        }
        _ => "refused",
    };
    refusal(id, why)
}

fn pr_of(pr: Option<&str>) -> Result<String, ActionError> {
    pr.and_then(diff_current::pr_key)
        .ok_or_else(|| no("review_input_invalid"))
}

fn need<'a>(input: &'a Value, key: &str) -> Result<&'a str, ActionError> {
    let given = text(input, key).filter(|x| !x.is_empty());
    given.ok_or_else(|| no("review_input_invalid"))
}

fn head_of(input: &Value) -> Result<&str, ActionError> {
    let head = need(input, "head")?;
    let ok = head_ok(head);
    ok.then_some(head).ok_or_else(|| no("review_input_invalid"))
}

/// A question or an answer: 1 to 2000 characters, newline the only control character.
fn said(text: &str) -> bool {
    !text.is_empty()
        && text.chars().count() <= 2000
        && !text.chars().any(|c| c.is_control() && c != '\n')
}

/// The report lock, held until the write, and the facts read under it.
async fn locked<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    pr: &str,
) -> Result<(File, Facts), ActionError> {
    let lock = diff_current::lock(data, REPORT_LOCK)?;
    let f = load(view, pr).await?;
    match &f.unreadable {
        Some(why) => Err(refusal("review_unreadable", why.clone())),
        None => Ok((lock, f)),
    }
}

/// The current report, when `head` is its head and the one the forge gives.
fn at_head(f: &Facts, input: &Value, head: &str) -> Result<request::Now, ActionError> {
    let forge = diff_current::forge(input, "head");
    f.now()
        .filter(|n| n.head == head && forge.is_none_or(|h| h == head))
        .ok_or_else(|| no("review_stale_head"))
}

fn same_revision(now: &request::Now, id: &str, revision: &str) -> Result<(), ActionError> {
    let live = now.decisions.get(id).map(|d| &d.0);
    let mut known = live.into_iter().chain(now.owed.get(id)).peekable();
    if known.peek().is_some() && !known.any(|r| r == revision) {
        return Err(no("review_stale_revision"));
    }
    Ok(())
}

// ---- actions ----

/// `diff.verdict`.
pub(super) async fn verdict<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let head = head_of(input)?;
    let (id, revision) = (need(input, "decision")?, need(input, "review_revision")?);
    let v = verdict_of(need(input, "verdict")?).ok_or_else(|| no("review_input_invalid"))?;
    let reason = text(input, "reason");
    let view = &ctx.store;
    let (_lock, f) = locked(view, &diff_current::data_dir(input)?, &pr).await?;
    let now = at_head(&f, input, head)?;
    same_revision(&now, id, revision)?;
    let pointed = Pointed::Decision {
        decision: id,
        review_revision: revision,
    };
    let action = request::allowed_actions(head, pointed, &now)
        .into_iter()
        // a question is asked with diff.ask
        .find(|a| a.verdict == v && v != Verdict::ClarificationRequested)
        .ok_or_else(|| no("review_not_allowed"))?;
    let reason_ok = match reason {
        None => !action.reason_required,
        Some(r) => {
            matches!(v, Verdict::Rejected | Verdict::Acknowledged) && old_review::valid_reason(r)
        }
    };
    if !reason_ok {
        return Err(no("review_reason_invalid"));
    }
    let at = f.at(ctx.clock.now());
    let write = f.log_write(view, id, (v, reason), revision, at).await;
    view.apply(&[write]).await.map_err(map_apply)?;
    Ok(object([
        ("decision", s(id)),
        ("verdict", s(verdict_word(v))),
        ("review_version", Value::Int(f.version + 1)),
    ]))
}

/// The fragments of `block` the question is about: those given, else all of them.
async fn fragments_of<S: Store>(
    view: &ModuleStore<'_, S>,
    f: &Facts,
    block: &str,
    given: Option<&Value>,
) -> Result<Vec<String>, ActionError> {
    let (id, current) = f.current.as_ref().ok_or_else(|| no("review_stale_head"))?;
    let comparison = diff_current::comparison_of(view, id, current).await?;
    let held = comparison.blocks.iter().filter(|b| b.occurrence == block);
    let all: Vec<String> = held
        .flat_map(|b| b.fragments.iter().map(|x| x.id.clone()))
        .collect();
    // the dispatch fills an omitted list with `[]`
    let Some(Value::List(given)) = given else {
        return Ok(all);
    };
    if given.is_empty() {
        return Ok(all);
    }
    let named = |v: &Value| match v {
        Value::Str(x) if all.contains(x) => Ok(x.clone()),
        _ => Err(no("review_input_invalid")),
    };
    given.iter().map(named).collect()
}

/// `diff.ask`.
pub(super) async fn ask<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let head = head_of(input)?;
    let question = need(input, "question")?;
    let given = match input {
        Value::Object(m) => m.get("fragments"),
        _ => None,
    };
    let none = given.is_none_or(|g| matches!(g, Value::List(l) if l.is_empty()));
    let (decision, revision, block) = (
        text(input, "decision"),
        text(input, "review_revision"),
        text(input, "block"),
    );
    let pointed = match (decision, revision, block) {
        (Some(decision), Some(review_revision), None) if none => Pointed::Decision {
            decision,
            review_revision,
        },
        (None, None, Some(block)) => Pointed::Block(block),
        _ => return Err(no("review_input_invalid")),
    };
    if !said(question) {
        return Err(no("review_input_invalid"));
    }
    let view = &ctx.store;
    let (_lock, f) = locked(view, &diff_current::data_dir(input)?, &pr).await?;
    let now = at_head(&f, input, head)?;
    if let Pointed::Decision {
        decision,
        review_revision,
    } = pointed
    {
        same_revision(&now, decision, review_revision)?;
    }
    let allowed = request::allowed_actions(head, pointed, &now);
    let asks = |a: &request::Action| a.verdict == Verdict::ClarificationRequested;
    if !allowed.iter().any(asks) {
        return Err(no("review_not_allowed"));
    }
    let target = match pointed {
        Pointed::Decision {
            decision,
            review_revision,
        } => Target::Decision {
            decision: decision.into(),
            review_revision: review_revision.into(),
        },
        Pointed::Block(block) => Target::Lines {
            report: f.current.as_ref().map_or_else(String::new, |c| c.0.clone()),
            block: block.into(),
            fragments: fragments_of(view, &f, block, given).await?,
        },
    };
    let at = f.at(ctx.clock.now());
    let target_body = target_value(&target);
    let digest = object([
        ("pr", s(&pr)),
        ("target", target_body.clone()),
        ("at", Value::Int(at)),
    ]);
    let hash = sha256_hex(encode(&digest).as_bytes());
    let id = format!("q-{}", &hash[..16]);
    let body = object([
        ("pr", s(&pr)),
        ("target", target_body),
        ("question", s(question)),
        ("at", Value::Int(at)),
    ]);
    let mut writes = vec![record(REQUEST, format!("{pr}/{id}"), body)];
    if let Target::Decision {
        decision,
        review_revision,
    } = &target
    {
        let asked = (Verdict::ClarificationRequested, None);
        let log = f.log_write(view, decision, asked, review_revision, at.saturating_add(1));
        writes.push(log.await);
    }
    let version = f.version + i64::try_from(writes.len()).unwrap_or(0);
    view.apply(&writes).await.map_err(map_apply)?;
    Ok(object([
        ("request", s(&id)),
        ("review_version", Value::Int(version)),
    ]))
}

/// Records the answer of `responder` to a request of `pr` (RG-14); also how a session answers.
pub(crate) async fn answer<S: Store>(
    view: &ModuleStore<'_, S>,
    data: &Path,
    (pr, request_id, event): (&str, &str, &str),
    responder: &str,
    body: Body,
    clock: u64,
) -> Result<Output, ActionError> {
    let pr = pr_of(Some(pr))?;
    let event_ok = (1..=100).contains(&event.len())
        && event
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    let body_ok = match &body {
        Body::Text(t) => said(t),
        Body::Head(h) => head_ok(h),
    };
    if request_id.is_empty() || !event_ok || !body_ok {
        return Err(no("review_input_invalid"));
    }
    let (_lock, f) = locked(view, data, &pr).await?;
    let mut requests = f.requests.clone();
    if !requests.iter().any(|r| r.id == request_id) {
        // the same id under another pull request, to say which refusal
        for (id, st) in view.records(REQUEST).await.map_err(map_store)? {
            let other = id.rsplit_once('/').filter(|x| x.1 == request_id);
            let body = other.and_then(|_| present(Some(st))?.text("body"));
            if let Some(Ok((Record::Request(r), _))) = body.map(|b| parse(REQUEST, request_id, &b))
            {
                requests.push(r);
            }
        }
    }
    let sent = Answer {
        request: request_id.into(),
        event: event.into(),
        responder: responder.into(),
        body,
        applicable: false,
        at: f.at(clock),
    };
    let recorded =
        request::answer(&requests, &f.answers, &pr, sent, |t| f.applies(t)).map_err(no)?;
    let (result, applicable, version) = match recorded {
        None => {
            let known = f
                .answers
                .iter()
                .find(|a| a.request == request_id && a.event == event);
            ("already", known.is_some_and(|a| a.applicable), f.version)
        }
        Some(a) => {
            let said = match &a.body {
                Body::Text(t) => ("text", s(t)),
                Body::Head(h) => ("answer_head", s(h)),
            };
            let body = object([
                ("request", s(&a.request)),
                ("event", s(&a.event)),
                ("responder", s(&a.responder)),
                said,
                ("applicable", Value::Bool(a.applicable)),
                ("at", Value::Int(a.at)),
            ]);
            let id = format!("{pr}/{request_id}/{event}");
            view.apply(&[record(ANSWER, id, body)])
                .await
                .map_err(map_apply)?;
            ("recorded", a.applicable, f.version + 1)
        }
    };
    Ok(object([
        ("request", s(request_id)),
        ("result", s(result)),
        ("applicable", Value::Bool(applicable)),
        ("review_version", Value::Int(version)),
    ]))
}

/// `diff.answer`: the pilot's own answer.
pub(super) async fn pilot_answer<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let field = |k| text(input, k).unwrap_or_default();
    answer(
        &ctx.store,
        &diff_current::data_dir(input)?,
        (field("pr"), field("request"), field("event")),
        "pilot",
        Body::Text(field("answer").into()),
        ctx.clock.now(),
    )
    .await
}

/// `diff.objection.resolve`.
pub(super) async fn resolve_objection<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let (id, word) = (need(input, "objection")?, need(input, "outcome")?);
    if !matches!(word, "settled" | "moved") {
        return Err(no("review_input_invalid"));
    }
    let outcome = match (word, text(input, "decision")) {
        ("settled", None) => Resolved::Settled,
        ("moved", Some(d)) => Resolved::Moved(d.into()),
        // no such decision: refused as a wrong target
        _ => Resolved::Moved(String::new()),
    };
    let view = &ctx.store;
    let (_lock, f) = locked(view, &diff_current::data_dir(input)?, &pr).await?;
    let open: Vec<Objection> =
        objections(&f.old, &f.resolutions).map_err(|why| refusal("review_unreadable", why))?;
    let (carriers, entries) = (f.carriers(), f.entries());
    let rejected = |d: &str| {
        let carries = carriers
            .iter()
            .any(|c| matches!(c, Carrier::Decision(x) | Carrier::Withdrawn(x) if x == d));
        let acts = [Verdict::Accepted, Verdict::Rejected, Verdict::Acknowledged];
        let mut on = entries.iter().rev().filter(|e| e.decision == d);
        let last = on.find(|e| acts.contains(&e.verdict));
        carries
            && last.is_some_and(|e| {
                e.verdict == Verdict::Rejected && e.review_revision == f.revision_of(d)
            })
    };
    let reason = text(input, "reason").unwrap_or_default();
    let done = lineage::resolve(&open, id, outcome, reason, rejected).map_err(no)?;
    let at = f.at(ctx.clock.now());
    let mut body = vec![
        ("objection", s(&done.objection)),
        ("of", Value::Int(done.at)),
        ("outcome", s(word)),
        ("reason", s(&done.reason)),
        ("at", Value::Int(at)),
    ];
    if let Resolved::Moved(d) = &done.outcome {
        body.push(("decision", s(d)));
    }
    let write = record(RESOLUTION, format!("{pr}/{id}/{at}"), object(body));
    view.apply(&[write]).await.map_err(map_apply)?;
    Ok(object([
        ("objection", s(id)),
        ("outcome", s(word)),
        ("review_version", Value::Int(f.version + 1)),
    ]))
}

fn actions_value(now: Option<&request::Now>, pointed: Pointed) -> Value {
    let all = now.map(|n| request::allowed_actions(&n.head, pointed, n));
    let one = |a: request::Action| {
        object([
            ("verdict", s(verdict_word(a.verdict))),
            ("reason_required", Value::Bool(a.reason_required)),
            ("note", s(a.note)),
        ])
    };
    Value::List(all.unwrap_or_default().into_iter().map(one).collect())
}

async fn decision_rows<S: Store>(
    view: &ModuleStore<'_, S>,
    f: &Facts,
    now: Option<&request::Now>,
) -> Vec<Value> {
    let Some(n) = now.filter(|n| n.analysed) else {
        return vec![];
    };
    let analysis = f.analysis(view).await;
    let mut rows = Vec::new();
    for d in f.live() {
        let Some((revision, state)) = n.decisions.get(&d.id) else {
            continue;
        };
        let last = f.latest_on(&d.id);
        let (held, changed) = last.map_or_else(Default::default, |l| {
            review::compare(&l.snapshot, &snapshot_of(d, analysis.as_ref()))
        });
        let changed = changed.into_iter().map(|c| {
            let mut m = vec![("field", s(&c.field))];
            m.extend(c.was.map(|v| ("was", v)));
            m.extend(c.now.map(|v| ("now", v)));
            object(m)
        });
        let pointed = Pointed::Decision {
            decision: &d.id,
            review_revision: revision,
        };
        let mut row = vec![
            ("id", s(&d.id)),
            ("review_revision", s(revision)),
            ("state", s(state_word(*state))),
            ("held", texts(&held)),
            ("changed", Value::List(changed.collect())),
            ("actions", actions_value(now, pointed)),
        ];
        if let Some(l) = last {
            row.push(("verdict", s(verdict_word(l.entry.verdict))));
            row.push(("at", Value::Int(l.entry.at)));
            row.extend(l.reason.as_deref().map(|r| ("reason", s(r))));
        }
        rows.push(object(row));
    }
    rows
}

fn carrier_row(f: &Facts, now: Option<&request::Now>, carrier: &Carrier) -> Value {
    let (kind, id) = match carrier {
        Carrier::Decision(id) => ("decision", id),
        Carrier::Withdrawn(id) => ("withdrawn", id),
        Carrier::Objection(id) => ("objection", id),
    };
    let mut row = vec![("kind", s(kind)), ("id", s(id))];
    if matches!(carrier, Carrier::Objection(_)) {
        let open = objections(&f.old, &f.resolutions).unwrap_or_default();
        if let Some(o) = open.iter().find(|o| &o.id == id) {
            row.push(("summary", s(&o.summary)));
            row.push(("at", Value::Int(o.at)));
            row.extend(o.reason.as_deref().map(|r| ("reason", s(r))));
        }
        row.push(("actions", Value::List(vec![])));
        return object(row);
    }
    let revision = f.revision_of(id);
    let pointed = Pointed::Decision {
        decision: id,
        review_revision: &revision,
    };
    row.push(("actions", actions_value(now, pointed)));
    row.push(("review_revision", s(&revision)));
    let refused = f
        .log
        .iter()
        .rev()
        .find(|l| &l.entry.decision == id && l.entry.verdict == Verdict::Rejected);
    if let Some(l) = refused {
        row.push(("at", Value::Int(l.entry.at)));
        row.extend(l.reason.as_deref().map(|r| ("reason", s(r))));
    }
    object(row)
}

fn request_rows(f: &Facts) -> Vec<Value> {
    let open = request::open(&f.requests, &f.answers, |t| f.applies(t));
    let answer = |a: &Answer| {
        let said = match &a.body {
            Body::Text(t) => ("text", s(t)),
            Body::Head(h) => ("answer_head", s(h)),
        };
        object([
            ("event", s(&a.event)),
            ("responder", s(&a.responder)),
            said,
            ("applicable", Value::Bool(a.applicable)),
            ("at", Value::Int(a.at)),
        ])
    };
    let row = |r: &Request| {
        let answers = f.answers.iter().filter(|a| a.request == r.id).map(answer);
        object([
            ("id", s(&r.id)),
            ("target", target_value(&r.target)),
            ("question", s(&r.question)),
            ("at", Value::Int(r.at)),
            ("open", Value::Bool(open.iter().any(|o| o.id == r.id))),
            ("answers", Value::List(answers.collect())),
        ])
    };
    f.requests.iter().map(row).collect()
}

/// `diff.reviews`.
pub(super) async fn reviews<S: Store>(
    input: &Value,
    view: &ModuleStore<'_, S>,
) -> Result<Output, ActionError> {
    let pr = pr_of(text(input, "pr"))?;
    let f = load(view, &pr).await?;
    // nothing is shown as judged when a record cannot be read
    let readable = f.unreadable.is_none();
    let now = f.now().filter(|_| readable);
    let decisions = decision_rows(view, &f, now.as_ref()).await;
    let rejections = match outstanding(&f) {
        Outstanding::Known(carriers) => {
            let rows = carriers.iter().map(|c| carrier_row(&f, now.as_ref(), c));
            object([
                ("state", s("known")),
                ("carriers", Value::List(rows.collect())),
            ])
        }
        Outstanding::Unknown(why) => object([("state", s("unknown")), ("reason", s(&why))]),
    };
    let mut out = vec![
        ("pr", s(&pr)),
        ("review_version", Value::Int(f.version)),
        ("analysed", Value::Bool(f.analysed())),
        ("rejections", rejections),
    ];
    // what an unreadable record hides is left out, never shown as empty
    if let Some(why) = &f.unreadable {
        out.push(("unreadable", s(why)));
    } else {
        let blocks = now.iter().flat_map(|n| {
            let asks =
                |b: &&String| !request::allowed_actions(&n.head, Pointed::Block(b), n).is_empty();
            n.blocks.keys().filter(asks)
        });
        out.push(("decisions", Value::List(decisions)));
        out.push(("requests", Value::List(request_rows(&f))));
        out.push(("blocks", texts(blocks)));
    }
    if let Some((id, current)) = &f.current {
        out.push(("head", s(&current.report.head)));
        out.push(("report", s(id)));
    }
    Ok(object(out))
}

// ---- descriptors ----

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |d: ActionDescriptor| ActionDescriptor {
        mutating: true,
        pilot_only: true,
        ..d
    };
    let txt = |name: &str, about: &str| prop(name, about, true, string(None));
    let opt = |name: &str, about: &str| prop(name, about, false, string(None));
    let pr = || txt("pr", "Pull request <owner>/<repo>#<n>.");
    let head = || txt("head", "Head commit of the report read, 40 lowercase hex.");
    let version = || prop("review_version", "Review version.", true, int(0, None));
    let flag = |name: &str, about: &str| prop(name, about, true, Schema::Boolean);
    let any = |name: &str, about: &str| prop(name, about, true, Schema::Any);
    let many = |name: &str, about: &str, item| prop(name, about, true, list(item));
    vec![
        pilot(action(
            "diff.verdict",
            "Records the pilot's verdict on a decision of the current report.",
            vec![
                pr(),
                head(),
                txt("decision", "Decision id."),
                txt("review_revision", "Review revision as read."),
                txt("verdict", "accepted, rejected or acknowledged."),
                opt("reason", "One line, at most 200 characters."),
            ],
            vec![
                txt("decision", "Decision id."),
                txt("verdict", "Verdict recorded."),
                version(),
            ],
        )),
        pilot(action(
            "diff.ask",
            "Asks a question on a decision, or on lines nothing explains.",
            vec![
                pr(),
                head(),
                opt("decision", "Decision id."),
                opt("review_revision", "Review revision, with decision."),
                opt("block", "Block, instead of a decision."),
                prop(
                    "fragments",
                    "Fragments of the block; none means all.",
                    true,
                    list(string(None)),
                ),
                txt("question", "1 to 2000 characters."),
            ],
            vec![txt("request", "Request id."), version()],
        )),
        pilot(action(
            "diff.answer",
            "Answers a question; an answer never changes a verdict.",
            vec![
                pr(),
                txt("request", "Request id."),
                txt("event", "Id of this answer; a repeated one does nothing."),
                txt("answer", "1 to 2000 characters."),
            ],
            vec![
                txt("request", "Request id."),
                txt("result", "recorded or already."),
                flag("applicable", "Whether the question still applied."),
                version(),
            ],
        )),
        pilot(action(
            "diff.objection.resolve",
            "Settles a rejection recorded on a stored summary, or moves it to a rejected decision.",
            vec![
                pr(),
                txt("objection", "Objection id."),
                txt("outcome", "settled or moved."),
                opt("decision", "With moved: the decision that carries it."),
                txt("reason", "One line, at most 200 characters."),
            ],
            vec![
                txt("objection", "Objection id."),
                txt("outcome", "Outcome recorded."),
                version(),
            ],
        )),
        action(
            "diff.reviews",
            "Reads the verdicts, rejections still owed and questions of a pull request.",
            vec![pr()],
            vec![
                txt("pr", "Pull request."),
                version(),
                flag("analysed", "Whether the current report has decisions."),
                opt("head", "Head of the current report."),
                opt("report", "Id of the current report."),
                opt(
                    "unreadable",
                    "Why a record cannot be read; the lists are then absent.",
                ),
                prop(
                    "decisions",
                    "Decisions with their state.",
                    false,
                    list(Schema::Any),
                ),
                any("rejections", "Rejections still owed, or unknown."),
                prop(
                    "requests",
                    "Questions and their answers.",
                    false,
                    list(Schema::Any),
                ),
                prop(
                    "blocks",
                    "Blocks a question may be asked on.",
                    false,
                    list(string(None)),
                ),
            ],
        ),
        action(
            "diff.gate",
            "Reads whether a pull request head may merge.",
            vec![pr(), head()],
            vec![
                flag("enforced", "Whether Anvil applies the answer."),
                flag("merges", "Whether it may merge."),
                opt("report", "Id of the report."),
                version(),
                txt("head", "Head judged."),
                many("rows", "One row per dimension.", Schema::Any),
            ],
        ),
        pilot(action(
            "diff.override",
            "Lifts named refusals for one report and version.",
            vec![
                pr(),
                head(),
                txt("report", "Id of the report seen."),
                version(),
                many("codes", "Refusal codes to lift.", string(None)),
                txt("reason", "Why."),
            ],
            vec![many("codes", "Codes lifted.", string(None)), version()],
        )),
    ]
}
