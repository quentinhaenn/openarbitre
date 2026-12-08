//! Pure rules of the planning extension: defaults, edit checks, overdue, id resolution, output
//! object (ST-05 specs RG-ST05-2 to 4, 7).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{
    ActionError, Actor, Change, Item, ItemOp, ItemType, RecordState, StoredStatus, Value, may_edit,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    High,
    Normal,
    Low,
}

impl Priority {
    /// Input and output word: `high`, `normal`, `low`.
    pub fn word(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Normal => "normal",
            Self::Low => "low",
        }
    }

    pub fn from_word(w: &str) -> Option<Self> {
        [Self::High, Self::Normal, Self::Low]
            .into_iter()
            .find(|p| p.word() == w)
    }

    /// Stored number: 0, 1, 2.
    pub fn number(self) -> i64 {
        self as i64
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
pub fn default_duration(kind: ItemType) -> u32 {
    match kind {
        ItemType::PendingDecision => 15,
        ItemType::DatedCommitment => 60,
        _ => 30,
    }
}

/// Short type name of the surfaces (`gesture`, `decision`, `commitment`) to the foundation's.
pub fn kind_from_word(w: &str) -> Option<ItemType> {
    [
        ItemType::Gesture,
        ItemType::PendingDecision,
        ItemType::DatedCommitment,
    ]
    .into_iter()
    .find(|k| kind_word(*k) == w)
}

pub fn kind_word(k: ItemType) -> &'static str {
    match k {
        ItemType::Gesture => "gesture",
        ItemType::PendingDecision => "decision",
        ItemType::DatedCommitment => "commitment",
        ItemType::Knowledge => "knowledge",
    }
}

impl Extension {
    /// Defaults for an item of type `kind`: normal, `default_duration`, proposed, not urgent.
    pub fn default_for(kind: ItemType) -> Self {
        Self {
            priority: Priority::Normal,
            duration: default_duration(kind),
            origin: Origin::Proposed,
            urgent: false,
        }
    }

    /// Decodes a stored record; `Err((problem id, message))` for the first bad field
    /// (`bad_priority`, `bad_duration`, `bad_origin`, `bad_urgent`). Missing fields take the
    /// defaults of `kind`.
    pub fn decode(st: &RecordState, kind: ItemType) -> Result<Self, (&'static str, String)> {
        let mut e = Self::default_for(kind);
        let bad = |id, f: &str, v: String| Err((id, format!("{f}: {v}")));
        if let Some(v) = st.text("priority") {
            match v.parse::<i64>().ok().and_then(|n| {
                [Priority::High, Priority::Normal, Priority::Low]
                    .into_iter()
                    .find(|p| p.number() == n)
            }) {
                Some(p) => e.priority = p,
                None => return bad("bad_priority", "priority", v),
            }
        }
        if let Some(v) = st.text("duration") {
            match v.parse::<u32>() {
                Ok(d @ 1..=2400) => e.duration = d,
                _ => return bad("bad_duration", "duration", v),
            }
        }
        if let Some(v) = st.text("duration_origin") {
            e.origin = match v.as_str() {
                "\"proposed\"" => Origin::Proposed,
                "\"fixed\"" => Origin::Fixed,
                _ => return bad("bad_origin", "duration_origin", v),
            };
        }
        if let Some(v) = st.text("urgent") {
            e.urgent = match v.as_str() {
                "true" => true,
                "false" => false,
                _ => return bad("bad_urgent", "urgent", v),
            };
        }
        Ok(e)
    }

    /// The four `(field, value)` changes, always all four (P-5).
    pub fn changes(&self) -> Vec<(String, Change)> {
        let origin = match self.origin {
            Origin::Proposed => "\"proposed\"",
            Origin::Fixed => "\"fixed\"",
        };
        [
            ("priority", self.priority.number().to_string()),
            ("duration", self.duration.to_string()),
            ("duration_origin", origin.to_string()),
            ("urgent", self.urgent.to_string()),
        ]
        .map(|(f, v)| (f.to_string(), Change::field(f, v.as_bytes())))
        .into()
    }
}

/// The rank key of `plan/item/<id>`: `None` when absent. Stored as a JSON string of `a`-`z`,
/// never ending in `a` (ST-06 RG-ST06-1.1); `Err(stored text)` when it does not decode.
pub fn rank_of(st: &RecordState) -> Result<Option<String>, String> {
    let Some(v) = st.text("rank") else {
        return Ok(None);
    };
    match v.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some(k)
            if !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase()) && !k.ends_with('a') =>
        {
            Ok(Some(k.to_string()))
        }
        _ => Err(v),
    }
}

/// The change that stores `rank`.
pub fn rank_change(rank: &str) -> Change {
    Change::field("rank", format!("\"{rank}\"").as_bytes())
}

/// The planned day of `plan/item/<id>`: `None` when absent or empty. Stored as a JSON string
/// `YYYY-MM-DD` (ST-59 RG-ST59-1); `Err(stored text)` when it does not decode.
pub fn planned_of(st: &RecordState) -> Result<Option<String>, String> {
    let Some(v) = st.text("planned_day") else {
        return Ok(None);
    };
    match v.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some("") => Ok(None),
        Some(d) if crate::day::valid_date(d) => Ok(Some(d.to_string())),
        _ => Err(v),
    }
}

/// The change that stores the planned day, or clears it (`None`).
pub fn planned_change(day: Option<&str>) -> Change {
    Change::field(
        "planned_day",
        format!("\"{}\"", day.unwrap_or("")).as_bytes(),
    )
}

/// The project name of `plan/item/<id>` as stored (a JSON string): `None` when absent, empty or
/// undecodable. Opaque text, matched exactly (ST-101).
pub fn project_of(st: &RecordState) -> Option<String> {
    let v = st.text("project")?;
    let t = v.strip_prefix('"')?.strip_suffix('"')?;
    (!t.is_empty()).then(|| t.to_string())
}

/// The change that stores the project, or clears it (`None`). `name` is valid.
pub fn project_change(name: Option<&str>) -> Change {
    Change::field("project", format!("\"{}\"", name.unwrap_or("")).as_bytes())
}

/// A project name: 1 to 64 characters, not blank, no control character (as the agents module).
pub fn valid_project(s: &str) -> bool {
    let n = s.chars().count();
    (1..=64).contains(&n) && !s.trim().is_empty() && !s.chars().any(char::is_control)
}

/// A public subject: 1 to 40 letters, digits, spaces or `- _ . , & / ( ) ' +`, no edge space (ST-14).
pub fn valid_subject(s: &str) -> bool {
    let n = s.chars().count();
    (1..=40).contains(&n)
        && s.trim() == s
        && s.chars()
            .all(|c| c.is_alphanumeric() || " -_.,&/()'+".contains(c))
}

/// The public subject of `plan/item/<id>` as stored (a JSON string): `None` when absent, empty
/// or undecodable. Not validated: see `Pile::public`.
pub fn public_of(st: &RecordState) -> Option<String> {
    let v = st.text("public_subject")?;
    let t = v.strip_prefix('"')?.strip_suffix('"')?;
    (!t.is_empty()).then(|| t.to_string())
}

/// The change that stores the public subject, or clears it (`None`). `subject` is valid.
pub fn public_change(subject: Option<&str>) -> Change {
    Change::field(
        "public_subject",
        format!("\"{}\"", subject.unwrap_or("")).as_bytes(),
    )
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
    pub planned: Option<String>,
    pub remove_planned: bool,
    pub public: Option<String>,
    pub remove_public: bool,
    pub project: Option<String>,
    pub remove_project: bool,
}

/// Refusal `not_creator`, naming the creator.
pub fn not_creator(item: &Item) -> ActionError {
    ActionError::refusal(
        "not_creator",
        format!(
            "this item was created by {}: act on it from there",
            item.creator.as_text()
        ),
    )
}

/// Checks `edit` on `item` (extension `ext`, creator rules as `plan`): the new extension and the
/// foundation op, if title, type or due change. Refusals: `nothing_to_change`,
/// `conflicting_options`, `finished`, `not_creator`, `empty_title`, `due_required`.
pub fn check_edit(
    item: &Item,
    ext: Extension,
    edit: &Edit,
) -> Result<(Extension, Option<ItemOp>), ActionError> {
    let refuse = |id, m: &str| Err(ActionError::refusal(id, m));
    if *edit == Edit::default() {
        return refuse(
            "nothing_to_change",
            "nothing to change: give at least one of --title, --type, --due, --remove-due, --priority, --urgent, --minutes, --planned, --remove-planned, --public, --remove-public, --project, --remove-project",
        );
    }
    if edit.planned.is_some() && edit.remove_planned {
        return refuse(
            "conflicting_options",
            "--planned and --remove-planned exclude each other",
        );
    }
    if edit.public.is_some() && edit.remove_public {
        return refuse(
            "conflicting_options",
            "--public and --remove-public exclude each other",
        );
    }
    if edit.project.is_some() && edit.remove_project {
        return refuse(
            "conflicting_options",
            "--project and --remove-project exclude each other",
        );
    }
    if edit.project.as_deref().is_some_and(|p| !valid_project(p)) {
        return refuse(
            "project_invalid",
            "project: 1 to 64 characters, no control character",
        );
    }
    if edit.public.as_deref().is_some_and(|p| !valid_subject(p)) {
        return refuse(
            "public_invalid",
            "the public subject is 1 to 40 letters, digits, spaces or - _ . , & / ( ) ' +",
        );
    }
    if edit.due.is_some() && edit.remove_due {
        return refuse(
            "conflicting_options",
            "--due and --remove-due exclude each other",
        );
    }
    if item.stored == StoredStatus::Done {
        return refuse("finished", "this item is done: it can no longer be changed");
    }
    let foundation =
        edit.title.is_some() || edit.kind.is_some() || edit.due.is_some() || edit.remove_due;
    if foundation && !may_edit(item, Actor::Module("plan")) {
        return Err(not_creator(item));
    }
    if edit.title.as_deref().is_some_and(|t| t.trim().is_empty()) {
        return refuse("empty_title", "the title is empty");
    }
    let kind = edit.kind.unwrap_or(item.kind);
    let due = if edit.remove_due {
        None
    } else {
        edit.due.clone().or(item.due.clone())
    };
    if kind == ItemType::DatedCommitment && due.is_none() {
        return refuse(
            "due_required",
            "a dated commitment needs a due date: add --due YYYY-MM-DD",
        );
    }
    let mut new = ext;
    new.priority = edit.priority.unwrap_or(ext.priority);
    new.urgent = edit.urgent.unwrap_or(ext.urgent);
    if let Some(m) = edit.minutes {
        (new.duration, new.origin) = (m, Origin::Fixed);
    } else if kind != item.kind && ext.origin == Origin::Proposed {
        new.duration = default_duration(kind);
    }
    let op = foundation.then(|| ItemOp::Update {
        id: item.id.clone(),
        title: edit.title.clone(),
        kind: edit.kind,
        due: if edit.remove_due {
            Some(None)
        } else {
            edit.due.clone().map(Some)
        },
    });
    Ok((new, op))
}

/// `due < today` for an active item (`YYYY-MM-DD` strings compare as dates).
pub fn overdue(due: Option<&str>, active: bool, today: &str) -> bool {
    active && due.is_some_and(|d| d < today)
}

/// The pilot work item `prefix` names among `items` (stored status other than deleted):
/// `not_found` or `ambiguous_id` (data `candidates`, sorted by id).
pub fn resolve<'a>(prefix: &str, items: &'a [Item]) -> Result<&'a Item, ActionError> {
    let mut hits: Vec<&Item> = items
        .iter()
        .filter(|i| {
            crate::is_work(i)
                && i.recipient == arbitre_core::Recipient::Pilot
                && i.stored != StoredStatus::Deleted
                && i.id.starts_with(prefix)
        })
        .collect();
    hits.sort_by(|a, b| a.id.cmp(&b.id));
    match hits.as_slice() {
        [] => Err(ActionError::refusal(
            "not_found",
            format!("no item {prefix}"),
        )),
        [one] => Ok(one),
        many => {
            let candidates = many
                .iter()
                .map(|i| {
                    object([
                        ("id", Value::Str(i.id.clone())),
                        ("title", Value::Str(i.title.clone())),
                    ])
                })
                .collect();
            Err(ActionError::refusal(
                "ambiguous_id",
                format!(
                    "{prefix} matches {} items: give more characters",
                    many.len()
                ),
            )
            .with_data(object([("candidates", Value::List(candidates))])))
        }
    }
}

pub(crate) fn object<const N: usize>(kv: [(&str, Value); N]) -> Value {
    Value::Object(
        kv.into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// The output object of an item; `due`, `overdue`, `slipped`, `later`, `urgent`, `position` only
/// when they carry a value. `planned` is the planned day, `not planned` without one (RG-ST06-1.2).
pub fn to_value(
    item: &Item,
    ext: Extension,
    today: &str,
    with_status: bool,
    position: Option<usize>,
    planned: Option<&str>,
) -> Value {
    let mut o = BTreeMap::new();
    let mut put = |k: &str, v: Value| o.insert(k.to_string(), v);
    put("id", Value::Str(item.id.clone()));
    put("title", Value::Str(item.title.clone()));
    put("type", Value::Str(kind_word(item.kind).into()));
    put("creator", Value::Str(item.creator.as_text()));
    put("priority", Value::Str(ext.priority.word().into()));
    put("duration", Value::Int(i64::from(ext.duration)));
    let origin = if ext.origin == Origin::Fixed {
        "you"
    } else {
        "proposed"
    };
    put("duration_origin", Value::Str(origin.into()));
    if let Some(d) = &item.due {
        put("due", Value::Str(d.clone()));
    }
    if overdue(
        item.due.as_deref(),
        item.stored == StoredStatus::Active,
        today,
    ) {
        put("overdue", Value::Bool(true));
    }
    let active = item.stored == StoredStatus::Active;
    if crate::day::slipped(planned, active, today) {
        put("slipped", Value::Bool(true));
    }
    if crate::day::later(planned, active, today) {
        put("later", Value::Bool(true));
    }
    if ext.urgent {
        put("urgent", Value::Bool(true));
    }
    if with_status {
        put("status", Value::Str(item.stored.as_str().into()));
    }
    put(
        "planned",
        Value::Str(planned.unwrap_or("not planned").into()),
    );
    if let Some(p) = position {
        put("position", Value::Int(i64::try_from(p).unwrap_or(i64::MAX)));
    }
    Value::Object(o)
}
