//! Reconciliation of gestures with the forge, pure (ST-34 specs RG-ST34-1 to 6;
//! `.ctdd/stories/ST-34/03_archi.md`). Readings and facts are read by the caller, never here.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::error::ActionError;
use crate::item::{Item, ItemOp, ItemStatus};
use crate::merge::RecordState;
use crate::ports::{ForgeKind, ForgeObject, PortError};
use crate::write::RecordId;

/// The only source of V1; third party (RG-20.2 a).
pub const SOURCE_ID: &str = "github";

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
        todo!("T-1: Settings::default, RG-ST34-5.2")
    }
}

impl Settings {
    /// `read(key)` gives the canonical JSON text of a pilot setting; max age and timeout in
    /// seconds. A missing or invalid value gives the default.
    pub fn from_pilot(_read: impl Fn(&str) -> Option<String>) -> Self {
        todo!("T-1: Settings::from_pilot, RG-ST34-5.2")
    }
}

/// A readable object of a gesture: `kind:locator`, version dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cited {
    pub kind: ForgeKind,
    pub locator: String,
}

impl Cited {
    /// `Ok(None)`: a kind the forge cannot read (`other`); `Err`: malformed (RG-ST34-1.6).
    pub fn parse(_text: &str) -> Result<Option<Self>, String> {
        todo!("T-1: Cited::parse, RG-ST34-1.6")
    }

    /// `code_review:owner/repo#1`, the key of a reading.
    pub fn key(&self) -> String {
        todo!("T-1: Cited::key, RG-ST34-1.3")
    }
}

/// What the forge said about one object at `at` ms, stored as `arbitre/source/o:<key>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub at: u64,
    pub result: Result<ForgeObject, PortError>,
}

impl Reading {
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        todo!("T-1: Reading::fields, RG-ST34-6.1")
    }

    pub fn from_fields(_get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        todo!("T-1: Reading::from_fields, RG-ST34-6.1")
    }
}

/// Per gesture, stored as `arbitre/source/g:<item id>` (RG-ST34-6.1).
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
        todo!("T-1: GestureFact::fields, RG-ST34-6.1")
    }

    pub fn from_fields(_get: impl Fn(&str) -> Option<String>) -> Self {
        todo!("T-1: GestureFact::from_fields, RG-ST34-6.1")
    }
}

/// Everything stored in `arbitre/source`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub readings: BTreeMap<String, Reading>,
    pub gestures: BTreeMap<String, GestureFact>,
}

impl Facts {
    /// From the records of category `source`; an undecodable one is ignored.
    pub fn decode(_records: &[(RecordId, RecordState)]) -> Self {
        todo!("T-1: Facts::decode, RG-ST34-6.1")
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

/// RG-ST34-1.1 to 1.6, 2.1. `third_party`: the source is not written by an agent (INV-ST34-1).
pub fn reconcile_source(
    _third_party: bool,
    _items: &[Item],
    _cites: &[Citation],
    _facts: &Facts,
    _s: &Settings,
) -> Plan {
    todo!("T-1: reconcile_source, RG-ST34-1.1 to 1.6, 2.1, INV-ST34-1 to 3")
}

/// Derived status of a gesture (RG-ST34-4.1): unknown if verifiable and its main object has
/// no reading, a failed one, or one older than `max_age`. Never stored.
pub fn gesture_status(
    _item: &Item,
    _main: Option<&str>,
    _facts: &Facts,
    _now: u64,
    _s: &Settings,
) -> ItemStatus {
    todo!("T-2: gesture_status, RG-ST34-4.1, INV-ST34-6")
}

/// A closed cited object keeps the gesture from being current (RG-ST34-2.2, INV-ST34-4).
pub fn flagged(_facts: &Facts, _item: &str) -> bool {
    todo!("T-2: flagged, RG-ST34-2.2")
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
    _items: &[Item],
    _cites: &[Citation],
    _facts: &Facts,
    _now: u64,
    _s: &Settings,
) -> Freshness {
    todo!("T-2: freshness, RG-ST34-4.2, 5.1, INV-ST34-7")
}

/// Active pilot-addressed gestures the pilot suspects done (RG-ST34-3.1, Q3 (c)).
pub fn candidates<'a>(_items: &'a [Item], _facts: &Facts) -> Vec<&'a Item> {
    todo!("T-2: candidates, RG-ST34-3.1")
}

/// The one question over all candidates: create, update or retire (RG-ST34-3.1, INV-ST34-5).
/// Empty when it is already right.
pub fn question_ops(_items: &[Item], _facts: &Facts) -> Vec<ItemOp> {
    todo!("T-2: question_ops, RG-ST34-3.1, INV-ST34-5")
}

/// Ops and fact changes of the pilot's answer `all_done` or `none` (RG-ST34-3.2); the ops are
/// applied as the pilot.
pub fn answer(
    _option: &str,
    _items: &[Item],
    _facts: &Facts,
) -> Result<(Vec<ItemOp>, BTreeMap<String, GestureFact>), ActionError> {
    todo!("T-2: answer, RG-ST34-3.2")
}
