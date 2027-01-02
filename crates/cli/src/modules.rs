//! Toggleable modules: one `mod` line and one list line per module (ST-04 plan P-9).
//! The foundation (`anvil`) is not listed here: `wiring/anvil.rs`.

use crate::cli::Outcome;
use anvil_core::{Author, Catalog, CatalogError, Clock, Module, Principal, Value};
use anvil_sqlite::SqliteStore;

#[path = "wiring/anvil.rs"]
pub mod foundation;

#[cfg(test)]
#[path = "wiring/story_records_fixture.rs"]
pub(crate) mod story_records;

#[path = "wiring/agents.rs"]
mod agents;
pub(crate) use agents::{Who, on_merged, who, with_declared};

#[path = "wiring/calendar.rs"]
pub mod calendar;

#[path = "wiring/calendar_snapshot.rs"]
pub(crate) mod calendar_snapshot;

#[path = "wiring/code.rs"]
mod code;

#[path = "wiring/law.rs"]
mod law;

#[path = "wiring/law_build.rs"]
mod law_build;

#[path = "wiring/diff.rs"]
mod diff;
pub(crate) use diff::{list_of, merge_verdict, with_forge};

#[path = "wiring/review_port.rs"]
pub(crate) mod review_port;

#[path = "wiring/agents_turn.rs"]
pub(crate) mod turn;

#[path = "wiring/repo.rs"]
pub(crate) mod repo;

#[path = "wiring/connect.rs"]
mod connect;

#[path = "wiring/envforge.rs"]
pub(crate) mod envforge;

#[path = "wiring/interpret_ai.rs"]
pub(crate) mod interpret_ai;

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

/// The hidden turn process (ST-254): runs and exits when `words` ask for it.
pub fn turn_if_asked(words: &[&str]) {
    if words.first() == Some(&turn::TURN) {
        std::process::exit(turn::run(&words[1..]).into());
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
            anvil_sources::git::Git,
            envforge::EnvForge::new(FORGE_TIMEOUT_MS),
        )),
        Box::new(code::Code),
        Box::new(diff::Diff),
        Box::new(law::Law),
        Box::new(repo::Repo),
        Box::new(prs::Prs::new(pulls::GhPulls::new(
            PRS_LIST_MS,
            PRS_MERGE_MS,
        ))),
        // The capacity follows the calendar of the first connected account, if any (ST-10).
        Box::new(plan_with_calendar()),
        Box::new(anvil_inbox::Inbox),
    ];
    #[cfg(feature = "test-actions")]
    all.extend(fake::modules());
    all
}

/// The plan module and its calendar snapshot actions; one agenda shared by both (ST-180).
fn plan_with_calendar() -> calendar_snapshot::PlanCalendar {
    let agenda: Option<std::rc::Rc<dyn anvil_plan::agenda::Agenda>> =
        calendar::agenda().map(std::rc::Rc::from);
    let plan = agenda.clone().map_or_else(anvil_plan::Plan::default, |a| {
        anvil_plan::Plan::with_agenda(Box::new(a))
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

/// Join only the adapters owned by the selected action. All surfaces use this route.
pub(crate) fn route(
    name: &str,
    input: Value,
    store: &SqliteStore,
    author: Author,
    principal: &Principal,
    clock: &dyn Clock,
    run: impl FnOnce(Value) -> Outcome,
) -> Outcome {
    match name {
        "prs.merge" => {
            let checked = merge_verdict::merging(input, store, clock)?;
            let merged = run(checked);
            // Once merged, a missing project registry cannot hide the remote result.
            let projects = crate::call::projects_of("agents", store).unwrap_or_default();
            let forge = envforge::EnvForge::new(5_000);
            on_merged(
                merged,
                store,
                author,
                principal.clone(),
                clock,
                &projects,
                &forge,
            )
        }
        "agents.gesture.grant" => run(merge_verdict::granting(input, store, clock)?),
        "agents.gesture.show" => prs_triage::with_merge(run(input), store, author, clock),
        "prs.list" => prs_triage::with_triage(run(input), store, author, clock),
        calendar_snapshot::REFRESH => run(calendar_snapshot::with_max_age(name, input, store)),
        n if repo::HELD.contains(&n) || repo::READS.contains(&n) => {
            run(repo::declared(n, input, store, principal, clock)?)
        }
        n if n.starts_with("agents.setup.") => run(with_declared(n, input, store)),
        n if n.starts_with("diff.") => run(with_forge(n, input, store)),
        _ => run(input),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_catalogue_builds() {
        // E-ST03-7 "without test-actions" (DA F-7 of ST-03 and of ST-04).
        let c = catalog(&Vec::new(), |_| true).expect("shipped catalogue valid");
        let names: Vec<_> = c.actions().iter().map(|a| a.name.as_str()).collect();
        assert!(names.contains(&"anvil.module.list"));
        assert!(!names.contains(&"anvil.module.enable"));
    }

    #[test]
    fn get_by_id() {
        let all = all();
        assert!(get(&all, "anvil").is_none());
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
        assert!(!test_actions || (has("anvil.test.echo") && has("fake-a.put")));
        // The answer is under `item`: a first word `plan` would refuse the module `plan` (ST-13).
        assert!(has("anvil.item.answer") && has("plan.arbitrate.apply"));
    }
}
