//! Planning extension of the item: module `plan` (ST-05, `.ctdd/stories/ST-05/`).

#![no_std]
#[macro_use]
extern crate alloc;

mod actions;
pub mod agenda;
mod arbitrate;
pub mod block;
mod blockact;
pub mod blocksync;
mod calendarsync;
pub mod calsnap;
pub mod current;
pub mod day;
mod dayarb;
mod dayplan;
mod draw;
mod drawact;
pub mod duration;
mod item;
mod question;
mod recompute;
pub mod reconcile;
pub mod score;
pub mod stack;
mod week;
mod weekplan;

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{
    ActionDescriptor, ActionError, ApplyError, Cause, Change, Clock, Context, Item, ItemApplyError,
    ItemOp, ItemType, LocalBoxFuture, LoggedAs, Module, ModuleStore, Output, Problem, Property,
    Recipient, RecordId, Schema, Status, Store, StoreError, StoredStatus, Value, may_set_status,
};
use arbitre_core::{Edge, playable, unblocks};

use score::{Breakdown, Inputs, Weights};
use stack::Ranked;

pub use calendarsync::ItemEnvironments;
use item::object;
pub use item::*;
pub(crate) use question::is_work;
pub use question::{is_plan_question, option_day};

/// The module `plan`; with an agenda, the capacity of a day follows the calendar (ST-09).
#[derive(Default)]
pub struct Plan {
    agenda: Option<Box<dyn agenda::Agenda>>,
    environments: Option<ItemEnvironments>,
}

impl Plan {
    /// The agenda when it has an account behind it; `none` (settings only) otherwise.
    fn agenda(&self) -> Option<&dyn agenda::Agenda> {
        self.agenda.as_deref().filter(|a| a.connected())
    }

    pub fn with_agenda(agenda: Box<dyn agenda::Agenda>) -> Self {
        Self {
            agenda: Some(agenda),
            environments: None,
        }
    }

    /// How a block's items name their environment (ST-15b); without it no block is written.
    #[must_use]
    pub fn with_environments(mut self, environments: ItemEnvironments) -> Self {
        self.environments = Some(environments);
        self
    }
}

pub(crate) fn prop(name: &str, description: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: description.into(),
        required,
        schema,
    }
}

pub(crate) fn words(w: &[&str]) -> Schema {
    Schema::Enum(w.iter().map(ToString::to_string).collect())
}

pub(crate) fn text_schema(min: u64, max: Option<u64>) -> Schema {
    Schema::String {
        min_length: Some(min),
        max_length: max,
    }
}

pub(crate) fn id_prop() -> Property {
    prop(
        "id",
        "Item id or a unique prefix of 4 characters or more.",
        true,
        text_schema(4, None),
    )
}

/// Optional input options shared by `add` and `edit`.
fn change_props() -> Vec<Property> {
    vec![
        prop("due", "Due date, YYYY-MM-DD.", false, Schema::Date),
        prop(
            "priority",
            "Priority.",
            false,
            words(&["high", "normal", "low"]),
        ),
        prop("urgent", "Marked urgent.", false, words(&["yes", "no"])),
        prop(
            "minutes",
            "Duration in minutes (1 to 2400).",
            false,
            Schema::Integer {
                minimum: Some(1),
                maximum: Some(2400),
            },
        ),
    ]
}

fn project_prop() -> Property {
    prop(
        "project",
        "Project name, matched exactly (1 to 64 characters); changing it on an existing item is the pilot's.",
        false,
        text_schema(1, Some(64)),
    )
}

fn title_prop(required: bool) -> Property {
    prop("title", "Title.", required, text_schema(1, Some(200)))
}

fn type_prop(required: bool) -> Property {
    prop(
        "type",
        "Item type.",
        required,
        words(&["gesture", "decision", "commitment"]),
    )
}

/// Output properties of one item.
pub(crate) fn item_props(with_status: bool) -> Vec<Property> {
    let text = || Schema::String {
        min_length: None,
        max_length: None,
    };
    let int = || Schema::Integer {
        minimum: None,
        maximum: None,
    };
    let mut p = vec![
        prop("creator", "Who created the item.", true, text()),
        prop("due", "Due date.", false, Schema::Date),
        prop("duration", "Minutes.", true, int()),
        prop("duration_origin", "`proposed` or `you`.", true, text()),
        prop("id", "Item id.", true, text()),
        prop(
            "overdue",
            "Present and true when late.",
            false,
            Schema::Boolean,
        ),
        prop("priority", "Priority.", true, text()),
        prop(
            "slipped",
            "Present and true when planned for an earlier day and not done.",
            false,
            Schema::Boolean,
        ),
        prop(
            "later",
            "Present and true when planned for a later day.",
            false,
            Schema::Boolean,
        ),
        prop("moves", "Where `apply` would move it.", false, text()),
        prop("planned", "Planned day or `not planned`.", true, text()),
        prop("project", "Project name, when set.", false, text()),
        prop("public", "Public subject, when set.", false, text()),
        prop("position", "Place in your stack.", false, int()),
        prop("score", "Score.", false, int()),
        prop("title", "Title.", true, text()),
        prop("type", "Item type.", true, text()),
        prop(
            "urgent",
            "Present and true when marked urgent.",
            false,
            Schema::Boolean,
        ),
    ];
    if with_status {
        p.push(prop("status", "`active` or `done`.", true, text()));
    }
    p
}

pub(crate) fn action(
    name: &str,
    summary: &str,
    input: Vec<Property>,
    output: Vec<Property>,
    mutating: bool,
) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: summary.into(),
        input: Schema::Object(input),
        output: Schema::Object(output),
        mutating,
        pilot_only: false,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
    }
}

/// Output of `show`: the item and its score.
fn show_props() -> Vec<Property> {
    let int = || Schema::Integer {
        minimum: None,
        maximum: None,
    };
    let factor = |name: &str| {
        prop(
            name,
            "Factor: value, weight, contribution.",
            true,
            Schema::Object(vec![
                prop(
                    "value",
                    "Thousandths as a decimal, or `capacity unknown`.",
                    true,
                    Schema::String {
                        min_length: None,
                        max_length: None,
                    },
                ),
                prop("weight", "Weight.", true, int()),
                prop("contribution", "Points of the score.", true, int()),
            ]),
        )
    };
    let mut p = item_props(true);
    p.push(prop(
        "breakdown",
        "The five factors of the score.",
        false,
        Schema::Object(score::FACTORS.map(factor).into()),
    ));
    p.push(prop("score_max", "Sum of the weights.", false, int()));
    p
}

fn status_prop() -> Property {
    prop("status", "Which items.", false, words(&["active", "done"]))
}

pub(crate) fn map_store(e: StoreError) -> ActionError {
    let (id, msg) = match e {
        StoreError::StorageFull => ("storage_full", "storage is full".to_string()),
        StoreError::Corrupted(d) => ("storage_corrupted", format!("store damaged: {d:?}")),
        StoreError::Unavailable(Cause::Busy) => ("storage_busy", "store is busy".to_string()),
        StoreError::Unavailable(c @ Cause::IncompatibleVersion { .. }) => {
            ("storage_incompatible_version", format!("{c:?}"))
        }
        StoreError::Unavailable(c) => ("storage_unavailable", format!("store unavailable: {c:?}")),
    };
    ActionError::tool_error(id, msg)
}

pub(crate) fn map_apply(e: ItemApplyError) -> ActionError {
    match e {
        ItemApplyError::Refused(e) => e,
        ItemApplyError::Apply(ApplyError::Store(s)) => map_store(s),
        ItemApplyError::Apply(ApplyError::Rejected(r)) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {r:?}"))
        }
        ItemApplyError::Apply(ApplyError::Violated(v)) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {v:?}"))
        }
    }
}

pub(crate) fn str_of<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    match input {
        Value::Object(o) => match o.get(key) {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

fn minutes_of(input: &Value) -> Option<u32> {
    match input {
        Value::Object(o) => match o.get("minutes") {
            Some(Value::Int(n)) => u32::try_from(*n).ok(),
            _ => None,
        },
        _ => None,
    }
}

/// Today's date `YYYY-MM-DD` in the clock's time zone.
pub fn today(clock: &dyn Clock) -> String {
    let ts = i64::try_from(clock.now())
        .ok()
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok())
        .unwrap_or(jiff::Timestamp::MAX);
    clock
        .timezone()
        .to_datetime(ts)
        .strftime("%Y-%m-%d")
        .to_string()
}

/// What a call reads: the pilot's items, edges, extension records and weights.
pub(crate) struct Pile {
    items: Vec<Item>,
    edges: Vec<Edge>,
    records: Vec<(String, arbitre_core::RecordState)>,
    weights: Weights,
    /// Ranked members of the stack, in stack order.
    order: Vec<Ranked>,
    /// Members without a valid rank, in `(created, id)` order.
    unranked: Vec<String>,
}

/// An active work item of the pilot: it is in the stack (RG-ST06-1.1).
fn member(i: &Item) -> bool {
    is_work(i) && i.recipient == Recipient::Pilot && i.stored == StoredStatus::Active
}

impl Pile {
    /// `forget`: an item whose stored rank is ignored (a reopened one, RG-ST06-3.2).
    async fn load<S: Store>(
        view: &ModuleStore<'_, S>,
        forget: Option<&str>,
    ) -> Result<Self, ActionError> {
        let items = view.items().await.map_err(map_store)?.0;
        let settings = view.state("settings", "weights").await.map_err(map_store)?;
        let mut pile = Self {
            items,
            edges: view.edges().await.map_err(map_store)?.0,
            records: view.records("item").await.map_err(map_store)?,
            weights: Weights::decode(settings.as_ref()).0,
            order: vec![],
            unranked: vec![],
        };
        let mut members: Vec<&Item> = pile.items.iter().filter(|i| member(i)).collect();
        members.sort_by(|a, b| (&a.created, &a.id).cmp(&(&b.created, &b.id)));
        let (mut ranked, mut unranked) = (vec![], vec![]);
        for i in members {
            match pile.rank(&i.id).filter(|_| forget != Some(i.id.as_str())) {
                Some(rank) => ranked.push(Ranked {
                    id: i.id.clone(),
                    rank,
                }),
                None => unranked.push(i.id.clone()),
            }
        }
        pile.order = stack::stack_order(ranked);
        pile.unranked = unranked;
        Ok(pile)
    }

    fn record(&self, id: &str) -> Option<&arbitre_core::RecordState> {
        self.records.iter().find(|(i, _)| i == id).map(|(_, s)| s)
    }

    /// The stored rank when it decodes.
    fn rank(&self, id: &str) -> Option<String> {
        self.record(id)
            .and_then(|st| item::rank_of(st).ok().flatten())
    }

    /// The planned day when it decodes.
    fn planned(&self, id: &str) -> Option<String> {
        self.record(id)
            .and_then(|st| item::planned_of(st).ok().flatten())
    }

    /// The public subject when it is stored and still valid; an invalid one counts as none.
    fn public(&self, id: &str) -> Option<String> {
        self.record(id)
            .and_then(item::public_of)
            .filter(|p| item::valid_subject(p))
    }

    /// The project name when stored.
    fn project(&self, id: &str) -> Option<String> {
        self.record(id).and_then(item::project_of)
    }

    /// The extension of `item`, defaults when it has none (or an undecodable one).
    fn ext(&self, item: &Item) -> Extension {
        self.record(&item.id)
            .and_then(|st| Extension::decode(st, item.kind).ok())
            .unwrap_or_else(|| Extension::default_for(item.kind))
    }

    /// The durations the pilot fixed, on items not deleted; an undecodable extension counts for none.
    fn corrections(&self) -> Vec<duration::Correction> {
        self.items
            .iter()
            .filter(|i| is_work(i) && i.stored != StoredStatus::Deleted)
            .filter_map(|i| {
                let ext = Extension::decode(self.record(&i.id)?, i.kind).ok()?;
                (ext.origin == Origin::Fixed).then(|| duration::Correction {
                    kind: i.kind,
                    title: i.title.clone(),
                    minutes: ext.duration,
                })
            })
            .collect()
    }

    fn find(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    /// 1-based place in the stack.
    fn position(&self, id: &str) -> Option<usize> {
        self.order.iter().position(|r| r.id == id).map(|p| p + 1)
    }

    /// The output object of `item`, with its position when it is ranked.
    fn doc(&self, item: &Item, today: &str, with_status: bool) -> Value {
        let mut doc = item::to_value(
            item,
            self.ext(item),
            today,
            with_status,
            self.position(&item.id),
            self.planned(&item.id).as_deref(),
        );
        if let (Value::Object(o), Some(p)) = (&mut doc, self.public(&item.id)) {
            o.insert("public".into(), Value::Str(p));
        }
        if let (Value::Object(o), Some(p)) = (&mut doc, self.project(&item.id)) {
            o.insert("project".into(), Value::Str(p));
        }
        doc
    }

    /// Breakdown of every member (RG-ST06-2.1); `M` is taken over the stack.
    fn scoring(&self) -> BTreeMap<String, Breakdown> {
        let members: Vec<&Item> = self.items.iter().filter(|i| member(i)).collect();
        let counts: Vec<usize> = members
            .iter()
            .map(|i| unblocks(&self.items, &self.edges, &i.id))
            .collect();
        let max = counts.iter().copied().max().unwrap_or(0);
        members
            .iter()
            .zip(counts)
            .map(|(i, unblocks)| {
                let ext = self.ext(i);
                let inputs = Inputs {
                    priority: ext.priority,
                    urgent: ext.urgent,
                    duration: ext.duration,
                    unblocks,
                    capacity: None,
                };
                (i.id.clone(), score::breakdown(&inputs, &self.weights, max))
            })
            .collect()
    }

    /// Open questions of the stack: undecided decisions of the pilot.
    fn questions(&self) -> BTreeSet<String> {
        self.items
            .iter()
            .filter(|i| member(i) && i.kind == ItemType::PendingDecision && i.chosen.is_none())
            .map(|i| i.id.clone())
            .collect()
    }

    /// Candidates for the current gesture: playable members that are not open questions.
    fn eligible(&self) -> BTreeSet<String> {
        let questions = self.questions();
        playable(&self.items, &self.edges)
            .into_iter()
            .filter(|id| !questions.contains(id) && self.find(id).is_some_and(member))
            .collect()
    }
}

async fn write<S: Store>(
    view: &ModuleStore<'_, S>,
    own: Vec<(String, String, Change)>,
    ops: &[ItemOp],
) -> Result<(), ActionError> {
    if own.is_empty() && ops.is_empty() {
        return Ok(());
    }
    view.apply_items(&own, ops)
        .await
        .map(drop)
        .map_err(map_apply)
}

fn own_changes(id: &str, ext: &Extension) -> Vec<(String, String, Change)> {
    ext.changes()
        .into_iter()
        .map(|(_, c)| ("item".to_string(), id.to_string(), c))
        .collect()
}

async fn add<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let title = str_of(input, "title").unwrap_or_default();
    let kind = str_of(input, "type")
        .and_then(kind_from_word)
        .unwrap_or(ItemType::Gesture);
    let due = str_of(input, "due").map(String::from);
    if title.trim().is_empty() {
        return Err(ActionError::refusal("empty_title", "the title is empty"));
    }
    if kind == ItemType::DatedCommitment && due.is_none() {
        return Err(ActionError::refusal(
            "due_required",
            "a dated commitment needs a due date: add --due YYYY-MM-DD",
        ));
    }
    let mut ext = Extension::default_for(kind);
    if minutes_of(input).is_none() {
        let pile = Pile::load(&ctx.store, None).await?;
        ext.duration = duration::propose(kind, title, &pile.corrections());
    }
    if let Some(p) = str_of(input, "priority").and_then(Priority::from_word) {
        ext.priority = p;
    }
    ext.urgent = str_of(input, "urgent") == Some("yes");
    if let Some(m) = minutes_of(input) {
        (ext.duration, ext.origin) = (m, Origin::Fixed);
    }
    let project = str_of(input, "project");
    if project.is_some_and(|p| !item::valid_project(p)) {
        return Err(ActionError::refusal(
            "project_invalid",
            "project: 1 to 64 characters, no control character",
        ));
    }
    let device = ctx.store.device().await.map_err(map_store)?;
    let stamp = ctx
        .store
        .reserve_stamp()
        .await
        .map_err(|e| map_apply(ItemApplyError::Apply(e)))?;
    let id = arbitre_core::item_id(&arbitre_core::seed(device, stamp), 0);
    let op = ItemOp::Create {
        id: Some(id.clone()),
        kind,
        title: title.into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due,
        on_behalf_of_user: false,
        options: vec![],
    };
    let mut own = own_changes(&id, &ext);
    if let Some(p) = project {
        own.push((
            "item".to_string(),
            id.clone(),
            item::project_change(Some(p)),
        ));
    }
    write(&ctx.store, own, &[op]).await?;
    shown(ctx, &id, false, None).await
}

/// The item `id` as stored now, after the first-sight pass (so it has its position).
async fn shown<S: Store>(
    ctx: &Context<'_, S>,
    id: &str,
    with_status: bool,
    forget: Option<&str>,
) -> Result<Value, ActionError> {
    let pile = actions::first_sight(ctx, forget).await?;
    let item = pile.find(id).ok_or_else(|| {
        ActionError::tool_error("internal_error", "the item just written is missing")
    })?;
    Ok(pile.doc(item, &today(ctx.clock), with_status))
}

async fn edit<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store, None).await?;
    let item = resolve(str_of(input, "id").unwrap_or_default(), &pile.items)?;
    let ext = pile.ext(item);
    let edit = Edit {
        title: str_of(input, "title").map(String::from),
        kind: str_of(input, "type").and_then(kind_from_word),
        due: str_of(input, "due").map(String::from),
        remove_due: str_of(input, "remove_due") == Some("yes"),
        priority: str_of(input, "priority").and_then(Priority::from_word),
        urgent: str_of(input, "urgent").map(|u| u == "yes"),
        minutes: minutes_of(input),
        planned: str_of(input, "planned").map(String::from),
        remove_planned: str_of(input, "remove_planned") == Some("yes"),
        public: str_of(input, "public").map(String::from),
        remove_public: str_of(input, "remove_public") == Some("yes"),
        project: str_of(input, "project").map(String::from),
        remove_project: str_of(input, "remove_project") == Some("yes"),
    };
    // Changing a project is the pilot's (ST-101 05_devil.md).
    if (edit.project.is_some() || edit.remove_project)
        && (ctx.author == arbitre_core::Author::Assistant || ctx.principal.session().is_some())
    {
        return Err(ActionError::refusal(
            "pilot_only",
            "changing the project of an item is the pilot's",
        ));
    }
    let (new, op) = check_edit(item, ext, &edit)?;
    let mut own = if new != ext || pile.record(&item.id).is_none() {
        own_changes(&item.id, &new)
    } else {
        vec![]
    };
    if edit.planned.is_some() || edit.remove_planned {
        own.push((
            "item".to_string(),
            item.id.clone(),
            item::planned_change(edit.planned.as_deref()),
        ));
    }
    if edit.public.is_some() || edit.remove_public {
        own.push((
            "item".to_string(),
            item.id.clone(),
            item::public_change(edit.public.as_deref()),
        ));
    }
    if edit.project.is_some() || edit.remove_project {
        own.push((
            "item".to_string(),
            item.id.clone(),
            item::project_change(edit.project.as_deref()),
        ));
    }
    own.extend(actions::clear_shown(ctx, &item.id).await?);
    write(&ctx.store, own, op.as_slice()).await?;
    shown(ctx, &item.id.clone(), false, None).await
}

/// `done`, `delete` and `reopen`: one status change, under the closing rule.
async fn set_status<S: Store>(
    verb: &str,
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store, None).await?;
    let item = resolve(str_of(input, "id").unwrap_or_default(), &pile.items)?;
    let id = item.id.clone();
    let reopen = verb == "reopen";
    if reopen && item.stored != StoredStatus::Done {
        return Err(ActionError::refusal(
            "not_done",
            "this item is not done: nothing to reopen",
        ));
    }
    if !may_set_status(item, arbitre_core::Actor::Module("plan")) {
        return Err(not_creator(item));
    }
    let to = match verb {
        "done" => StoredStatus::Done,
        "delete" => StoredStatus::Deleted,
        _ => StoredStatus::Active,
    };
    let ops = match (item.stored, to) {
        (s, t) if s == t => vec![],
        _ => vec![ItemOp::SetStatus { id: id.clone(), to }],
    };
    let own = if reopen {
        vec![]
    } else {
        actions::clear_shown(ctx, &id).await?
    };
    write(&ctx.store, own, &ops).await?;
    if verb == "delete" {
        return Ok(object([("id", Value::Str(id))]));
    }
    shown(ctx, &id, true, reopen.then_some(id.as_str())).await
}

async fn list<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let (done, empty) = match str_of(input, "status") {
        Some("done") => (true, "nothing done yet"),
        _ => (false, "no active items; add one with arbitre plan add"),
    };
    let pile = actions::first_sight(ctx, None).await?;
    let today = today(ctx.clock);
    let items = if done {
        actions::done_items(&pile, &today)
    } else {
        actions::stack_items(
            &pile,
            &today,
            str_of(input, "scores") == Some("yes"),
            str_of(input, "order") == Some("proposed"),
        )
    };
    let note = items.is_empty().then(|| ("note", Value::Str(empty.into())));
    let mut out = object([("items", Value::List(items))]);
    if let (Value::Object(o), Some((k, v))) = (&mut out, note) {
        o.insert(k.to_string(), v);
    }
    Ok(out)
}

async fn show<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let pile = actions::first_sight(ctx, None).await?;
    let item = resolve(str_of(input, "id").unwrap_or_default(), &pile.items)?;
    let mut doc = pile.doc(item, &today(ctx.clock), true);
    if let (Value::Object(o), Some(b)) = (&mut doc, pile.scoring().get(&item.id)) {
        o.insert("breakdown".into(), score::breakdown_value(b));
        o.insert("score".into(), Value::Int(i64::from(b.score)));
        o.insert("score_max".into(), Value::Int(i64::from(b.score_max)));
    }
    Ok(doc)
}

impl<S: Store> Module<S> for Plan {
    fn id(&self) -> &'static str {
        "plan"
    }

    /// `add`, `edit`, `done`, `delete` (logged as delete), `reopen`, `list`, `show`.
    fn actions(&self) -> Vec<ActionDescriptor> {
        let by_id = |name: &str, summary: &str, out: Vec<Property>, mutating| {
            action(
                &format!("plan.{name}"),
                summary,
                vec![id_prop()],
                out,
                mutating,
            )
        };
        let mut add_in = vec![title_prop(true), type_prop(false), project_prop()];
        add_in.extend(change_props());
        let mut edit_in = vec![id_prop(), title_prop(false), type_prop(false)];
        edit_in.extend(change_props());
        edit_in.push(prop(
            "remove_due",
            "Remove the due date.",
            false,
            words(&["yes"]),
        ));
        edit_in.push(prop(
            "planned",
            "Plan for a day, YYYY-MM-DD.",
            false,
            Schema::Date,
        ));
        edit_in.push(prop(
            "remove_planned",
            "Remove the planned day.",
            false,
            words(&["yes"]),
        ));
        edit_in.push(prop(
            "public",
            "Public subject shown to colleagues on the calendar block: 1 to 40 letters, digits, spaces or - _ . , & / ( ) ' +.",
            false,
            text_schema(1, Some(200)),
        ));
        edit_in.push(project_prop());
        edit_in.push(prop(
            "remove_project",
            "Remove the project (the pilot's).",
            false,
            words(&["yes"]),
        ));
        edit_in.push(prop(
            "remove_public",
            "Remove the public subject.",
            false,
            words(&["yes"]),
        ));
        let delete = ActionDescriptor {
            logged_as: LoggedAs::Delete,
            ..by_id(
                "delete",
                "Deletes an item for good.",
                vec![prop(
                    "id",
                    "Deleted item id.",
                    true,
                    Schema::String {
                        min_length: None,
                        max_length: None,
                    },
                )],
                true,
            )
        };
        let mut all = vec![
            action(
                "plan.add",
                "Adds an item to your pile.",
                add_in,
                item_props(false),
                true,
            ),
            action(
                "plan.edit",
                "Changes an item.",
                edit_in,
                item_props(false),
                true,
            ),
            by_id("done", "Marks an item done.", item_props(true), true),
            delete,
            by_id(
                "reopen",
                "Puts a done item back in the pile.",
                item_props(true),
                true,
            ),
            action(
                "plan.list",
                "Lists your items, in stack order.",
                vec![
                    status_prop(),
                    prop(
                        "scores",
                        "Add the score of each item.",
                        false,
                        words(&["yes"]),
                    ),
                    prop(
                        "order",
                        "`stack` (default) or `proposed`: the order `apply` would give.",
                        false,
                        words(&["stack", "proposed"]),
                    ),
                ],
                vec![
                    prop(
                        "items",
                        "Items, in stack order.",
                        true,
                        Schema::List(Box::new(Schema::Object(item_props(false)))),
                    ),
                    prop(
                        "note",
                        "Next step, when the list is empty.",
                        false,
                        Schema::String {
                            min_length: None,
                            max_length: None,
                        },
                    ),
                ],
                false,
            ),
            by_id("show", "Shows one item.", show_props(), false),
            action(
                "plan.now",
                "Shows the one gesture to do now.",
                vec![],
                actions::now_props(),
                true,
            ),
            action(
                "plan.move",
                "Puts an item at a place in your stack.",
                vec![
                    id_prop(),
                    prop(
                        "to",
                        "New place, 1 = first.",
                        true,
                        Schema::Integer {
                            minimum: None,
                            maximum: None,
                        },
                    ),
                ],
                item_props(false),
                true,
            ),
            action(
                "plan.apply",
                "Puts your stack in the proposed order.",
                vec![],
                vec![
                    prop(
                        "moved",
                        "Items whose place changed.",
                        true,
                        Schema::Integer {
                            minimum: None,
                            maximum: None,
                        },
                    ),
                    prop(
                        "note",
                        "What happened.",
                        true,
                        Schema::String {
                            min_length: None,
                            max_length: None,
                        },
                    ),
                ],
                true,
            ),
            action(
                "plan.day",
                "Shows the load of today against your capacity, or one environment's.",
                dayplan::summary_input(),
                dayplan::summary_props(),
                false,
            ),
            action(
                "plan.day.timeline",
                "Shows today's calendar events and your blocks by time.",
                vec![],
                dayplan::timeline_props(),
                false,
            ),
            action(
                "plan.overflow",
                "Shows what would move to tomorrow to fit the day.",
                vec![],
                dayplan::overflow_props(),
                false,
            ),
            action(
                "plan.push",
                "Plans the overflow for tomorrow, if it is the one shown.",
                vec![prop(
                    "ids",
                    "Item ids of the overflow, as `plan overflow` shows them.",
                    true,
                    Schema::List(Box::new(text_schema(1, None))),
                )],
                dayplan::push_props(),
                true,
            ),
            action(
                "plan.capacity.show",
                "Shows your capacity for a day.",
                vec![
                    dayplan::date_prop("Show this date's capacity."),
                    dayplan::environment_prop(),
                ],
                dayplan::capacity_show_props(),
                false,
            ),
            action(
                "plan.capacity.set",
                "Changes your capacity for a day, or for one weekday.",
                dayplan::capacity_set_props(),
                dayplan::capacity_props(),
                true,
            ),
            action(
                "plan.weights.show",
                "Shows the weights of the score.",
                vec![],
                actions::weight_props(true),
                false,
            ),
            action(
                "plan.weights.set",
                "Changes some weights of the score.",
                actions::weight_props(false),
                actions::weight_props(true),
                true,
            ),
        ];
        all.extend(blockact::descriptors());
        all.extend(weekplan::descriptors());
        all.extend(drawact::descriptors());
        all.extend(calendarsync::descriptors());
        all.extend(dayarb::descriptors());
        all.extend(recompute::descriptors());
        all
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            match action {
                "plan.add" => add(&input, ctx).await,
                "plan.edit" => edit(&input, ctx).await,
                "plan.list" => list(&input, ctx).await,
                "plan.show" => show(&input, ctx).await,
                "plan.now" => actions::now(ctx).await,
                "plan.move" => actions::move_item(&input, ctx).await,
                "plan.apply" => actions::apply(ctx).await,
                "plan.day" => dayplan::summary(&input, ctx, self.agenda()).await,
                "plan.day.timeline" => dayplan::timeline(ctx, self.agenda()).await,
                "plan.overflow" => dayplan::overflow(ctx, self.agenda()).await,
                "plan.push" => dayplan::push(&input, ctx, self.agenda()).await,
                "plan.capacity.show" => dayplan::capacity_show(&input, ctx).await,
                "plan.capacity.set" => dayplan::capacity_set(&input, ctx).await,
                "plan.weights.show" => actions::weights_show(ctx).await,
                "plan.weights.set" => actions::weights_set(&input, ctx).await,
                "plan.week" => weekplan::week(&input, ctx, self.agenda()).await,
                "plan.blocks" => drawact::blocks(&input, ctx, self.agenda()).await,
                "plan.blocks.preview" | "plan.blocks.apply" => {
                    let write = action == "plan.blocks.apply";
                    let envs = self.environments.as_ref();
                    calendarsync::run(&input, ctx, self.agenda(), envs, write).await
                }
                "plan.week.apply" => weekplan::apply(&input, ctx, self.agenda()).await,
                "plan.arbitrate" => dayarb::arbitrate(ctx, self.agenda()).await,
                "plan.arbitrate.apply" => dayarb::apply(&input, ctx, self.agenda()).await,
                "plan.recompute" => recompute::recompute(ctx, self.agenda()).await,
                "plan.block.set" => blockact::set(&input, ctx).await,
                "plan.block.remove" => blockact::remove(&input, ctx).await,
                "plan.block.list" => blockact::list(ctx).await,
                _ => set_status(action.rsplit('.').next().unwrap_or(action), &input, ctx).await,
            }
        })
    }

    fn revalidate<'a>(
        &'a self,
        records: &'a [(String, String)],
        view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async move {
            let mut problems = Vec::new();
            let problem = |category: &str, id: &str, pid: &str, message: String| Problem {
                record: RecordId {
                    module: "plan".into(),
                    category: category.into(),
                    id: id.into(),
                },
                id: pid.into(),
                message,
            };
            for (category, id) in records.iter().filter(|(c, _)| c == "item") {
                // An extension whose item is unknown may arrive later by sync (RG-ST05-G.2).
                let (Some(item), Some(st)) =
                    (view.item(id).await?, view.state(category, id).await?)
                else {
                    continue;
                };
                if let Err((pid, message)) = Extension::decode(&st, item.kind) {
                    problems.push(problem(category, id, pid, message));
                }
                if let Err(v) = item::rank_of(&st) {
                    problems.push(problem(category, id, "bad_rank", format!("rank: {v}")));
                }
                if let Err(v) = item::planned_of(&st) {
                    problems.push(problem(
                        category,
                        id,
                        "bad_planned",
                        format!("planned_day: {v}"),
                    ));
                }
            }
            for (category, id) in records.iter().filter(|(c, _)| c == "settings") {
                let st = view.state(category, id).await?;
                for (f, v) in Weights::decode(st.as_ref()).1 {
                    problems.push(problem(category, id, "bad_weight", format!("w_{f}: {v}")));
                }
                let bad = |name: &str, decode: fn(&str) -> Result<u32, String>| {
                    let t = st.as_ref()?.text(name)?;
                    decode(&t).err().map(|v| format!("{name}: {v}"))
                };
                let minutes = if id == "capacity-personal" {
                    day::decode_day_capacity
                } else {
                    day::decode_capacity
                };
                let days = block::WORDS
                    .iter()
                    .map(|w| bad(w, day::decode_day_capacity));
                for msg in days.chain([bad("minutes", minutes)]).flatten() {
                    problems.push(problem(category, id, "bad_capacity", msg));
                }
            }
            for (category, id) in records.iter().filter(|(c, _)| c == "capacity_day") {
                let Some(st) = view.state(category, id).await? else {
                    continue;
                };
                let text = st.text("minutes").unwrap_or_default();
                if let Err(v) = day::decode_day_capacity(&text) {
                    problems.push(problem(
                        category,
                        id,
                        "bad_capacity",
                        format!("minutes: {v}"),
                    ));
                }
            }
            for (category, id) in records.iter().filter(|(c, _)| c == "block") {
                let Some(st) = view.state(category, id).await? else {
                    continue;
                };
                if st.status != Status::Present {
                    continue;
                }
                if let Err(v) = block::Recurring::decode(&st) {
                    problems.push(problem(category, id, "bad_block", v));
                }
            }
            Ok(problems)
        })
    }
}
