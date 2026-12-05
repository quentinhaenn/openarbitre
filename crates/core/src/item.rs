//! Items and edges: shape, validation, closing rule, derived status, planned ops
//! (ST-A1 specs RG-STA1-1 to 7; `.ctdd/stories/ST-A1/03_archi.md`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::clock::Clock;
use crate::error::ActionError;
use crate::hlc::Stamp;
use crate::merge::RecordState;
use crate::store::{ApplyError, LocalChange, Store, StoreError};
use crate::write::{Author, Change, RecordId, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Gesture,
    PendingDecision,
    DatedCommitment,
    Knowledge,
}

impl ItemType {
    /// Stored name: `gesture`, `pending_decision`, `dated_commitment`, `knowledge`.
    pub fn as_str(self) -> &'static str {
        todo!("T-2: ItemType::as_str, RG-STA1-1.1")
    }

    pub fn parse(_s: &str) -> Option<Self> {
        todo!("T-2: ItemType::parse, RG-STA1-1.1")
    }
}

/// The only status ever written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredStatus {
    Active,
    Done,
    Deleted,
}

impl StoredStatus {
    /// `active`, `done`, `deleted`.
    pub fn as_str(self) -> &'static str {
        todo!("T-2: StoredStatus::as_str, RG-STA1-1.1")
    }

    pub fn parse(_s: &str) -> Option<Self> {
        todo!("T-2: StoredStatus::parse, RG-STA1-1.1")
    }
}

/// Derived status; `Unknown` is never stored (RG-STA1-4.1). `Status` is the merge projection's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Stored(StoredStatus),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recipient {
    Pilot,
    Agent,
}

impl Recipient {
    /// `pilot`, `agent`.
    pub fn as_str(self) -> &'static str {
        todo!("T-2: Recipient::as_str, RG-STA1-1.1")
    }

    pub fn parse(_s: &str) -> Option<Self> {
        todo!("T-2: Recipient::parse, RG-STA1-1.1")
    }
}

/// Stored as `<module id>`, `user`, `arbitre` or `source:<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Creator {
    Module(String),
    User,
    Foundation,
    Source(String),
}

impl Creator {
    pub fn as_text(&self) -> String {
        todo!("T-2: Creator::as_text, RG-STA1-1.1")
    }

    pub fn parse(_s: &str) -> Option<Self> {
        todo!("T-2: Creator::parse, RG-STA1-1.1")
    }
}

/// Who asks for an item operation; never stored, given by whoever holds the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor<'a> {
    Module(&'a str),
    Source(&'a str),
    Pilot,
    Foundation,
}

impl Actor<'_> {
    /// `retired_by` text: `module:<id>`, `source:<id>`, `pilot`, `arbitre`.
    pub fn as_text(&self) -> String {
        todo!("T-4: Actor::as_text, RG-STA1-5.2")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    /// Stamp of the record's creation (creator field), `(created, id)` is the list order.
    pub created: Stamp,
    /// Module that created this item on behalf of the user (RG-STA1-6.2).
    pub via: Option<String>,
    pub title: String,
    pub kind: ItemType,
    pub stored: StoredStatus,
    pub creator: Creator,
    pub origin_object: Option<String>,
    pub recipient: Recipient,
    pub parent: Option<String>,
    pub due: Option<String>,
    /// `(key, label)` of a decision's options (Q1 (a)).
    pub options: Vec<(String, String)>,
    pub chosen: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// `encode([name, from, to])`.
    pub id: String,
    pub name: String,
    pub from: String,
    pub to: String,
    pub retired: bool,
    pub retired_by: Option<String>,
}

/// A stored record that does not decode (RG-STA1-1.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadRecord {
    pub record: RecordId,
    pub reason: String,
}

/// Read state of one source, given by the caller (RG-STA1-4.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFreshness {
    pub last_ok: Option<u64>,
    pub last_attempt_failed: bool,
    pub max_age: u64,
    pub removed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemOp {
    Create {
        id: Option<String>,
        kind: ItemType,
        title: String,
        recipient: Recipient,
        origin_object: Option<String>,
        parent: Option<String>,
        due: Option<String>,
        on_behalf_of_user: bool,
        options: Vec<(String, String)>,
    },
    SetStatus {
        id: String,
        to: StoredStatus,
    },
    /// `due: Some(None)` clears the due date.
    Update {
        id: String,
        title: Option<String>,
        kind: Option<ItemType>,
        due: Option<Option<String>>,
    },
    SetRecipient {
        id: String,
        to: Recipient,
    },
    SetParent {
        id: String,
        parent: Option<String>,
    },
    AddEdge {
        name: String,
        from: String,
        to: String,
    },
    RetireEdge {
        id: String,
    },
    RestoreEdge {
        id: String,
    },
    Choose {
        id: String,
        option: String,
    },
}

/// Failure of `apply_items`: an op refused, or the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemApplyError {
    Refused(ActionError),
    Apply(ApplyError),
}

impl From<ApplyError> for ItemApplyError {
    fn from(e: ApplyError) -> Self {
        Self::Apply(e)
    }
}

impl From<StoreError> for ItemApplyError {
    fn from(e: StoreError) -> Self {
        Self::Apply(e.into())
    }
}

impl From<ActionError> for ItemApplyError {
    fn from(e: ActionError) -> Self {
        Self::Refused(e)
    }
}

/// `type ≠ knowledge` (RG-STA1-1.4).
pub fn is_work(_item: &Item) -> bool {
    todo!("T-2: is_work, RG-STA1-1.4")
}

/// Refusal `item_invalid` if `item` breaks RG-STA1-1.1 (title, dated commitment without due).
pub fn valid(_item: &Item) -> Result<(), ActionError> {
    todo!("T-2: valid, RG-STA1-1.1")
}

/// Derived status of `item` at `now` ms (RG-STA1-4.1). Total.
pub fn status(_item: &Item, _fresh: Option<&SourceFreshness>, _now: u64) -> ItemStatus {
    todo!("T-2: status, RG-STA1-4.1")
}

/// Closing rule (RG-STA1-6.1).
pub fn may_set_status(_item: &Item, _actor: Actor<'_>) -> bool {
    todo!("T-2: may_set_status, RG-STA1-6.1")
}

/// Edit rule for fields other than status (RG-STA1-6.2).
pub fn may_edit(_item: &Item, _actor: Actor<'_>) -> bool {
    todo!("T-2: may_edit, RG-STA1-6.2")
}

/// Items of `arbitre/item` records, `(created, id)` order; undecodable ones in the second list.
pub fn decode_items(_records: &[(RecordId, RecordState)]) -> (Vec<Item>, Vec<BadRecord>) {
    todo!("T-2: decode_items, RG-STA1-1.6, 1.9")
}

/// Edges of `arbitre/edge` records, by id; undecodable ones in the second list.
pub fn decode_edges(_records: &[(RecordId, RecordState)]) -> (Vec<Edge>, Vec<BadRecord>) {
    todo!("T-2: decode_edges, RG-STA1-1.6")
}

/// Edge id: `encode([name, from, to])`.
pub fn edge_id(_name: &str, _from: &str, _to: &str) -> String {
    todo!("T-4: edge_id, RG-STA1-2.4")
}

/// Validates `ops` in order against a working copy and returns the changes to write.
///
/// `seed` makes generated ids stable (RG-STA1-1.8); `build` is the module ids a creator may be.
pub fn plan_ops(
    _items: &[Item],
    _edges: &[Edge],
    _actor: Actor<'_>,
    _ops: &[ItemOp],
    _build: &[&str],
    _seed: &str,
) -> Result<Vec<(RecordId, Change)>, ActionError> {
    todo!("T-4: plan_ops, RG-STA1-1.2, 1.5, 1.7, 2.3, 2.4, 3.1, 5.2, 6.1, 6.2")
}

pub async fn read_items<S: Store>(_store: &S) -> Result<(Vec<Item>, Vec<BadRecord>), StoreError> {
    todo!("T-4: read_items, RG-STA1-7.2")
}

pub async fn read_edges<S: Store>(_store: &S) -> Result<(Vec<Edge>, Vec<BadRecord>), StoreError> {
    todo!("T-4: read_edges, RG-STA1-7.2")
}

/// Reads items and edges, plans `ops`, then applies `own` and the item changes in **one**
/// `apply_local` (RG-STA1-7.1). Any op refused: nothing written.
pub async fn apply_items<S: Store>(
    _store: &S,
    _clock: &dyn Clock,
    _author: Author,
    _actor: Actor<'_>,
    _own: Vec<LocalChange>,
    _ops: &[ItemOp],
    _build: &[&str],
) -> Result<Vec<Write>, ItemApplyError> {
    todo!("T-4: apply_items, RG-STA1-7.1")
}
