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

use super::foundation::{Env, action, mutating, prop, string};
use crate::serve::refresh::{FLIGHTS, Flights};

pub const REFRESH: &str = "plan.calendar.refresh";
pub const VERSION: &str = "plan.calendar.version";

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
        _input: &Value,
        _ctx: &Context<'_, S>,
        _force: bool,
    ) -> Result<Value, ActionError> {
        let _ = (&self.agenda, self.flights);
        todo!("ST-180 T-3")
    }

    /// Versions and times of the stored snapshot; never reads the calendar.
    fn version<S: Store>(&self, _ctx: &Context<'_, S>) -> Result<Value, ActionError> {
        todo!("ST-180 T-3")
    }
}

/// Drops the stored snapshot (account connected, disconnected, calendars changed).
pub(crate) fn forget(_env: &Env<'_>) -> Result<(), ActionError> {
    todo!("ST-180 T-4")
}

/// `input` of `name` with the pilot's `snapshot.max_age` (ms) as `max_age`; other actions pass.
pub(crate) fn with_max_age(
    _name: &str,
    _input: Value,
    _store: &arbitre_sqlite::SqliteStore,
) -> Value {
    todo!("ST-180 T-5")
}

fn snapshot_out() -> Vec<arbitre_core::Property> {
    let int = || Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    vec![
        prop("version", "Rises when the events change.", true, int()),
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
    let force = prop("force", "Fetch even when fresh.", false, Schema::Boolean);
    let mut version = snapshot_out();
    version.push(prop("agenda", "none, empty or read.", true, string(None)));
    vec![
        mutating(action(
            REFRESH,
            "Reads the calendar window (yesterday to 14 days on) and stores it; skipped when fresh.",
            vec![force],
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
                let force = matches!(&input, Value::Object(o) if o.get("force") == Some(&Value::Bool(true)));
                Box::pin(async move { self.refresh(&input, ctx, force) })
            }
            VERSION => Box::pin(async move { self.version(ctx) }),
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
