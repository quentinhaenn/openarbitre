//! Actions `plan.week` and `plan.week.apply` (ST-12 RG-ST12-6, `.ctdd/stories/ST-12/`). The rules
//! are in `week`.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{ActionDescriptor, ActionError, Context, Property, Schema, Store, Value};

use crate::actions::first_sight;
use crate::agenda::Agenda;
use crate::dayplan::{capacities, count};
use crate::item::{self, object};
use crate::week::{self, Candidate, Line, WeekPlan};
use crate::{Pile, action, is_plan_question, prop, text_schema, today, write};

fn window_error(m: impl Into<String>) -> ActionError {
    ActionError::refusal("week_window_invalid", m.into())
}

/// `from` and `span` from the input; a present value of the wrong type is a bad window.
fn window_input(input: &Value) -> Result<(Option<&str>, Option<i64>), ActionError> {
    let Value::Object(o) = input else {
        return Ok((None, None));
    };
    let from = match o.get("from") {
        None => None,
        Some(Value::Str(s)) => Some(s.as_str()),
        Some(_) => return Err(window_error("from is a date YYYY-MM-DD")),
    };
    let span = match o.get("span") {
        None => None,
        Some(Value::Int(n)) => Some(*n),
        Some(_) => return Err(window_error("span is a number of days")),
    };
    Ok((from, span))
}

/// The stack as placement candidates, in stack order.
pub(crate) fn candidates(pile: &Pile) -> Vec<Candidate> {
    (pile.order.iter())
        .filter_map(|r| pile.find(&r.id))
        .filter(|i| !is_plan_question(i))
        .map(|i| {
            let ext = pile.ext(i);
            Candidate {
                id: i.id.clone(),
                title: i.title.clone(),
                duration: ext.duration,
                urgent: ext.urgent,
                due: i.due.clone(),
                planned: pile.planned(&i.id),
            }
        })
        .collect()
}

/// The pile and the week plan for `input`; the window is checked before anything is read.
async fn propose<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<(&'static str, WeekPlan), ActionError> {
    let today = today(ctx.clock);
    let (from, span) = window_input(input)?;
    let (from, n) = week::window(&today, from, span).map_err(window_error)?;
    let pile = first_sight(ctx, None).await?;
    let (caps, source) = capacities(ctx, agenda, &from, n).await?;
    let items = candidates(&pile);
    let plan = week::plan_week(&today, &caps, &items);
    Ok((source, plan))
}

fn line(l: &Line) -> Value {
    object([
        ("duration", count(l.duration)),
        ("id", Value::Str(l.id.clone())),
        ("new", Value::Bool(l.new)),
        ("title", Value::Str(l.title.clone())),
    ])
}

fn change_texts(plan: &WeekPlan) -> Vec<String> {
    plan.changes
        .iter()
        .map(|(id, day)| format!("{id}@{day}"))
        .collect()
}

/// `plan.week`: the proposal; writes nothing but first-sight ranks.
pub(crate) async fn week<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let (source, plan) = propose(input, ctx, agenda).await?;
    let days: Vec<Value> = plan
        .days
        .iter()
        .map(|d| {
            object([
                ("blocks", count(d.blocks)),
                ("capacity", count(d.capacity)),
                ("closed", Value::Bool(d.closed)),
                ("date", Value::Str(d.date.clone())),
                ("items", Value::List(d.items.iter().map(line).collect())),
                ("load", count(d.load)),
            ])
        })
        .collect();
    let unplaced: Vec<Value> = plan
        .unplaced
        .iter()
        .map(|u| {
            let Value::Object(mut o) = line(&u.line) else {
                unreachable!("line is an object")
            };
            o.remove("new");
            o.insert("reason".into(), Value::Str(u.reason.word().into()));
            for (k, v) in [("from", &u.from), ("suggest", &u.suggest)] {
                if let Some(v) = v {
                    o.insert(k.into(), Value::Str(v.clone()));
                }
            }
            Value::Object(o)
        })
        .collect();
    let date = |i: usize| plan.days.get(i).map(|d| d.date.clone()).unwrap_or_default();
    Ok(object([
        ("agenda", Value::Str(source.into())),
        (
            "changes",
            Value::List(change_texts(&plan).into_iter().map(Value::Str).collect()),
        ),
        ("days", Value::List(days)),
        ("from", Value::Str(date(0))),
        ("to", Value::Str(date(plan.days.len().saturating_sub(1)))),
        ("warnings", count(unplaced.len())),
        ("unplaced", Value::List(unplaced)),
    ]))
}

/// `plan.week.apply`: writes the proposal's days in one write, only if `changes` (when given) is
/// the same set (RG-ST12-6, as `plan.push`).
pub(crate) async fn apply<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let (_, plan) = propose(input, ctx, agenda).await?;
    let given = match input {
        Value::Object(o) => match o.get("changes") {
            None => None,
            Some(Value::Str(g)) => Some(g.as_str()),
            Some(_) => Some("?"), // not text: never equals a proposal
        },
        _ => None,
    };
    if let Some(given) = given {
        let given: BTreeSet<&str> = given
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let texts = change_texts(&plan);
        let proposed: BTreeSet<&str> = texts.iter().map(String::as_str).collect();
        if given != proposed {
            return Err(ActionError::refusal(
                "proposal_changed",
                "the week plan changed: read the proposal again with arbitre plan week",
            ));
        }
    }
    // `first_sight` gave every item its extension record: the day is one more field.
    let own = (plan.changes.iter())
        .map(|(id, day)| {
            let change = item::planned_change(Some(day));
            ("item".to_string(), id.clone(), change)
        })
        .collect();
    write(&ctx.store, own, &[]).await?;
    Ok(object([
        ("planned", count(plan.changes.len())),
        ("unplaced", count(plan.unplaced.len())),
    ]))
}

pub(crate) fn date_prop(name: &str, what: &str, required: bool) -> Property {
    prop(name, what, required, Schema::Date)
}

pub(crate) fn int_prop(name: &str, what: &str) -> Property {
    let int = Schema::Integer {
        minimum: None,
        maximum: None,
    };
    prop(name, what, true, int)
}

pub(crate) fn text_prop(name: &str, what: &str) -> Property {
    prop(name, what, true, text_schema(0, None))
}

fn window_props() -> Vec<Property> {
    vec![
        prop(
            "from",
            "First day, YYYY-MM-DD, today or later; default today.",
            false,
            text_schema(1, None),
        ),
        prop(
            "span",
            "Days in the window, 1 to 14; default up to Sunday (next week's from a Saturday or Sunday).",
            false,
            Schema::Integer {
                minimum: None,
                maximum: None,
            },
        ),
    ]
}

pub(crate) fn list_of(name: &str, what: &str, item: Vec<Property>) -> Property {
    prop(
        name,
        what,
        true,
        Schema::List(Box::new(Schema::Object(item))),
    )
}

fn line_props() -> Vec<Property> {
    vec![
        int_prop("duration", "Minutes."),
        text_prop("id", "Item id."),
        prop("new", "Placed by this plan.", true, Schema::Boolean),
        text_prop("title", "Title."),
    ]
}

fn week_props() -> Vec<Property> {
    let day = vec![
        int_prop("blocks", "Minutes taken by recurring blocks."),
        int_prop(
            "capacity",
            "Capacity net of the calendar and blocks, minutes.",
        ),
        prop("closed", "Weekend or absence.", true, Schema::Boolean),
        date_prop("date", "The day.", true),
        list_of("items", "Tasks on the day, in stack order.", line_props()),
        int_prop("load", "Kept plus new minutes."),
    ];
    let mut unplaced: Vec<Property> = line_props()
        .into_iter()
        .filter(|p| p.name != "new")
        .collect();
    unplaced.extend([
        date_prop("from", "The day a slipped task had.", false),
        prop(
            "reason",
            "Why it is not placed: `urgent`, `too_long` or `no_room`.",
            true,
            text_schema(1, None),
        ),
        date_prop("suggest", "On an urgent task: a day to set by hand.", false),
    ]);
    vec![
        prop(
            "agenda",
            "`none`, `read`, or why the calendar was not read.",
            true,
            text_schema(0, None),
        ),
        prop(
            "changes",
            "`id@YYYY-MM-DD` per task whose day is set.",
            true,
            Schema::List(Box::new(text_schema(1, None))),
        ),
        list_of("days", "One entry per day of the window.", day),
        date_prop("from", "First day.", true),
        date_prop("to", "Last day.", true),
        list_of("unplaced", "Tasks left without a day.", unplaced),
        int_prop("warnings", "Number of unplaced tasks."),
    ]
}

/// The two week actions.
pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    let mut apply_in = window_props();
    apply_in.push(prop(
        "changes",
        "The `changes` shown, comma-separated; refused when the plan differs.",
        false,
        text_schema(0, None),
    ));
    vec![
        action(
            "plan.week",
            "Proposes a day for each task without one, in a window of days.",
            window_props(),
            week_props(),
            false,
        ),
        action(
            "plan.week.apply",
            "Plans the days of the proposal, if it is the one shown.",
            apply_in,
            vec![
                int_prop("planned", "Tasks planned."),
                int_prop("unplaced", "Tasks left without a day."),
            ],
            true,
        ),
    ]
}
