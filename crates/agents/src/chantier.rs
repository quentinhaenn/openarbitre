//! Phases of a work item: cycle, state machine, merge gate, end (ST-39 RG-ST39-1.x, 2.2, 2.3).
//! Pure: no store, no clock (`now` is an argument), no path. Specs: `.ctdd/stories/ST-39/`.

use serde_json::{Value, json};

use crate::key::id;
use crate::pilot::Malformed;
use crate::refusal::{
    CHANTIER_ENDED, PHASE_INVALID, PHASE_NOT_VALIDATED, PHASE_ROLE_REFUSED,
    PHASE_TRANSITION_REFUSED, Refusal,
};
use crate::session::valid_name;

pub const MAX_PHASES: usize = 12;
pub const MAX_ROLES: usize = 8;
pub const MAX_WORD: usize = 32;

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

/// Story, specs, plan, devil's advocate, code, review (A-5).
pub fn builtin() -> Vec<Spec> {
    vec![
        Spec::new("story", &["story-writer"], true),
        Spec::new("specs", &["specificateur", "architecte"], true),
        Spec::new("plan", &["planner"], true),
        Spec::new("da", &["devil-advocate"], true),
        Spec::new("code", &["skeleton", "codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ]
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
    }
    Ok(())
}

/// One history line (append-only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub at: u64,
    pub kind: String,
    pub phase: String,
    pub by: String,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chantier {
    pub phases: Vec<Phase>,
    pub history: Vec<Entry>,
    pub review: String,
    pub end: End,
    pub alert: bool,
}

fn transition(why: impl Into<String>) -> Refusal {
    Refusal::new(PHASE_TRANSITION_REFUSED, "phase", why)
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
            alert: false,
        };
        c.log("created", "", by, now);
        c
    }

    fn log(&mut self, kind: &str, phase: &str, by: &str, at: u64) {
        let (kind, phase, by) = (kind.into(), phase.into(), by.into());
        self.history.push(Entry {
            at,
            kind,
            phase,
            by,
        });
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

    fn validate_at(&mut self, i: usize, by: &str, now: u64) {
        self.phases[i].state = State::Validated;
        let name = self.phases[i].name.clone();
        self.log("validated", &name, by, now);
        if let Some(next) = self.phases.get_mut(i + 1) {
            next.state = State::InProgress;
        }
    }

    fn decision(&self, i: usize) -> Decision {
        let mut options = vec![
            ("validate".to_string(), "Validate".to_string()),
            ("resume".to_string(), "Resume".to_string()),
        ];
        for p in &self.phases[..i] {
            options.push((
                format!("back-{}", p.name),
                format!("Send back to {}", p.name),
            ));
        }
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
        self.live()?;
        let i = self
            .current()
            .filter(|i| self.phases[*i].state == State::ToValidate);
        let i = i.ok_or_else(|| transition("no phase is waiting for a decision"))?;
        let mut n = self.clone();
        match option {
            "validate" => n.validate_at(i, "pilot", now),
            "resume" => {
                n.phases[i].state = State::InProgress;
                let name = n.phases[i].name.clone();
                n.log("resumed", &name, "pilot", now);
            }
            o => match o.strip_prefix("back-") {
                Some(p) if self.phases[..i].iter().any(|x| x.name == p) => {
                    return self.reopen(p, now);
                }
                _ => return Err(transition(format!("unknown option {o}"))),
            },
        }
        Ok(Step {
            next: n,
            open: None,
        })
    }

    /// RG-ST39-1.7: `phase` (validated or current) in progress, every later phase closed.
    pub fn reopen(&self, phase: &str, now: u64) -> Result<Step, Refusal> {
        self.live()?;
        let k = self.phases.iter().position(|p| p.name == phase);
        let k = k.ok_or_else(|| invalid("phase", "unknown phase"))?;
        if k > self.current().unwrap_or(self.phases.len()) {
            return Err(invalid("phase", "not reached yet"));
        }
        let mut n = self.clone();
        n.phases[k].state = State::InProgress;
        n.phases[k + 1..]
            .iter_mut()
            .for_each(|p| p.state = State::Closed);
        n.log("reopened", phase, "pilot", now);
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

    /// The final state; `OutsideCycle` raises the alert and logs `cycle_bypassed`.
    pub fn finish(&self, end: End, by: &str, now: u64) -> Self {
        let mut n = self.clone();
        n.end = end;
        match end {
            End::OutsideCycle => {
                n.alert = true;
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
            .map(|e| json!({"at": e.at, "kind": e.kind, "phase": e.phase, "by": e.by}))
            .collect();
        vec![
            ("phases", Value::Array(phases).to_string()),
            ("history", Value::Array(history).to_string()),
            ("review", self.review.clone()),
            ("end", self.end.as_str().into()),
            (
                "alert",
                if self.alert { "cycle_bypassed" } else { "" }.into(),
            ),
        ]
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
            alert: !t("alert").is_empty(),
        }))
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
    })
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
