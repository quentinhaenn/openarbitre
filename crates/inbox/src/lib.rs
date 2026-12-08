//! Module `inbox`: frictions and needs noted with their context, then triaged (ST-54).
//! Records `inbox/friction/<ms>-<device>`; fields in `Friction`. A screenshot is a path, never its content.

use std::collections::BTreeSet;

use arbitre_core::{
    ActionDescriptor, ActionError, ApplyError, Cause, Change, Context, LocalBoxFuture, LoggedAs,
    Module, ModuleStore, Output, Problem, Property, RecordId, RecordState, Schema, Store,
    StoreError, Value,
};

const CATEGORY: &str = "friction";
const KINDS: [&str; 2] = ["friction", "need"];
/// Statuses a triaged item can hold: `story` is provisional (to refine), `drop` and `done` are final (ST-91).
const TRIAGE: [&str; 4] = ["story", "backlog", "drop", "done"];

pub struct Inbox;

/// One friction as stored; `status` is `new` until triaged.
#[derive(Debug, PartialEq, Eq)]
struct Friction {
    id: String,
    text: String,
    at: i64,
    status: String,
    kind: String,
    context: Vec<(&'static str, String)>,
}

/// Optional context fields, in output order.
const CONTEXT: [&str; 4] = ["project", "screen", "ref", "screenshot"];

fn decode(id: &str, st: &RecordState) -> Result<Friction, &'static str> {
    let text = st
        .text("text")
        .filter(|t| !t.is_empty())
        .ok_or("text is missing")?;
    let at = st
        .text("at")
        .and_then(|t| t.parse().ok())
        .ok_or("at is not a number")?;
    let status = st.text("status").unwrap_or_else(|| "new".into());
    if status != "new" && !TRIAGE.contains(&status.as_str()) {
        return Err("status is unknown");
    }
    let kind = st.text("kind").unwrap_or_else(|| "friction".into());
    if !KINDS.contains(&kind.as_str()) {
        return Err("kind is unknown");
    }
    let context = CONTEXT
        .iter()
        .filter_map(|k| st.text(k).map(|v| (*k, v)))
        .collect();
    Ok(Friction {
        id: id.into(),
        text,
        at,
        status,
        kind,
        context,
    })
}

fn to_value(f: &Friction) -> Value {
    let mut o = vec![
        ("id", Value::Str(f.id.clone())),
        ("text", Value::Str(f.text.clone())),
        ("at", Value::Int(f.at)),
        ("status", Value::Str(f.status.clone())),
        ("kind", Value::Str(f.kind.clone())),
    ];
    o.extend(f.context.iter().map(|(k, v)| (*k, Value::Str(v.clone()))));
    Value::Object(o.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn string(min: u64, max: u64) -> Schema {
    Schema::String {
        min_length: Some(min),
        max_length: Some(max),
    }
}

fn prop(name: &str, description: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: description.into(),
        required,
        schema,
    }
}

fn words(w: &[&str]) -> Schema {
    Schema::Enum(w.iter().map(|s| s.to_string()).collect())
}

fn entry_props() -> Vec<Property> {
    let any = || Schema::String {
        min_length: None,
        max_length: None,
    };
    vec![
        prop("id", "Friction id.", true, any()),
        prop("text", "What the friction is.", true, any()),
        prop(
            "at",
            "Time noted, ms since the epoch.",
            true,
            Schema::Integer {
                minimum: None,
                maximum: None,
            },
        ),
        prop(
            "status",
            "`new`, `story` (provisional), `backlog`, `drop` or `done`.",
            true,
            any(),
        ),
        prop("kind", "`friction` or `need`.", true, any()),
        prop("project", "Project it happened in.", false, any()),
        prop("screen", "Screen it happened on.", false, any()),
        prop("ref", "Request or story it concerns.", false, any()),
        prop("screenshot", "Local path of a screenshot.", false, any()),
    ]
}

fn descriptor(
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

fn arg<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    match input {
        Value::Object(o) => match o.get(key) {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

fn store_error(e: StoreError) -> ActionError {
    let (id, msg) = match e {
        StoreError::StorageFull => ("storage_full", "storage is full".to_string()),
        StoreError::Corrupted(d) => ("storage_corrupted", format!("store damaged: {d:?}")),
        StoreError::Unavailable(Cause::Busy) => ("storage_busy", "store is busy".to_string()),
        StoreError::Unavailable(c) => ("storage_unavailable", format!("store unavailable: {c:?}")),
    };
    ActionError::tool_error(id, msg)
}

fn apply_error(e: ApplyError) -> ActionError {
    match e {
        ApplyError::Store(s) => store_error(s),
        ApplyError::Rejected(r) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {r:?}"))
        }
    }
}

async fn all<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Friction>, ActionError> {
    let mut v: Vec<_> = view
        .records(CATEGORY)
        .await
        .map_err(store_error)?
        .iter()
        .filter_map(|(id, st)| decode(id, st).ok())
        .collect();
    v.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
    Ok(v)
}

async fn add<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let text = arg(input, "text").unwrap_or_default().trim();
    if text.is_empty() {
        return Err(ActionError::refusal(
            "friction_empty",
            "a friction needs some text",
        ));
    }
    if arg(input, "screenshot").is_some_and(|p| p.contains("://")) {
        return Err(ActionError::refusal(
            "screenshot_not_local",
            "a screenshot is a local file path, not a URL",
        ));
    }
    let device = ctx.store.device().await.map_err(store_error)?.hex();
    let mut at = ctx.clock.now();
    let id = loop {
        let id = format!("{at}-{device}");
        if ctx
            .store
            .state(CATEGORY, &id)
            .await
            .map_err(store_error)?
            .is_none()
        {
            break id;
        }
        at += 1;
    };
    let at_text = at.to_string();
    let kind = arg(input, "kind").unwrap_or("friction");
    let mut changes = vec![("text", text), ("at", &at_text), ("kind", kind)]
        .into_iter()
        .map(|(k, v)| {
            (
                CATEGORY.to_string(),
                id.clone(),
                Change::field(k, v.as_bytes()),
            )
        })
        .collect::<Vec<_>>();
    for k in CONTEXT {
        if let Some(v) = arg(input, k).map(str::trim).filter(|v| !v.is_empty()) {
            changes.push((CATEGORY.into(), id.clone(), Change::field(k, v.as_bytes())));
        }
    }
    ctx.store.apply(&changes).await.map_err(apply_error)?;
    let st = ctx
        .store
        .state(CATEGORY, &id)
        .await
        .map_err(store_error)?
        .expect("just written");
    Ok(to_value(&decode(&id, &st).expect("just written")))
}

async fn list<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let want = arg(input, "status").unwrap_or("new");
    let rows = all(&ctx.store).await?;
    let rows = rows
        .iter()
        .filter(|f| want == "all" || f.status == want)
        .map(to_value)
        .collect();
    Ok(Value::Object(
        [("frictions".to_string(), Value::List(rows))].into(),
    ))
}

async fn triage<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let id = arg(input, "id").unwrap_or_default();
    let to = arg(input, "to").unwrap_or_default();
    let found = all(&ctx.store).await?.into_iter().find(|f| f.id == id);
    let Some(mut f) = found else {
        return Err(ActionError::refusal(
            "friction_unknown",
            format!("no friction {id}"),
        ));
    };
    if matches!(f.status.as_str(), "drop" | "done") || f.status == to {
        return Err(ActionError::refusal(
            "friction_triaged",
            format!("friction {id} is already {}", f.status),
        ));
    }
    let change = Change::field("status", to.as_bytes());
    ctx.store
        .apply(&[(CATEGORY.into(), id.into(), change)])
        .await
        .map_err(apply_error)?;
    f.status = to.into();
    Ok(to_value(&f))
}

/// Refines an open item: new text and/or the story or PR it became (`ref`).
async fn edit<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let id = arg(input, "id").unwrap_or_default();
    let Some(mut f) = all(&ctx.store).await?.into_iter().find(|f| f.id == id) else {
        return Err(ActionError::refusal(
            "friction_unknown",
            format!("no friction {id}"),
        ));
    };
    if matches!(f.status.as_str(), "drop" | "done") {
        return Err(ActionError::refusal(
            "friction_closed",
            format!("friction {id} is closed ({})", f.status),
        ));
    }
    let given = |k| arg(input, k).map(str::trim);
    let (text, link) = (given("text"), given("ref"));
    if text.is_some_and(str::is_empty) || link.is_some_and(str::is_empty) {
        return Err(ActionError::refusal(
            "friction_empty",
            "text and ref cannot be blank",
        ));
    }
    let mut changes = Vec::new();
    for (k, v) in [("text", text), ("ref", link)] {
        let Some(v) = v else { continue };
        changes.push((
            CATEGORY.to_string(),
            id.to_string(),
            Change::field(k, v.as_bytes()),
        ));
        if k == "text" {
            f.text = v.into();
        } else if let Some(c) = f.context.iter_mut().find(|(c, _)| *c == "ref") {
            c.1 = v.into();
        } else {
            f.context.push(("ref", v.into()));
        }
    }
    ctx.store.apply(&changes).await.map_err(apply_error)?;
    Ok(to_value(&f))
}

impl<S: Store> Module<S> for Inbox {
    fn id(&self) -> &'static str {
        "inbox"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        vec![
            descriptor(
                "inbox.add",
                "Notes a friction with where it happened.",
                vec![
                    prop(
                        "text",
                        "What the friction is (1 to 500 characters).",
                        true,
                        string(1, 500),
                    ),
                    prop(
                        "kind",
                        "A friction (default) or a need.",
                        false,
                        words(&KINDS),
                    ),
                    prop("project", "Project it happened in.", false, string(1, 200)),
                    prop("screen", "Screen it happened on.", false, string(1, 200)),
                    prop(
                        "ref",
                        "Request or story it concerns.",
                        false,
                        string(1, 200),
                    ),
                    prop(
                        "screenshot",
                        "Local path of a screenshot (kept as a path).",
                        false,
                        string(1, 1000),
                    ),
                ],
                entry_props(),
                true,
            ),
            descriptor(
                "inbox.list",
                "Lists frictions, oldest first.",
                vec![prop(
                    "status",
                    "Which ones (default `new`).",
                    false,
                    words(&["new", "story", "backlog", "drop", "done", "all"]),
                )],
                vec![prop(
                    "frictions",
                    "Frictions.",
                    true,
                    Schema::List(Box::new(Schema::Object(entry_props()))),
                )],
                false,
            ),
            descriptor(
                "inbox.edit",
                "Refines an open friction: its text and/or the story or PR it became.",
                vec![
                    prop("id", "Friction id.", true, string(1, 200)),
                    prop(
                        "text",
                        "New text (1 to 500 characters).",
                        false,
                        string(1, 500),
                    ),
                    prop("ref", "Story id or PR it became.", false, string(1, 200)),
                ],
                entry_props(),
                true,
            ),
            descriptor(
                "inbox.triage",
                "Sends a friction to a story (provisional), the backlog, drops it, or closes it as done.",
                vec![
                    prop("id", "Friction id.", true, string(1, 200)),
                    prop("to", "Where it goes.", true, words(&TRIAGE)),
                ],
                entry_props(),
                true,
            ),
        ]
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            match action {
                "inbox.add" => add(&input, ctx).await,
                "inbox.list" => list(&input, ctx).await,
                "inbox.edit" => edit(&input, ctx).await,
                _ => triage(&input, ctx).await,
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
            for (category, id) in records.iter().filter(|(c, _)| c == CATEGORY) {
                let Some(st) = view.state(category, id).await? else {
                    continue;
                };
                if let Err(message) = decode(id, &st) {
                    problems.push(Problem {
                        record: RecordId {
                            module: "inbox".into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: "friction_unreadable".into(),
                        message: message.into(),
                    });
                }
            }
            Ok(problems)
        })
    }
}
