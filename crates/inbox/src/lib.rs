//! Module `inbox`: frictions and needs noted with their context, then triaged (ST-54).
//! Records `inbox/friction/<ms>-<device>`; fields in `Friction`. A screenshot is a path, never its content.

use std::collections::BTreeSet;

use arbitre_core::{
    ActionDescriptor, ActionError, ApplyError, Cause, Change, Context, LocalBoxFuture, LoggedAs,
    Module, ModuleStore, Output, Problem, Property, RecordId, RecordState, Schema, Status, Store,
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
    proposal: Vec<(&'static str, String)>,
}

/// Optional context fields, in output order.
const CONTEXT: [&str; 4] = ["project", "screen", "ref", "screenshot"];
/// Proposal fields (ST-94): target, refined text, group, who proposed, stamp (ms, strictly increasing).
const PROPOSAL: [&str; 5] = [
    "proposal_to",
    "proposal_text",
    "proposal_ref",
    "proposal_by",
    "proposal_at",
];
/// Targets a proposal may name; `done` is a pilot decision.
const PROPOSE_TO: [&str; 3] = ["story", "backlog", "drop"];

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
    let proposal = PROPOSAL
        .iter()
        .filter_map(|k| st.text(k).filter(|v| !v.is_empty()).map(|v| (*k, v)))
        .collect();
    Ok(Friction {
        id: id.into(),
        text,
        at,
        status,
        kind,
        context,
        proposal,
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
    o.extend(f.proposal.iter().map(|(k, v)| match (*k, v.parse()) {
        ("proposal_at", Ok(n)) => (*k, Value::Int(n)),
        _ => (*k, Value::Str(v.clone())),
    }));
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
        prop(
            "proposal_to",
            "Proposed target: `story`, `backlog` or `drop`.",
            false,
            any(),
        ),
        prop("proposal_text", "Proposed refined text.", false, any()),
        prop(
            "proposal_ref",
            "Proposed group (same value = duplicates).",
            false,
            any(),
        ),
        prop(
            "proposal_by",
            "Who proposed (`pilot` or a session id).",
            false,
            any(),
        ),
        prop(
            "proposal_at",
            "Stamp of the proposal, ms; changes at every proposal.",
            false,
            Schema::Integer {
                minimum: None,
                maximum: None,
            },
        ),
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

fn ids_prop() -> Property {
    prop(
        "ids",
        "Friction ids (at least one).",
        true,
        Schema::List(Box::new(string(1, 200))),
    )
}

fn outcome_props(done: &str) -> Vec<Property> {
    let ids = || Schema::List(Box::new(string(0, 200)));
    vec![
        prop(done, "Ids done.", true, ids()),
        prop(
            "skipped",
            "Ids left out with why.",
            true,
            Schema::List(Box::new(Schema::Object(vec![
                prop("id", "Friction id.", true, string(0, 200)),
                prop("why", "Refusal id.", true, string(0, 200)),
            ]))),
        ),
    ]
}

fn pilot(mut d: ActionDescriptor) -> ActionDescriptor {
    d.pilot_only = true;
    d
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
        ApplyError::Violated(v) => {
            ActionError::tool_error("write_rejected", format!("write rejected: {v:?}"))
        }
    }
}

async fn all<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Friction>, ActionError> {
    let mut v: Vec<_> = view
        .records(CATEGORY)
        .await
        .map_err(store_error)?
        .iter()
        .filter(|(_, st)| st.status == Status::Present)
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

fn unknown(id: &str) -> ActionError {
    ActionError::refusal("friction_unknown", format!("no friction {id}"))
}

fn invalid(message: &str) -> ActionError {
    ActionError::refusal("proposal_invalid", message.to_string())
}

/// Control characters removed, ends trimmed; `None` when empty or over `max` characters.
fn clean(raw: &str, max: usize) -> Option<String> {
    let t: String = raw.chars().filter(|c| !c.is_control()).collect();
    let t = t.trim();
    (!t.is_empty() && t.chars().count() <= max).then(|| t.to_string())
}

fn list_of<'a>(input: &'a Value, key: &str) -> &'a [Value] {
    match input {
        Value::Object(o) => match o.get(key) {
            Some(Value::List(l)) => l,
            _ => &[],
        },
        _ => &[],
    }
}

fn ids_of(input: &Value) -> Result<Vec<&str>, ActionError> {
    let ids: Vec<&str> = list_of(input, "ids")
        .iter()
        .filter_map(|v| match v {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();
    if ids.is_empty() {
        return Err(invalid("ids is empty"));
    }
    Ok(ids)
}

fn clear_proposal(id: &str) -> Vec<(String, String, Change)> {
    PROPOSAL
        .iter()
        .map(|k| (CATEGORY.to_string(), id.to_string(), Change::field(k, b"")))
        .collect()
}

fn outcome(done: &str, ok: Vec<String>, skipped: Vec<(String, &str)>) -> Output {
    let row = |(id, why): (String, &str)| {
        Value::Object(
            [
                ("id".to_string(), Value::Str(id)),
                ("why".to_string(), Value::Str(why.into())),
            ]
            .into(),
        )
    };
    Value::Object(
        [
            (
                done.to_string(),
                Value::List(ok.into_iter().map(Value::Str).collect()),
            ),
            (
                "skipped".to_string(),
                Value::List(skipped.into_iter().map(row).collect()),
            ),
        ]
        .into(),
    )
}

/// Stores a proposal on a `new` item; never touches status, text or ref (ST-94).
async fn propose<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let id = arg(input, "id").unwrap_or_default();
    let to = arg(input, "to");
    let given = |k, max| arg(input, k).map(|v| clean(v, max));
    let (text, link) = (given("text", 500), given("ref", 200));
    if to.is_none() && text.is_none() && link.is_none() {
        return Err(invalid("give at least one of to, text, ref"));
    }
    if to.is_some_and(|t| !PROPOSE_TO.contains(&t)) || text == Some(None) || link == Some(None) {
        return Err(invalid(
            "to is story, backlog or drop; text 1 to 500, ref 1 to 200 characters",
        ));
    }
    let Some(f) = all(&ctx.store).await?.into_iter().find(|f| f.id == id) else {
        return Err(unknown(id));
    };
    if f.status != "new" {
        return Err(ActionError::refusal(
            "friction_triaged",
            format!("friction {id} is already {}", f.status),
        ));
    }
    let prev: i64 = f
        .proposal
        .iter()
        .find(|(k, _)| *k == "proposal_at")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    let stamp = (ctx.clock.now() as i64).max(prev + 1).to_string();
    let by = ctx.principal.session().unwrap_or("pilot").to_string();
    let mut changes = Vec::new();
    for (k, v) in [
        ("proposal_to", to.map(str::to_string)),
        ("proposal_text", text.flatten()),
        ("proposal_ref", link.flatten()),
        ("proposal_by", Some(by)),
        ("proposal_at", Some(stamp)),
    ] {
        if let Some(v) = v {
            changes.push((
                CATEGORY.to_string(),
                id.to_string(),
                Change::field(k, v.as_bytes()),
            ));
        }
    }
    ctx.store.apply(&changes).await.map_err(apply_error)?;
    let st = ctx.store.state(CATEGORY, id).await.map_err(store_error)?;
    Ok(to_value(
        &decode(id, &st.expect("just written")).expect("just written"),
    ))
}

/// Applies the proposed text, ref and target (the status, when set) of each item whose stamp still matches.
async fn accept<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let ids = ids_of(input)?;
    let stamps: Vec<i64> = list_of(input, "stamps")
        .iter()
        .filter_map(|v| match v {
            Value::Int(n) => Some(*n),
            _ => None,
        })
        .collect();
    if stamps.len() != ids.len() {
        return Err(invalid("stamps must hold one stamp per id"));
    }
    let mut rows = all(&ctx.store).await?;
    let (mut done, mut skipped) = (Vec::new(), Vec::new());
    for (id, at) in ids.into_iter().zip(stamps) {
        let id = id.to_string();
        let Some(f) = rows.iter_mut().find(|f| f.id == id) else {
            skipped.push((id, "friction_unknown"));
            continue;
        };
        let field = |f: &Friction, k: &str| {
            f.proposal
                .iter()
                .find(|(c, _)| *c == k)
                .map(|(_, v)| v.clone())
        };
        let why = if f.status != "new" {
            Some("friction_triaged")
        } else if f.proposal.is_empty() {
            Some("proposal_none")
        } else if field(f, "proposal_at") != Some(at.to_string()) {
            Some("proposal_changed")
        } else {
            None
        };
        if let Some(why) = why {
            skipped.push((id, why));
            continue;
        }
        let mut changes = clear_proposal(&id);
        for (from, to) in [
            ("proposal_text", "text"),
            ("proposal_ref", "ref"),
            ("proposal_to", "status"),
        ] {
            if let Some(v) = field(f, from) {
                changes.push((
                    CATEGORY.to_string(),
                    id.clone(),
                    Change::field(to, v.as_bytes()),
                ));
            }
        }
        ctx.store.apply(&changes).await.map_err(apply_error)?;
        if let Some(to) = field(f, "proposal_to") {
            f.status = to;
        }
        f.proposal.clear();
        done.push(id);
    }
    Ok(outcome("accepted", done, skipped))
}

async fn dismiss<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let mut rows = all(&ctx.store).await?;
    let (mut done, mut skipped) = (Vec::new(), Vec::new());
    for id in ids_of(input)? {
        let Some(f) = rows.iter_mut().find(|f| f.id == id) else {
            skipped.push((id.to_string(), "friction_unknown"));
            continue;
        };
        if f.proposal.is_empty() {
            skipped.push((id.to_string(), "proposal_none"));
            continue;
        }
        ctx.store
            .apply(&clear_proposal(id))
            .await
            .map_err(apply_error)?;
        f.proposal.clear();
        done.push(id.to_string());
    }
    Ok(outcome("dismissed", done, skipped))
}

async fn delete<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let mut rows = all(&ctx.store).await?;
    let (mut done, mut skipped) = (Vec::new(), Vec::new());
    for id in ids_of(input)? {
        let Some(at) = rows.iter().position(|f| f.id == id) else {
            skipped.push((id.to_string(), "friction_unknown"));
            continue;
        };
        let gone = [(CATEGORY.to_string(), id.to_string(), Change::Delete)];
        ctx.store.apply(&gone).await.map_err(apply_error)?;
        rows.remove(at);
        done.push(id.to_string());
    }
    Ok(outcome("deleted", done, skipped))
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
            pilot(descriptor(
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
            )),
            pilot(descriptor(
                "inbox.triage",
                "Sends a friction to a story (provisional), the backlog, drops it, or closes it as done.",
                vec![
                    prop("id", "Friction id.", true, string(1, 200)),
                    prop("to", "Where it goes.", true, words(&TRIAGE)),
                ],
                entry_props(),
                true,
            )),
            descriptor(
                "inbox.propose",
                "Proposes, on a new friction, a target, a refined text and a group; changes no status, text or ref.",
                vec![
                    prop("id", "Friction id.", true, string(1, 200)),
                    prop(
                        "to",
                        "`story`, `backlog` or `drop`.",
                        false,
                        words(&PROPOSE_TO),
                    ),
                    prop(
                        "text",
                        "Refined text (1 to 500 characters).",
                        false,
                        string(1, 500),
                    ),
                    prop(
                        "ref",
                        "Group label, shared by duplicates (1 to 200 characters).",
                        false,
                        string(1, 200),
                    ),
                ],
                entry_props(),
                true,
            ),
            pilot(descriptor(
                "inbox.accept",
                "Applies the shown proposals' text, ref and target (the target becomes the status); skips an item whose proposal moved.",
                vec![
                    ids_prop(),
                    prop(
                        "stamps",
                        "The `proposal_at` of each id as shown, same order.",
                        true,
                        Schema::List(Box::new(Schema::Integer {
                            minimum: None,
                            maximum: None,
                        })),
                    ),
                ],
                outcome_props("accepted"),
                true,
            )),
            pilot(descriptor(
                "inbox.dismiss",
                "Clears the proposals of the given frictions.",
                vec![ids_prop()],
                outcome_props("dismissed"),
                true,
            )),
            pilot(descriptor(
                "inbox.delete",
                "Deletes the given frictions, whatever their status.",
                vec![ids_prop()],
                outcome_props("deleted"),
                true,
            )),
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
                "inbox.propose" => propose(&input, ctx).await,
                "inbox.accept" => accept(&input, ctx).await,
                "inbox.dismiss" => dismiss(&input, ctx).await,
                "inbox.delete" => delete(&input, ctx).await,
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
