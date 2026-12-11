//! Actions of the recurring blocks (ST-12 RG-ST12-5, `.ctdd/stories/ST-12/`). The rules are in
//! `block`.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{ActionDescriptor, ActionError, Change, Context, LoggedAs, Property};
use arbitre_core::{Schema, Status, Store, Value};

use crate::block::{self, MAX_MINUTES, MAX_TITLE, Recurring};
use crate::dayplan::{ENVIRONMENTS, environment_prop};
use crate::item::object;
use crate::{action, map_store, prop, str_of, text_schema, write};

/// The stored blocks by name, each decoded or with the reason it does not; removed ones are absent.
pub(crate) async fn stored<S: Store>(
    ctx: &Context<'_, S>,
) -> Result<Vec<(String, Result<Recurring, String>)>, ActionError> {
    let records = ctx.store.records("block").await.map_err(map_store)?;
    Ok(records
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .map(|(name, st)| (name, Recurring::decode(&st)))
        .collect())
}

fn line(name: &str, b: &Recurring) -> Value {
    object([
        ("days", Value::Str(block::days_text(b.days))),
        ("environment", Value::Str(b.environment.clone())),
        ("minutes", Value::Int(i64::from(b.minutes))),
        ("name", Value::Str(name.to_string())),
        ("title", Value::Str(b.title.clone())),
    ])
}

/// `plan.block.set`: declares or replaces a block.
pub(crate) async fn set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let name = str_of(input, "name").unwrap_or_default();
    let minutes = match input {
        Value::Object(o) => match o.get("minutes") {
            Some(Value::Int(m)) => Some(*m),
            _ => None,
        },
        _ => None,
    };
    let mut b = Recurring::new(name, str_of(input, "title"), minutes, str_of(input, "days"))
        .map_err(|m| ActionError::refusal("block_invalid", m))?;
    if let Some(e) = str_of(input, "environment") {
        if !ENVIRONMENTS.contains(&e) {
            return Err(ActionError::refusal(
                "environment_invalid",
                "environment is employer or personal",
            ));
        }
        b.environment = e.to_string();
    }
    let own = b
        .changes()
        .into_iter()
        .map(|c| ("block".to_string(), name.to_string(), c))
        .collect();
    write(&ctx.store, own, &[]).await?;
    Ok(line(name, &b))
}

/// `plan.block.remove`: deletes the record.
pub(crate) async fn remove<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let name = str_of(input, "name").unwrap_or_default();
    if !stored(ctx).await?.iter().any(|(n, _)| n == name) {
        return Err(ActionError::refusal(
            "block_not_found",
            format!("no block named `{name}`: see arbitre plan block list"),
        ));
    }
    let own = vec![("block".to_string(), name.to_string(), Change::Delete)];
    write(&ctx.store, own, &[]).await?;
    Ok(object([("name", Value::Str(name.to_string()))]))
}

/// `plan.block.list`: by name; a block that does not decode shows its `problem` and takes no capacity.
pub(crate) async fn list<S: Store>(ctx: &Context<'_, S>) -> Result<Value, ActionError> {
    let blocks = stored(ctx)
        .await?
        .iter()
        .map(|(name, b)| match b {
            Ok(b) => line(name, b),
            Err(p) => object([
                ("name", Value::Str(name.clone())),
                ("problem", Value::Str(p.clone())),
            ]),
        })
        .collect();
    Ok(object([("blocks", Value::List(blocks))]))
}

fn name_prop() -> Property {
    prop(
        "name",
        "Block name: a-z, 0-9, -, up to 32 characters.",
        true,
        text_schema(1, Some(32)),
    )
}

fn minutes_prop(required: bool) -> Property {
    prop(
        "minutes",
        "Minutes taken on each of its days, 1 to 1440.",
        required,
        Schema::Integer {
            minimum: Some(1),
            maximum: Some(i64::from(MAX_MINUTES)),
        },
    )
}

fn days_prop(required: bool) -> Property {
    prop(
        "days",
        "`weekdays` (default), `daily`, or a list such as `mon,wed`.",
        required,
        text_schema(1, None),
    )
}

fn title_prop(required: bool) -> Property {
    prop(
        "title",
        "Title, default the name.",
        required,
        text_schema(1, Some(MAX_TITLE as u64)),
    )
}

/// The three block actions.
pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    let problem = prop(
        "problem",
        "The stored field that does not decode.",
        false,
        text_schema(1, None),
    );
    let entry = vec![
        days_prop(false),
        environment_prop(),
        minutes_prop(false),
        name_prop(),
        problem,
        title_prop(false),
    ];
    vec![
        action(
            "plan.block.set",
            "Declares a recurring block.",
            vec![
                days_prop(false),
                environment_prop(),
                minutes_prop(true),
                name_prop(),
                title_prop(false),
            ],
            vec![
                days_prop(true),
                environment_prop(),
                minutes_prop(true),
                name_prop(),
                title_prop(true),
            ],
            true,
        ),
        ActionDescriptor {
            logged_as: LoggedAs::Delete,
            ..action(
                "plan.block.remove",
                "Removes a recurring block.",
                vec![name_prop()],
                vec![name_prop()],
                true,
            )
        },
        action(
            "plan.block.list",
            "Lists your recurring blocks.",
            vec![],
            vec![prop(
                "blocks",
                "Blocks, by name.",
                true,
                Schema::List(Box::new(Schema::Object(entry))),
            )],
            false,
        ),
    ]
}
