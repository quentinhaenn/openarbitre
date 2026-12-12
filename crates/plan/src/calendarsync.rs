//! `plan.blocks.preview` and `plan.blocks.apply`: the drawn blocks written to the calendar
//! (ST-15b). Order: own blocks, pins, draw (ST-14), environments, reconcile and apply (ST-15a).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{
    ActionDescriptor, ActionError, Author, Context, LocalBoxFuture, Property, Schema, Store, Value,
};

use crate::agenda::{Agenda, AgendaError, Block, Event, OwnBlock, Patch};
use crate::blocksync::apply;
use crate::day;
use crate::dayplan::{ENVIRONMENTS, count};
use crate::draw;
use crate::drawact::{Prepared, prepare};
use crate::item::object;
use crate::reconcile::{Op, reconcile};
use crate::weekplan::{int_prop, list_of, text_prop, window_props};
use crate::{action, prop, text_schema};

/// Item ids to the environment of their project; absent when unknown. `None`: not readable.
pub type ItemEnvironments = Box<dyn Fn(&[String]) -> Option<BTreeMap<String, String>>>;

fn refusal(id: &str, message: &str) -> ActionError {
    ActionError::refusal(id, message.to_string())
}

/// One op as the answer shows it: word, key, title, span, environment.
fn describe(op: &Op, own: &[OwnBlock]) -> (&'static str, String, String, i64, i64, String) {
    let of = |id: &str| own.iter().find(|o| o.id == id);
    let env = |e: &Option<String>| e.clone().unwrap_or_default();
    match op {
        Op::Create(b) => (
            "create",
            b.key.clone(),
            b.title.clone(),
            b.start,
            b.end,
            env(&b.environment),
        ),
        Op::Update { id, patch } => {
            let o = of(id);
            let (s, e) = patch
                .span
                .or(o.map(|o| (o.start, o.end)))
                .unwrap_or_default();
            let title = patch.title.clone().or(o.map(|o| o.title.clone()));
            let word = if patch.span.is_some() {
                "move"
            } else {
                "retitle"
            };
            let key = o.map(|o| o.key.clone()).unwrap_or_default();
            let environment = o.map(|o| env(&o.environment)).unwrap_or_default();
            (word, key, title.unwrap_or_default(), s, e, environment)
        }
        Op::Delete { id } => {
            let o = of(id);
            (
                "delete",
                o.map(|o| o.key.clone()).unwrap_or_default(),
                o.map(|o| o.title.clone()).unwrap_or_default(),
                o.map_or(0, |o| o.start),
                o.map_or(0, |o| o.end),
                o.map(|o| env(&o.environment)).unwrap_or_default(),
            )
        }
    }
}

/// The environment all the items of a block resolve to, else why not.
fn environment_of(
    items: &[draw::DrawItem],
    known: &BTreeMap<String, String>,
) -> Result<String, &'static str> {
    let mut seen = BTreeSet::new();
    for i in items {
        match known.get(&i.id) {
            Some(e) if ENVIRONMENTS.contains(&e.as_str()) => {
                seen.insert(e.as_str());
            }
            _ => return Err("unknown_environment"),
        }
    }
    match (seen.len(), seen.first()) {
        (1, Some(e)) => Ok((*e).to_string()),
        (0, _) => Err("unknown_environment"),
        _ => Err("mixed_environments"),
    }
}

/// The agenda read live (a write checks the real calendar, not the snapshot).
struct Live<'a>(&'a dyn Agenda);

impl Agenda for Live<'_> {
    fn connected(&self) -> bool {
        self.0.connected()
    }
    fn writable(&self, environment: &str) -> bool {
        self.0.writable(environment)
    }
    fn kind(&self, environment: &str) -> &'static str {
        self.0.kind(environment)
    }
    fn account(&self) -> String {
        self.0.account()
    }
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        self.0.events(from, to)
    }
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        self.0.own_blocks(from, to)
    }
    fn create<'a>(&'a self, b: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        self.0.create(b)
    }
    fn update<'a>(
        &'a self,
        id: &'a str,
        p: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.0.update(id, p)
    }
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        self.0.delete(id)
    }
}

/// Preview (`apply` false) or write of the blocks drawn for the window.
pub(crate) async fn run<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    envs: Option<&ItemEnvironments>,
    write: bool,
) -> Result<Value, ActionError> {
    if write && ctx.author != Author::UiUser {
        return Err(refusal(
            "pilot_only",
            "writing to the calendar is the pilot's",
        ));
    }
    let pilot = ctx.author != Author::Assistant && ctx.principal.session().is_none();
    let not_ready = |m: &str| refusal("calendar_not_ready", m);
    let Some(agenda) = agenda else {
        return Err(not_ready("no calendar account is connected"));
    };
    let ready: Vec<&str> = (ENVIRONMENTS.into_iter())
        .filter(|e| agenda.writable(e))
        .collect();
    if ready.is_empty() {
        return Err(not_ready(
            "no environment has an explicitly bound, connected account",
        ));
    }
    let Prepared {
        cals,
        inputs,
        source,
        tz,
        ..
    } = prepare(input, ctx, Some(&Live(agenda))).await?;
    if source != "read" {
        return Err(refusal(
            source,
            "the calendar was not read; nothing written",
        ));
    }
    let bounds = |d: Option<&day::DayCalendar>| d.and_then(|d| day::day_bounds(&d.date, &tz));
    let (Some(first), Some(last)) = (bounds(cals.first()), bounds(cals.last())) else {
        return Err(refusal("week_window_invalid", "no day in the window"));
    };
    let window = (first.start, last.end);
    let mut own = (agenda.own_blocks(window.0, window.1).await)
        .map_err(|e| refusal(e.id(), "the calendar did not answer"))?;
    // Every own block is a pin, touched or not: a hand-moved block stays where it is.
    let pins: Vec<(String, i64)> = own.iter().map(|o| (o.key.clone(), o.start)).collect();
    let ids: Vec<String> = (inputs.iter())
        .flat_map(|d| d.items.iter().map(|i| i.id.clone()))
        .collect();
    let mut known = match envs {
        Some(f) => {
            f(&ids).ok_or_else(|| refusal("environment_unavailable", "projects unreadable"))?
        }
        None => BTreeMap::new(),
    };
    known.retain(|_, e| ENVIRONMENTS.contains(&e.as_str()));
    let drawings = draw::draw_days_in(&inputs, &pins, &known);
    let drawn: Vec<&draw::Drawn> = drawings.iter().flat_map(|d| &d.drawn).collect();
    let (mut wanted, mut unresolved) = (Vec::new(), Vec::new());
    for d in drawn {
        match environment_of(&d.items, &known) {
            Ok(e) => {
                let mut b = d.block.clone();
                b.environment = Some(e);
                wanted.push(b);
            }
            Err(why) => unresolved.push((d.block.key.clone(), why)),
        }
    }
    if let Some(e) =
        (wanted.iter().filter_map(|b| b.environment.as_deref())).find(|e| !ready.contains(e))
    {
        return Err(not_ready(&format!(
            "{e} has no explicitly bound, connected account"
        )));
    }
    // An unresolved block is left alone, on the calendar too.
    // An unresolved block's own copy (its key, or that key plus `/<env>`) is left alone.
    let held = |o: &OwnBlock| {
        (unresolved.iter()).any(|(k, _)| o.key == *k || o.key.starts_with(&format!("{k}/")))
    };
    own.retain(|o| wanted.iter().any(|b| b.key == o.key) || !held(o));
    let ops = reconcile(window, &wanted, &own)
        .map_err(|e| refusal("calendar_plan_invalid", &format!("{e:?}")))?;
    let done = if write {
        Some(apply(agenda, ops.clone()).await)
    } else {
        None
    };
    let kind = |e: &str| agenda.kind(e);
    let rows: Vec<Value> = ops
        .iter()
        .map(|op| {
            let (word, key, title, start, end, environment) = describe(op, &own);
            let result = match &done {
                None => "planned",
                Some(a) if a.done.contains(op) => "written",
                Some(a) if a.skipped.contains(op) => "skipped",
                Some(_) => "not_tried",
            };
            object([
                ("end", Value::Str(draw::rfc3339(end, &tz))),
                ("kind", Value::Str(kind(&environment).into())),
                ("environment", Value::Str(environment)),
                ("key", Value::Str(key)),
                ("op", Value::Str(word.into())),
                ("result", Value::Str(result.into())),
                ("start", Value::Str(draw::rfc3339(start, &tz))),
                ("title", Value::Str(title)),
            ])
        })
        .collect();
    let of = |w: &str| (ops.iter()).filter(|o| describe(o, &own).0 == w).count();
    let counts = object([
        ("applied", count(done.as_ref().map_or(0, |a| a.done.len()))),
        ("create", count(of("create"))),
        ("delete", count(of("delete"))),
        (
            "skipped",
            count(done.as_ref().map_or(0, |a| a.skipped.len())),
        ),
        ("unresolved", count(unresolved.len())),
        ("update", count(of("move") + of("retitle"))),
    ]);
    let stopped = done.as_ref().and_then(|a| a.stopped).map(AgendaError::id);
    let kinds = ready.iter().map(|e| {
        object([
            ("environment", Value::Str((*e).into())),
            ("kind", Value::Str(kind(e).into())),
        ])
    });
    let mut out = vec![
        ("counts", counts),
        ("kinds", Value::List(kinds.collect())),
        ("stopped", Value::Str(stopped.unwrap_or("").into())),
        ("written", Value::Bool(write)),
    ];
    if pilot {
        out.push(("operations", Value::List(rows)));
        let list = unresolved.iter().map(|(k, why)| {
            object([
                ("key", Value::Str(k.clone())),
                ("reason", Value::Str((*why).into())),
            ])
        });
        out.push(("unresolved", Value::List(list.collect())));
    }
    Ok(Value::Object(
        out.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
    ))
}

fn optional_list(name: &str, what: &str, item: Vec<Property>) -> Property {
    let mut p = list_of(name, what, item);
    p.required = false;
    p
}

fn output_props() -> Vec<Property> {
    let counts = [
        "applied",
        "create",
        "delete",
        "skipped",
        "unresolved",
        "update",
    ]
    .map(|n| int_prop(n, "Number of blocks."));
    let op = vec![
        text_prop("end", "RFC 3339."),
        text_prop("environment", "`employer` or `personal`."),
        text_prop("key", "Opaque identity of the block."),
        text_prop("kind", "`focusTime` or `plain`."),
        text_prop("op", "`create`, `move`, `retitle` or `delete`."),
        text_prop("result", "`planned`, `written`, `skipped` or `not_tried`."),
        text_prop("start", "RFC 3339."),
        text_prop("title", "The title on the calendar."),
    ];
    vec![
        prop(
            "counts",
            "Operations by kind.",
            true,
            Schema::Object(counts.into()),
        ),
        list_of(
            "kinds",
            "The kind written per environment.",
            vec![
                text_prop("environment", "`employer` or `personal`."),
                text_prop("kind", "`focusTime` or `plain`."),
            ],
        ),
        optional_list("operations", "What changes; the pilot's view only.", op),
        prop(
            "stopped",
            "Error id when an outage stopped the run, else empty.",
            true,
            text_schema(0, None),
        ),
        optional_list(
            "unresolved",
            "Blocks left alone: items with no environment or several; the pilot's view only.",
            vec![
                text_prop("key", "Opaque identity of the block."),
                text_prop("reason", "`unknown_environment` or `mixed_environments`."),
            ],
        ),
        prop(
            "written",
            "True for `plan.blocks.apply`.",
            true,
            Schema::Boolean,
        ),
    ]
}

pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    let preview = action(
        "plan.blocks.preview",
        "Shows what writing the drawn blocks to the calendar would change; writes nothing.",
        window_props(),
        output_props(),
        false,
    );
    let apply = ActionDescriptor {
        pilot_only: true,
        ..action(
            "plan.blocks.apply",
            "Writes the drawn blocks to the calendar of each block's environment.",
            window_props(),
            output_props(),
            true,
        )
    };
    vec![preview, apply]
}
