//! Toggleable modules: one `mod` line and one list line per module (ST-04 plan P-9).
//! The foundation (`arbitre`) is not listed here: `wiring/arbitre.rs`.

use arbitre_core::{Catalog, CatalogError, Module};
use arbitre_sqlite::SqliteStore;

#[path = "wiring/arbitre.rs"]
pub mod foundation;

#[path = "wiring/agents.rs"]
mod agents;
pub(crate) use agents::{is_setup, role_of, with_declared};

#[path = "wiring/calendar.rs"]
pub mod calendar;

#[path = "wiring/calendar_snapshot.rs"]
pub(crate) mod calendar_snapshot;

#[path = "wiring/code.rs"]
mod code;

#[path = "wiring/law.rs"]
mod law;

#[path = "wiring/diff.rs"]
mod diff;

#[path = "wiring/connect.rs"]
mod connect;

#[path = "wiring/envforge.rs"]
pub(crate) mod envforge;

#[path = "wiring/prs.rs"]
pub(crate) mod prs;

#[path = "wiring/prs_triage.rs"]
pub(crate) mod prs_triage;

#[path = "wiring/pulls.rs"]
mod pulls;

#[path = "wiring/snapshot.rs"]
pub(crate) mod snapshot;

#[cfg(feature = "test-actions")]
#[path = "wiring/fake.rs"]
mod fake;

/// The hidden executor process (ST-37): runs and exits when `words` ask for it.
pub fn exec_envelope_if_asked(words: &[&str]) {
    if words.first() == Some(&agents::ENVELOPE) {
        std::process::exit(agents::envelope(&words[1..]).into());
    }
}

/// Longest a forge read of the work item module may take.
const FORGE_TIMEOUT_MS: u64 = 5_000;

/// Longest a pull request list read, and a merge call, may take.
const PRS_LIST_MS: u64 = 10_000;
const PRS_MERGE_MS: u64 = 8_000;

pub type Modules = Vec<Box<dyn Module<SqliteStore>>>;

/// Toggleable modules of this build.
pub fn all() -> Modules {
    #[cfg_attr(not(feature = "test-actions"), allow(unused_mut))]
    let mut all: Modules = vec![
        Box::new(agents::Agents::new(
            arbitre_sources::git::Git,
            envforge::EnvForge::new(FORGE_TIMEOUT_MS),
        )),
        Box::new(code::Code),
        Box::new(diff::Diff),
        Box::new(law::Law),
        Box::new(prs::Prs::new(pulls::GhPulls::new(
            PRS_LIST_MS,
            PRS_MERGE_MS,
        ))),
        // The capacity follows the calendar of the first connected account, if any (ST-10).
        Box::new(plan_with_calendar()),
        Box::new(arbitre_inbox::Inbox),
    ];
    #[cfg(feature = "test-actions")]
    all.extend(fake::modules());
    all
}

/// The plan module and its calendar snapshot actions; one agenda shared by both (ST-180).
fn plan_with_calendar() -> calendar_snapshot::PlanCalendar {
    let agenda: Option<std::rc::Rc<dyn arbitre_plan::agenda::Agenda>> =
        calendar::agenda().map(std::rc::Rc::from);
    let plan = agenda
        .clone()
        .map_or_else(arbitre_plan::Plan::default, |a| {
            arbitre_plan::Plan::with_agenda(Box::new(a))
        });
    let plan = plan.with_environments(Box::new(foundation::item_environments));
    calendar_snapshot::PlanCalendar::new(plan, agenda)
}

pub fn ids(modules: &Modules) -> Vec<&'static str> {
    modules.iter().map(|m| m.id()).collect()
}

pub fn get<'a>(modules: &'a Modules, id: &str) -> Option<&'a dyn Module<SqliteStore>> {
    modules.iter().find(|m| m.id() == id).map(|m| m.as_ref())
}

/// Catalogue of the foundation and the `modules` kept by `enabled` (RG-ST03-4.6,
/// RG-ST04-2.1, 3.4); the `module` enum always names the whole build.
pub fn catalog(modules: &Modules, enabled: impl Fn(&str) -> bool) -> Result<Catalog, CatalogError> {
    let listed: Vec<_> = modules
        .iter()
        .filter(|m| enabled(m.id()))
        .map(|m| (m.id(), m.actions()))
        .collect();
    Catalog::build(&foundation::descriptors(&ids(modules)), &listed)
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod removal_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_catalogue_builds() {
        // E-ST03-7 "without test-actions" (DA F-7 of ST-03 and of ST-04).
        let c = catalog(&Vec::new(), |_| true).expect("shipped catalogue valid");
        let names: Vec<_> = c.actions().iter().map(|a| a.name.as_str()).collect();
        assert!(names.contains(&"arbitre.module.list"));
        assert!(!names.contains(&"arbitre.module.enable"));
    }

    #[test]
    fn get_by_id() {
        let all = all();
        assert!(get(&all, "arbitre").is_none());
        if cfg!(feature = "test-actions") {
            assert_eq!(get(&all, "fake-b").expect("fake-b").id(), "fake-b");
            assert!(get(&all, "fake-c").is_none());
        }
    }

    #[test]
    fn full_catalogue_builds() {
        let c = catalog(&all(), |_| true).expect("catalogue valid");
        let test_actions = cfg!(feature = "test-actions");
        let has = |n: &str| c.actions().iter().any(|a| a.name == n);
        assert!(!test_actions || (has("arbitre.test.echo") && has("fake-a.put")));
        // The answer is under `item`: a first word `plan` would refuse the module `plan` (ST-13).
        assert!(has("arbitre.item.answer") && has("plan.arbitrate.apply"));
    }
}
