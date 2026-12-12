//! Actions of the day: capacity, day summary, overflow proposal, push (ST-59,
//! `.ctdd/stories/ST-59/`). No rule lives here: the rules are in `day`.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::{ActionError, Change, Context, Item, Property, Schema, Status, Store, Value};

use crate::actions::first_sight;
use crate::agenda::Agenda;
use crate::block::{self, Recurring};
use crate::item::{self, object};
use crate::{Pile, blockact, day, map_store, own_changes, prop, today, write};

fn int_schema() -> Schema {
    Schema::Integer {
        minimum: None,
        maximum: None,
    }
}

fn text_schema() -> Schema {
    Schema::String {
        min_length: None,
        max_length: None,
    }
}

pub(crate) fn count(n: impl TryInto<i64>) -> Value {
    Value::Int(n.try_into().unwrap_or(i64::MAX))
}

/// Environments with a capacity record; `employer` is the default and owns `settings/capacity`
/// (ST-84 RG-84-4).
pub(crate) const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];

fn capacity_record(environment: &str) -> &'static str {
    if environment == "personal" {
        "capacity-personal"
    } else {
        "capacity"
    }
}

/// `personal` may be 0 again (F-9); `employer` keeps 1 to 1440.
fn decode_default(environment: &str, text: &str) -> Option<u32> {
    if environment == "personal" {
        day::decode_day_capacity(text).ok()
    } else {
        day::decode_capacity(text).ok()
    }
}

fn default_of(environment: &str) -> u32 {
    if environment == "personal" {
        0
    } else {
        day::DEFAULT_CAPACITY
    }
}

/// The capacity of each weekday of one environment in minutes, Monday first: its own setting, else
/// the default (`minutes`, or 6 h) on Monday to Friday and 0 on Saturday and Sunday (ST-75).
/// `personal` without a record counts 0 (A-6).
async fn env_capacity<S: Store>(
    ctx: &Context<'_, S>,
    environment: &str,
) -> Result<day::WeekCaps, ActionError> {
    let st = ctx
        .store
        .state("settings", capacity_record(environment))
        .await
        .map_err(map_store)?;
    if st.is_none() && environment == "personal" {
        return Ok([0; 7]);
    }
    let field = |name: &str| st.as_ref().and_then(|s| s.text(name));
    let base = field("minutes")
        .and_then(|t| decode_default(environment, &t))
        .unwrap_or(default_of(environment));
    let mut caps = [base, base, base, base, base, 0, 0];
    for (cap, word) in caps.iter_mut().zip(block::WORDS) {
        if let Some(m) = field(word).and_then(|t| day::decode_day_capacity(&t).ok()) {
            *cap = m;
        }
    }
    Ok(caps)
}

/// The day capacity: one environment's, else the sum over the environments (A-6), at most a whole day.
async fn capacity<S: Store>(
    ctx: &Context<'_, S>,
    only: Option<&str>,
) -> Result<day::WeekCaps, ActionError> {
    if let Some(env) = only {
        return env_capacity(ctx, env).await;
    }
    let mut sum = [0u32; 7];
    for env in ENVIRONMENTS {
        for (t, c) in sum.iter_mut().zip(env_capacity(ctx, env).await?) {
            *t = t.saturating_add(c).min(day::MAX_CAPACITY);
        }
    }
    Ok(sum)
}

fn override_id(environment: &str, date: &str) -> String {
    format!("{environment}/{date}")
}

/// The day overrides of one environment (`capacity_day/<env>/<date>`), by date; one that does not
/// decode is ignored (`revalidate` names it).
async fn env_overrides<S: Store>(
    ctx: &Context<'_, S>,
    environment: &str,
) -> Result<day::DayOverrides, ActionError> {
    let prefix = override_id(environment, "");
    let records = ctx.store.records("capacity_day").await.map_err(map_store)?;
    Ok(records
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter_map(|(id, st)| {
            let date = id.strip_prefix(&prefix)?.to_string();
            Some((date, day::decode_day_capacity(&st.text("minutes")?).ok()?))
        })
        .collect())
}

/// The overrides of one environment, else for the sum: each overridden date adds each
/// environment's effective minutes (its override, else its weekday's).
async fn overrides<S: Store>(
    ctx: &Context<'_, S>,
    only: Option<&str>,
) -> Result<day::DayOverrides, ActionError> {
    if let Some(env) = only {
        return env_overrides(ctx, env).await;
    }
    let mut each = Vec::new();
    for env in ENVIRONMENTS {
        each.push((
            env_overrides(ctx, env).await?,
            env_capacity(ctx, env).await?,
        ));
    }
    let dates: BTreeSet<&String> = each.iter().flat_map(|(o, _)| o.keys()).collect();
    Ok(dates
        .into_iter()
        .map(|d| {
            let sum: u32 = (each.iter())
                .map(|(o, b)| {
                    o.get(d)
                        .copied()
                        .or_else(|| day::base_of(b, d))
                        .unwrap_or(0)
                })
                .sum();
            (d.clone(), sum.min(day::MAX_CAPACITY))
        })
        .collect())
}

/// The `environment` input of `plan.capacity.*`: absent is `employer`.
fn environment_of(input: &Value) -> Result<&'static str, ActionError> {
    let bad = || ActionError::refusal("environment_invalid", "environment is employer or personal");
    match input {
        Value::Object(o) => match o.get("environment") {
            None => Ok("employer"),
            Some(Value::Str(e)) => ENVIRONMENTS.into_iter().find(|k| k == e).ok_or_else(bad),
            Some(_) => Err(bad()),
        },
        _ => Ok("employer"),
    }
}

/// What one day offers: its capacity net of the recurring blocks, and the minutes they take.
pub(crate) struct DayCap {
    pub date: String,
    /// Weekend or an all-day absence (the calendar's `closed`).
    pub closed: bool,
    pub capacity: u32,
    pub blocks: u32,
}

/// Capacity of the `n` days from `from`, one agenda read: the calendar's when an agenda reads, else
/// the weekday settings, less the blocks; with the reason (`none`, `read` or the port
/// error id). ST-09 RG-ST09-4, ST-12 RG-ST12-2, 7.
pub(crate) async fn capacities<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    from: &str,
    n: u32,
) -> Result<(Vec<DayCap>, &'static str), ActionError> {
    capacities_in(ctx, agenda, from, n, None).await
}

/// The calendar of each of the `n` days from `from`, one agenda read, with the reason
/// (`none`, `read` or the port error id); a failing port gives the bare days.
pub(crate) async fn calendars<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    from: &str,
    n: u32,
    env: Option<&str>,
) -> Result<(Vec<day::DayCalendar>, &'static str), ActionError> {
    let bases = capacity(ctx, env).await?;
    let over = overrides(ctx, env).await?;
    let tz = ctx.clock.timezone();
    let (cals, source) = match agenda {
        None => (day::bare_days(&bases, &over, &tz, from, n), "none"),
        Some(a) => match read(ctx, a, &bases, &over, &tz, from, n, env).await {
            Ok(days) => (days, "read"),
            Err(e) => (day::bare_days(&bases, &over, &tz, from, n), e.id()),
        },
    };
    Ok((cals, source))
}

/// `day::read_days` through the snapshot when the agenda has one.
#[allow(clippy::too_many_arguments)]
async fn read<S: Store>(
    ctx: &Context<'_, S>,
    agenda: &dyn Agenda,
    bases: &day::WeekCaps,
    over: &day::DayOverrides,
    tz: &jiff::tz::TimeZone,
    from: &str,
    n: u32,
    env: Option<&str>,
) -> Result<Vec<day::DayCalendar>, crate::agenda::AgendaError> {
    let Some((start, end)) = day::days_window(from, n, tz) else {
        return Ok(Vec::new());
    };
    let events = crate::calsnap::events(ctx, agenda, start, end).await?;
    Ok(day::days_of(events, bases, over, tz, from, n, env))
}

/// `capacities` for one environment (ST-95), the sum when `None`.
async fn capacities_in<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    from: &str,
    n: u32,
    env: Option<&str>,
) -> Result<(Vec<DayCap>, &'static str), ActionError> {
    let (cals, source) = calendars(ctx, agenda, from, n, env).await?;
    let blocks: Vec<Recurring> = blockact::stored(ctx)
        .await?
        .into_iter()
        .filter_map(|(_, b)| b.ok())
        .filter(|b| env.is_none_or(|e| b.environment == e))
        .collect();
    let caps = cals
        .iter()
        .filter_map(|d| {
            let weekday = d.date.parse::<jiff::civil::Date>().ok()?.weekday();
            let blocks = block::taken(&blocks, weekday, d.capacity);
            Some(DayCap {
                date: d.date.clone(),
                closed: d.closed,
                capacity: d.capacity - blocks,
                blocks,
            })
        })
        .collect();
    Ok((caps, source))
}

/// Capacity of one date: `capacities` for a single day.
pub(crate) async fn capacity_of<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    date: &str,
) -> Result<(DayCap, &'static str), ActionError> {
    capacity_of_in(ctx, agenda, date, None).await
}

async fn capacity_of_in<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
    date: &str,
    env: Option<&str>,
) -> Result<(DayCap, &'static str), ActionError> {
    let (caps, source) = capacities_in(ctx, agenda, date, 1, env).await?;
    let cap = caps
        .into_iter()
        .next()
        .ok_or_else(|| ActionError::tool_error("internal_error", "the date is not a date"))?;
    Ok((cap, source))
}

pub(crate) fn capacity_props() -> Vec<Property> {
    vec![prop(
        "minutes",
        "Minutes of work in a day, 1 to 1440; with a weekday, 0 closes it.",
        true,
        Schema::Integer {
            minimum: Some(0),
            maximum: Some(i64::from(day::MAX_CAPACITY)),
        },
    )]
}

pub(crate) fn environment_prop() -> Property {
    prop(
        "environment",
        "`employer` (default) or `personal`.",
        false,
        Schema::Enum(ENVIRONMENTS.iter().map(|e| (*e).to_string()).collect()),
    )
}

pub(crate) fn capacity_set_props() -> Vec<Property> {
    let mut props = capacity_props();
    props.push(environment_prop());
    props.push(date_prop(
        "Set this date only, 0 closes it; wins over the weekday's capacity.",
    ));
    props.push(prop(
        "weekday",
        "Set this weekday only (mon to sun); without it, the default of Monday to Friday.",
        false,
        Schema::Enum(block::WORDS.iter().map(|w| (*w).to_string()).collect()),
    ));
    props
}

pub(crate) fn date_prop(what: &str) -> Property {
    prop("date", what, false, text_schema())
}

pub(crate) fn capacity_show_props() -> Vec<Property> {
    let mut props = capacity_props();
    props[0].description = "The default minutes of Monday to Friday.".to_string();
    for w in block::WORDS {
        props.push(prop(
            w,
            "Minutes of this weekday, 0 when closed.",
            false,
            Schema::Integer {
                minimum: Some(0),
                maximum: Some(i64::from(day::MAX_CAPACITY)),
            },
        ));
    }
    props.push(prop(
        "base",
        "With a `date`: the capacity of its weekday.",
        false,
        Schema::Integer {
            minimum: Some(0),
            maximum: Some(i64::from(day::MAX_CAPACITY)),
        },
    ));
    props.push(prop(
        "overridden",
        "With a `date`: whether the date has its own capacity.",
        false,
        Schema::Boolean,
    ));
    props
}

fn date_of(input: &Value) -> Result<Option<String>, ActionError> {
    match input {
        Value::Object(o) => match o.get("date") {
            None => Ok(None),
            Some(Value::Str(d)) if day::valid_date(d) => Ok(Some(d.clone())),
            Some(_) => Err(ActionError::refusal("date_invalid", "date is YYYY-MM-DD")),
        },
        _ => Ok(None),
    }
}

pub(crate) async fn capacity_show<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let env = environment_of(input)?;
    if let Some(date) = date_of(input)? {
        let base = day::base_of(&env_capacity(ctx, env).await?, &date).unwrap_or(0);
        let over = env_overrides(ctx, env).await?.get(&date).copied();
        return Ok(object([
            ("base", Value::Int(i64::from(base))),
            ("minutes", Value::Int(i64::from(over.unwrap_or(base)))),
            ("overridden", Value::Bool(over.is_some())),
        ]));
    }
    let st = ctx
        .store
        .state("settings", capacity_record(env))
        .await
        .map_err(map_store)?;
    let base = st
        .and_then(|s| s.text("minutes"))
        .and_then(|t| decode_default(env, &t))
        .unwrap_or(default_of(env));
    let mut shown = BTreeMap::from([("minutes".to_string(), Value::Int(i64::from(base)))]);
    for (w, m) in block::WORDS.iter().zip(env_capacity(ctx, env).await?) {
        shown.insert((*w).to_string(), Value::Int(i64::from(m)));
    }
    Ok(Value::Object(shown))
}

/// `plan.capacity.set`: the setting record next to the weights (RG-ST59-3); with a `weekday`, that
/// day's own capacity, 0 allowed (ST-75).
pub(crate) async fn capacity_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Value, ActionError> {
    let env = environment_of(input)?;
    let get = |k: &str| match input {
        Value::Object(o) => o.get(k).cloned(),
        _ => None,
    };
    if let Some(date) = date_of(input)? {
        let given = match get("minutes") {
            Some(Value::Int(m)) => day::decode_day_capacity(&m.to_string()).ok(),
            _ => None,
        };
        let Some(m) = given else {
            return Err(ActionError::refusal(
                "capacity_out_of_range",
                format!("capacity is 0 to {} minutes", day::MAX_CAPACITY),
            ));
        };
        let own = vec![(
            "capacity_day".to_string(),
            override_id(env, &date),
            Change::field("minutes", m.to_string().as_bytes()),
        )];
        write(&ctx.store, own, &[]).await?;
        return Ok(object([("minutes", Value::Int(i64::from(m)))]));
    }
    let field = match get("weekday") {
        None => "minutes".to_string(),
        Some(Value::Str(w)) if block::WORDS.contains(&w.as_str()) => w,
        Some(_) => {
            return Err(ActionError::refusal(
                "capacity_out_of_range",
                "weekday is mon, tue, wed, thu, fri, sat or sun",
            ));
        }
    };
    let given = match get("minutes") {
        Some(Value::Int(m)) if field == "minutes" => decode_default(env, &m.to_string()),
        Some(Value::Int(m)) => day::decode_day_capacity(&m.to_string()).ok(),
        _ => None,
    };
    let Some(m) = given else {
        return Err(ActionError::refusal(
            "capacity_out_of_range",
            format!(
                "capacity is {} to {} minutes",
                u8::from(field == "minutes" && env != "personal"),
                day::MAX_CAPACITY
            ),
        ));
    };
    let own = vec![(
        "settings".to_string(),
        capacity_record(env).to_string(),
        Change::field(&field, m.to_string().as_bytes()),
    )];
    write(&ctx.store, own, &[]).await?;
    Ok(object([("minutes", Value::Int(i64::from(m)))]))
}

/// The day list (the stack without the `later` items, in stack order) and how many of it fit.
fn day_list<'a>(pile: &'a Pile, today: &str, capacity: u32) -> (Vec<&'a Item>, usize) {
    let list: Vec<&Item> = pile
        .order
        .iter()
        .filter_map(|r| pile.find(&r.id))
        .filter(|i| !day::later(pile.planned(&i.id).as_deref(), true, today))
        .collect();
    let durations: Vec<u32> = list.iter().map(|i| pile.ext(i).duration).collect();
    let fits = day::fits(&durations, capacity);
    (list, fits)
}

fn total(pile: &Pile, items: &[&Item]) -> u64 {
    items.iter().map(|i| u64::from(pile.ext(i).duration)).sum()
}

/// `plan.day`: planned load against capacity, where it runs out (RG-ST59-4). With `environment`,
/// that environment's capacity against the whole day list (ST-95).
// ponytail: items carry no environment, so the load stays global; per-environment load and busy
// time when ST-86 joins project to environment.
pub(crate) async fn summary<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let env = match input {
        Value::Object(o) if o.contains_key("environment") => Some(environment_of(input)?),
        _ => None,
    };
    let pile = first_sight(ctx, None).await?;
    let today = today(ctx.clock);
    let (day_cap, source) = capacity_of_in(ctx, agenda, &today, env).await?;
    let cap = day_cap.capacity;
    let (list, fits) = day_list(&pile, &today, cap);
    let load = total(&pile, &list);
    let slipped = pile
        .order
        .iter()
        .filter(|r| day::slipped(pile.planned(&r.id).as_deref(), true, &today))
        .count();
    let over = load.saturating_sub(u64::from(cap));
    let later = (pile.order.iter())
        .filter_map(|r| pile.find(&r.id))
        .filter(|i| day::later(pile.planned(&i.id).as_deref(), true, &today))
        .count();
    Ok(object([
        ("agenda", Value::Str(source.into())),
        ("blocks", Value::Int(i64::from(day_cap.blocks))),
        ("capacity", Value::Int(i64::from(cap))),
        ("date", Value::Str(today)),
        ("fits", count(fits)),
        ("later", count(later)),
        ("load", count(load)),
        ("over", count(over)),
        ("overflow", Value::Bool(over > 0)),
        ("slipped", count(slipped)),
    ]))
}

/// `plan.day.timeline`: the day's calendar events and the tool's own blocks, as local minutes of
/// the day (with its title, ST-84). Declined and "available" events take no time and are left out.
pub(crate) async fn timeline<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let tz = ctx.clock.timezone();
    let date = today(ctx.clock);
    let win = day::day_bounds(&date, &tz)
        .ok_or_else(|| ActionError::tool_error("internal_error", "the date is not a date"))?;
    let (source, events) = match agenda {
        None => ("none", Vec::new()),
        Some(a) => match crate::calsnap::events(ctx, a, win.start, win.end).await {
            Ok(e) => ("read", e),
            Err(e) => (e.id(), Vec::new()),
        },
    };
    // Wall-clock minute (a DST day has 23 or 25 hours); outside the day, 0 or 1440.
    let minute = |ms: i64| {
        if ms <= win.start {
            return 0;
        }
        if ms >= win.end {
            return 1440;
        }
        jiff::Timestamp::from_millisecond(ms).map_or(0, |t| {
            let z = t.to_zoned(tz.clone());
            i64::from(z.hour()) * 60 + i64::from(z.minute())
        })
    };
    let mut shown: Vec<_> = events
        .iter()
        .filter(|e| {
            e.start < e.end
                && e.start < win.end
                && e.end > win.start
                && (e.own || (!e.free && e.response != crate::agenda::Response::Declined))
        })
        .collect();
    shown.sort_by_key(|e| (e.start, e.end));
    let rows = shown
        .into_iter()
        .map(|e| {
            let kind = if e.own { "block" } else { "meeting" };
            object([
                ("all_day", Value::Bool(e.all_day)),
                ("from", Value::Int(minute(e.start))),
                ("kind", Value::Str(kind.into())),
                ("title", Value::Str(e.title.clone())),
                ("to", Value::Int(minute(e.end))),
            ])
        })
        .collect();
    let now = i64::try_from(ctx.clock.now()).unwrap_or(win.end);
    Ok(object([
        ("agenda", Value::Str(source.into())),
        ("date", Value::Str(date)),
        ("events", Value::List(rows)),
        ("now", Value::Int(minute(now))),
    ]))
}

pub(crate) fn timeline_props() -> Vec<Property> {
    let int = |name: &str, what: &str| prop(name, what, true, int_schema());
    let row = vec![
        prop("all_day", "An all-day event.", true, Schema::Boolean),
        int("from", "Local minute of the day it starts, 0 to 1440."),
        prop(
            "kind",
            "`meeting` or `block` (written by the tool).",
            true,
            text_schema(),
        ),
        prop(
            "title",
            "The event's title, empty when none.",
            true,
            text_schema(),
        ),
        int("to", "Local minute of the day it ends, 0 to 1440."),
    ];
    vec![
        agenda_prop(),
        prop("date", "Today.", true, text_schema()),
        prop(
            "events",
            "Today's events, by start.",
            true,
            Schema::List(Box::new(Schema::Object(row))),
        ),
        int("now", "Local minute of the day now."),
    ]
}

/// The `agenda` output property shared by `plan.day`, `plan.overflow` and `plan.push`.
fn agenda_prop() -> Property {
    prop(
        "agenda",
        "`none`, `read`, or why the calendar was not read.",
        true,
        text_schema(),
    )
}

pub(crate) fn summary_input() -> Vec<Property> {
    vec![environment_prop()]
}

pub(crate) fn summary_props() -> Vec<Property> {
    let int = |name: &str, what: &str| prop(name, what, true, int_schema());
    vec![
        agenda_prop(),
        int("blocks", "Minutes of the day taken by recurring blocks."),
        int("capacity", "Capacity of the day net of blocks, minutes."),
        prop("date", "Today.", true, text_schema()),
        int("fits", "Tasks of the day list that fit in the capacity."),
        int("later", "Active tasks planned for a later day."),
        int("load", "Planned minutes of the day list."),
        int("over", "Minutes over the capacity, 0 when it fits."),
        prop(
            "overflow",
            "The load is over the capacity.",
            true,
            Schema::Boolean,
        ),
        int("slipped", "Active tasks planned for an earlier day."),
    ]
}

/// What the push would move and the day it moves to: tomorrow, and the tasks after the fitting
/// prefix.
fn proposal<'a>(
    pile: &'a Pile,
    today: &str,
    cap: u32,
) -> Result<(String, Vec<&'a Item>), ActionError> {
    let to = day::tomorrow(today)
        .ok_or_else(|| ActionError::tool_error("internal_error", "today is not a date"))?;
    let (list, fits) = day_list(pile, today, cap);
    Ok((to, list[fits..].to_vec()))
}

/// `plan.overflow`: the proposal of frame 04b; writes nothing (RG-ST59-5).
pub(crate) async fn overflow<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let pile = first_sight(ctx, None).await?;
    let today = today(ctx.clock);
    let (cap, source) = capacity_of(ctx, agenda, &today).await?;
    let (to, moves) = proposal(&pile, &today, cap.capacity)?;
    let lines = moves
        .iter()
        .map(|i| {
            object([
                ("duration", Value::Int(i64::from(pile.ext(i).duration))),
                ("id", Value::Str(i.id.clone())),
                ("title", Value::Str(i.title.clone())),
            ])
        })
        .collect();
    let mut out = object([
        ("agenda", Value::Str(source.into())),
        ("minutes", count(total(&pile, &moves))),
        ("moves", Value::List(lines)),
        ("to", Value::Str(to)),
    ]);
    if let (Value::Object(o), true) = (&mut out, moves.is_empty()) {
        o.insert(
            "note".into(),
            Value::Str("the day fits: nothing to push".into()),
        );
    }
    Ok(out)
}

pub(crate) fn overflow_props() -> Vec<Property> {
    let line = Schema::Object(vec![
        prop("duration", "Minutes.", true, int_schema()),
        prop("id", "Item id.", true, text_schema()),
        prop("title", "Title.", true, text_schema()),
    ]);
    vec![
        agenda_prop(),
        prop("minutes", "Minutes that would move.", true, int_schema()),
        prop(
            "moves",
            "Tasks that would move, in list order.",
            true,
            Schema::List(Box::new(line)),
        ),
        prop("note", "Why nothing moves.", false, text_schema()),
        prop("to", "The day they would move to.", true, text_schema()),
    ]
}

/// `plan.push`: plans the proposal's tasks for tomorrow, only if `ids` are exactly the proposal's
/// (RG-ST59-6).
pub(crate) async fn push<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let pile = first_sight(ctx, None).await?;
    let today = today(ctx.clock);
    let (cap, source) = capacity_of(ctx, agenda, &today).await?;
    let (to, moves) = proposal(&pile, &today, cap.capacity)?;
    if moves.is_empty() {
        return Err(ActionError::refusal(
            "nothing_to_push",
            "the day fits: nothing to push",
        ));
    }
    let given: Vec<&str> = match input {
        Value::Object(o) => match o.get("ids") {
            Some(Value::List(l)) => l
                .iter()
                .filter_map(|v| match v {
                    Value::Str(s) => Some(s.as_str()),
                    _ => None,
                })
                .collect(),
            _ => vec![],
        },
        _ => vec![],
    };
    let proposed: BTreeSet<&str> = moves.iter().map(|i| i.id.as_str()).collect();
    if given.len() != proposed.len() || given.iter().copied().collect::<BTreeSet<_>>() != proposed {
        return Err(ActionError::refusal(
            "proposal_changed",
            "the tasks to push changed: read the proposal again with arbitre plan overflow",
        ));
    }
    let mut own = Vec::new();
    for i in &moves {
        if pile.record(&i.id).is_none() {
            own.extend(own_changes(&i.id, &pile.ext(i)));
        }
        own.push((
            "item".to_string(),
            i.id.clone(),
            item::planned_change(Some(&to)),
        ));
    }
    write(&ctx.store, own, &[]).await?;
    Ok(object([
        ("agenda", Value::Str(source.into())),
        ("moved", count(moves.len())),
        ("to", Value::Str(to)),
    ]))
}

pub(crate) fn push_props() -> Vec<Property> {
    vec![
        agenda_prop(),
        prop("moved", "Tasks planned for tomorrow.", true, int_schema()),
        prop("to", "The day they were planned for.", true, text_schema()),
    ]
}
