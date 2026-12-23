//! Reconciliation of gestures with the forge, pure (ST-34 specs RG-ST34-1 to 6;
//! `.ctdd/stories/ST-34/03_archi.md`). Readings and facts are read by the caller, never here.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::error::ActionError;
use crate::item::{Item, ItemOp, ItemStatus, ItemType, Recipient, StoredStatus};
use crate::merge::{RecordState, Status};
use crate::ports::{ForgeKind, ForgeObject, ForgeState, PortError};
use crate::value::{Value, decode, encode};
use crate::write::RecordId;

/// The only source of V1; third party (RG-20.2 a).
pub const SOURCE_ID: &str = "github";

const QUESTION: &str = "source-already-done-";

/// Settings `sources.max_age`, `sources.budget`, `sources.timeout` (RG-ST34-5.2); times in ms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub max_age: u64,
    pub budget: usize,
    pub timeout: u64,
}

impl Default for Settings {
    /// 120 s, 20 calls, 5 s.
    fn default() -> Self {
        Self {
            max_age: 120_000,
            budget: 20,
            timeout: 5_000,
        }
    }
}

impl Settings {
    /// `read(key)` gives the canonical JSON text of a pilot setting; max age and timeout in
    /// seconds. A missing or invalid value gives the default.
    pub fn from_pilot(read: impl Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str| match read(k).as_deref().and_then(decode) {
            Some(Value::Int(n)) if n > 0 => Some(n as u64),
            _ => None,
        };
        let d = Self::default();
        Self {
            max_age: num("sources.max_age").map_or(d.max_age, |n| n * 1000),
            budget: num("sources.budget").map_or(d.budget, |n| n as usize),
            timeout: num("sources.timeout").map_or(d.timeout, |n| n * 1000),
        }
    }
}

/// A readable object of a gesture: `kind:locator`, version dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cited {
    pub kind: ForgeKind,
    pub locator: String,
}

fn positive(n: &str) -> bool {
    !n.starts_with('0') && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
}

fn name_ok(s: &str) -> bool {
    !s.is_empty() && !s.contains(['/', '#']) && !s.contains(char::is_whitespace)
}

impl Cited {
    /// `Ok(None)`: a kind the forge cannot read (`other`); `Err`: malformed (RG-ST34-1.6).
    pub fn parse(text: &str) -> Result<Option<Self>, String> {
        let bad = || Err(format!("{text:?} is not a valid object"));
        let Some((kind, rest)) = text.split_once(':') else {
            return bad();
        };
        let locator = rest.rsplit_once('@').map_or(rest, |(l, _)| l);
        let kind = match kind {
            "code_review"
                if locator.split_once('#').is_some_and(|(r, n)| {
                    r.split_once('/')
                        .is_some_and(|(o, p)| name_ok(o) && name_ok(p))
                        && positive(n)
                }) =>
            {
                ForgeKind::Review
            }
            "ci_run"
                if matches!(locator.split('/').collect::<Vec<_>>()[..],
                    [o, p, "runs", n] if name_ok(o) && name_ok(p) && positive(n)) =>
            {
                ForgeKind::CiRun
            }
            "other" => return Ok(None),
            _ => return bad(),
        };
        Ok(Some(Self {
            kind,
            locator: locator.to_string(),
        }))
    }

    /// `code_review:owner/repo#1`, the key of a reading.
    pub fn key(&self) -> String {
        let kind = match self.kind {
            ForgeKind::Review => "code_review",
            ForgeKind::CiRun => "ci_run",
        };
        format!("{kind}:{}", self.locator)
    }

    /// Closed at the forge: a review merged or closed; a CI run finished **and passed** (Q2 (b)).
    fn closed(&self, o: &ForgeObject) -> bool {
        match self.kind {
            ForgeKind::Review => o.state != ForgeState::Open,
            ForgeKind::CiRun => o.state == ForgeState::Closed && o.passed,
        }
    }
}

/// What the forge said about one object at `at` ms, stored as `anvil/source/o:<key>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub at: u64,
    pub result: Result<ForgeObject, PortError>,
}

impl Reading {
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        let (state, version, passed, error) = match &self.result {
            Ok(o) => (
                match o.state {
                    ForgeState::Open => "open",
                    ForgeState::Closed => "closed",
                    ForgeState::Merged => "merged",
                },
                o.version,
                o.passed,
                String::new(),
            ),
            Err(PortError::NotFound) => ("", 0, false, "not_found".into()),
            Err(PortError::Unreachable) => ("", 0, false, "unreachable".into()),
            Err(PortError::Failed(m)) => ("", 0, false, format!("failed:{m}")),
        };
        vec![
            ("at", self.at.to_string()),
            ("state", state.into()),
            ("version", version.to_string()),
            ("passed", u8::from(passed).to_string()),
            ("error", error),
        ]
    }

    pub fn from_fields(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let at = get("at")?.parse().ok()?;
        let error = get("error").unwrap_or_default();
        let result = match error.as_str() {
            "" => Ok(ForgeObject {
                state: match get("state")?.as_str() {
                    "open" => ForgeState::Open,
                    "closed" => ForgeState::Closed,
                    "merged" => ForgeState::Merged,
                    _ => return None,
                },
                version: get("version")?.parse().ok()?,
                head: None,
                base: None,
                passed: get("passed").as_deref() == Some("1"),
            }),
            "not_found" => Err(PortError::NotFound),
            "unreachable" => Err(PortError::Unreachable),
            e => Err(PortError::Failed(e.strip_prefix("failed:")?.to_string())),
        };
        Some(Self { at, result })
    }
}

/// Per gesture, stored as `anvil/source/g:<item id>` (RG-ST34-6.1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GestureFact {
    /// Cited objects found closed (or not found) at the forge, other than the main one.
    pub flags: Vec<String>,
    /// Forge version that closed the gesture, when the source did.
    pub closed_by: Option<u64>,
    /// An alert about a done gesture still open at the forge was raised.
    pub noted: bool,
    /// The pilot suspects the gesture done (Q3 (c)).
    pub suspected: bool,
}

impl GestureFact {
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        let flag = |b: bool| u8::from(b).to_string();
        let flags = Value::List(self.flags.iter().map(|f| Value::Str(f.clone())).collect());
        vec![
            ("flags", encode(&flags)),
            (
                "closed_by",
                self.closed_by.map(|v| v.to_string()).unwrap_or_default(),
            ),
            ("noted", flag(self.noted)),
            ("suspected", flag(self.suspected)),
        ]
    }

    pub fn from_fields(get: impl Fn(&str) -> Option<String>) -> Self {
        let flags = match get("flags").as_deref().and_then(decode) {
            Some(Value::List(l)) => l
                .into_iter()
                .filter_map(|v| match v {
                    Value::Str(s) => Some(s),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        Self {
            flags,
            closed_by: get("closed_by").and_then(|v| v.parse().ok()),
            noted: get("noted").as_deref() == Some("1"),
            suspected: get("suspected").as_deref() == Some("1"),
        }
    }
}

/// Everything stored in `anvil/source`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub readings: BTreeMap<String, Reading>,
    pub gestures: BTreeMap<String, GestureFact>,
}

impl Facts {
    /// From the records of category `source`; an undecodable one is ignored.
    pub fn decode(records: &[(RecordId, RecordState)]) -> Self {
        let mut facts = Self::default();
        for (r, st) in records
            .iter()
            .filter(|(_, st)| st.status == Status::Present)
        {
            if let Some(key) = r.id.strip_prefix("o:") {
                if let Some(x) = Reading::from_fields(|k| st.text(k)) {
                    facts.readings.insert(key.into(), x);
                }
            } else if let Some(id) = r.id.strip_prefix("g:") {
                facts
                    .gestures
                    .insert(id.into(), GestureFact::from_fields(|k| st.text(k)));
            }
        }
        facts
    }
}

/// A gesture's citations, from `origin_object` and the agents extension (RG-ST34-D-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    pub item: String,
    pub main: Option<String>,
    pub others: Vec<String>,
    /// Form `authorize`.
    pub authorize: bool,
    /// The executor took it (absent until ST-37).
    pub taken: bool,
}

/// What a run decides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// Status changes, to apply as `Module("agents")`.
    pub ops: Vec<ItemOp>,
    /// New facts, only the gestures whose fact changes.
    pub facts: BTreeMap<String, GestureFact>,
    /// One line each, to deposit as signals.
    pub alerts: Vec<String>,
    /// Items with a malformed citation, skipped (RG-ST34-1.6).
    pub invalid: Vec<String>,
}

fn set(id: &str, to: StoredStatus) -> ItemOp {
    ItemOp::SetStatus { id: id.into(), to }
}

/// Parsed citations of one gesture: `(main, others)`.
type Parsed = (Option<Cited>, Vec<Cited>);

fn parse_cite(c: &Citation) -> Result<Parsed, String> {
    let main = match &c.main {
        Some(t) => Cited::parse(t)?,
        None => None,
    };
    let others = c
        .others
        .iter()
        .map(|t| Cited::parse(t))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((main, others.into_iter().flatten().collect()))
}

/// RG-ST34-1.1 to 1.6, 2.1. `third_party`: the source is not written by an agent (INV-ST34-1).
pub fn reconcile_source(
    third_party: bool,
    items: &[Item],
    cites: &[Citation],
    facts: &Facts,
    _s: &Settings,
) -> Plan {
    let mut plan = Plan::default();
    for c in cites {
        let Some(item) = items.iter().find(|i| i.id == c.item) else {
            continue;
        };
        let Ok((main, others)) = parse_cite(c) else {
            plan.invalid.push(c.item.clone());
            continue;
        };
        let old = facts.gestures.get(&c.item).cloned().unwrap_or_default();
        let mut new = old.clone();
        let reading = |x: &Cited| facts.readings.get(&x.key()).map(|r| &r.result);
        let title = &item.title;
        match item.stored {
            StoredStatus::Active => {
                let mut flags = Vec::new();
                let main_reading = main.as_ref().and_then(reading);
                match (&main, main_reading) {
                    (Some(m), Some(Ok(o))) if m.closed(o) => {
                        if item.recipient == Recipient::Pilot && !third_party {
                            plan.ops.push(set(&item.id, StoredStatus::Deleted));
                            plan.alerts.push(format!("{title}: withdrawn by the agent"));
                        } else {
                            plan.ops.push(set(&item.id, StoredStatus::Done));
                            new.closed_by = Some(o.version);
                            if c.authorize && !c.taken {
                                plan.alerts
                                    .push(format!("{title}: done outside the executor"));
                            }
                        }
                    }
                    (Some(m), Some(Err(PortError::NotFound))) => flags.push(m.key()),
                    _ => {}
                }
                if !plan
                    .ops
                    .iter()
                    .any(|o| matches!(o, ItemOp::SetStatus { id, .. } if id == &item.id))
                {
                    for x in &others {
                        match reading(x) {
                            Some(Ok(o)) if x.closed(o) => flags.push(x.key()),
                            Some(Ok(_) | Err(PortError::NotFound)) => {}
                            _ if old.flags.contains(&x.key()) => flags.push(x.key()),
                            _ => {}
                        }
                    }
                    new.flags = flags;
                } else {
                    new.flags = Vec::new();
                }
            }
            StoredStatus::Done => {
                new.flags = Vec::new();
                let open = main
                    .as_ref()
                    .and_then(reading)
                    .and_then(|r| r.as_ref().ok());
                if old.closed_by.is_some() && open.is_some_and(|o| o.state == ForgeState::Open) {
                    plan.ops.push(set(&item.id, StoredStatus::Active));
                    plan.alerts.push(format!("{title}: reopened at the forge"));
                    new.closed_by = None;
                    new.noted = false;
                } else if old.closed_by.is_none()
                    && !old.noted
                    && open.is_some_and(|o| o.state == ForgeState::Open)
                {
                    plan.alerts
                        .push(format!("{title}: done here but still open at the forge"));
                    new.noted = true;
                }
            }
            StoredStatus::Deleted => continue,
        }
        if new != old {
            plan.facts.insert(c.item.clone(), new);
        }
    }
    plan
}

/// Derived status of a gesture (RG-ST34-4.1): unknown if verifiable and its main object has
/// no reading, a failed one, or one older than `max_age`. Never stored.
pub fn gesture_status(
    item: &Item,
    main: Option<&str>,
    facts: &Facts,
    now: u64,
    s: &Settings,
) -> ItemStatus {
    let stored = ItemStatus::Stored(item.stored);
    let Some(Ok(Some(m))) = main.map(Cited::parse) else {
        return stored;
    };
    if item.stored != StoredStatus::Active {
        return stored;
    }
    match facts.readings.get(&m.key()) {
        Some(r)
            if !matches!(r.result, Err(PortError::Unreachable | PortError::Failed(_)))
                && now.saturating_sub(r.at) <= s.max_age =>
        {
            stored
        }
        _ => ItemStatus::Unknown,
    }
}

/// A closed cited object keeps the gesture from being current (RG-ST34-2.2, INV-ST34-4).
pub fn flagged(facts: &Facts, item: &str) -> bool {
    facts
        .gestures
        .get(item)
        .is_some_and(|g| !g.flags.is_empty())
}

/// Reading state of the pile (RG-ST34-4.2, 5.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Freshness {
    pub verifiable: usize,
    pub unknown: usize,
    /// Age in ms of the oldest reading; `None` when none was ever made.
    pub age: Option<u64>,
    /// Some verifiable active gesture has a reading older than `max_age` (or none).
    pub due: bool,
}

pub fn freshness(
    items: &[Item],
    cites: &[Citation],
    facts: &Facts,
    now: u64,
    s: &Settings,
) -> Freshness {
    let mut f = Freshness {
        verifiable: 0,
        unknown: 0,
        age: None,
        due: false,
    };
    let mut oldest: Option<u64> = None;
    for c in cites {
        let Some(item) = items.iter().find(|i| i.id == c.item) else {
            continue;
        };
        let Some(Ok(Some(m))) = c.main.as_deref().map(Cited::parse) else {
            continue;
        };
        if item.stored != StoredStatus::Active {
            continue;
        }
        f.verifiable += 1;
        let r = facts.readings.get(&m.key());
        f.due |= r.is_none_or(|r| now.saturating_sub(r.at) > s.max_age);
        if let Some(r) = r {
            oldest = Some(oldest.map_or(r.at, |o| o.min(r.at)));
        }
        if gesture_status(item, c.main.as_deref(), facts, now, s) == ItemStatus::Unknown {
            f.unknown += 1;
        }
    }
    f.age = oldest.map(|at| now.saturating_sub(at));
    f
}

/// Active pilot-addressed gestures the pilot suspects done (RG-ST34-3.1, Q3 (c)).
pub fn candidates<'a>(items: &'a [Item], facts: &Facts) -> Vec<&'a Item> {
    items
        .iter()
        .filter(|i| {
            i.stored == StoredStatus::Active
                && i.recipient == Recipient::Pilot
                && facts.gestures.get(&i.id).is_some_and(|g| g.suspected)
        })
        .collect()
}

/// The open question, or the id the next one takes.
fn question_slot(items: &[Item]) -> (String, bool) {
    let mut n = 0;
    loop {
        let id = format!("{QUESTION}{n}");
        match items.iter().find(|i| i.id == id) {
            None => return (id, false),
            Some(i) if i.stored == StoredStatus::Active => return (id, true),
            Some(_) => n += 1,
        }
    }
}

/// The one question over all candidates: create, update or retire (RG-ST34-3.1, INV-ST34-5).
/// Empty when it is already right.
pub fn question_ops(items: &[Item], facts: &Facts) -> Vec<ItemOp> {
    let cands = candidates(items, facts);
    let (id, open) = question_slot(items);
    if cands.is_empty() {
        return if open {
            alloc::vec![set(&id, StoredStatus::Deleted)]
        } else {
            Vec::new()
        };
    }
    let titles: Vec<&str> = cands.iter().map(|i| i.title.as_str()).collect();
    let title = format!("Already done? {}: {}", cands.len(), titles.join("; "));
    if !open {
        return alloc::vec![ItemOp::Create {
            id: Some(id),
            kind: ItemType::PendingDecision,
            title,
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: alloc::vec![
                ("all_done".into(), "All of them are done".into()),
                ("none".into(), "None of them".into()),
            ],
        }];
    }
    if items.iter().any(|i| i.id == id && i.title == title) {
        return Vec::new();
    }
    alloc::vec![ItemOp::Update {
        id,
        title: Some(title),
        kind: None,
        due: None,
    }]
}

/// Ops and fact changes of the pilot's answer `all_done` or `none` (RG-ST34-3.2); the ops are
/// applied as the pilot.
pub fn answer(
    option: &str,
    items: &[Item],
    facts: &Facts,
) -> Result<(Vec<ItemOp>, BTreeMap<String, GestureFact>), ActionError> {
    if !matches!(option, "all_done" | "none") {
        return Err(ActionError::refusal(
            "option_invalid",
            format!("{option:?} is not all_done or none"),
        ));
    }
    let cands = candidates(items, facts);
    let mut ops = Vec::new();
    if option == "all_done" {
        ops.extend(cands.iter().map(|i| set(&i.id, StoredStatus::Done)));
    }
    let (q, open) = question_slot(items);
    if open {
        ops.push(set(&q, StoredStatus::Done));
    }
    let cleared = cands
        .iter()
        .map(|i| {
            let fact = GestureFact {
                suspected: false,
                ..facts.gestures[&i.id].clone()
            };
            (i.id.clone(), fact)
        })
        .collect();
    Ok((ops, cleared))
}
