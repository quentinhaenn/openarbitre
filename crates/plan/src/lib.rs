//! Planning extension of the item: module `plan` (ST-05, `.ctdd/stories/ST-05/`).

#![no_std]
#[macro_use]
extern crate alloc;

mod item;

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{
    ActionDescriptor, ActionError, ApplyError, Cause, Change, Clock, Context, DeviceId, Item,
    ItemApplyError, ItemOp, ItemType, LocalBoxFuture, LoggedAs, Module, ModuleStore, Output,
    Problem, Property, Recipient, RecordId, Schema, Store, StoreError, StoredStatus, Value,
    may_set_status,
};

pub use item::*;

/// The module `plan`.
pub struct Plan;

fn prop(name: &str, description: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: description.into(),
        required,
        schema,
    }
}

fn words(w: &[&str]) -> Schema {
    Schema::Enum(w.iter().map(ToString::to_string).collect())
}

fn text_schema(min: u64, max: Option<u64>) -> Schema {
    Schema::String {
        min_length: Some(min),
        max_length: max,
    }
}

fn id_prop() -> Property {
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
fn item_props(with_status: bool) -> Vec<Property> {
    let text = || Schema::String {
        min_length: None,
        max_length: None,
    };
    let mut p = vec![
        prop("creator", "Who created the item.", true, text()),
        prop("due", "Due date.", false, Schema::Date),
        prop(
            "duration",
            "Minutes.",
            true,
            Schema::Integer {
                minimum: None,
                maximum: None,
            },
        ),
        prop("duration_origin", "`proposed` or `you`.", true, text()),
        prop("id", "Item id.", true, text()),
        prop(
            "overdue",
            "Present and true when late.",
            false,
            Schema::Boolean,
        ),
        prop("priority", "Priority.", true, text()),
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

fn action(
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
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
    }
}

fn status_prop() -> Property {
    prop("status", "Which items.", false, words(&["active", "done"]))
}

fn map_store(e: StoreError) -> ActionError {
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

fn map_apply(e: ItemApplyError) -> ActionError {
    match e {
        ItemApplyError::Refused(e) => e,
        ItemApplyError::Apply(ApplyError::Store(s)) => map_store(s),
        ItemApplyError::Apply(ApplyError::Rejected(r)) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {r:?}"))
        }
    }
}

fn str_of<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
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
fn today(clock: &dyn Clock) -> String {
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

/// Item id: a hash prefix (ids differ in their first characters, so a 4-character prefix
/// resolves), then device and time, stable across store copies for the same call.
fn new_id(device: DeviceId, now: u64) -> String {
    let tail = format!("{}-{now}", device.hex());
    let hash = tail.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    format!("{hash:08x}-{tail}")
}

fn object<const N: usize>(kv: [(&str, Value); N]) -> Value {
    Value::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// What a call reads: the pilot's items and the extension records.
struct Pile {
    items: Vec<Item>,
    records: Vec<(String, arbitre_core::RecordState)>,
}

impl Pile {
    async fn load<S: Store>(view: &ModuleStore<'_, S>) -> Result<Self, ActionError> {
        Ok(Self {
            items: view.items().await.map_err(map_store)?.0,
            records: view.records("item").await.map_err(map_store)?,
        })
    }

    fn record(&self, id: &str) -> Option<&arbitre_core::RecordState> {
        self.records.iter().find(|(i, _)| i == id).map(|(_, s)| s)
    }

    /// The extension of `item`, defaults when it has none (or an undecodable one).
    fn ext(&self, item: &Item) -> Extension {
        self.record(&item.id)
            .and_then(|st| Extension::decode(st, item.kind).ok())
            .unwrap_or_else(|| Extension::default_for(item.kind))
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
    if let Some(p) = str_of(input, "priority").and_then(Priority::from_word) {
        ext.priority = p;
    }
    ext.urgent = str_of(input, "urgent") == Some("yes");
    if let Some(m) = minutes_of(input) {
        (ext.duration, ext.origin) = (m, Origin::Fixed);
    }
    let id = new_id(
        ctx.store.device().await.map_err(map_store)?,
        ctx.clock.now(),
    );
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
    write(&ctx.store, own_changes(&id, &ext), &[op]).await?;
    shown(ctx, &id, false).await
}

/// The item `id` as stored now.
async fn shown<S: Store>(
    ctx: &Context<'_, S>,
    id: &str,
    with_status: bool,
) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store).await?;
    let item = pile.items.iter().find(|i| i.id == id).ok_or_else(|| {
        ActionError::tool_error("internal_error", "the item just written is missing")
    })?;
    Ok(item::to_value(
        item,
        pile.ext(item),
        &today(ctx.clock),
        with_status,
    ))
}

async fn edit<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store).await?;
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
    };
    let (new, op) = check_edit(item, ext, &edit)?;
    let own = if new != ext || pile.record(&item.id).is_none() {
        own_changes(&item.id, &new)
    } else {
        vec![]
    };
    write(&ctx.store, own, op.as_slice()).await?;
    shown(ctx, &item.id.clone(), false).await
}

/// `done`, `delete` and `reopen`: one status change, under the closing rule.
async fn set_status<S: Store>(
    verb: &str,
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store).await?;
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
    let op = |to| ItemOp::SetStatus { id: id.clone(), to };
    // The foundation has no `done -> deleted`: reopen and delete in the same apply.
    let ops = match (item.stored, to) {
        (s, t) if s == t => vec![],
        (StoredStatus::Done, StoredStatus::Deleted) => vec![op(StoredStatus::Active), op(to)],
        _ => vec![op(to)],
    };
    write(&ctx.store, vec![], &ops).await?;
    if verb == "delete" {
        return Ok(object([("id", Value::Str(id))]));
    }
    shown(ctx, &id, true).await
}

async fn list<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let (wanted, empty) = match str_of(input, "status") {
        Some("done") => (StoredStatus::Done, "nothing done yet"),
        _ => (
            StoredStatus::Active,
            "no active items; add one with arbitre plan add",
        ),
    };
    let pile = Pile::load(&ctx.store).await?;
    let today = today(ctx.clock);
    let items: Vec<Value> = pile
        .items
        .iter()
        .filter(|i| {
            i.kind != ItemType::Knowledge && i.recipient == Recipient::Pilot && i.stored == wanted
        })
        .map(|i| item::to_value(i, pile.ext(i), &today, false))
        .collect();
    let note = items.is_empty().then(|| ("note", Value::Str(empty.into())));
    let mut out = object([("items", Value::List(items))]);
    if let (Value::Object(o), Some((k, v))) = (&mut out, note) {
        o.insert(k.to_string(), v);
    }
    Ok(out)
}

async fn show<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let pile = Pile::load(&ctx.store).await?;
    let item = resolve(str_of(input, "id").unwrap_or_default(), &pile.items)?;
    Ok(item::to_value(
        item,
        pile.ext(item),
        &today(ctx.clock),
        true,
    ))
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
        let mut add_in = vec![title_prop(true), type_prop(true)];
        add_in.extend(change_props());
        let mut edit_in = vec![id_prop(), title_prop(false), type_prop(false)];
        edit_in.extend(change_props());
        edit_in.push(prop(
            "remove_due",
            "Remove the due date.",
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
        vec![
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
                "Lists your items.",
                vec![status_prop()],
                vec![
                    prop(
                        "items",
                        "Items, in creation order.",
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
            by_id("show", "Shows one item.", item_props(true), false),
        ]
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            match action.rsplit('.').next().unwrap_or(action) {
                "add" => add(&input, ctx).await,
                "edit" => edit(&input, ctx).await,
                "list" => list(&input, ctx).await,
                "show" => show(&input, ctx).await,
                verb => set_status(verb, &input, ctx).await,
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
            for (category, id) in records.iter().filter(|(c, _)| c == "item") {
                // An extension whose item is unknown may arrive later by sync (RG-ST05-G.2).
                let (Some(item), Some(st)) =
                    (view.item(id).await?, view.state(category, id).await?)
                else {
                    continue;
                };
                if let Err((pid, message)) = Extension::decode(&st, item.kind) {
                    problems.push(Problem {
                        record: RecordId {
                            module: "plan".into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: pid.into(),
                        message,
                    });
                }
            }
            Ok(problems)
        })
    }
}
