//! Calendar snapshot (ST-180): `plan.calendar.refresh` and `plan.calendar.version` around the
//! plan module, and the refresh after `plan.blocks.apply`. One merged record `plan/snapshot/calendar`
//! holds both environments; reads live in `arbitre_plan::calsnap`. Rules: R-SNAP-1 to 4, 6, 9
//! (`.ctdd/cadre/refonte-6b-epics.md`, `.ctdd/stories/ST-180/`).

use std::rc::Rc;

use arbitre_core::{
    ActionDescriptor, ActionError, Context, LocalBoxFuture, Module, ModuleStore, Output, Problem,
    Schema, Store, StoreError, Value,
};
use arbitre_plan::Plan;
use arbitre_plan::agenda::Agenda;
use arbitre_plan::calsnap;

use super::foundation::{Env, action, mutating, object, prop, string};
use super::snapshot::{self, Req};
use crate::serve::refresh::{FLIGHTS, Flights};
use crate::store::{block_on, wait};

pub const REFRESH: &str = "plan.calendar.refresh";
pub const VERSION: &str = "plan.calendar.version";

const DEFAULT_MAX_AGE: u64 = 120_000;

/// The plan module with the calendar snapshot actions; `agenda` is the one `plan` reads.
pub struct PlanCalendar {
    plan: Plan,
    agenda: Option<Rc<dyn Agenda>>,
    flights: &'static Flights,
}

impl PlanCalendar {
    pub fn new(plan: Plan, agenda: Option<Rc<dyn Agenda>>) -> Self {
        Self {
            plan,
            agenda,
            flights: &FLIGHTS,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_flights(self, flights: &'static Flights) -> Self {
        Self { flights, ..self }
    }

    /// Fetches the window and writes the snapshot; skipped under `max_age` unless `force`.
    fn refresh<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
        force: bool,
    ) -> Result<Value, ActionError> {
        let Some(agenda) = self.agenda.as_ref().filter(|a| a.connected()) else {
            return Ok(object([
                ("ran", Value::Bool(false)),
                ("wrote", Value::Bool(false)),
                ("revision", Value::Int(0)),
                ("fetched_at", Value::Int(0)),
                ("status", Value::Str("none".into())),
            ]));
        };
        let max_age = match input {
            Value::Object(o) => match o.get("max_age") {
                Some(Value::Int(n)) if *n >= 0 => *n as u64,
                _ => DEFAULT_MAX_AGE,
            },
            _ => DEFAULT_MAX_AGE,
        };
        let account = agenda.account();
        let req = Req {
            action: REFRESH,
            environment: calsnap::KEY,
            account: &account,
            now: ctx.clock.now(),
            max_age,
            force,
        };
        let answer = snapshot::refresh(&ctx.store, self.flights, &req, || {
            let (from, to) = calsnap::window(ctx.clock).ok_or("no calendar window")?;
            let events = block_on(agenda.events(from, to))
                .map_err(|_| "calendar read pending".to_string())?
                .map_err(|e| e.id().to_string())?;
            Ok(calsnap::encode(&events))
        })?;
        Ok(renamed(answer))
    }

    /// Versions and times of the stored snapshot; never reads the calendar.
    fn version<S: Store>(&self, ctx: &Context<'_, S>) -> Result<Value, ActionError> {
        let agenda = self.agenda.as_ref().filter(|a| a.connected());
        let snap = match agenda {
            Some(a) => snapshot::read(&ctx.store, calsnap::KEY, &a.account())?,
            None => None,
        };
        let seen = match (agenda, &snap) {
            (None, _) => "none",
            (_, None) => "empty",
            _ => "read",
        };
        let (version, fetched_at, status) = snap.map_or((0, 0, "never".to_string()), |s| {
            (s.version, s.fetched_at, s.status)
        });
        Ok(object([
            ("revision", Value::Int(version as i64)),
            ("fetched_at", Value::Int(fetched_at as i64)),
            ("status", Value::Str(status)),
            ("agenda", Value::Str(seen.into())),
        ]))
    }
}

/// Drops the stored snapshot (account connected, disconnected, calendars changed).
pub(crate) fn forget(env: &Env<'_>) -> Result<(), ActionError> {
    let view = ModuleStore::new(env.store, "plan", env.author, env.clock);
    snapshot::remove(&view, calsnap::KEY)
}

/// `input` of `name` with the pilot's `snapshot.max_age` (ms) as `max_age`; other actions pass.
pub(crate) fn with_max_age(name: &str, input: Value, store: &arbitre_sqlite::SqliteStore) -> Value {
    if name != REFRESH {
        return input;
    }
    let clock = arbitre_core::SimClock::new(0);
    let view = ModuleStore::new(store, "arbitre", arbitre_core::Author::System, &clock);
    let st = wait(view.state("settings", "pilot")).ok().flatten();
    let ms = snapshot::max_age_ms(|k| st.as_ref().and_then(|s| s.text(k)));
    let mut o = match input {
        Value::Object(o) => o,
        _ => Default::default(),
    };
    o.insert("max_age".into(), Value::Int(ms as i64));
    Value::Object(o)
}

fn snapshot_out() -> Vec<arbitre_core::Property> {
    let int = || Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    vec![
        prop("revision", "Rises when the events change.", true, int()),
        prop(
            "fetched_at",
            "Last good fetch, ms; 0 when none.",
            true,
            int(),
        ),
        prop("status", "ok, failed:<why> or never.", true, string(None)),
    ]
}

fn descriptors() -> Vec<ActionDescriptor> {
    let mut refreshed = snapshot_out();
    refreshed.push(prop("ran", "A fetch was made.", true, Schema::Boolean));
    refreshed.push(prop("wrote", "The record changed.", true, Schema::Boolean));
    let mut version = snapshot_out();
    version.push(prop("agenda", "none, empty or read.", true, string(None)));
    vec![
        mutating(action(
            REFRESH,
            "Reads the calendar window (yesterday to 14 days on) and stores it; skipped when fresh.",
            vec![prop(
                "force",
                "yes: fetch whatever the age.",
                false,
                Schema::Enum(vec!["yes".into()]),
            )],
            refreshed,
        )),
        action(
            VERSION,
            "Version and age of the stored calendar; never calls the calendar.",
            vec![],
            version,
        ),
    ]
}

impl<S: Store> Module<S> for PlanCalendar {
    fn id(&self) -> &'static str {
        "plan"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        let mut all = Module::<S>::actions(&self.plan);
        all.extend(descriptors());
        all
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        match action {
            REFRESH => {
                let force = matches!(&input, Value::Object(o) if o.get("force") == Some(&Value::Str("yes".into())));
                Box::pin(async move { self.refresh(&input, ctx, force) })
            }
            VERSION => Box::pin(async move { self.version(ctx) }),
            "plan.blocks.apply" => Box::pin(async move {
                let out = self.plan.execute(action, input, ctx).await;
                let _ = self.refresh(&Value::Object(Default::default()), ctx, true);
                out
            }),
            _ => self.plan.execute(action, input, ctx),
        }
    }

    fn revalidate<'a>(
        &'a self,
        records: &'a [(String, String)],
        view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        self.plan.revalidate(records, view)
    }
}

#[cfg(test)]
#[path = "calendar_snapshot_tests.rs"]
mod tests;

/// `version` is a reserved output name of the catalogue: the answer carries `revision`.
fn renamed(answer: Value) -> Value {
    let Value::Object(mut o) = answer else {
        return answer;
    };
    if let Some(v) = o.remove("version") {
        o.insert("revision".into(), v);
    }
    Value::Object(o)
}
