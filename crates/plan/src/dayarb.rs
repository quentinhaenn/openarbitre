//! Actions `plan.arbitrate` and `plan.arbitrate.apply` (ST-13 RG-ST13-8, `.ctdd/stories/ST-13/`).
//! The rules are in `arbitrate`.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, ItemOp, Property, Schema, Store, Value,
};

use crate::actions::first_sight;
use crate::agenda::Agenda;
use crate::arbitrate::{Load, Placed, Proposal, arbitrate_day};
use crate::dayplan::{DayCap, capacities, count};
use crate::item::{self, object};
use crate::question::{self, Derived};
use crate::weekplan::{candidates, date_prop, int_prop, list_of, text_prop};
use crate::{action, prop, text_schema, today, write};

/// Days read: today and the 13 after (the pushing window and the overflow reach, RG-ST13-1).
const HORIZON: u32 = 14;

/// What a call computes: today, the calendar's state, the capacities, the proposal, its questions
/// against the stored ones.
pub(crate) struct Day {
    pub today: String,
    pub source: &'static str,
    pub caps: Vec<DayCap>,
    pub plan: Proposal,
    pub stored: Derived,
}

/// The day's proposal with the capacity and the calendar's state it rests on.
pub(crate) async fn propose<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Day, ActionError> {
    let today = today(ctx.clock);
    let pile = first_sight(ctx, None).await?;
    let (caps, source) = capacities(ctx, agenda, &today, HORIZON).await?;
    let (mut list, mut later) = (Vec::new(), Vec::new());
    for c in candidates(&pile) {
        match c.planned.as_deref() {
            Some(p) if p > today.as_str() => later.push(c),
            _ => list.push(c),
        }
    }
    let pinned = question::pinned(&pile.items, &today);
    let plan = arbitrate_day(&today, &caps, &later, &list, &pinned);
    // A port failure is a different capacity: its questions are not retired (RG-ST13-5).
    let may_retire = matches!(source, "none" | "read");
    let stored = question::derive(&pile.items, &plan.questions, may_retire);
    Ok(Day {
        today,
        source,
        caps,
        plan,
        stored,
    })
}

fn placed(p: &Placed, with_to: bool) -> Value {
    let mut o = object([
        ("duration", count(p.duration)),
        ("id", Value::Str(p.id.clone())),
        ("title", Value::Str(p.title.clone())),
        ("why", Value::Str(p.why.word().into())),
    ]);
    if let Value::Object(m) = &mut o {
        if let Some(from) = &p.from {
            m.insert("from".into(), Value::Str(from.clone()));
        }
        if with_to {
            m.insert("to".into(), Value::Str(p.to.clone()));
        }
    }
    o
}

fn load(l: Load) -> Value {
    object([("load", count(l.load)), ("over", count(l.over))])
}

fn change_texts(plan: &Proposal) -> Vec<String> {
    plan.changes
        .iter()
        .map(|(id, day)| format!("{id}@{day}"))
        .collect()
}

/// `plan.arbitrate`: the proposal; writes nothing but first-sight ranks.
pub(crate) async fn arbitrate<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let Day {
        today,
        source,
        caps,
        plan,
        stored,
    } = propose(ctx, agenda).await?;
    let (capacity, blocks) = caps.first().map_or((0, 0), |c| (c.capacity, c.blocks));
    let questions = plan.questions.iter().zip(&stored.states).map(|(q, state)| {
        let options = q.options.iter().map(|(k, l)| {
            object([
                ("key", Value::Str(k.clone())),
                ("label", Value::Str(l.clone())),
            ])
        });
        object([
            ("id", Value::Str(q.id.clone())),
            ("item", Value::Str(q.item.clone())),
            ("kind", Value::Str(q.kind.into())),
            ("options", Value::List(options.collect())),
            ("state", Value::Str((*state).into())),
            ("title", Value::Str(q.title.clone())),
        ])
    });
    let warnings = plan.warnings.iter().map(|w| {
        object([
            ("duration", count(w.duration)),
            ("id", Value::Str(w.id.clone())),
            ("reason", Value::Str(w.reason.word().into())),
            ("title", Value::Str(w.title.clone())),
        ])
    });
    Ok(object([
        ("after", load(plan.after)),
        ("agenda", Value::Str(source.into())),
        ("before", load(plan.before)),
        ("blocks", count(blocks)),
        ("capacity", count(capacity)),
        (
            "changes",
            Value::List(change_texts(&plan).into_iter().map(Value::Str).collect()),
        ),
        ("date", Value::Str(today)),
        ("free", count(plan.free)),
        (
            "moves",
            Value::List(plan.moves.iter().map(|p| placed(p, true)).collect()),
        ),
        ("questions", Value::List(questions.collect())),
        (
            "retire",
            Value::List(stored.retire.iter().cloned().map(Value::Str).collect()),
        ),
        (
            "stay",
            Value::List(plan.stay.iter().map(|p| placed(p, false)).collect()),
        ),
        ("warnings", Value::List(warnings.collect())),
    ]))
}

/// The ops that store the `new` questions (when `create`) and retire the gone ones, with the count
/// created.
pub(crate) fn question_ops(
    plan: &Proposal,
    stored: &Derived,
    create: bool,
) -> (Vec<ItemOp>, usize) {
    let new = (plan.questions.iter().zip(&stored.states)).filter(|(_, s)| create && **s == "new");
    let mut ops: Vec<_> = new.map(|(q, _)| question::create(q)).collect();
    let asked = ops.len();
    ops.extend(stored.retire.iter().map(|id| question::retire_op(id)));
    (ops, asked)
}

/// `plan.arbitrate.apply`: writes all the proposal's days, or the given subset of them, in one
/// write (RG-ST13-8, as `plan.week.apply`).
pub(crate) async fn apply<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let Day { plan, stored, .. } = propose(ctx, agenda).await?;
    let given = match input {
        Value::Object(o) => match o.get("changes") {
            None => None,
            Some(Value::Str(g)) => Some(g.as_str()),
            Some(_) => Some("?"), // not text: never in a proposal
        },
        _ => None,
    };
    let texts = change_texts(&plan);
    let accepted: BTreeSet<&str> = match given {
        None => texts.iter().map(String::as_str).collect(),
        Some(g) => {
            let given: BTreeSet<&str> = g
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !given.iter().all(|c| texts.iter().any(|t| t == c)) {
                return Err(ActionError::refusal(
                    "proposal_changed",
                    "the day changed: read the proposal again with arbitre plan arbitrate",
                ));
            }
            given
        }
    };
    // `first_sight` gave every item its extension record: the day is one more field.
    let own: Vec<_> = (plan.changes.iter())
        .zip(&texts)
        .filter(|(_, t)| accepted.contains(t.as_str()))
        .map(|((id, day), _)| {
            (
                "item".to_string(),
                id.clone(),
                item::planned_change(Some(day)),
            )
        })
        .collect();
    let planned = own.len();
    let (ops, asked) = question_ops(&plan, &stored, true);
    write(&ctx.store, own, &ops).await?;
    Ok(object([
        ("asked", count(asked)),
        ("planned", count(planned)),
        ("retired", count(stored.retire.len())),
    ]))
}

fn load_props() -> Vec<Property> {
    vec![
        int_prop("load", "Minutes on today's list."),
        int_prop("over", "Minutes over the capacity, 0 when it fits."),
    ]
}

fn placed_props(with_to: bool) -> Vec<Property> {
    let mut p = vec![
        int_prop("duration", "Minutes."),
        prop(
            "from",
            "The day it had, when different.",
            false,
            Schema::Date,
        ),
        text_prop("id", "Item id."),
        text_prop("title", "Title."),
        prop(
            "why",
            "`urgent`, `slipped`, `new` or `planned`.",
            true,
            text_schema(1, None),
        ),
    ];
    if with_to {
        p.push(date_prop("to", "The day it goes to.", true));
    }
    p
}

fn arbitrate_props() -> Vec<Property> {
    let option = vec![
        text_prop("key", "`plan:<YYYY-MM-DD>`: plan the item for that day."),
        text_prop("label", "What the option does, with minutes used and over."),
    ];
    let question = vec![
        text_prop("id", "Question id, the key itself."),
        text_prop("item", "Item id."),
        text_prop("kind", "`urgent` or `overflow`."),
        list_of("options", "Two or more options.", option),
        text_prop(
            "state",
            "`new` (apply creates it), `open` (stored, unanswered) or `closed` (answered or retired).",
        ),
        text_prop("title", "What is wrong, naming the item."),
    ];
    let warning = vec![
        int_prop("duration", "Minutes."),
        text_prop("id", "Item id."),
        prop(
            "reason",
            "`too_long` or `no_room`: the item keeps its day.",
            true,
            text_schema(1, None),
        ),
        text_prop("title", "Title."),
    ];
    let load = |name: &str, what: &str| prop(name, what, true, Schema::Object(load_props()));
    vec![
        load("after", "Today's list after the changes."),
        prop(
            "agenda",
            "`none`, `read`, or why the calendar was not read.",
            true,
            text_schema(0, None),
        ),
        load("before", "Today's list now."),
        int_prop("blocks", "Minutes of today taken by recurring blocks."),
        int_prop(
            "capacity",
            "Capacity of today net of the calendar and blocks, minutes.",
        ),
        prop(
            "changes",
            "`id@YYYY-MM-DD` per task whose day is set, in stack order.",
            true,
            Schema::List(Box::new(text_schema(1, None))),
        ),
        date_prop("date", "Today.", true),
        int_prop("free", "Minutes left today after the changes."),
        list_of("moves", "Tasks sent to a later day.", placed_props(true)),
        list_of("questions", "What the tool asks today.", question),
        prop(
            "retire",
            "Ids of open questions the situation no longer asks: apply retires them.",
            true,
            Schema::List(Box::new(text_schema(1, None))),
        ),
        list_of("stay", "Tasks kept today.", placed_props(false)),
        list_of("warnings", "Tasks left on today with no change.", warning),
    ]
}

/// The two day actions.
pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        action(
            "plan.arbitrate",
            "Proposes what stays today and what moves to which day.",
            vec![],
            arbitrate_props(),
            false,
        ),
        action(
            "plan.arbitrate.apply",
            "Plans the days of the proposal, all or the given ones, if they are still proposed.",
            vec![prop(
                "changes",
                "The `changes` to accept, comma-separated; default all. Refused when one is not proposed.",
                false,
                text_schema(0, None),
            )],
            vec![
                int_prop("asked", "Questions created."),
                int_prop("planned", "Tasks planned."),
                int_prop("retired", "Questions retired."),
            ],
            true,
        ),
    ]
}
