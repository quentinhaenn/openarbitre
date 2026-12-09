//! Items and edges: shape, validation, closing rule, derived status, planned ops
//! (ST-A1 specs RG-STA1-1 to 7; `.ctdd/stories/ST-A1/03_archi.md`).

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::clock::Clock;
use crate::error::ActionError;
use crate::graph::would_loop;
use crate::hlc::{DeviceId, Stamp};
use crate::merge::{RecordState, Status};
use crate::store::{ApplyError, LocalChange, Store, StoreError};
use crate::value::{Value, decode, encode};
use crate::write::{Author, Change, Field, RecordId, Write};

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
        match self {
            Self::Gesture => "gesture",
            Self::PendingDecision => "pending_decision",
            Self::DatedCommitment => "dated_commitment",
            Self::Knowledge => "knowledge",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [
            Self::Gesture,
            Self::PendingDecision,
            Self::DatedCommitment,
            Self::Knowledge,
        ]
        .into_iter()
        .find(|t| t.as_str() == s)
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
        match self {
            Self::Active => "active",
            Self::Done => "done",
            Self::Deleted => "deleted",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Active, Self::Done, Self::Deleted]
            .into_iter()
            .find(|t| t.as_str() == s)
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
        match self {
            Self::Pilot => "pilot",
            Self::Agent => "agent",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Pilot, Self::Agent]
            .into_iter()
            .find(|t| t.as_str() == s)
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
        match self {
            Self::Module(m) => m.clone(),
            Self::User => "user".into(),
            Self::Foundation => "arbitre".into(),
            Self::Source(s) => format!("source:{s}"),
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "" => None,
            "user" => Some(Self::User),
            "arbitre" => Some(Self::Foundation),
            _ => match s.strip_prefix("source:") {
                Some("") => None,
                Some(id) => Some(Self::Source(id.into())),
                None => Some(Self::Module(s.into())),
            },
        }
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
        match self {
            Self::Module(m) => format!("module:{m}"),
            Self::Source(s) => format!("source:{s}"),
            Self::Pilot => "pilot".into(),
            Self::Foundation => "arbitre".into(),
        }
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
pub fn is_work(item: &Item) -> bool {
    item.kind != ItemType::Knowledge
}

fn invalid(message: impl Into<String>) -> ActionError {
    ActionError::refusal("item_invalid", message)
}

fn refusal(id: &str, message: impl Into<String>) -> ActionError {
    ActionError::refusal(id, message)
}

/// Refusal `item_invalid` if `item` breaks RG-STA1-1.1 (title, dated commitment without due).
pub fn valid(item: &Item) -> Result<(), ActionError> {
    if item.title.trim().is_empty() {
        return Err(invalid("the title is empty"));
    }
    if item.kind == ItemType::DatedCommitment && item.due.as_deref().is_none_or(str::is_empty) {
        return Err(invalid("a dated commitment needs a due date"));
    }
    let bad_due = |d: &String| {
        !(d.len() == 10 && d.parse::<jiff::civil::Date>().is_ok_and(|d| d.year() >= 1))
    };
    if item.due.as_ref().is_some_and(bad_due) {
        return Err(invalid("due must be a date written YYYY-MM-DD"));
    }
    Ok(())
}

/// Derived status of `item` at `now` ms (RG-STA1-4.1). Total.
pub fn status(item: &Item, fresh: Option<&SourceFreshness>, now: u64) -> ItemStatus {
    let stored = ItemStatus::Stored(item.stored);
    if item.stored != StoredStatus::Active || !matches!(item.creator, Creator::Source(_)) {
        return stored;
    }
    let stale = |f: &SourceFreshness| {
        f.removed
            || f.last_attempt_failed
            || f.last_ok
                .is_none_or(|ok| now.saturating_sub(ok) > f.max_age)
    };
    if fresh.is_none_or(stale) {
        ItemStatus::Unknown
    } else {
        stored
    }
}

/// Closing rule (RG-STA1-6.1).
pub fn may_set_status(item: &Item, actor: Actor<'_>) -> bool {
    match (&item.creator, actor) {
        (_, Actor::Pilot)
        | (Creator::User, Actor::Module(_))
        | (Creator::Foundation, Actor::Foundation) => true,
        (Creator::Module(c), Actor::Module(m)) => c == m,
        (Creator::Source(c), Actor::Source(s)) => c == s,
        _ => false,
    }
}

/// Edit rule for fields other than status (RG-STA1-6.2).
pub fn may_edit(item: &Item, actor: Actor<'_>) -> bool {
    match (&item.creator, actor) {
        (Creator::User, Actor::Module(m)) => item.via.as_deref() == Some(m),
        (Creator::User, a) => a == Actor::Pilot,
        _ => may_set_status(item, actor),
    }
}

/// Typed access to the JSON fields of one stored record.
struct Fields<'a>(&'a RecordState);

impl Fields<'_> {
    fn value(&self, name: &str) -> Result<Option<Value>, String> {
        let Some(w) = self.0.fields.get(&Field(name.into())) else {
            return Ok(None);
        };
        match &w.change {
            Change::Field { value, .. } => core::str::from_utf8(&value.0)
                .ok()
                .and_then(decode)
                .map(Some)
                .ok_or_else(|| format!("field {name} is not JSON")),
            Change::Delete => Ok(None),
        }
    }

    fn text(&self, name: &str) -> Result<Option<String>, String> {
        match self.value(name)? {
            None => Ok(None),
            Some(Value::Str(s)) => Ok(Some(s)),
            Some(_) => Err(format!("field {name} is not text")),
        }
    }

    fn req(&self, name: &str) -> Result<String, String> {
        self.text(name)?
            .ok_or_else(|| format!("field {name} is missing"))
    }

    /// Optional text; an empty one means none.
    fn opt(&self, name: &str) -> Result<Option<String>, String> {
        Ok(self.text(name)?.filter(|s| !s.is_empty()))
    }

    fn options(&self) -> Result<Vec<(String, String)>, String> {
        let bad = || String::from("field options is not a list of pairs");
        match self.value("options")? {
            None => Ok(Vec::new()),
            Some(Value::List(l)) => l
                .into_iter()
                .map(|o| match o {
                    Value::List(p) => match <[Value; 2]>::try_from(p) {
                        Ok([Value::Str(k), Value::Str(v)]) => Ok((k, v)),
                        _ => Err(bad()),
                    },
                    _ => Err(bad()),
                })
                .collect(),
            Some(_) => Err(bad()),
        }
    }
}

fn parsed<T>(f: &Fields<'_>, name: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T, String> {
    let t = f.req(name)?;
    parse(&t).ok_or_else(|| format!("field {name}: unknown value {t:?}"))
}

fn decode_item(id: &str, st: &RecordState) -> Result<Item, String> {
    let f = Fields(st);
    let title = f.req("title")?;
    let creator = parsed(&f, "creator", Creator::parse)?;
    let created = st.fields[&Field("creator".into())].stamp;
    let item = Item {
        id: id.into(),
        created,
        via: f.opt("via")?.filter(|_| creator == Creator::User),
        title,
        kind: parsed(&f, "type", ItemType::parse)?,
        stored: parsed(&f, "status", StoredStatus::parse)?,
        creator,
        origin_object: f.opt("origin_object")?,
        recipient: parsed(&f, "recipient", Recipient::parse)?,
        parent: f.opt("parent")?,
        due: f.opt("due")?,
        options: f.options()?,
        chosen: f.opt("chosen")?,
    };
    valid(&item).map_err(|e| e.message().to_string())?;
    Ok(item)
}

fn decode_edge(id: &str, st: &RecordState) -> Result<Edge, String> {
    let f = Fields(st);
    let non_empty = |name: &str| {
        f.req(name).and_then(|t| {
            if t.is_empty() {
                Err(format!("field {name} is empty"))
            } else {
                Ok(t)
            }
        })
    };
    let retired = match f.value("retired")? {
        None | Some(Value::Int(0)) => false,
        Some(Value::Int(1)) => true,
        Some(_) => return Err("field retired is neither 0 nor 1".into()),
    };
    Ok(Edge {
        id: id.into(),
        name: non_empty("name")?,
        from: non_empty("from")?,
        to: non_empty("to")?,
        retired,
        retired_by: f.opt("retired_by")?,
    })
}

/// Decodes the present records with `one`; the others (not decodable) are listed.
fn decode_all<T>(
    records: &[(RecordId, RecordState)],
    one: impl Fn(&str, &RecordState) -> Result<T, String>,
) -> (Vec<T>, Vec<BadRecord>) {
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for (r, st) in records
        .iter()
        .filter(|(_, st)| st.status == Status::Present)
    {
        match one(&r.id, st) {
            Ok(x) => good.push(x),
            Err(reason) => bad.push(BadRecord {
                record: r.clone(),
                reason,
            }),
        }
    }
    (good, bad)
}

/// Items of `arbitre/item` records, `(created, id)` order; undecodable ones in the second list.
pub fn decode_items(records: &[(RecordId, RecordState)]) -> (Vec<Item>, Vec<BadRecord>) {
    let (mut items, bad) = decode_all(records, decode_item);
    items.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
    (items, bad)
}

/// Edges of `arbitre/edge` records, by id; undecodable ones in the second list.
pub fn decode_edges(records: &[(RecordId, RecordState)]) -> (Vec<Edge>, Vec<BadRecord>) {
    let (mut edges, bad) = decode_all(records, decode_edge);
    edges.sort_by(|a, b| a.id.cmp(&b.id));
    (edges, bad)
}

/// Edge id: `encode([name, from, to])`, injective whatever the characters of the ids.
pub fn edge_id(name: &str, from: &str, to: &str) -> String {
    encode(&Value::List(
        [name, from, to].map(|s| Value::Str(s.into())).into(),
    ))
}

/// Working copy of the piles while `ops` are validated one after the other.
struct Plan<'a> {
    items: Vec<Item>,
    edges: Vec<Edge>,
    actor: Actor<'a>,
    build: &'a [&'a str],
    out: Vec<(RecordId, Change)>,
}

fn record(category: &str, id: &str) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    }
}

fn text(s: &str) -> Value {
    Value::Str(s.into())
}

impl Plan<'_> {
    fn put(&mut self, category: &str, id: &str, field: &str, v: Value) {
        self.out.push((
            record(category, id),
            Change::field(field, encode(&v).as_bytes()),
        ));
    }

    fn item_at(&self, id: &str) -> Result<usize, ActionError> {
        self.items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| refusal("item_not_found", format!("no item {id}")))
    }

    fn edge_at(&self, id: &str) -> Result<usize, ActionError> {
        self.edges
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| refusal("edge_not_found", format!("no edge {id}")))
    }

    /// Index of item `id` that the actor may edit.
    fn editable(&self, id: &str) -> Result<usize, ActionError> {
        let i = self.item_at(id)?;
        if may_edit(&self.items[i], self.actor) {
            Ok(i)
        } else {
            Err(forbidden(&self.items[i]))
        }
    }

    /// `p` may become the parent of `child` (RG-STA1-3.1).
    fn parent_ok(&self, child: &str, p: &str) -> Result<(), ActionError> {
        let bad = |why: &str| {
            Err(refusal(
                "parent_invalid",
                format!("{p} cannot be the parent of {child}: {why}"),
            ))
        };
        match self.items.iter().find(|i| i.id == p) {
            None => bad("no such item"),
            Some(_) if p == child => bad("itself"),
            Some(x) if x.parent.is_some() => bad("it has a parent"),
            Some(_)
                if self
                    .items
                    .iter()
                    .any(|i| i.parent.as_deref() == Some(child)) =>
            {
                bad("the child has children")
            }
            Some(_) => Ok(()),
        }
    }

    fn run(&mut self, n: usize, op: &ItemOp, seed: &str) -> Result<(), ActionError> {
        match op {
            ItemOp::Create { .. } => self.create(n, op, seed),
            ItemOp::SetStatus { id, to } => self.set_status(id, *to),
            ItemOp::Update {
                id,
                title,
                kind,
                due,
            } => self.update(id, title, *kind, due),
            ItemOp::SetRecipient { id, to } => {
                let i = self.editable(id)?;
                if self.items[i].recipient != *to {
                    self.items[i].recipient = *to;
                    self.put("item", id, "recipient", text(to.as_str()));
                }
                Ok(())
            }
            ItemOp::SetParent { id, parent } => self.set_parent(id, parent.as_deref()),
            ItemOp::AddEdge { name, from, to } => self.add_edge(name, from, to),
            ItemOp::RetireEdge { id } => {
                let i = self.edge_at(id)?;
                if !self.edges[i].retired {
                    self.edges[i].retired = true;
                    let by = self.actor.as_text();
                    self.edges[i].retired_by = Some(by.clone());
                    self.put("edge", id, "retired", Value::Int(1));
                    self.put("edge", id, "retired_by", text(&by));
                }
                Ok(())
            }
            ItemOp::RestoreEdge { id } => self.restore_edge(id),
            ItemOp::Choose { id, option } => self.choose(id, option),
        }
    }

    fn create(&mut self, n: usize, op: &ItemOp, seed: &str) -> Result<(), ActionError> {
        let ItemOp::Create {
            id,
            kind,
            title,
            recipient,
            origin_object,
            parent,
            due,
            on_behalf_of_user,
            options,
        } = op
        else {
            unreachable!("create is called for Create")
        };
        let (creator, via) = match (self.actor, on_behalf_of_user) {
            (Actor::Module(m), false) => (Creator::Module(m.into()), None),
            (Actor::Module(m), true) => (Creator::User, Some(m.to_string())),
            (_, true) => return Err(invalid("only a module creates on behalf of the user")),
            (Actor::Source(s), false) => (Creator::Source(s.into()), None),
            (Actor::Pilot | Actor::Foundation, false) => (Creator::Foundation, None),
        };
        let known = match self.actor {
            Actor::Module(m) => self.build.contains(&m),
            Actor::Source(s) => !s.is_empty(),
            _ => true,
        };
        if !known {
            return Err(refusal(
                "creator_invalid",
                "the creator is not in this build",
            ));
        }
        let id = id.clone().unwrap_or_else(|| item_id(seed, n));
        if id.is_empty() || self.items.iter().any(|i| i.id == id) {
            return Err(invalid(format!("item id {id:?} is empty or taken")));
        }
        let item = Item {
            id: id.clone(),
            created: Stamp {
                l: 0,
                c: 0,
                a: DeviceId([0; 16]),
            },
            via,
            title: title.clone(),
            kind: *kind,
            stored: StoredStatus::Active,
            creator,
            origin_object: origin_object.clone(),
            recipient: *recipient,
            parent: parent.clone(),
            due: due.clone(),
            options: options.clone(),
            chosen: None,
        };
        valid(&item)?;
        if let Some(p) = parent {
            self.parent_ok(&id, p)?;
        }
        let pairs = |o: &[(String, String)]| {
            Value::List(
                o.iter()
                    .map(|(k, v)| Value::List(alloc::vec![text(k), text(v)]))
                    .collect(),
            )
        };
        self.put("item", &id, "title", text(title));
        self.put("item", &id, "type", text(kind.as_str()));
        self.put("item", &id, "status", text("active"));
        self.put("item", &id, "creator", text(&item.creator.as_text()));
        self.put("item", &id, "recipient", text(recipient.as_str()));
        for (name, v) in [
            ("via", &item.via),
            ("origin_object", origin_object),
            ("parent", parent),
            ("due", due),
        ] {
            if let Some(v) = v {
                self.put("item", &id, name, text(v));
            }
        }
        if !options.is_empty() {
            self.put("item", &id, "options", pairs(options));
        }
        self.items.push(item);
        Ok(())
    }

    fn set_status(&mut self, id: &str, to: StoredStatus) -> Result<(), ActionError> {
        use StoredStatus::*;
        let i = self.item_at(id)?;
        let from = self.items[i].stored;
        if !may_set_status(&self.items[i], self.actor) {
            return Err(forbidden(&self.items[i]));
        }
        match (from, to) {
            _ if from == to => return Ok(()),
            (Deleted, _) => {
                return Err(refusal("status_final", format!("{id} is deleted for good")));
            }
            // active, done, deleted: any other change of a non-deleted item is a transition
            _ => {}
        }
        self.items[i].stored = to;
        self.put("item", id, "status", text(to.as_str()));
        Ok(())
    }

    fn update(
        &mut self,
        id: &str,
        title: &Option<String>,
        kind: Option<ItemType>,
        due: &Option<Option<String>>,
    ) -> Result<(), ActionError> {
        let i = self.editable(id)?;
        let old = self.items[i].clone();
        let mut new = old.clone();
        if let Some(t) = title {
            new.title = t.clone();
        }
        if let Some(k) = kind {
            new.kind = k;
        }
        if let Some(d) = due {
            new.due = d.clone();
        }
        valid(&new)?;
        if new.title != old.title {
            self.put("item", id, "title", text(&new.title));
        }
        if new.kind != old.kind {
            self.put("item", id, "type", text(new.kind.as_str()));
        }
        if new.due != old.due {
            self.put("item", id, "due", text(new.due.as_deref().unwrap_or("")));
        }
        self.items[i] = new;
        Ok(())
    }

    fn set_parent(&mut self, id: &str, parent: Option<&str>) -> Result<(), ActionError> {
        let i = self.editable(id)?;
        if let Some(p) = parent {
            self.parent_ok(id, p)?;
        }
        if self.items[i].parent.as_deref() != parent {
            self.items[i].parent = parent.map(Into::into);
            self.put("item", id, "parent", text(parent.unwrap_or("")));
        }
        Ok(())
    }

    fn add_edge(&mut self, name: &str, from: &str, to: &str) -> Result<(), ActionError> {
        if name != "blocks" {
            return Err(refusal(
                "edge_invalid",
                format!("unknown edge name {name:?}"),
            ));
        }
        let (f, t) = (self.item_at(from)?, self.item_at(to)?);
        if !is_work(&self.items[f]) || !is_work(&self.items[t]) {
            return Err(refusal("edge_invalid", "an edge joins two work items"));
        }
        let id = edge_id(name, from, to);
        let from_source = matches!(self.actor, Actor::Source(_));
        match self.edges.iter().position(|e| e.id == id) {
            Some(e) if !self.edges[e].retired || from_source => Ok(()),
            existing => {
                if !from_source && would_loop(&self.items, &self.edges, from, to) {
                    return Err(refusal(
                        "edge_loop",
                        format!("{from} blocks {to} would close a loop"),
                    ));
                }
                match existing {
                    Some(e) => {
                        self.edges[e].retired = false;
                        self.put("edge", &id, "retired", Value::Int(0));
                    }
                    None => {
                        self.put("edge", &id, "name", text(name));
                        self.put("edge", &id, "from", text(from));
                        self.put("edge", &id, "to", text(to));
                        self.put("edge", &id, "retired", Value::Int(0));
                        self.edges.push(Edge {
                            id,
                            name: name.into(),
                            from: from.into(),
                            to: to.into(),
                            retired: false,
                            retired_by: None,
                        });
                    }
                }
                Ok(())
            }
        }
    }

    fn restore_edge(&mut self, id: &str) -> Result<(), ActionError> {
        let e = self.edge_at(id)?;
        if matches!(self.actor, Actor::Source(_)) {
            return Err(refusal(
                "actor_forbidden",
                "a source cannot restore a retired edge",
            ));
        }
        if !self.edges[e].retired {
            return Ok(());
        }
        let (from, to) = (self.edges[e].from.clone(), self.edges[e].to.clone());
        if would_loop(&self.items, &self.edges, &from, &to) {
            return Err(refusal(
                "edge_loop",
                format!("restoring {from} blocks {to} would close a loop"),
            ));
        }
        self.edges[e].retired = false;
        self.put("edge", id, "retired", Value::Int(0));
        Ok(())
    }

    fn choose(&mut self, id: &str, option: &str) -> Result<(), ActionError> {
        if self.actor != Actor::Pilot {
            return Err(refusal(
                "actor_forbidden",
                "only the pilot chooses an option",
            ));
        }
        let i = self.item_at(id)?;
        if self.items[i].stored == StoredStatus::Deleted {
            return Err(refusal("status_final", format!("{id} is deleted for good")));
        }
        if !self.items[i].options.iter().any(|(k, _)| k == option) {
            return Err(refusal(
                "option_invalid",
                format!("{option:?} is not an option of {id}"),
            ));
        }
        self.items[i].chosen = Some(option.into());
        self.put("item", id, "chosen", text(option));
        if self.items[i].stored == StoredStatus::Active {
            self.items[i].stored = StoredStatus::Done;
            self.put("item", id, "status", text("done"));
        }
        Ok(())
    }
}

/// Seed of the ids generated in one call: `<device hex>-<l>-<c>` of a reserved stamp (ST-106).
pub fn seed(device: DeviceId, stamp: Stamp) -> String {
    format!("{}-{}-{}", device.hex(), stamp.l, stamp.c)
}

/// `<8 hex of FNV-1a(seed, n)>-<seed>-<n>`: the first characters already tell items apart
/// (a short prefix is unambiguous), and the id depends only on `seed` and `n` (D-3).
pub fn item_id(seed: &str, n: usize) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in format!("{seed}-{n}").bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:08x}-{seed}-{n}", h >> 32)
}

fn forbidden(item: &Item) -> ActionError {
    refusal(
        "actor_forbidden",
        format!("item {} belongs to {}", item.id, item.creator.as_text()),
    )
}

/// Validates `ops` in order against a working copy and returns the changes to write.
///
/// `seed` makes generated ids stable (RG-STA1-1.8): `<seed>-<index of the op>`. `build` is the
/// module ids a creator may be.
pub fn plan_ops(
    items: &[Item],
    edges: &[Edge],
    actor: Actor<'_>,
    ops: &[ItemOp],
    build: &[&str],
    seed: &str,
) -> Result<Vec<(RecordId, Change)>, ActionError> {
    let mut plan = Plan {
        items: items.to_vec(),
        edges: edges.to_vec(),
        actor,
        build,
        out: Vec::new(),
    };
    for (n, op) in ops.iter().enumerate() {
        plan.run(n, op, seed)?;
    }
    Ok(plan.out)
}

pub async fn read_items<S: Store>(store: &S) -> Result<(Vec<Item>, Vec<BadRecord>), StoreError> {
    Ok(decode_items(&store.records("arbitre", "item").await?))
}

pub async fn read_edges<S: Store>(store: &S) -> Result<(Vec<Edge>, Vec<BadRecord>), StoreError> {
    Ok(decode_edges(&store.records("arbitre", "edge").await?))
}

/// Reads items and edges, plans `ops`, then applies `own` and the item changes in **one**
/// `apply_local` (RG-STA1-7.1). Any op refused: nothing written.
///
/// `ponytail:` read, validate and write are not one SQLite transaction; two processes adding
/// the two halves of a loop both pass, and it is then a received loop (reported, never lost).
pub async fn apply_items<S: Store>(
    store: &S,
    clock: &dyn Clock,
    author: Author,
    actor: Actor<'_>,
    own: Vec<LocalChange>,
    ops: &[ItemOp],
    build: &[&str],
) -> Result<Vec<Write>, ItemApplyError> {
    let (items, _) = read_items(store).await?;
    let (edges, _) = read_edges(store).await?;
    let now = clock.now();
    let seed = if ops
        .iter()
        .any(|op| matches!(op, ItemOp::Create { id: None, .. }))
    {
        let stamp = store.reserve_stamp(now).await?;
        seed(store.device().await?, stamp)
    } else {
        String::new()
    };
    let planned = plan_ops(&items, &edges, actor, ops, build, &seed)?;
    let all: Vec<LocalChange> = own
        .into_iter()
        .chain(planned.into_iter().map(|(record, change)| LocalChange {
            record,
            change,
            author,
        }))
        .collect();
    Ok(store.apply_local(now, &all).await?)
}
