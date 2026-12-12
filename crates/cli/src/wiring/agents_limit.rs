//! Usage readings: report, store, alert, show (ST-43). The rules live in `arbitre_agents::limit`;
//! this file reads, sequences and writes. Specs: `.ctdd/stories/ST-43/`.

use std::collections::BTreeMap;

use arbitre_agents::launcher::Read;
use arbitre_agents::limit::{
    Gauge, Reading, Stored, alert_key, event_key, gauge, high_usage, parse_usage, should_store,
    utc_text,
};
use arbitre_agents::session::{Alert, State, watched_rules};
use arbitre_core::{ActionDescriptor, RecordState, Status};

use super::session::{KEEP_ALERTS, alerts_text, lock, recs, recs_now};
use super::*;

pub const INGEST: &str = "agents.usage.ingest";
pub const SHOW: &str = "agents.limits.show";

const PROVIDER: &str = "claude-code";
const USAGE: &str = "usage";
const ALERT: &str = "usage-alert";
const LIMIT: &str = "limit";
const SESSION: &str = "session";
/// Events listed by `agents.limits.show`.
const SHOWN_EVENTS: usize = 10;
const NO_READING: &str = "no session has reported yet; the tool may not run the status line of a background session, or the account may have no such limit";
/// `(window, [pct, resets, at])` field names of `agents/usage/<provider>`.
const WINDOWS: [(&str, [&str; 3]); 2] = [
    (
        "five_hour",
        ["five_hour_pct", "five_hour_resets", "five_hour_at"],
    ),
    (
        "seven_day",
        ["seven_day_pct", "seven_day_resets", "seven_day_at"],
    ),
];

fn gauge_rows() -> Vec<Property> {
    vec![
        word("kind", "value, reset or unavailable.", true),
        word(
            "pct",
            "Percentage as the tool gave it; only for `value`.",
            false,
        ),
        prop("resets_at", "Reset time (ms).", false, int()),
        prop("read_at", "Time the reading was stored (ms).", false, int()),
        prop(
            "old",
            "True when the reading is older than 15 minutes.",
            false,
            Schema::Boolean,
        ),
        word(
            "reason",
            "Why there is no value; only for `unavailable`.",
            false,
        ),
    ]
}

fn alert_rows() -> Vec<Property> {
    vec![
        word("window", "five_hour.", true),
        word("pct", "Percentage when the alert was raised.", true),
        prop("resets_at", "Reset time of the window (ms).", true, int()),
        prop("at", "Time the alert was raised (ms).", true, int()),
    ]
}

fn event_rows() -> Vec<Property> {
    vec![
        word("session", "Session id.", true),
        word("kind", "Window of the limit.", true),
        prop("at", "Time of the hit (ms).", true, int()),
        prop("resets_at", "Lift time (ms).", true, int()),
        word("status", "open or closed.", true),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        mutating(action(
            INGEST,
            "Records one usage report of the tool (the JSON its status line receives).",
            vec![prop(
                "report",
                "The report, at most 262144 bytes.",
                true,
                string(None),
            )],
            vec![
                word("five_hour", "Stored 5-hour percentage, or none.", true),
                word("seven_day", "Stored 7-day percentage, or none.", true),
            ],
        )),
        action(
            SHOW,
            "Shows the usage gauges, the live 80 % alerts and the watched rules.",
            vec![],
            vec![
                word("provider", "Provider the readings belong to.", true),
                prop(
                    "gauges",
                    "The 5-hour and 7-day gauges.",
                    true,
                    Schema::Object(vec![
                        prop(
                            "five_hour",
                            "5-hour gauge.",
                            true,
                            Schema::Object(gauge_rows()),
                        ),
                        prop(
                            "seven_day",
                            "7-day gauge.",
                            true,
                            Schema::Object(gauge_rows()),
                        ),
                    ]),
                ),
                prop(
                    "alerts",
                    "Alerts of windows not yet reset.",
                    true,
                    list(Schema::Object(alert_rows())),
                ),
                prop(
                    "events",
                    "The last limit hits, newest first.",
                    true,
                    list(Schema::Object(event_rows())),
                ),
                prop("blocked", "Live sessions at a limit hit.", true, int()),
                prop("mode", "normal, economy or reserve.", true, string(None)),
                prop(
                    "watched",
                    "Rules that can only be reported, with the reason.",
                    true,
                    list(string(None)),
                ),
            ],
        ),
    ]
}

/// The record when present (a deleted or absent one reads as `None`).
async fn present<S: Store>(
    view: &ModuleStore<'_, S>,
    category: &str,
    id: &str,
) -> Result<Option<RecordState>, ActionError> {
    let st = view.state(category, id).await.map_err(map_store)?;
    Ok(st.filter(|s| s.status == Status::Present))
}

/// The quota mode from the stored readings of both windows (ST-138 RG-138-1).
pub(super) async fn quota_mode<S: Store>(
    view: &ModuleStore<'_, S>,
    now: u64,
) -> Result<arbitre_agents::router::Mode, ActionError> {
    let st = present(view, USAGE, PROVIDER).await?;
    let g = |i: usize| {
        let stored = st.as_ref().and_then(|s| stored_of(s, &WINDOWS[i].1));
        gauge(stored, now)
    };
    Ok(arbitre_agents::router::mode(g(0), g(1)))
}

/// The stored reading of one window; an unreadable one reads as absent.
fn stored_of(st: &RecordState, fields: &[&str; 3]) -> Option<Stored> {
    let num = |k: &str| st.text(k)?.parse::<u64>().ok();
    let pct = st.text(fields[0])?.parse::<f64>().ok()?;
    Some(Stored {
        reading: Reading {
            pct: (0.0..=100.0).contains(&pct).then_some(pct)?,
            resets_at_ms: num(fields[1])?,
        },
        at_ms: num(fields[2])?,
    })
}

fn pct_text(r: Option<Reading>) -> Value {
    Value::Str(r.map_or_else(|| "none".into(), |r| r.pct.to_string()))
}

/// Validates the report, writes the windows it improves and the alert it raises, in one apply.
async fn ingest_as<S: Store>(
    view: &ModuleStore<'_, S>,
    now: u64,
    report: &str,
    session: &str,
) -> Result<Output, ActionError> {
    let parsed = parse_usage(report, now).map_err(|r| r.to_action_error())?;
    let st = present(view, USAGE, PROVIDER).await?;
    let (mut fields, mut shown) = (Vec::new(), Vec::new());
    for ((_, names), new) in WINDOWS.iter().zip([parsed.five_hour, parsed.seven_day]) {
        let old = st.as_ref().and_then(|s| stored_of(s, names));
        let kept = match new {
            Some(r) if should_store(old, r, now) => {
                let at = now.to_string();
                let values = [r.pct.to_string(), r.resets_at_ms.to_string(), at];
                fields.extend(names.iter().copied().zip(values));
                Some(r)
            }
            _ => old.map(|s| s.reading),
        };
        shown.push(kept);
    }
    let mut writes = Vec::new();
    if !fields.is_empty() {
        fields.push(("session", session.to_string()));
        fields.push(("at", now.to_string()));
        writes.extend(record(USAGE, PROVIDER, fields));
    }
    if let Some(r) = shown[0].filter(|r| high_usage(r.pct) && r.resets_at_ms > now) {
        let key = alert_key(PROVIDER, r.resets_at_ms);
        if present(view, ALERT, &key).await?.is_none() {
            let alert = vec![
                ("pct", r.pct.to_string()),
                ("resets_at", r.resets_at_ms.to_string()),
                ("at", now.to_string()),
            ];
            writes.extend(record(ALERT, &key, alert));
        }
    }
    if !writes.is_empty() {
        view.apply(&writes).await.map_err(map_apply)?;
    }
    Ok(object([
        ("five_hour", pct_text(shown[0])),
        ("seven_day", pct_text(shown[1])),
    ]))
}

/// A report is accepted from a proven session and from the pilot; an identity-less call is the
/// pilot's (the reading is the account's), a wrong token is refused (RG-ST43-1.4).
pub(super) async fn usage_ingest<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let by = super::session::caller(&ctx.store, ctx.principal.session()).await?;
    let session = by.map(|r| r.id).unwrap_or_default();
    ingest_as(&ctx.store, ctx.clock.now(), &s(input, "report"), &session).await
}

fn gauge_value(g: Gauge) -> Value {
    let text = |v: &str| Value::Str(v.into());
    let ms = |v: u64| Value::Int(v as i64);
    match g {
        Gauge::Unavailable => object([("kind", text("unavailable")), ("reason", text(NO_READING))]),
        Gauge::Reset { resets_at_ms } => {
            object([("kind", text("reset")), ("resets_at", ms(resets_at_ms))])
        }
        Gauge::Value {
            pct,
            resets_at_ms,
            read_at_ms,
            old,
        } => object([
            ("kind", text("value")),
            ("pct", Value::Str(pct.to_string())),
            ("resets_at", ms(resets_at_ms)),
            ("read_at", ms(read_at_ms)),
            ("old", Value::Bool(old)),
        ]),
    }
}

/// A limit hit as stored (`agents/limit/<key>`).
struct Event {
    id: String,
    session: String,
    kind: String,
    at: u64,
    resets_at: u64,
    open: bool,
}

impl Event {
    fn value(&self) -> Value {
        let text = |v: &str| Value::Str(v.into());
        object([
            ("session", text(&self.session)),
            ("kind", text(&self.kind)),
            ("at", Value::Int(self.at as i64)),
            ("resets_at", Value::Int(self.resets_at as i64)),
            ("status", text(if self.open { "open" } else { "closed" })),
        ])
    }
}

async fn events<S: Store>(view: &ModuleStore<'_, S>) -> Result<Vec<Event>, ActionError> {
    let mut out = Vec::new();
    for (id, st) in view.records(LIMIT).await.map_err(map_store)? {
        let num = |k: &str| st.text(k).and_then(|v| v.parse::<u64>().ok());
        let (Some(at), Some(resets_at)) = (num("at"), num("resets_at")) else {
            continue;
        };
        if st.status == Status::Present {
            out.push(Event {
                id,
                session: st.text("session").unwrap_or_default(),
                kind: st.text("kind").unwrap_or_default(),
                at,
                resets_at,
                open: st.text("status").as_deref() == Some("open"),
            });
        }
    }
    Ok(out)
}

/// Session id to `(kind, resets_at ms)` of its open event (the latest when there are several).
pub(super) async fn open_limits<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<BTreeMap<String, (String, u64)>, ActionError> {
    let mut open: Vec<Event> = events(view).await?.into_iter().filter(|e| e.open).collect();
    open.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
    Ok(open
        .into_iter()
        .map(|e| (e.session, (e.kind, e.resets_at)))
        .collect())
}

/// The `limit` column of a session row: `{kind, resets_at}` or empty.
pub(super) fn limit_value(open: Option<&(String, u64)>) -> Value {
    match open {
        Some((kind, resets_at)) => object([
            ("kind", Value::Str(kind.clone())),
            ("resets_at", Value::Int(*resets_at as i64)),
        ]),
        None => object([]),
    }
}

impl<R: arbitre_core::Repo> Agents<R> {
    /// Reads the conversation of every live session once: a new rejection is recorded and alerted
    /// once, a conversation that moved on closes its open event, an unread one changes nothing
    /// (RG-ST43-3.2, 3.3). Under the launch lock so that two polls never record one event twice.
    /// Returns the alerts raised.
    pub(super) async fn limit_scan<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<i64, ActionError> {
        let _lock = lock(&self.data()?)?;
        let (now, known) = (ctx.clock.now(), events(&ctx.store).await?);
        let (mut writes, mut raised) = (Vec::new(), 0);
        for r in recs(&ctx.store).await? {
            let live = r.state.is_some_and(State::live);
            if r.released || !live || r.tool_session.is_empty() {
                continue;
            }
            let Read::Seen(fact) = self.launcher.limit_event(&r.tool_session) else {
                continue;
            };
            let key = fact
                .as_ref()
                .map(|f| event_key(&r.id, &f.kind, f.resets_at_s));
            for e in known.iter().filter(|e| e.session == r.id && e.open) {
                if key.as_ref() != Some(&e.id) {
                    writes.extend(record(LIMIT, &e.id, vec![("status", "closed".into())]));
                }
            }
            let (Some(f), Some(key)) = (fact, key) else {
                continue;
            };
            if known.iter().any(|e| e.id == key) {
                continue;
            }
            let lift = f.resets_at_s * 1000;
            let alert = lift > now;
            let fields = vec![
                ("session", r.id.clone()),
                ("provider", PROVIDER.into()),
                ("kind", f.kind),
                ("resets_at", lift.to_string()),
                ("at", f.at_ms.to_string()),
                ("status", "open".into()),
                ("alerted", if alert { "1" } else { "" }.into()),
            ];
            writes.extend(record(LIMIT, &key, fields));
            if alert {
                let text = format!("{} until {}", Alert::LimitHit.as_str(), utc_text(lift));
                let mut alerts = r.alerts.clone();
                alerts.push((text, now as i64));
                let skip = alerts.len().saturating_sub(KEEP_ALERTS);
                let alerts = vec![("alerts", alerts_text(&alerts[skip..]))];
                writes.extend(record(SESSION, &r.id, alerts));
                raised += 1;
            }
        }
        if !writes.is_empty() {
            ctx.store.apply(&writes).await.map_err(map_apply)?;
        }
        Ok(raised)
    }

    pub(super) async fn limits_show<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let now = ctx.clock.now();
        let mode = quota_mode(&ctx.store, now).await?;
        let st = present(&ctx.store, USAGE, PROVIDER).await?;
        let gauges = WINDOWS.map(|(name, names)| {
            let stored = st.as_ref().and_then(|s| stored_of(s, &names));
            (name, gauge_value(gauge(stored, now)))
        });
        let mut alerts = Vec::new();
        for (id, a) in ctx.store.records(ALERT).await.map_err(map_store)? {
            let num = |k: &str| a.text(k).and_then(|v| v.parse::<u64>().ok());
            let (Some(resets), Some(at)) = (num("resets_at"), num("at")) else {
                continue;
            };
            if a.status == Status::Present && resets > now {
                let pct = a.text("pct").unwrap_or_default();
                let row = object([
                    ("window", Value::Str("five_hour".into())),
                    ("pct", Value::Str(pct)),
                    ("resets_at", Value::Int(resets as i64)),
                    ("at", Value::Int(at as i64)),
                ]);
                alerts.push((at, id, row));
            }
        }
        alerts.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let mut hits = events(&ctx.store).await?;
        let live: Vec<String> = recs_now(&ctx.store, &self.data()?, now)
            .await?
            .into_iter()
            .filter(|(_, state)| state.live())
            .map(|(r, _)| r.id)
            .collect();
        let blocked = live
            .iter()
            .filter(|id| hits.iter().any(|e| e.open && e.session == **id))
            .count();
        hits.sort_by(|a, b| (b.at, &a.id).cmp(&(a.at, &b.id)));
        let events = hits.iter().take(SHOWN_EVENTS).map(Event::value);
        let watched = watched_rules(&self.launcher.capabilities(), false, false)
            .iter()
            .map(|w| Value::Str(format!("{}: {}", w.rule, w.reason)))
            .collect();
        Ok(object([
            ("provider", Value::Str(PROVIDER.into())),
            ("gauges", object(gauges)),
            (
                "alerts",
                Value::List(alerts.into_iter().map(|(_, _, r)| r).collect()),
            ),
            ("events", Value::List(events.collect())),
            ("blocked", Value::Int(blocked as i64)),
            ("watched", Value::List(watched)),
            ("mode", Value::Str(format!("{mode:?}").to_lowercase())),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_limit_events_tests.rs"]
mod events_tests;
#[cfg(test)]
#[path = "agents_limit_tests.rs"]
mod tests;
