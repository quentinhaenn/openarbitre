//! Pure rules of the planning extension: defaults, edit checks, overdue, id resolution, output
//! object (ST-05 specs RG-ST05-2 to 4, 7).

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{ActionError, Change, Item, ItemOp, ItemType, RecordState, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    High,
    Normal,
    Low,
}

impl Priority {
    /// Input and output word: `high`, `normal`, `low`.
    pub fn word(self) -> &'static str {
        todo!("T-2: RG-ST05-3.1")
    }

    pub fn from_word(_w: &str) -> Option<Self> {
        todo!("T-2: RG-ST05-3.1")
    }

    /// Stored number: 0, 1, 2.
    pub fn number(self) -> i64 {
        todo!("T-2: RG-ST05-3.1")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Proposed,
    Fixed,
}

/// The four fields of `plan/item/<item id>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extension {
    pub priority: Priority,
    /// Minutes, 1 to 2400.
    pub duration: u32,
    pub origin: Origin,
    pub urgent: bool,
}

/// Proposed duration of a type: 30, 15, 60 (RG-ST05-2.2).
pub fn default_duration(_kind: ItemType) -> u32 {
    todo!("T-2: RG-ST05-2.2")
}

/// Short type name of the surfaces (`gesture`, `decision`, `commitment`) to the foundation's.
pub fn kind_from_word(_w: &str) -> Option<ItemType> {
    todo!("T-2: RG-ST05-1.1")
}

pub fn kind_word(_k: ItemType) -> &'static str {
    todo!("T-2: RG-ST05-1.1")
}

impl Extension {
    /// Defaults for an item of type `kind`: normal, `default_duration`, proposed, not urgent.
    pub fn default_for(_kind: ItemType) -> Self {
        todo!("T-2: RG-ST05-7.5")
    }

    /// Decodes a stored record; `Err((problem id, message))` for the first bad field
    /// (`bad_priority`, `bad_duration`, `bad_origin`, `bad_urgent`). Missing fields take the
    /// defaults of `kind`.
    pub fn decode(_st: &RecordState, _kind: ItemType) -> Result<Self, (&'static str, String)> {
        todo!("T-2: RG-ST05-G.2")
    }

    /// The four `(field, value)` changes, always all four (P-5).
    pub fn changes(&self) -> Vec<(String, Change)> {
        todo!("T-2: RG-ST05-1.1")
    }
}

/// What `plan.edit` asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Edit {
    pub title: Option<String>,
    pub kind: Option<ItemType>,
    pub due: Option<String>,
    pub remove_due: bool,
    pub priority: Option<Priority>,
    pub urgent: Option<bool>,
    pub minutes: Option<u32>,
}

/// Checks `edit` on `item` (extension `ext`, creator rules as `plan`): the new extension and the
/// foundation op, if title, type or due change. Refusals: `nothing_to_change`,
/// `conflicting_options`, `finished`, `not_creator`, `empty_title`, `due_required`.
pub fn check_edit(
    _item: &Item,
    _ext: Extension,
    _edit: &Edit,
) -> Result<(Extension, Option<ItemOp>), ActionError> {
    todo!("T-2: RG-ST05-4.1 to 4.5")
}

/// `due < today` for an active item (`YYYY-MM-DD` strings compare as dates).
pub fn overdue(_due: Option<&str>, _active: bool, _today: &str) -> bool {
    todo!("T-2: RG-ST05-7.2")
}

/// The pilot work item `prefix` names among `items` (stored status other than deleted):
/// `not_found` or `ambiguous_id` (data `candidates`, sorted by id).
pub fn resolve<'a>(_prefix: &str, _items: &'a [Item]) -> Result<&'a Item, ActionError> {
    todo!("T-2: RG-ST05-7.4")
}

/// The output object of an item; `due`, `overdue`, `urgent` only when they carry a value.
pub fn to_value(_item: &Item, _ext: Extension, _today: &str, _with_status: bool) -> Value {
    todo!("T-2: RG-ST05-1.3, 2.4, 7.1, 7.3")
}
