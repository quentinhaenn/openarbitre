//! The blocking view of a work item, pure (ST-217, RG-217-1..25). Contract: `docs/contract/ST-217.md`.
//! Specs: `.ctdd/stories/ST-217/02_specs.md`.

use std::collections::BTreeSet;

use crate::change::PrChange;
use crate::chantier::{
    Actor, Applied, Call, Chantier, CiteTarget, End, PilotEvent, State, option_label,
};
use crate::delegation::After;
use crate::reconcile::{
    HeldRec, Prereq, SessionVerbFacts, owed, resume_guard, resume_sessions, session_verbs,
};
use crate::session::{EndedAs, Lifecycle};
use crate::transition::{Cell, Kind, at_of, cell};

/// The closed list of conditions, in priority order (RG-217-6). `waiting_external` is last: a
/// normal wait never leads over another condition.
pub const CONDITIONS: [&str; 20] = [
    "ended",
    "merged_outside",
    "rejection_outstanding",
    "rejection_unknown",
    "pr_patch_changed",
    "waiting_pilot",
    "session_lost",
    "launch_refused",
    "launch_pending",
    "no_live_session",
    "observation_unavailable",
    "limit_until",
    "request_open",
    "delivery_failed",
    "prerequisite_open",
    "prerequisite_abandoned",
    "prerequisite_not_started",
    "law_changed_since_plan",
    "working",
    "waiting_external",
];

/// The review's state as the wiring read it (RG-217-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrState {
    #[default]
    NoReview,
    Open,
    Merged,
    Unreadable,
}

/// A session record's lifecycle; `Released` records are kept (RG-217-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    Reserved,
    Running,
    Ended,
    Lost,
    Released,
}

/// A session record of the work item's project scope, any attempt (RG-217-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFact {
    pub id: String,
    pub attempt: Option<u32>,
    pub life: Life,
    pub started_at: Option<u64>,
    pub lost_since: Option<u64>,
    pub observation_since: Option<u64>,
    pub has_ref: bool,
    pub adopted: bool,
}

/// The stored refusal, already valid for the current attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalFact {
    pub id: String,
    pub transient: bool,
    pub at: u64,
    pub not_before: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitFact {
    pub until: u64,
    pub since: Option<u64>,
}

/// A fact that holds an optional start time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Since {
    pub since: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejections {
    Absent,
    Unknown {
        since: Option<u64>,
    },
    Known {
        ids: Vec<String>,
        since: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrereqFact {
    pub story: String,
    pub kind: Prereq,
}

/// Every fact the view reads. No `Default`: `later_absent` is the one constructor (AD-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts<'a> {
    pub now: u64,
    pub name: &'a str,
    pub rec: &'a Chantier,
    pub records: &'a [RecordFact],
    pub refusal: Option<RefusalFact>,
    pub pr: PrState,
    pub patch_changed: Option<Since>,
    /// The pull request as read now when it differs: what `rebind` would accept.
    pub rebind: Option<&'a PrChange>,
    pub rejections: Rejections,
    pub limit: Option<LimitFact>,
    pub request_open: Option<Since>,
    pub delivery_failed: Option<Since>,
    pub prerequisites: Vec<PrereqFact>,
    pub law_changed_since_plan: bool,
    /// A persisted wait on an external event (future, not built): absent today.
    pub wait: Option<Since>,
    pub question_open: bool,
    pub digest: &'a str,
    /// What follows the ended run of the held session (ST-252 RG-252-8, 9).
    pub after: Option<After>,
}

impl<'a> Facts<'a> {
    /// Every fact a later story supplies at its absent value (RG-217-6).
    pub fn later_absent(
        name: &'a str,
        rec: &'a Chantier,
        records: &'a [RecordFact],
        now: u64,
        digest: &'a str,
    ) -> Self {
        Self {
            now,
            name,
            rec,
            records,
            refusal: None,
            pr: PrState::NoReview,
            patch_changed: None,
            rebind: None,
            rejections: Rejections::Absent,
            limit: None,
            request_open: None,
            delivery_failed: None,
            prerequisites: Vec::new(),
            law_changed_since_plan: false,
            wait: None,
            question_open: false,
            digest,
            after: None,
        }
    }
}

/// The leading condition (RG-217-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocking {
    pub condition: &'static str,
    pub owner: String,
    pub since: Option<u64>,
    pub until: Option<u64>,
    pub detail: Vec<&'static str>,
}

/// The last history entry (RG-217-2); `rev` is `history.len()`. All values observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastTransition {
    pub rev: u64,
    pub kind: String,
    pub phase: String,
    pub by: String,
    pub at: u64,
}

/// What a call must carry that only the engine knows (RG-217-3): optional members.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Expects {
    pub chantier: Option<String>,
    pub id: Option<String>,
    pub phase: Option<String>,
    pub rev: Option<u64>,
    pub digest: Option<String>,
    pub confirm: Option<bool>,
    pub extend_cap: Option<String>,
    pub answer: Option<String>,
    pub head: Option<String>,
    pub base: Option<String>,
    pub target: Option<String>,
    /// The `on` input of `agents.chantier.delegate` (ST-252 RG-252-1).
    pub on: Option<String>,
}

/// One offered gesture (RG-217-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerbRow {
    pub action: String,
    pub label: String,
    pub name: &'static str,
    pub option: String,
    pub enabled: bool,
    pub reason: &'static str,
    pub takes_note: bool,
    pub confirm: bool,
    pub expects: Expects,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub blocking: Option<Blocking>,
    pub last_transition: Option<LastTransition>,
    pub attempt: u32,
    pub actions: Vec<VerbRow>,
    /// The five of the named session, plus two `settle_*` rows on a final item with an open
    /// question (RG-217-23).
    pub other_actions: Vec<VerbRow>,
}

pub fn view(f: &Facts) -> View {
    let hits: Vec<(usize, Raised)> = (0..CONDITIONS.len())
        .filter_map(|i| cond(i, f).map(|r| (i, r)))
        .collect();
    let ids: Vec<&'static str> = hits.iter().map(|(i, _)| CONDITIONS[*i]).collect();
    let skip = skipped(f, &ids);
    let lead = ids
        .iter()
        .position(|id| !(skip && *id == "rejection_outstanding"));
    let blocking = lead.map(|k| {
        let r = &hits[k].1;
        Blocking {
            condition: ids[k],
            owner: r.owner.clone(),
            since: r.since,
            until: r.until,
            detail: (0..ids.len()).filter(|j| *j != k).map(|j| ids[j]).collect(),
        }
    });
    let actions = w_actions(f);
    View {
        blocking,
        last_transition: last_transition(f.rec),
        attempt: f.rec.attempt(),
        other_actions: other_actions(f, &actions),
        actions,
    }
}

/// Every raised condition, order of `CONDITIONS`, no skipping, no leading.
pub fn raised(f: &Facts) -> Vec<&'static str> {
    (0..CONDITIONS.len())
        .filter(|i| cond(*i, f).is_some())
        .map(|i| CONDITIONS[i])
        .collect()
}

struct Raised {
    since: Option<u64>,
    owner: String,
    until: Option<u64>,
}

fn rz(since: Option<u64>, owner: impl Into<String>) -> Raised {
    Raised {
        since,
        owner: owner.into(),
        until: None,
    }
}

/// Condition `i` of `CONDITIONS` (RG-217-7), `None` when not raised.
fn cond(i: usize, f: &Facts) -> Option<Raised> {
    let rec = f.rec;
    let last_at = rec.history.last().map(|e| e.at);
    if rec.end != End::None {
        return (i == 0).then(|| rz(last_at, ""));
    }
    let cur = rec.current().map(|k| &rec.phases[k]);
    let busy = cur.is_some_and(|p| p.state == State::InProgress);
    let opened = || {
        rec.history
            .get((rec.attempt() as usize).wrapping_sub(1))
            .map(|e| e.at)
    };
    let held = holder(f);
    let min = |it: &mut dyn Iterator<Item = Option<u64>>| it.flatten().min();
    match i {
        1 => (f.pr == PrState::Merged).then(|| rz(None, "pilot")),
        2 => match &f.rejections {
            Rejections::Known { ids, since } if !ids.is_empty() => Some(rz(*since, "pilot")),
            _ => None,
        },
        3 => match &f.rejections {
            Rejections::Unknown { since } => Some(rz(*since, "system")),
            _ => None,
        },
        4 => f.patch_changed.as_ref().map(|s| rz(s.since, "pilot")),
        5 => cur.filter(|p| p.state == State::ToValidate).map(|p| {
            let sub = rec
                .history
                .iter()
                .rev()
                .find(|e| e.kind == "submitted" && e.phase == p.name);
            rz(sub.map(|e| e.at).or(last_at), "pilot")
        }),
        6 => {
            let mut lost = f.records.iter().filter(|r| r.life == Life::Lost).peekable();
            lost.peek()?;
            Some(rz(min(&mut lost.map(|r| r.lost_since)), "pilot"))
        }
        7 => f.refusal.as_ref().filter(|_| busy).map(|x| {
            let owner = match (x.transient, x.id.as_str()) {
                (false, _) => "pilot",
                (true, "quota_economy") => "provider",
                _ => "system",
            };
            rz(Some(x.at), owner)
        }),
        8 => {
            let atts: Vec<Option<u32>> = f.records.iter().map(|r| r.attempt).collect();
            match f.after {
                // RG-252-9: a continuation due raises `launch_pending`, a hold leaves the pilot
                Some(After::Continue) => Some(rz(opened(), "system")),
                Some(After::Hold(_)) => None,
                _ => {
                    // owed_launch launches nothing at attempt 0 (RG-217-28)
                    (owed(rec, &atts).is_some_and(|a| a > 0) && f.refusal.is_none())
                        .then(|| rz(opened(), "system"))
                }
            }
        }
        9 => match f.after {
            // RG-252-9: a hold raises `no_live_session` even while the record still runs
            Some(After::Hold(_)) => Some(rz(None, "pilot")),
            Some(After::Continue) => None,
            _ => (busy && held.is_some_and(|h| matches!(h.life, Life::Ended | Life::Released)))
                .then(|| rz(None, "pilot")),
        },
        10 => {
            let mut obs = f
                .records
                .iter()
                .filter(|r| r.life == Life::Running && r.observation_since.is_some())
                .peekable();
            obs.peek()?;
            Some(rz(min(&mut obs.map(|r| r.observation_since)), "system"))
        }
        11 => f
            .limit
            .as_ref()
            .filter(|l| f.now < l.until)
            .map(|l| Raised {
                until: Some(l.until),
                ..rz(l.since, "provider")
            }),
        12 => f.request_open.as_ref().map(|s| rz(s.since, "pilot")),
        13 => f.delivery_failed.as_ref().map(|s| rz(s.since, "pilot")),
        14 => f
            .prerequisites
            .iter()
            .filter(|p| p.kind == Prereq::Open)
            .map(|p| &p.story)
            .min()
            .map(|s| rz(None, format!("story {s}"))),
        15 | 16 => {
            let kind = if i == 15 {
                Prereq::Abandoned
            } else {
                Prereq::NotStarted
            };
            f.prerequisites
                .iter()
                .any(|p| p.kind == kind)
                .then(|| rz(None, "pilot"))
        }
        17 => f.law_changed_since_plan.then(|| rz(None, "pilot")),
        18 => held
            .filter(|h| {
                busy && !matches!(f.after, Some(After::Hold(_) | After::Continue))
                    && matches!(h.life, Life::Reserved | Life::Running)
            })
            .map(|h| rz(h.started_at.or_else(opened), format!("session {}", h.id))),
        19 => f.wait.as_ref().map(|s| rz(s.since, "event")),
        _ => None,
    }
}

/// The record holding the current attempt, any lifecycle.
fn holder<'a>(f: &'a Facts) -> Option<&'a RecordFact> {
    let att = Some(f.rec.attempt());
    f.records.iter().find(|r| r.attempt == att)
}

/// XR-19 (RG-217-9): the rejection is under correction, so it does not lead.
fn skipped(f: &Facts, raised: &[&'static str]) -> bool {
    let Rejections::Known { ids, .. } = &f.rejections else {
        return false;
    };
    let cited = cited(f.rec);
    raised.contains(&"rejection_outstanding")
        && ids.iter().all(|d| cited.contains(d))
        && ["working", "launch_pending", "launch_refused"]
            .iter()
            .any(|c| raised.contains(c))
}

/// Decision ids cited by the entry that opened the current attempt.
fn cited(rec: &Chantier) -> BTreeSet<String> {
    let entry = rec.history.get((rec.attempt() as usize).wrapping_sub(1));
    entry
        .into_iter()
        .flat_map(|e| &e.cites)
        .filter_map(|c| match &c.target {
            CiteTarget::Decision { decision, .. } => Some(decision.clone()),
            CiteTarget::Lines { .. } => None,
        })
        .collect()
}

fn last_transition(rec: &Chantier) -> Option<LastTransition> {
    rec.history.last().map(|e| LastTransition {
        rev: rec.rev(),
        kind: e.kind.clone(),
        phase: e.phase.clone(),
        by: e.by.clone(),
        at: e.at,
    })
}

fn lifecycle_of(l: Life) -> Lifecycle {
    match l {
        Life::Reserved => Lifecycle::Reserved,
        Life::Running => Lifecycle::Running,
        Life::Lost => Lifecycle::Lost,
        Life::Ended => Lifecycle::Ended(EndedAs::Stopped),
        Life::Released => Lifecycle::Released,
    }
}

/// The non-released records as the reconcile guards read them.
fn held_of(f: &Facts) -> Vec<HeldRec> {
    let live = f.records.iter().filter(|r| r.life != Life::Released);
    live.map(|r| HeldRec {
        id: r.id.clone(),
        attempt: r.attempt,
        lifecycle: lifecycle_of(r.life),
    })
    .collect()
}

/// RG-217-23: the five rows of the named session; on a final item, `settle_*` with an open
/// question, else `clean_up` (RG-240-7). The per-record guard is `reconcile::session_verbs`, never re-derived here.
fn other_actions(f: &Facts, actions: &[VerbRow]) -> Vec<VerbRow> {
    let live = |r: &&RecordFact| r.life != Life::Released;
    let ns = holder(f).filter(live).or_else(|| {
        let open = |r: &&RecordFact| matches!(r.life, Life::Reserved | Life::Running | Life::Lost);
        f.records
            .iter()
            .filter(open)
            .max_by_key(|r| (r.id.len(), r.id.as_str())) // ponytail: ids `s-<n>`, numeric order
    });
    let verbs = ns.map_or_else(
        || {
            session_verbs(&SessionVerbFacts {
                lifecycle: Lifecycle::Released,
                has_ref: false,
                observation_since: None,
            })
        },
        |r| {
            session_verbs(&SessionVerbFacts {
                lifecycle: lifecycle_of(r.life),
                has_ref: r.has_ref,
                observation_since: r.observation_since,
            })
        },
    );
    let item = |name, label: &str, option: &str, note, confirm, expects| VerbRow {
        action: String::new(),
        label: label.into(),
        name,
        option: option.into(),
        enabled: true,
        reason: "",
        takes_note: note,
        confirm,
        expects,
    };
    let id = ns.map(|r| r.id.clone());
    let chantier = Some(f.name.to_string());
    let mut rows = Vec::new();
    for (k, (action, on)) in verbs.into_iter().enumerate() {
        let (name, confirm, word) = [
            ("agents.session.stop", false, ""),
            ("agents.session.declare-lost", true, "lost"),
            ("agents.session.declare-ended", true, "ended"),
        ][k];
        let label = match (&id, action) {
            (Some(i), "stop") => format!("Stop {i}"),
            (None, "stop") => "Stop".into(),
            (Some(i), _) => format!("Declare {i} {word}"),
            (None, _) => format!("Declare {word}"),
        };
        let expects = Expects {
            id: id.clone(),
            confirm: confirm.then_some(true),
            ..Expects::default()
        };
        rows.push(VerbRow {
            action: action.into(),
            enabled: on.is_ok(),
            reason: on.err().unwrap_or(""),
            ..item(name, &label, "", false, confirm, expects)
        });
    }
    let own = Expects {
        chantier: chantier.clone(),
        ..Expects::default()
    };
    rows.push(VerbRow {
        action: "reconcile_now".into(),
        ..item("agents.reconcile", "Reconcile now", "", false, false, own)
    });
    let resume = match actions.iter().find(|r| r.action == "resume") {
        Some(r) => r.clone(),
        None => {
            let why = resume_guard(Some(f.rec), &held_of(f)).err();
            let expects = Expects {
                chantier: chantier.clone(),
                rev: Some(f.rec.rev()),
                ..Expects::default()
            };
            VerbRow {
                action: "resume".into(),
                enabled: false,
                reason: why.unwrap_or("phase_not_resumable"),
                ..item(
                    "agents.chantier.decide",
                    "Resume",
                    "resume",
                    true,
                    false,
                    expects,
                )
            }
        }
    };
    rows.push(resume);
    if f.rec.end == End::None {
        return rows;
    }
    if f.question_open {
        for answer in ["release", "keep"] {
            let expects = Expects {
                chantier: chantier.clone(),
                answer: Some(answer.into()),
                ..Expects::default()
            };
            let label = format!("Settle: {answer}");
            rows.push(VerbRow {
                action: format!("settle_{answer}"),
                ..item("agents.chantier.settle", &label, "", false, true, expects)
            });
        }
    } else {
        let expects = Expects {
            chantier,
            rev: Some(f.rec.rev()),
            ..Expects::default()
        };
        rows.push(VerbRow {
            action: "clean_up".into(),
            ..item("agents.chantier.end", "Clean up", "", false, true, expects)
        });
    }
    rows
}

/// The pilot's gestures: each candidate goes through `Chantier::apply` as a dry run (RG-217-19).
fn w_actions(f: &Facts) -> Vec<VerbRow> {
    let rec = f.rec;
    let base = || Expects {
        chantier: Some(f.name.to_string()),
        rev: Some(rec.rev()),
        ..Expects::default()
    };
    let verb = |action: &str, label: String, name, option: &str, note, confirm, expects| VerbRow {
        action: action.into(),
        label,
        name,
        option: option.into(),
        enabled: true,
        reason: "",
        takes_note: note,
        confirm,
        expects,
    };
    let call = Call {
        actor: Actor::Pilot,
        rev: rec.rev(),
        payload: "dry-run",
        lazy_digest: f.digest,
        now: f.now,
    };
    // ponytail: N items x ~20 clones per `list`; a read-only `Chantier::admits` would avoid them.
    let ok = |ev: PilotEvent| match rec.apply(&ev, &call) {
        Ok(Applied::Step(_)) => true,
        _ => false, // Replay cannot occur: the payload is no hash
    };
    let held = held_of(f);
    let decide = "agents.chantier.decide";
    let mut rows = Vec::new();
    let hex = f.digest.len() == 64
        && f.digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if hex
        && ok(PilotEvent::Validate {
            digest: f.digest,
            confirm: None,
        })
    {
        let expects = Expects {
            digest: Some(f.digest.into()),
            ..base()
        };
        let label = option_label("validate").unwrap_or_default();
        rows.push(verb(
            "validate", label, decide, "validate", false, false, expects,
        ));
    }
    let resume = PilotEvent::Resume {
        note: "",
        cites: &[],
        held: resume_sessions(&held, rec.attempt()),
    };
    if ok(resume) {
        let label = option_label("resume").unwrap_or_default();
        rows.push(verb("resume", label, decide, "resume", true, false, base()));
        let capped = f
            .refusal
            .as_ref()
            .is_some_and(|x| matches!(x.id.as_str(), "escalation_exhausted" | "cycle_cap_reached"));
        if capped {
            let expects = Expects {
                extend_cap: Some("true".into()),
                ..base()
            };
            let label = "Resume with a higher cap".into();
            rows.push(verb(
                "resume_extend_cap",
                label,
                decide,
                "resume",
                true,
                false,
                expects,
            ));
        }
    }
    let names: Vec<&str> = rec.phases.iter().map(|p| p.name.as_str()).collect();
    let before = rec.current().unwrap_or(0); // `back-<q>` only for earlier phases
    for q in &names[..before] {
        let ev = PilotEvent::Reopen {
            phase: q,
            note: "",
            cites: &[],
            back: true,
        };
        if ok(ev) {
            let option = format!("back-{q}");
            let label = option_label(&option).unwrap_or_default();
            rows.push(verb(&option, label, decide, &option, true, false, base()));
        }
    }
    for q in &names {
        let ev = PilotEvent::Reopen {
            phase: q,
            note: "",
            cites: &[],
            back: false,
        };
        if ok(ev) {
            let expects = Expects {
                phase: Some((*q).into()),
                ..base()
            };
            let name = "agents.chantier.reopen";
            rows.push(verb(
                &format!("reopen-{q}"),
                format!("Reopen {q}"),
                name,
                "",
                false,
                false,
                expects,
            ));
        }
    }
    // `amend` is decided by the table cell: its guard depends on the phases sent (RG-217-19)
    if cell(at_of(rec), Kind::Amend) == Cell::Ok {
        let label = "Amend the phases".into();
        rows.push(verb(
            "amend",
            label,
            "agents.chantier.amend",
            "",
            false,
            false,
            base(),
        ));
    }
    if let Some(pr) = f.rebind {
        let (head, c) = (&pr.head, &pr.change);
        let ev = PilotEvent::Rebind {
            head,
            base: &c.merge_base,
            target: &c.target,
            pr: Some(pr),
        };
        if ok(ev) {
            let expects = Expects {
                head: Some(head.clone()),
                base: Some(c.merge_base.clone()),
                target: Some(c.target.clone()),
                ..base()
            };
            rows.push(verb(
                "rebind",
                "Accept the new change".into(),
                "agents.chantier.rebind",
                "",
                false,
                true,
                expects,
            ));
        }
    }
    let snapshot = match f.pr {
        PrState::NoReview => Some(None),
        PrState::Open => Some(Some(false)),
        PrState::Merged => Some(Some(true)),
        PrState::Unreadable => None,
    };
    if let Some(end) = snapshot.and_then(|m| rec.end_for(m))
        && ok(PilotEvent::End { end })
    {
        rows.push(verb(
            "end",
            "End".into(),
            "agents.chantier.end",
            "",
            false,
            true,
            base(),
        ));
    }
    // ST-252 RG-252-1: the `delegate`/`undelegate` row is pushed here, just before `abandon`.
    let on = !rec.delegated();
    if ok(PilotEvent::Delegate { on }) {
        let (action, label, option) = if on {
            ("delegate", "Delegate".to_string(), "delegate")
        } else {
            (
                "undelegate",
                "Withdraw the delegation".to_string(),
                "undelegate",
            )
        };
        let expects = Expects {
            on: Some(if on { "true".into() } else { "false".into() }),
            ..base()
        };
        rows.push(verb(
            action,
            label,
            "agents.chantier.delegate",
            option,
            false,
            false,
            expects,
        ));
    }
    if ok(PilotEvent::Abandon) {
        rows.push(verb(
            "abandon",
            "Abandon".into(),
            "agents.chantier.abandon",
            "",
            false,
            true,
            base(),
        ));
    }
    rows
}
