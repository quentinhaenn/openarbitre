//! Phases of a work item: cycle, state machine, merge gate, end (ST-39 RG-ST39-1.x, 2.2, 2.3).
//! Pure: no store, no clock (`now` is an argument), no path. Specs: `.ctdd/stories/ST-39/`.

use serde_json::{Value, json};

use crate::change::{AnchorRec, Change, PrChange, patch_differs};
use crate::key::{id, strip_control};
use crate::pilot::Malformed;
use crate::reconcile::Held;
use crate::refusal::{
    CHANGED, CHANTIER_ENDED, CITE_INVALID, INPUT_INVALID, NOT_PILOT_ACTION, PATCH_UNCHANGED,
    PATCH_UNREADABLE, PHASE_CHANGED, PHASE_INVALID, PHASE_NOT_VALIDATED, PHASE_ROLE_REFUSED,
    PHASE_TRANSITION_REFUSED, PHASE_WAITING, REV_STALE, ROLE_HAS_NO_CARD, Refusal, SESSION_FENCED,
    SESSION_LOST,
};
use crate::session::valid_name;
use crate::transition::{Cell, Kind, at_of, cell};
use crate::wake::NOTE_MAX;
use crate::work::DocKind;
use anvil_core::Anchor;

pub const MAX_PHASES: usize = 12;
pub const MAX_ROLES: usize = 8;
pub const MAX_WORD: usize = 32;
pub const MAX_CITES: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    InProgress,
    ToValidate,
    Validated,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Closed => "closed",
            State::InProgress => "in_progress",
            State::ToValidate => "to_validate",
            State::Validated => "validated",
        }
    }

    fn parse(s: &str) -> Option<State> {
        [
            State::Closed,
            State::InProgress,
            State::ToValidate,
            State::Validated,
        ]
        .into_iter()
        .find(|x| x.as_str() == s)
    }
}

/// The label of a decision option: `validate`, `resume`, `back-<q>`; `None` for any other
/// (ST-217 RG-217-38: the one label source of `decision()` and the blocking view).
pub fn option_label(option: &str) -> Option<String> {
    match option {
        "validate" => Some("Validate".into()),
        "resume" => Some("Resume".into()),
        o => o
            .strip_prefix("back-")
            .filter(|q| !q.is_empty())
            .map(|q| format!("Send back to {q}")),
    }
}

/// A phase of a cycle template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub name: String,
    pub roles: Vec<String>,
    pub pilot: bool,
}

impl Spec {
    pub fn new(name: &str, roles: &[&str], pilot: bool) -> Self {
        Self {
            name: name.into(),
            roles: roles.iter().map(|r| (*r).into()).collect(),
            pilot,
        }
    }
}

/// A phase of one work item. `round` counts the hand-overs (makes the decision id unique).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub name: String,
    pub roles: Vec<String>,
    pub pilot: bool,
    pub state: State,
    pub round: u32,
}

impl Phase {
    fn of(spec: &Spec, state: State) -> Self {
        Self {
            name: spec.name.clone(),
            roles: spec.roles.clone(),
            pilot: spec.pilot,
            state,
            round: 0,
        }
    }
}

/// Full cycle (RG-76-1): sheet, devil's advocate, skeleton, code, review.
pub fn builtin_full() -> Vec<Spec> {
    vec![
        Spec::new(
            "sheet",
            &["planner", "story-writer", "specificateur", "architecte"],
            true,
        ),
        Spec::new("da", &["devil-advocate"], true),
        Spec::new("skeleton", &["skeleton"], true),
        Spec::new("code", &["codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ]
}

/// Light cycle (RG-76-1): sheet, code, review.
pub fn builtin_light() -> Vec<Spec> {
    let mut v = builtin_full();
    v.retain(|s| matches!(s.name.as_str(), "sheet" | "code" | "review"));
    v
}

pub fn word(s: &str) -> bool {
    s.len() <= MAX_WORD && valid_name(s)
}

fn invalid(field: impl AsRef<str>, why: &str) -> Refusal {
    Refusal::new(PHASE_INVALID, field.as_ref(), why)
}

/// RG-ST39-1.2: 1 to 12 phases, unique names, 1 to 8 distinct role words each.
pub fn validate_cycle(specs: &[Spec]) -> Result<(), Refusal> {
    if specs.is_empty() || specs.len() > MAX_PHASES {
        return Err(invalid("phases", "1 to 12 phases"));
    }
    for (i, s) in specs.iter().enumerate() {
        let at = |f: &str| format!("phases[{i}].{f}");
        if !word(&s.name) || specs[..i].iter().any(|o| o.name == s.name) {
            return Err(invalid(at("name"), "unique, [a-z0-9-], 1 to 32 characters"));
        }
        let distinct = s
            .roles
            .iter()
            .enumerate()
            .all(|(j, r)| !s.roles[..j].contains(r));
        if s.roles.is_empty()
            || s.roles.len() > MAX_ROLES
            || !distinct
            || !s.roles.iter().all(|r| word(r))
        {
            return Err(invalid(
                at("roles"),
                "1 to 8 distinct words [a-z0-9-], 1 to 32 characters",
            ));
        }
        if let Some(r) = s.roles.iter().find(|r| !crate::card::has_card(r)) {
            return Err(Refusal::new(
                ROLE_HAS_NO_CARD,
                &at("roles"),
                format!("no role card for {r}"),
            ));
        }
        // ST-209 G1 (docs/contract/ST-209.md)
        if !s.pilot && DocKind::parse(&s.name).is_some() {
            return Err(invalid(at("pilot"), "a document phase needs the pilot"));
        }
    }
    Ok(())
}

/// Who made an entry (ST-208 RG-208-1); an old entry reads it from `by`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Actor {
    Pilot,
    Session,
    #[default]
    System,
}

impl Actor {
    pub fn as_str(self) -> &'static str {
        match self {
            Actor::Pilot => "pilot",
            Actor::Session => "session",
            Actor::System => "system",
        }
    }

    /// RG-208-48: `by` of an entry that stores no actor.
    pub fn of_by(by: &str) -> Actor {
        match by {
            "pilot" => Actor::Pilot,
            "system" => Actor::System,
            _ => Actor::Session,
        }
    }
}

/// Which side of the PR a cited line is read on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Base,
    Head,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiteTarget {
    Decision {
        decision: String,
        review_revision: String,
    },
    Lines {
        head: String,
        path: String,
        side: Side,
        start: u32,
        end: u32,
    },
}

/// One citation of a `resume`, `back-<q>` or `reopen-<q>` (RG-208-45): at most 20 per event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cite {
    pub pr: String,
    pub target: CiteTarget,
}

/// One history line (append-only).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    pub at: u64,
    pub kind: String,
    pub phase: String,
    pub by: String,
    /// The pilot's note of a `resumed` entry, empty otherwise (ST-52 RG-ST52-9).
    pub note: String,
    /// Commit the next phase's copy starts at (ST-76 RG-76-3), empty when none.
    pub base: String,
    /// Submit warnings (ST-76 RG-76-5), empty when none.
    pub warnings: Vec<String>,
    pub actor: Actor,
    /// `<rev>:<option>:<payload hash>` on the last entry of a pilot transition, else empty.
    pub event: String,
    /// Written copy of `attempt()` when the entry was appended.
    pub attempt: u32,
    /// Head of a `submitted` or `rebound` entry.
    pub head: String,
    /// Submission digest of a `submitted` entry, empty on an old one.
    pub digest: String,
    /// The verdict of a `submitted` entry (`validate`, `back-<phase>`, `pilot`), empty when
    /// none was given (ST-252 RG-252-2).
    pub verdict: String,
    pub cites: Vec<Cite>,
    /// Merge base, patch and anchors of a `submitted` or `rebound` entry (RG-208-30, 33).
    pub change: Option<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    None,
    Ended,
    OutsideCycle,
    Abandoned,
}

impl End {
    pub fn as_str(self) -> &'static str {
        match self {
            End::None => "",
            End::Ended => "ended",
            End::OutsideCycle => "outside_cycle",
            End::Abandoned => "abandoned",
        }
    }

    fn parse(s: &str) -> Option<End> {
        [End::None, End::Ended, End::OutsideCycle, End::Abandoned]
            .into_iter()
            .find(|x| x.as_str() == s)
    }
}

/// The decision a hand-over asks of the pilot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub phase: String,
    pub round: u32,
    /// Hand-overs so far in the work item: keeps the id unique when an amended cycle reuses a
    /// phase name.
    pub seq: usize,
    /// `(key, label)`: validate, resume, one `back-<phase>` per earlier phase.
    pub options: Vec<(String, String)>,
}

impl Decision {
    /// Item id of this decision (`ph-` is reserved to the work-item module).
    pub fn item_id(&self, chantier: &str) -> String {
        let key = format!("{chantier}\0{}\0{}\0{}", self.phase, self.round, self.seq);
        id("ph-", &key)
    }
}

/// The result of one transition: the new work item and the decision to open, if any. The caller
/// closes the previously open decision in the same write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub next: Chantier,
    pub open: Option<Decision>,
}

/// The work item's alert (RG-76-7): a kind, stored as text; a pilot decision clears it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alert {
    None,
    CycleBypassed,
    CapReached,
    CycleLightened,
}

impl Alert {
    pub fn as_str(self) -> &'static str {
        match self {
            Alert::None => "",
            Alert::CycleBypassed => "cycle_bypassed",
            Alert::CapReached => "cap_reached",
            Alert::CycleLightened => "cycle_lightened",
        }
    }

    fn parse(s: &str) -> Option<Alert> {
        [
            Alert::None,
            Alert::CycleBypassed,
            Alert::CapReached,
            Alert::CycleLightened,
        ]
        .into_iter()
        .find(|x| x.as_str() == s)
    }
}

/// The pilot's confirmation of `sheet` (RG-76-2): the cycle chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirm {
    pub light: bool,
    /// Light chosen against a Full proposal: raises `cycle_lightened`.
    pub lightened: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chantier {
    pub phases: Vec<Phase>,
    pub history: Vec<Entry>,
    pub review: String,
    pub end: End,
    pub alert: Alert,
    /// The pilot's intention of the work item, never changed after `create` (ST-252 RG-252-10).
    pub intent: String,
    /// The pilot's token budget of the work item (ST-253 RG-253-3); `None` when none is set.
    pub budget: Option<u64>,
}

fn transition(why: impl Into<String>) -> Refusal {
    Refusal::new(PHASE_TRANSITION_REFUSED, "phase", why)
}

/// RG-ST52-9: whitespace runs become one space, control characters go, trimmed; at most
/// `NOTE_MAX` characters (refused, never cut).
fn clean_note(raw: &str) -> Result<String, Refusal> {
    let one_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let note = strip_control(&one_line).trim().to_string();
    if note.chars().count() > NOTE_MAX {
        return Err(invalid("note", "at most 500 characters"));
    }
    Ok(note)
}

impl Chantier {
    /// RG-ST39-1.1: first phase in progress, the others closed.
    pub fn create(cycle: &[Spec], by: &str, now: u64) -> Self {
        let phases = cycle
            .iter()
            .enumerate()
            .map(|(i, s)| {
                Phase::of(
                    s,
                    if i == 0 {
                        State::InProgress
                    } else {
                        State::Closed
                    },
                )
            })
            .collect();
        let mut c = Self {
            phases,
            history: Vec::new(),
            review: String::new(),
            end: End::None,
            alert: Alert::None,
            intent: String::new(),
            budget: None,
        };
        c.log("created", "", by, now);
        c.stamp(0);
        c
    }

    /// Writes the derived attempt on the entries from `from` on (RG-208-1).
    fn stamp(&mut self, from: usize) {
        let a = self.attempt();
        self.history[from..].iter_mut().for_each(|e| e.attempt = a);
    }

    fn log(&mut self, kind: &str, phase: &str, by: &str, at: u64) {
        self.log_note(kind, phase, by, "", at);
    }

    fn log_note(&mut self, kind: &str, phase: &str, by: &str, note: &str, at: u64) {
        let actor = Actor::of_by(by);
        let (kind, phase, by) = (kind.into(), phase.into(), by.into());
        let note = note.into();
        self.history.push(Entry {
            actor,
            at,
            kind,
            phase,
            by,
            note,
            base: String::new(),
            warnings: Vec::new(),
            ..Entry::default()
        });
    }

    /// The session that handed `phase` over last (ST-52 RG-ST52-9).
    pub fn submitter(&self, phase: &str) -> Option<&str> {
        let last = self
            .history
            .iter()
            .rev()
            .find(|e| e.kind == "submitted" && e.phase == phase);
        last.map(|e| e.by.as_str())
    }

    /// The approved commit of `phase` (ST-197 RG-197-26): the one of its latest hand-over, when
    /// the cycle has the phase and it is validated. Empty when it was handed over with none.
    pub fn handed_over(&self, phase: &str) -> Option<&str> {
        let done = |p: &Phase| p.name == phase && p.state == State::Validated;
        self.phases.iter().any(done).then(|| {
            let submitted = |e: &&Entry| e.kind == "submitted" && e.phase == phase;
            let last = self.history.iter().rev().find(submitted);
            last.map_or("", |e| e.base.as_str())
        })
    }

    /// The session that made the last `submitted` entry, whatever the phase (ST-197 RG-197-13).
    pub fn last_submitter(&self) -> Option<&str> {
        let last = self.history.iter().rev().find(|e| e.kind == "submitted");
        last.map(|e| e.by.as_str())
    }

    /// Index of the first phase that is not validated.
    pub fn current(&self) -> Option<usize> {
        self.phases.iter().position(|p| p.state != State::Validated)
    }

    pub fn all_validated(&self) -> bool {
        self.current().is_none()
    }

    /// RG-ST39-1.11: a final work item takes no transition.
    pub fn live(&self) -> Result<(), Refusal> {
        match self.end {
            End::None => Ok(()),
            _ => Err(Refusal::new(
                CHANTIER_ENDED,
                "chantier",
                "the work item is ended",
            )),
        }
    }

    /// RG-ST39-1.4.
    pub fn launch_allowed(&self, role: &str) -> Result<(), Refusal> {
        self.live()?;
        let refused = |why: String| Refusal::new(PHASE_ROLE_REFUSED, "role", why);
        let Some(i) = self.current() else {
            return Err(refused("all phases are validated, reopen one".into()));
        };
        let p = &self.phases[i];
        if p.state == State::ToValidate {
            let why = format!("{} is to_validate: the pilot decides", p.name);
            return Err(Refusal::new(PHASE_WAITING, "phase", why));
        }
        if p.roles.iter().any(|r| r == role) {
            return Ok(());
        }
        let why = format!(
            "{} is {}: allowed roles {}",
            p.name,
            p.state.as_str(),
            p.roles.join(", ")
        );
        Err(refused(why))
    }

    /// RG-ST39-1.5: a session of an allowed role hands the current phase over.
    pub fn submit(&self, role: &str, by: &str, now: u64) -> Result<Step, Refusal> {
        self.live()?;
        let i = self
            .current()
            .ok_or_else(|| transition("all phases are validated"))?;
        let p = &self.phases[i];
        if !p.roles.iter().any(|r| r == role) {
            return Err(transition(format!(
                "role {role} is not allowed in {}",
                p.name
            )));
        }
        if p.state != State::InProgress {
            return Err(transition(format!("{} is {}", p.name, p.state.as_str())));
        }
        let mut n = self.clone();
        n.log("submitted", &p.name, by, now);
        if !p.pilot {
            n.validate_at(i, by, now);
            return Ok(Step {
                next: n,
                open: None,
            });
        }
        n.phases[i].state = State::ToValidate;
        n.phases[i].round += 1;
        let open = n.decision(i);
        Ok(Step {
            next: n,
            open: Some(open),
        })
    }

    /// `submit` storing on the `submitted` entry the head the next copy starts at and the
    /// precheck warnings (RG-76-3, RG-76-5).
    pub fn submit_with(
        &self,
        role: &str,
        by: &str,
        base: &str,
        warnings: &[String],
        now: u64,
    ) -> Result<Step, Refusal> {
        let mut step = self.submit(role, by, now)?;
        let entry = step
            .next
            .history
            .iter_mut()
            .rev()
            .find(|e| e.kind == "submitted");
        if let Some(e) = entry {
            e.base = base.into();
            e.warnings = warnings.to_vec();
        }
        Ok(step)
    }

    fn validate_at(&mut self, i: usize, by: &str, now: u64) {
        self.phases[i].state = State::Validated;
        let name = self.phases[i].name.clone();
        self.log("validated", &name, by, now);
        if let Some(next) = self.phases.get_mut(i + 1) {
            next.state = State::InProgress;
        }
    }

    fn decision(&self, i: usize) -> Decision {
        let keys = ["validate".to_string(), "resume".to_string()]
            .into_iter()
            .chain(self.phases[..i].iter().map(|p| format!("back-{}", p.name)));
        let options = keys
            .map(|k| {
                let label = option_label(&k).unwrap_or_else(|| k.clone());
                (k, label)
            })
            .collect();
        Decision {
            phase: self.phases[i].name.clone(),
            round: self.phases[i].round,
            seq: self
                .history
                .iter()
                .filter(|e| e.kind == "submitted")
                .count(),
            options,
        }
    }

    /// RG-ST39-1.6: `validate`, `resume` or `back-<phase>`, on a phase to validate.
    pub fn decide(&self, option: &str, now: u64) -> Result<Step, Refusal> {
        self.decide_with(option, "", now)
    }

    /// `decide` with the pilot's note (ST-52 RG-ST52-9): `resume` and `back-<phase>`, cleaned,
    /// 500 characters.
    pub fn decide_with(&self, option: &str, note: &str, now: u64) -> Result<Step, Refusal> {
        self.decide_in(option, note, false, None, now)
    }

    /// `decide_with` where `idle` (some session ran and none is live) lets `resume` act on an
    /// `in_progress` phase and bump its round (RG-76-6), and `confirm` is the pilot's cycle
    /// choice on `validate` of `sheet` (RG-76-2). Every pilot decision clears the alert.
    pub fn decide_in(
        &self,
        option: &str,
        note: &str,
        idle: bool,
        confirm: Option<&Confirm>,
        now: u64,
    ) -> Result<Step, Refusal> {
        self.live()?;
        let cur = self.current();
        let waiting = cur.filter(|i| self.phases[*i].state == State::ToValidate);
        let stalled = cur
            .filter(|i| self.phases[*i].state == State::InProgress && idle)
            .filter(|_| option == "resume");
        let Some(i) = waiting.or(stalled) else {
            let busy = cur.is_some_and(|i| self.phases[i].state == State::InProgress);
            return Err(transition(if busy && option == "resume" {
                "the phase is in progress: resume needs every session ended"
            } else {
                "no phase is waiting for a decision"
            }));
        };
        if confirm.is_some() && (option != "validate" || self.phases[i].name != "sheet") {
            return Err(invalid(
                "cycle",
                "a cycle goes with validate of the sheet only",
            ));
        }
        let note = clean_note(note);
        let bare = || match &note {
            Ok(n) if n.is_empty() => Ok(()),
            Ok(_) => Err(invalid(
                "note",
                "a note goes with resume or back-<phase> only",
            )),
            Err(e) => Err(e.clone()),
        };
        let mut n = self.clone();
        n.alert = Alert::None;
        match option {
            "validate" => {
                bare()?;
                match confirm {
                    Some(c) => n.confirm_at(i, c, now),
                    None => n.validate_at(i, "pilot", now),
                }
            }
            "resume" => {
                let note = note?;
                if waiting.is_none() {
                    n.phases[i].round += 1;
                }
                n.phases[i].state = State::InProgress;
                let name = n.phases[i].name.clone();
                n.log_note("resumed", &name, "pilot", &note, now);
            }
            o => match o.strip_prefix("back-") {
                Some(p) if self.phases[..i].iter().any(|x| x.name == p) => {
                    return self.reopen_with(p, &note?, "pilot", now);
                }
                _ => return Err(transition(format!("unknown option {o}"))),
            },
        }
        Ok(Step {
            next: n,
            open: None,
        })
    }

    /// Validates `sheet` on the pilot's choice: Light drops `da` and `skeleton`; a Light against
    /// a Full proposal raises `cycle_lightened`.
    fn confirm_at(&mut self, i: usize, c: &Confirm, now: u64) {
        if c.light {
            let after = self.phases.split_off(i + 1);
            let kept = after
                .into_iter()
                .filter(|p| !matches!(p.name.as_str(), "da" | "skeleton"));
            self.phases.extend(kept);
        }
        self.validate_at(i, "pilot", now);
        if c.lightened {
            self.alert = Alert::CycleLightened;
        }
    }

    /// RG-ST39-1.7: `phase` (validated or current) in progress, every later phase closed.
    pub fn reopen(&self, phase: &str, now: u64) -> Result<Step, Refusal> {
        self.reopen_with(phase, "", "pilot", now)
    }

    /// RG-252-3: `reopened` entries of `target` by `system` since the last pilot decision
    /// (`delegated` and `undelegated` grant nothing and reset nothing).
    fn system_reopens(&self, target: &str) -> u32 {
        let since = self
            .history
            .iter()
            .rposition(|e| {
                e.actor == Actor::Pilot && e.kind != "delegated" && e.kind != "undelegated"
            })
            .map_or(0, |p| p + 1);
        self.history[since..]
            .iter()
            .filter(|e| e.kind == "reopened" && e.phase == target && e.actor == Actor::System)
            .count() as u32
    }

    /// `reopen` with the pilot's note, already cleaned (RG-76-3: `back-<phase>` takes one).
    fn reopen_with(&self, phase: &str, note: &str, by: &str, now: u64) -> Result<Step, Refusal> {
        self.live()?;
        let k = self.phases.iter().position(|p| p.name == phase);
        let k = k.ok_or_else(|| invalid("phase", "unknown phase"))?;
        if k > self.current().unwrap_or(self.phases.len()) {
            return Err(invalid("phase", "not reached yet"));
        }
        let mut n = self.clone();
        // a system decision (RG-252-3) leaves the alert as it is
        if by == "pilot" {
            n.alert = Alert::None;
        }
        n.phases[k].state = State::InProgress;
        n.phases[k + 1..]
            .iter_mut()
            .for_each(|p| p.state = State::Closed);
        n.log_note("reopened", phase, by, note, now);
        Ok(Step {
            next: n,
            open: None,
        })
    }

    /// RG-ST39-1.8: replaces the phases that are not validated.
    pub fn amend(&self, list: &[Spec], now: u64) -> Result<Step, Refusal> {
        self.live()?;
        let kept = self
            .phases
            .iter()
            .take_while(|p| p.state == State::Validated)
            .count();
        if list.is_empty() && kept == 0 {
            return Err(invalid(
                "phases",
                "at least one phase while none is validated",
            ));
        }
        if !list.is_empty() {
            validate_cycle(list)?;
        }
        let clash = |s: &Spec| self.phases[..kept].iter().any(|p| p.name == s.name);
        if let Some(i) = list.iter().position(clash) {
            return Err(invalid(format!("phases[{i}].name"), "already validated"));
        }
        if kept + list.len() > MAX_PHASES {
            return Err(invalid("phases", "1 to 12 phases with the validated ones"));
        }
        let mut n = self.clone();
        n.alert = Alert::None;
        n.phases.truncate(kept);
        for (i, s) in list.iter().enumerate() {
            n.phases.push(Phase::of(
                s,
                if i == 0 {
                    State::InProgress
                } else {
                    State::Closed
                },
            ));
        }
        n.log("amended", "", "pilot", now);
        Ok(Step {
            next: n,
            open: None,
        })
    }

    /// RG-ST39-2.2: a merge go needs every phase validated; names `name` and the phase left.
    pub fn gate(&self, name: &str) -> Result<(), Refusal> {
        let Some(i) = self.current() else {
            return Ok(());
        };
        let p = &self.phases[i];
        let why = format!("{name}: {} is {}", p.name, p.state.as_str());
        Err(Refusal::new(PHASE_NOT_VALIDATED, "chantier", why))
    }

    /// RG-ST39-2.3: `merged` is the state of the main review, `None` when none was given.
    pub fn end_for(&self, merged: Option<bool>) -> Option<End> {
        match (self.all_validated(), merged) {
            (true, None | Some(true)) => Some(End::Ended),
            (false, Some(true)) => Some(End::OutsideCycle),
            _ => None,
        }
    }

    /// `end_for` once the merged patch was read (RG-208-27). `patch_ok`: the merged change is the
    /// validated one, `false` when unreadable; ignored unless the PR is merged.
    pub fn end_with(&self, merged: Option<bool>, patch_ok: bool) -> Option<End> {
        match self.end_for(merged) {
            Some(End::Ended) if merged == Some(true) && !patch_ok => Some(End::OutsideCycle),
            end => end,
        }
    }

    /// The final state; `OutsideCycle` raises the alert and logs `cycle_bypassed`.
    pub fn finish(&self, end: End, by: &str, now: u64) -> Self {
        let mut n = self.clone();
        n.end = end;
        match end {
            End::OutsideCycle => {
                n.alert = Alert::CycleBypassed;
                n.log("cycle_bypassed", "", by, now);
                n.log("ended", "", by, now);
            }
            End::Abandoned => n.log("abandoned", "", by, now),
            _ => n.log("ended", "", by, now),
        }
        n
    }

    /// The fields of the stored record owned by the rules (the wiring adds its own).
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        let phases: Vec<Value> = self
            .phases
            .iter()
            .map(|p| {
                let state = p.state.as_str();
                json!({"name": p.name, "roles": p.roles, "pilot": p.pilot, "state": state, "round": p.round})
            })
            .collect();
        let history: Vec<Value> = self
            .history
            .iter()
            .map(|e| {
                let mut o = json!({"at": e.at, "kind": e.kind, "phase": e.phase, "by": e.by});
                if !e.note.is_empty() {
                    o["note"] = Value::String(e.note.clone());
                }
                if !e.base.is_empty() {
                    o["base"] = Value::String(e.base.clone());
                }
                if !e.warnings.is_empty() {
                    o["warnings"] = json!(e.warnings);
                }
                if e.actor != Actor::of_by(&e.by) {
                    o["actor"] = e.actor.as_str().into();
                }
                for (k, v) in [
                    ("event", &e.event),
                    ("head", &e.head),
                    ("digest", &e.digest),
                    ("verdict", &e.verdict),
                ] {
                    if !v.is_empty() {
                        o[k] = Value::String(v.clone());
                    }
                }
                if e.attempt != 0 {
                    o["attempt"] = e.attempt.into();
                }
                if !e.cites.is_empty() {
                    o["cites"] = e.cites.iter().map(cite_json).collect();
                }
                if let Some(c) = &e.change {
                    o["merge_base"] = c.merge_base.as_str().into();
                    o["patch"] = c.patch.as_str().into();
                    if !c.target.is_empty() {
                        o["target"] = c.target.as_str().into();
                    }
                    if !c.anchors.is_empty() {
                        o["anchors"] = c.anchors.iter().map(anchor_json).collect();
                    }
                }
                o
            })
            .collect();
        let mut fields = vec![
            ("phases", Value::Array(phases).to_string()),
            ("history", Value::Array(history).to_string()),
            ("review", self.review.clone()),
            ("end", self.end.as_str().into()),
            ("alert", self.alert.as_str().into()),
        ];
        if !self.intent.is_empty() {
            fields.push(("intent", self.intent.clone()));
        }
        if let Some(b) = self.budget {
            fields.push(("budget", b.to_string()));
        }
        fields
    }

    /// `None` when the record holds no phases; `Err` when a field does not decode.
    pub fn decode(get: impl Fn(&str) -> Option<String>) -> Result<Option<Self>, Malformed> {
        let t = |k: &str| get(k).unwrap_or_default();
        if t("phases").is_empty() {
            return Ok(None);
        }
        let phases = array(&t("phases"))?
            .iter()
            .map(phase_of)
            .collect::<Result<_, _>>()?;
        let history = if t("history").is_empty() {
            Vec::new()
        } else {
            array(&t("history"))?
                .iter()
                .map(entry_of)
                .collect::<Result<_, _>>()?
        };
        let end = End::parse(&t("end")).ok_or(Malformed)?;
        Ok(Some(Self {
            phases,
            history,
            review: t("review"),
            end,
            alert: Alert::parse(&t("alert")).ok_or(Malformed)?,
            intent: t("intent"),
            // RG-253-3: an old record reads as no budget; an unparsable value reads as none.
            budget: get("budget").and_then(|v| v.parse::<u64>().ok()),
        }))
    }
}

/// A pilot event (RG-208 "pilot event").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PilotEvent<'a> {
    Validate {
        digest: &'a str,
        confirm: Option<&'a Confirm>,
    },
    /// `held` is read by the wiring from the session records (RG-216-23).
    Resume {
        note: &'a str,
        cites: &'a [Cite],
        held: Held,
    },
    /// `back` is `back-<q>` (admitted on `to_validate`), else `reopen-<q>` (any live state).
    Reopen {
        phase: &'a str,
        note: &'a str,
        cites: &'a [Cite],
        back: bool,
    },
    Amend {
        list: &'a [Spec],
    },
    /// ST-252 RG-252-1: the pilot grants (`on`) or withdraws the delegation of the item.
    Delegate {
        on: bool,
    },
    Abandon,
    /// The wiring read the forge; PR 1: `Ended` or `OutsideCycle`.
    End {
        end: End,
    },
    /// RG-208-42: `head`, `base` (the merge base) and `target` (the branch) are what the pilot
    /// saw, `pr` the PR as read now (`None`: unreadable).
    Rebind {
        head: &'a str,
        base: &'a str,
        target: &'a str,
        pr: Option<&'a PrChange>,
    },
}

impl PilotEvent<'_> {
    /// `validate`, `resume`, `back-code`, `reopen-sheet`, `amend`, `delegate`, `undelegate`,
    /// `abandon`, `end`, `rebind`.
    pub fn option(&self) -> String {
        match self {
            PilotEvent::Validate { .. } => "validate".into(),
            PilotEvent::Resume { .. } => "resume".into(),
            PilotEvent::Reopen { phase, back, .. } => {
                format!("{}-{phase}", if *back { "back" } else { "reopen" })
            }
            PilotEvent::Amend { .. } => "amend".into(),
            PilotEvent::Delegate { on } => if *on { "delegate" } else { "undelegate" }.into(),
            PilotEvent::Abandon => "abandon".into(),
            PilotEvent::End { .. } => "end".into(),
            PilotEvent::Rebind { .. } => "rebind".into(),
        }
    }

    /// The payload text the wiring hashes (note, cites, targets, digest, in a fixed order).
    pub fn canonical(&self) -> String {
        let cites = |c: &[Cite]| Value::Array(c.iter().map(cite_json).collect()).to_string();
        match self {
            PilotEvent::Validate { digest, confirm } => {
                let c = confirm.map_or(String::new(), |c| format!("{}:{}", c.light, c.lightened));
                format!("{digest}\n{c}")
            }
            PilotEvent::Resume { note, cites: c, .. } => format!("{note}\n{}", cites(c)),
            PilotEvent::Reopen {
                phase,
                note,
                cites: c,
                ..
            } => format!("{phase}\n{note}\n{}", cites(c)),
            PilotEvent::Amend { list } => encode_specs(list),
            PilotEvent::Delegate { on } => if *on { "delegate" } else { "undelegate" }.into(),
            PilotEvent::Abandon => String::new(),
            PilotEvent::End { end } => end.as_str().into(),
            PilotEvent::Rebind {
                head, base, target, ..
            } => format!("{head} {base} {target}"),
        }
    }
}

/// What the caller says about one event: who, the `rev` it saw (0 = absent, never matches), the
/// full hex hash of the payload (the wiring hashes; `anvil-agents` has no hash), and the
/// expected digest the wiring computed for an old `submitted` entry that stores none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call<'a> {
    pub actor: Actor,
    pub rev: u64,
    pub payload: &'a str,
    pub lazy_digest: &'a str,
    pub now: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    Step(Step),
    /// The key was already recorded: the position (1-based) of the keyed entry.
    Replay {
        at: u64,
    },
}

/// The proven session handing a phase over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submitter<'a> {
    pub role: &'a str,
    pub id: &'a str,
    pub attempt: Option<u32>,
    pub released: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission<'a> {
    /// The `rev` the prechecks ran against (step 1).
    pub expected_rev: u64,
    /// The head step 1 read; step 2 never re-reads it.
    pub head: &'a str,
    pub digest: &'a str,
    pub warnings: &'a [String],
    /// What `head` brings to the target, read in step 1 too; `None` without a head (RG-208-22).
    pub change: Option<&'a Change>,
}

/// What the hand-over says about the phase (ST-252 RG-252-2): the verdict and its note.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Said<'a> {
    pub verdict: &'a str,
    pub note: &'a str,
}

/// RG-208-16: `Ok` when the session may act on the work item.
pub fn fenced(c: &Chantier, session_attempt: Option<u32>, released: bool) -> Result<(), Refusal> {
    let no = |why: String| Err(Refusal::new(SESSION_FENCED, "session", why));
    if c.end != End::None {
        return no("work item ended".into());
    }
    if released {
        return no("session released".into());
    }
    let cur = c.attempt();
    match session_attempt {
        Some(a) if a == cur && cur != 0 => Ok(()),
        a => no(format!(
            "attempt {} is not current ({cur})",
            a.map_or("none".into(), |a| a.to_string())
        )),
    }
}

impl Chantier {
    /// `history.len()` (RG-208-1).
    pub fn rev(&self) -> u64 {
        self.history.len() as u64
    }

    /// RG-208-3, derived, never stored.
    pub fn attempt(&self) -> u32 {
        const STARTS: [&str; 5] = ["created", "validated", "resumed", "reopened", "amended"];
        if self.current().is_none() {
            return 0;
        }
        let at = self
            .history
            .iter()
            .rposition(|e| STARTS.contains(&e.kind.as_str()));
        at.map_or(0, |i| i as u32 + 1)
    }

    /// 1-based position of the entry whose `event` is `key`.
    pub fn event_at(&self, key: &str) -> Option<u64> {
        let at = self.history.iter().position(|e| e.event == key);
        at.map(|i| i as u64 + 1)
    }

    /// RG-208-45: at most 20 cites, each on the work item's PR with a sane range and path.
    fn check_cites(&self, cites: &[Cite]) -> Result<(), Refusal> {
        if cites.len() > MAX_CITES {
            return Err(Refusal::new(INPUT_INVALID, "cites", "at most 20 cites"));
        }
        for (i, c) in cites.iter().enumerate() {
            let bad =
                |f: &str, why: &str| Refusal::new(CITE_INVALID, &format!("cites[{i}].{f}"), why);
            if self.review.is_empty() || c.pr != self.review {
                return Err(bad("pr", "not the work item's review"));
            }
            if let CiteTarget::Lines {
                path, start, end, ..
            } = &c.target
            {
                if *start < 1 || end < start {
                    return Err(bad("lines", "start at 1 or more, end at start or more"));
                }
                if path.is_empty() || path.starts_with('/') || path.split('/').any(|s| s == "..") {
                    return Err(bad("path", "a relative path without .."));
                }
            }
        }
        Ok(())
    }

    /// The digest of the latest `submitted` entry of the current phase, else the lazy one.
    fn check_digest(&self, got: &str, lazy: &str) -> Result<(), Refusal> {
        let phase = self.current().map(|i| self.phases[i].name.as_str());
        let last = self
            .history
            .iter()
            .rev()
            .find(|e| e.kind == "submitted" && Some(e.phase.as_str()) == phase);
        let want = last.map_or(lazy, |e| if e.digest.is_empty() { lazy } else { &e.digest });
        if got == want {
            return Ok(());
        }
        Err(Refusal::new(
            CHANGED,
            "digest",
            "the submission changed since you saw it",
        ))
    }

    /// RG-208-42: accepts the PR as read now as the validated change; phases untouched.
    fn rebind(
        &self,
        seen: [&str; 3],
        pr: Option<&PrChange>,
        by: &str,
        now: u64,
    ) -> Result<Self, Refusal> {
        let whole = |p: &&PrChange| {
            let c = &p.change;
            ![&c.patch, &c.merge_base, &c.target]
                .iter()
                .any(|v| v.is_empty())
        };
        let Some(pr) = pr.filter(whole).filter(|_| !self.review.is_empty()) else {
            let why = "the PR's change could not be read";
            return Err(Refusal::new(PATCH_UNREADABLE, "pr", why));
        };
        let read = [&pr.head, &pr.change.merge_base, &pr.change.target];
        for ((field, seen), is) in ["head", "base", "target"].iter().zip(seen).zip(read) {
            if seen != is {
                let why = format!("the PR's {field} moved since you saw it: it is {is}");
                return Err(Refusal::new(PHASE_CHANGED, field, why));
            }
        }
        if patch_differs(self, Some(pr)).is_none() {
            let why = "the PR still is the validated change";
            return Err(Refusal::new(PATCH_UNCHANGED, "patch", why));
        }
        let mut n = self.clone();
        n.log("rebound", "", by, now);
        if let Some(e) = n.history.last_mut() {
            e.head = pr.head.clone();
            e.change = Some(pr.change.clone());
        }
        Ok(n)
    }

    /// RG-208-6: unknown actor, replay, final, `rev_stale`, table, digest, specifics.
    pub fn apply(&self, ev: &PilotEvent, call: &Call) -> Result<Applied, Refusal> {
        let system_end = call.actor == Actor::System && matches!(ev, PilotEvent::End { .. });
        if call.actor != Actor::Pilot && !system_end {
            return Err(Refusal::new(
                NOT_PILOT_ACTION,
                "caller",
                "only the pilot takes this action",
            ));
        }
        let key = format!("{}:{}:{}", call.rev, ev.option(), call.payload);
        if let Some(at) = self.event_at(&key).filter(|_| !system_end) {
            return Ok(Applied::Replay { at });
        }
        self.live()?;
        if !system_end && call.rev != self.rev() {
            let why = format!(
                "the work item is at rev {} (you sent {})",
                self.rev(),
                call.rev
            );
            return Err(Refusal::new(REV_STALE, "rev", why));
        }
        let kind = match ev {
            PilotEvent::Validate { .. } => Kind::Validate,
            PilotEvent::Resume { .. } => Kind::Resume,
            PilotEvent::Reopen { back: true, .. } => Kind::Back,
            PilotEvent::Reopen { .. } => Kind::Reopen,
            PilotEvent::Amend { .. } => Kind::Amend,
            PilotEvent::Delegate { .. } => Kind::Delegate,
            PilotEvent::Abandon => Kind::Abandon,
            PilotEvent::End { .. } => Kind::End,
            PilotEvent::Rebind { .. } => Kind::Rebind,
        };
        let row = at_of(self);
        if let Cell::Refuse(id) = cell(row, kind) {
            return Err(Refusal::new(
                id,
                "phase",
                format!("{kind:?} is not admitted: {row:?}"),
            ));
        }
        let now = call.now;
        let by = if system_end { "system" } else { "pilot" };
        let done = |next| Step { next, open: None };
        let with_cites = |mut s: Step, cites: &[Cite]| {
            if let Some(e) = s.next.history.last_mut() {
                e.cites = cites.to_vec();
            }
            s
        };
        let mut step = match ev {
            PilotEvent::Validate { digest, confirm } => {
                self.check_digest(digest, call.lazy_digest)?;
                self.decide_in("validate", "", false, *confirm, now)?
            }
            PilotEvent::Resume { note, cites, held } => {
                self.check_cites(cites)?;
                if let Held::Lost(id) = held {
                    let why = format!("session {id} is lost: declare it ended or adopt it first");
                    return Err(Refusal::new(SESSION_LOST, "session", why));
                }
                let idle = *held == Held::Free;
                with_cites(self.decide_in("resume", note, idle, None, now)?, cites)
            }
            PilotEvent::Reopen {
                phase, note, cites, ..
            } => {
                self.check_cites(cites)?;
                with_cites(
                    self.reopen_with(phase, &clean_note(note)?, "pilot", now)?,
                    cites,
                )
            }
            PilotEvent::Amend { list } => self.amend(list, now)?,
            PilotEvent::Delegate { on } => {
                // RG-252-1: granting twice or withdrawing without a grant is refused
                if *on == self.delegated() {
                    let why = if *on {
                        "the item is already delegated"
                    } else {
                        "the item is not delegated"
                    };
                    return Err(transition(why));
                }
                let kind = if *on { "delegated" } else { "undelegated" };
                let mut n = self.clone();
                n.log(kind, "", by, now);
                Step {
                    next: n,
                    open: None,
                }
            }
            PilotEvent::Abandon => done(self.finish(End::Abandoned, by, now)),
            PilotEvent::End { end } => done(self.finish(*end, by, now)),
            PilotEvent::Rebind {
                head,
                base,
                target,
                pr,
            } => done(self.rebind([head, base, target], *pr, by, now)?),
        };
        step.next.stamp(self.history.len());
        if !system_end && let Some(e) = step.next.history.last_mut() {
            e.event = key;
        }
        Ok(Applied::Step(step))
    }

    /// RG-208-21: `session_fenced`, `phase_changed`, then role and state. The unbound
    /// `submit`/`submit_with` stay for fixtures and old tests.
    pub fn submit_as(&self, who: &Submitter, s: &Submission, now: u64) -> Result<Step, Refusal> {
        self.submit_said(who, s, &Said::default(), now)
    }

    /// `submit_as` with what the session said about the phase (ST-252 RG-252-2, 3): the fence,
    /// the rev, the phase and the verdict words, then the hand-over and, under a delegation,
    /// the system's decision on a phase left to_validate.
    pub fn submit_said(
        &self,
        who: &Submitter,
        s: &Submission,
        said: &Said,
        now: u64,
    ) -> Result<Step, Refusal> {
        fenced(self, who.attempt, who.released)?;
        if self.rev() != s.expected_rev {
            return Err(Refusal::new(
                PHASE_CHANGED,
                "rev",
                "the work item moved since the prechecks: submit again",
            ));
        }
        // the phase handed over, read before the submit writes
        let i = self
            .current()
            .ok_or_else(|| transition("all phases are validated"))?;
        let name = self.phases[i].name.clone();
        // the verdict words (RG-252-2), checked before anything is written
        let v = said.verdict;
        let valid = v.is_empty()
            || v == "validate"
            || v == "pilot"
            || v.strip_prefix("back-")
                .is_some_and(|q| !q.is_empty() && self.phases[..i].iter().any(|p| p.name == q));
        if !valid {
            return Err(Refusal::new(
                INPUT_INVALID,
                "verdict",
                "unknown verdict word",
            ));
        }
        // under a delegation `da` and `review` need a verdict
        if self.delegated() && matches!(name.as_str(), "da" | "review") && v.is_empty() {
            return Err(Refusal::new(
                INPUT_INVALID,
                "verdict",
                "a verdict is needed",
            ));
        }
        // the note, cleaned like a pilot's note; `back-<phase>` and `pilot` need one
        let note = clean_note(said.note)
            .map_err(|e| Refusal::new(INPUT_INVALID, e.field.as_str(), e.reason))?;
        if (v == "pilot" || v.starts_with("back-")) && note.is_empty() {
            return Err(Refusal::new(INPUT_INVALID, "note", "a note is needed"));
        }
        // the hand-over: a contest (`code` with `back-skeleton`, RG-252-5) stores no commit
        let head = if name == "code" && v == "back-skeleton" {
            ""
        } else {
            s.head
        };
        let mut step = self.submit_with(who.role, who.id, head, s.warnings, now)?;
        if let Some(e) = step
            .next
            .history
            .iter_mut()
            .rev()
            .find(|e| e.kind == "submitted")
        {
            e.head = head.into();
            e.digest = s.digest.into();
            e.change = s.change.cloned();
            e.verdict = v.into();
            e.note = note.clone();
        }
        step.next.stamp(self.history.len());
        // the system decides only on a phase left to_validate, under a delegation
        if !self.delegated() || step.next.phases[i].state != State::ToValidate {
            return Ok(step);
        }
        // RG-252-3, first row that holds; `false` leaves the pilot's decision item
        let v = if v.is_empty() { "validate" } else { v };
        let last = i + 1 == self.phases.len();
        let has_skeleton = self.phases.iter().any(|p| p.name == "skeleton");
        let event = format!("{}:delegated:{v}", self.rev());
        let aimed = v.strip_prefix("back-").is_some_and(|q| {
            (name == "code" && q == "skeleton")
                || (name == "review" && (q == "code" || q == "skeleton"))
        });
        let system = has_skeleton
            && name != "sheet"
            && v != "pilot"
            && !(v == "validate" && last)
            && (v == "validate"
                || (aimed
                    && v.strip_prefix("back-")
                        .is_some_and(|q| self.system_reopens(q) < crate::delegation::MAX_ROUNDS)));
        if !system {
            return Ok(step);
        }
        if v == "validate" {
            step.next.validate_at(i, "system", now);
        } else {
            let q = v.strip_prefix("back-").expect("a back- verdict");
            step = step.next.reopen_with(q, &note, "system", now)?;
        }
        step.open = None;
        if let Some(e) = step.next.history.last_mut() {
            e.event = event;
        }
        let from = step.next.history.len() - 1;
        step.next.stamp(from);
        Ok(step)
    }

    /// ST-252 RG-252-1: the item is live and its latest `delegated`/`undelegated` entry grants
    /// the delegation.
    pub fn delegated(&self) -> bool {
        self.live().is_ok()
            && self
                .history
                .iter()
                .rev()
                .find(|e| e.kind == "delegated" || e.kind == "undelegated")
                .is_some_and(|e| e.kind == "delegated")
    }
}

fn array(text: &str) -> Result<Vec<Value>, Malformed> {
    match serde_json::from_str(text) {
        Ok(Value::Array(a)) => Ok(a),
        _ => Err(Malformed),
    }
}

fn str_in(o: &Value, k: &str) -> Result<String, Malformed> {
    o.get(k)
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or(Malformed)
}

fn opt_str(o: &Value, k: &str) -> Result<String, Malformed> {
    match o.get(k) {
        None => Ok(String::new()),
        Some(n) => n.as_str().map(String::from).ok_or(Malformed),
    }
}

fn roles_in(o: &Value) -> Result<Vec<String>, Malformed> {
    let list = o.get("roles").and_then(Value::as_array).ok_or(Malformed)?;
    list.iter()
        .map(|r| r.as_str().map(String::from).ok_or(Malformed))
        .collect()
}

fn phase_of(o: &Value) -> Result<Phase, Malformed> {
    Ok(Phase {
        name: str_in(o, "name")?,
        roles: roles_in(o)?,
        pilot: o.get("pilot").and_then(Value::as_bool).ok_or(Malformed)?,
        state: State::parse(&str_in(o, "state")?).ok_or(Malformed)?,
        round: o.get("round").and_then(Value::as_u64).ok_or(Malformed)? as u32,
    })
}

fn entry_of(o: &Value) -> Result<Entry, Malformed> {
    Ok(Entry {
        at: o.get("at").and_then(Value::as_u64).ok_or(Malformed)?,
        kind: str_in(o, "kind")?,
        phase: str_in(o, "phase")?,
        by: str_in(o, "by")?,
        note: opt_str(o, "note")?,
        base: opt_str(o, "base")?,
        warnings: match o.get("warnings") {
            None => Vec::new(),
            Some(w) => w
                .as_array()
                .ok_or(Malformed)?
                .iter()
                .map(|x| x.as_str().map(String::from).ok_or(Malformed))
                .collect::<Result<_, _>>()?,
        },
        actor: match o.get("actor") {
            None => Actor::of_by(&str_in(o, "by")?),
            Some(a) => [Actor::Pilot, Actor::Session, Actor::System]
                .into_iter()
                .find(|x| Some(x.as_str()) == a.as_str())
                .ok_or(Malformed)?,
        },
        event: opt_str(o, "event")?,
        head: opt_str(o, "head")?,
        digest: opt_str(o, "digest")?,
        verdict: opt_str(o, "verdict")?,
        attempt: match o.get("attempt") {
            None => 0,
            Some(n) => n.as_u64().ok_or(Malformed)? as u32,
        },
        cites: match o.get("cites") {
            None => Vec::new(),
            Some(c) => c
                .as_array()
                .ok_or(Malformed)?
                .iter()
                .map(cite_of)
                .collect::<Result<_, _>>()?,
        },
        change: change_of(o)?,
    })
}

/// One citation as a JSON line (the form an input or output list carries).
pub fn cite_line(c: &Cite) -> String {
    cite_json(c).to_string()
}

/// The citation of a JSON line, `None` when malformed.
pub fn cite_from_line(line: &str) -> Option<Cite> {
    cite_of(&serde_json::from_str(line).ok()?).ok()
}

fn anchor_json(a: &AnchorRec) -> Value {
    match a.anchor {
        Anchor::Range { start, end } => {
            json!({"path": a.path, "kind": "range", "start": start, "end": end})
        }
        Anchor::After { line } => json!({"path": a.path, "kind": "after", "line": line}),
    }
}

fn anchor_of(o: &Value) -> Result<AnchorRec, Malformed> {
    let n = |k: &str| {
        let v = o.get(k).and_then(Value::as_u64);
        v.and_then(|v| u32::try_from(v).ok()).ok_or(Malformed)
    };
    let anchor = match str_in(o, "kind")?.as_str() {
        "range" => Anchor::Range {
            start: n("start")?,
            end: n("end")?,
        },
        "after" => Anchor::After { line: n("line")? },
        _ => return Err(Malformed),
    };
    Ok(AnchorRec {
        path: str_in(o, "path")?,
        anchor,
    })
}

fn change_of(o: &Value) -> Result<Option<Change>, Malformed> {
    if ["merge_base", "patch", "anchors", "target"]
        .iter()
        .all(|k| o.get(k).is_none())
    {
        return Ok(None);
    }
    let text = |k: &str| {
        let v = str_in(o, k)?;
        if v.is_empty() { Err(Malformed) } else { Ok(v) }
    };
    Ok(Some(Change {
        merge_base: text("merge_base")?,
        patch: text("patch")?,
        target: opt_str(o, "target")?,
        anchors: match o.get("anchors") {
            None => Vec::new(),
            Some(a) => a
                .as_array()
                .ok_or(Malformed)?
                .iter()
                .map(anchor_of)
                .collect::<Result<_, _>>()?,
        },
    }))
}

fn cite_json(c: &Cite) -> Value {
    match &c.target {
        CiteTarget::Decision {
            decision,
            review_revision,
        } => json!({"pr": c.pr, "decision": decision, "review_revision": review_revision}),
        CiteTarget::Lines {
            head,
            path,
            side,
            start,
            end,
        } => {
            let side = if *side == Side::Base { "base" } else { "head" };
            json!({"pr": c.pr, "head": head, "path": path, "side": side,
                "lines": {"start": start, "end": end}})
        }
    }
}

fn cite_of(o: &Value) -> Result<Cite, Malformed> {
    let pr = str_in(o, "pr")?;
    if o.get("decision").is_some() {
        let target = CiteTarget::Decision {
            decision: str_in(o, "decision")?,
            review_revision: str_in(o, "review_revision")?,
        };
        return Ok(Cite { pr, target });
    }
    let n = |k: &str| {
        let v = o.get("lines").and_then(|l| l.get(k));
        v.and_then(Value::as_u64).map(|v| v as u32).ok_or(Malformed)
    };
    let side = match str_in(o, "side")?.as_str() {
        "base" => Side::Base,
        "head" => Side::Head,
        _ => return Err(Malformed),
    };
    let target = CiteTarget::Lines {
        head: str_in(o, "head")?,
        path: str_in(o, "path")?,
        side,
        start: n("start")?,
        end: n("end")?,
    };
    Ok(Cite { pr, target })
}

/// A cycle template as stored in a `cycle` record.
pub fn encode_specs(specs: &[Spec]) -> String {
    let rows: Vec<Value> = specs
        .iter()
        .map(|s| json!({"name": s.name, "roles": s.roles, "pilot": s.pilot}))
        .collect();
    Value::Array(rows).to_string()
}

/// A stored template; `Err` when it does not decode or no longer satisfies RG-ST39-1.2.
pub fn decode_specs(text: &str) -> Result<Vec<Spec>, Malformed> {
    let specs = array(text)?
        .iter()
        .map(|o| {
            let pilot = o.get("pilot").and_then(Value::as_bool).ok_or(Malformed)?;
            Ok(Spec {
                name: str_in(o, "name")?,
                roles: roles_in(o)?,
                pilot,
            })
        })
        .collect::<Result<Vec<_>, Malformed>>()?;
    validate_cycle(&specs).map_err(|_| Malformed)?;
    Ok(specs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_label_literals() {
        assert_eq!(option_label("validate").as_deref(), Some("Validate"));
        assert_eq!(option_label("resume").as_deref(), Some("Resume"));
        assert_eq!(
            option_label("back-code").as_deref(),
            Some("Send back to code")
        );
        assert_eq!(option_label("reopen-code"), None);
        assert_eq!(option_label("back-"), None);
        assert_eq!(option_label(""), None);
    }

    #[test]
    fn decision_options_use_option_label() {
        let c = Chantier::create(&builtin_full(), "system", 1);
        for i in 0..c.phases.len() {
            let d = c.decision(i);
            assert_eq!(d.options.len(), 2 + i);
            for (key, label) in &d.options {
                assert_eq!(Some(label.clone()), option_label(key), "phase index {i}");
            }
        }
    }
}
