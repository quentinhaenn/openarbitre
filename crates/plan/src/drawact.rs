//! `plan.blocks`: the plan drawn as blocks, nothing written (ST-14). No rule here: see `draw`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{ActionDescriptor, ActionError, Context, Property, Schema, Store, Value};

use crate::actions::first_sight;
use crate::agenda::Agenda;
use crate::day;
use crate::dayplan::{calendars, count};
use crate::draw::{self, DayInput, DrawItem, Drawing, Kind};
use crate::item::object;
use crate::weekplan::{
    date_prop, int_prop, list_of, text_prop, window_error, window_input, window_props,
};
use crate::{Pile, action, prop, text_schema, today, week};

fn hhmm(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn items_value(items: &[DrawItem]) -> Value {
    Value::List(
        items
            .iter()
            .map(|i| {
                object([
                    ("id", Value::Str(i.id.clone())),
                    ("minutes", count(i.minutes)),
                    ("title", Value::Str(i.title.clone())),
                ])
            })
            .collect(),
    )
}

fn kind_word(k: Kind) -> &'static str {
    match k {
        Kind::Item => "item",
        Kind::Daily => "daily",
    }
}

fn day_value(date: &str, closed: bool, d: &Drawing, tz: &jiff::tz::TimeZone) -> Value {
    let blocks = d.drawn.iter().map(|b| {
        let subject = match (b.kind, b.items.first().is_some_and(|i| i.subject.is_some())) {
            (Kind::Daily, _) => "daily",
            (Kind::Item, true) => "public",
            (Kind::Item, false) => "none",
        };
        object([
            ("items", items_value(&b.items)),
            ("key", Value::Str(b.block.key.clone())),
            ("kind", Value::Str(kind_word(b.kind).into())),
            ("minutes", count((b.block.end - b.block.start) / 60_000)),
            ("subject", Value::Str(subject.into())),
            ("view", draw::view(&b.block, tz)),
        ])
    });
    let unplaced = d.unplaced.iter().map(|u| {
        object([
            ("items", items_value(&u.items)),
            ("key", Value::Str(u.key.clone())),
            ("kind", Value::Str(kind_word(u.kind).into())),
            ("minutes", count(u.minutes)),
            ("reason", Value::Str("no_slot".into())),
        ])
    });
    object([
        ("blocks", Value::List(blocks.collect())),
        ("closed", Value::Bool(closed)),
        ("date", Value::Str(date.to_string())),
        ("unplaced", Value::List(unplaced.collect())),
    ])
}

/// The stack members planned for `date`, in stack order.
fn items_of(pile: &Pile, date: &str) -> Vec<DrawItem> {
    (pile.order.iter())
        .filter_map(|r| pile.find(&r.id))
        .filter(|i| pile.planned(&i.id).as_deref() == Some(date))
        .map(|i| DrawItem {
            id: i.id.clone(),
            title: i.title.clone(),
            minutes: pile.ext(i).duration,
            subject: pile.public(&i.id),
        })
        .collect()
}

/// The days of a window ready to draw (shared with `plan.blocks.*`).
pub(crate) struct Prepared {
    pub pile: Pile,
    pub cals: Vec<day::DayCalendar>,
    pub inputs: Vec<DayInput>,
    pub source: &'static str,
    pub in_window: usize,
    pub tz: jiff::tz::TimeZone,
}

pub(crate) async fn prepare<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Prepared, ActionError> {
    let today = today(ctx.clock);
    let (from, span) = window_input(input)?;
    let (from, n) = week::window(&today, from, span).map_err(window_error)?;
    let pile = first_sight(ctx, None).await?;
    let (cals, source) = calendars(ctx, agenda, &from, n, None).await?;
    let tz = ctx.clock.timezone();
    let now = i64::try_from(ctx.clock.now()).unwrap_or(i64::MAX);
    let mut in_window = 0;
    let (cals, inputs): (Vec<_>, Vec<_>) = cals
        .into_iter()
        .filter_map(|c| {
            let wh = draw::work_window(&c.date, &tz)?;
            let origin = day::day_bounds(&c.date, &tz)?.start;
            let lo = if c.date == today {
                wh.start.max(now)
            } else {
                wh.start
            };
            let items = items_of(&pile, &c.date);
            in_window += items.len();
            let input = DayInput {
                date: c.date.clone(),
                origin,
                free: draw::clip(&c.free, wh.start, wh.end),
                cut: lo,
                items,
            };
            Some((c, input))
        })
        .unzip();
    Ok(Prepared {
        pile,
        cals,
        inputs,
        source,
        in_window,
        tz,
    })
}

/// `plan.blocks`.
pub(crate) async fn blocks<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let Prepared {
        pile,
        cals,
        inputs,
        source,
        in_window,
        tz,
    } = prepare(input, ctx, agenda).await?;
    let drawings = draw::draw_days(&inputs, &[]); // pins come from the calendar (ST-15b)
    let days: Vec<Value> = cals
        .iter()
        .zip(&drawings)
        .map(|(c, d)| day_value(&c.date, c.closed, d, &tz))
        .collect();
    let date = |i: usize| cals.get(i).map(|c| c.date.clone()).unwrap_or_default();
    let warnings: usize = drawings.iter().map(|d| d.unplaced.len()).sum();
    Ok(object([
        ("agenda", Value::Str(source.into())),
        ("days", Value::List(days)),
        ("from", Value::Str(date(0))),
        (
            "hours",
            object([
                ("end", Value::Str(hhmm(draw::WORK_END))),
                ("start", Value::Str(hhmm(draw::WORK_START))),
            ]),
        ),
        ("to", Value::Str(date(cals.len().saturating_sub(1)))),
        ("undrawn", count(pile.order.len().saturating_sub(in_window))),
        ("warnings", count(warnings)),
        ("writable", Value::Bool(source == "read")),
    ]))
}

fn view_props() -> Vec<Property> {
    vec![
        text_prop("end", "RFC 3339."),
        text_prop("start", "RFC 3339."),
        text_prop("status", "Always `busy`."),
        text_prop("title", "The title a colleague reads."),
    ]
}

fn drawn_item_props() -> Vec<Property> {
    vec![
        text_prop("id", "Item id."),
        int_prop("minutes", "Minutes."),
        text_prop("title", "Item title (yours, not shown to colleagues)."),
    ]
}

fn block_props() -> Vec<Property> {
    vec![
        list_of("items", "The items in the block.", drawn_item_props()),
        text_prop("key", "Opaque identity of the block."),
        text_prop("kind", "`item` or `daily`."),
        int_prop("minutes", "Length."),
        text_prop(
            "subject",
            "`public`, `none` or `daily`: how the title was made.",
        ),
        prop(
            "view",
            "Everything a colleague sees.",
            true,
            Schema::Object(view_props()),
        ),
    ]
}

fn day_props() -> Vec<Property> {
    let unplaced = vec![
        list_of("items", "The items left out.", drawn_item_props()),
        text_prop("key", "Opaque identity."),
        text_prop("kind", "`item` or `daily`."),
        int_prop("minutes", "Length wanted."),
        text_prop("reason", "`no_slot`."),
    ];
    vec![
        list_of("blocks", "Blocks drawn, in stack order.", block_props()),
        prop("closed", "Weekend or absence.", true, Schema::Boolean),
        date_prop("date", "The day.", true),
        list_of("unplaced", "Without a slot.", unplaced),
    ]
}

fn output_props() -> Vec<Property> {
    vec![
        prop(
            "agenda",
            "`none`, `read`, or why the calendar was not read.",
            true,
            text_schema(0, None),
        ),
        list_of("days", "One entry per day of the window.", day_props()),
        date_prop("from", "First day.", true),
        prop(
            "hours",
            "Work hours.",
            true,
            Schema::Object(vec![
                text_prop("end", "HH:MM."),
                text_prop("start", "HH:MM."),
            ]),
        ),
        date_prop("to", "Last day.", true),
        int_prop("undrawn", "Tasks with no day in the window."),
        int_prop("warnings", "Number of unplaced entries."),
        prop(
            "writable",
            "True when the calendar was read: only then may the blocks be written.",
            true,
            Schema::Boolean,
        ),
    ]
}

pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    vec![action(
        "plan.blocks",
        "Draws the planned tasks as calendar blocks, as colleagues would see them; writes nothing.",
        window_props(),
        output_props(),
        false,
    )]
}
