//! The machine of ST-254 RG-254-20..25: the one adapter that reads the facts of the machine,
//! the pilot-only action `agents.settings.machine-limits` and the read `agents.machine.show`.
//! The pure rules are in `anvil_agents::room`; the existing reconciliation tick is the only
//! poll — no daemon, no new dependency, no new loop. Why and ceilings: the sheet of st-2541
//! (store document st-2541.sheet.2) and its da (A2: the OS sources of each fact, A3: in
//! cfg(test) the default is a stub with unknown facts, never the real adapter).

use anvil_agents::room::{Machine, MachineFacts, MachineLimits, Reason};
use anvil_agents::session::state_now;
use anvil_core::{
    ActionDescriptor, ActionError, Context, ModuleStore, Output, Schema, Store, Value,
};

use super::session::{Rec, read_at, recs, settings};
use super::*;

/// `agents.machine.show` (RG-254-25): a read open to the same callers as `agents.chantier.show`
/// — neither pilot-only nor mutating.
pub const MACHINE_SHOW: &str = "agents.machine.show";
/// `agents.settings.machine-limits` (RG-254-20): pilot only, listed in
/// crates/cli/tests/pilot_only/ST-254.txt.
pub const MACHINE_LIMITS_SET: &str = "agents.settings.machine-limits";

/// The machine limits of the pilot settings record (RG-254-20), read at each gate and each
/// read; an absent or invalid value reads as the default.
pub(super) async fn machine_limits<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<MachineLimits, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let t = |k: &str| st.as_ref().and_then(|s| s.text(k));
    Ok(MachineLimits::from_texts(
        t("memory_share_pct").as_deref(),
        t("session_memory_gb").as_deref(),
        t("disk_free_floor_gb").as_deref(),
        t("load_per_core_max").as_deref(),
        t("pressure_max").as_deref(),
    ))
}

fn limits_rows() -> Vec<Property> {
    vec![
        prop(
            "memory_share_pct",
            "Percent of the machine's memory the sessions may take.",
            true,
            int(),
        ),
        prop(
            "session_memory_gb",
            "GB one session is estimated at.",
            true,
            int(),
        ),
        prop(
            "disk_free_floor_gb",
            "GB of free disk floored.",
            true,
            int(),
        ),
        word(
            "load_per_core_max",
            "Ceiling of processor load per core.",
            true,
        ),
        word(
            "pressure_max",
            "Worst pressure level a start fits under.",
            true,
        ),
    ]
}

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    vec![
        action(
            MACHINE_SHOW,
            "Serves the facts of the machine, the pilot's limits, what they allow now and what each held item waits for (RG-254-25).",
            vec![],
            vec![
                prop(
                    "facts",
                    "The facts of the machine, each unknown marked.",
                    true,
                    Schema::Object(vec![
                        word("total_memory_gb", "GB, or unknown.", true),
                        word("disk_free_gb", "GB of the data volume, or unknown.", true),
                        word(
                            "load_per_core",
                            "Processor load per core, or unknown.",
                            true,
                        ),
                        word("pressure", "normal, high, critical or unknown.", true),
                    ]),
                ),
                prop(
                    "limits",
                    "The pilot's limits of the room on the machine.",
                    true,
                    Schema::Object(limits_rows()),
                ),
                word(
                    "verdict",
                    "fits, or the reason one more session does not: memory, disk, processor, pressure.",
                    true,
                ),
                prop(
                    "held",
                    "The items held for room, with the reason each waits.",
                    true,
                    list(Schema::Object(vec![
                        word("item", "Work item.", true),
                        word("hold", "machine.", true),
                        word("reason", "memory, disk, processor or pressure.", true),
                    ])),
                ),
            ],
        ),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                MACHINE_LIMITS_SET,
                "Sets the limits of the room on the machine (RG-254-20).",
                vec![
                    prop(
                        "memory_share_pct",
                        "Percent of the memory sessions may take, 1 to 100.",
                        true,
                        Schema::Integer {
                            minimum: Some(1),
                            maximum: Some(100),
                        },
                    ),
                    prop(
                        "session_memory_gb",
                        "GB one session is estimated at, at least 1.",
                        true,
                        Schema::Integer {
                            minimum: Some(1),
                            maximum: None,
                        },
                    ),
                    prop(
                        "disk_free_floor_gb",
                        "GB of free disk floored, at least 0.",
                        true,
                        Schema::Integer {
                            minimum: Some(0),
                            maximum: None,
                        },
                    ),
                    word(
                        "load_per_core_max",
                        "Ceiling of load per core, e.g. 1.5.",
                        true,
                    ),
                    prop(
                        "pressure_max",
                        "Worst pressure a start fits under: normal, high or critical.",
                        true,
                        Schema::Enum(["normal", "high", "critical"].map(String::from).into()),
                    ),
                ],
                limits_rows(),
            ))
        },
    ]
}

/// `agents.settings.machine-limits` (pilot only, RG-254-20): stores the five limits as text
/// fields of the pilot settings record `settings/pilot`.
// Stub: writes nothing and reads back the defaults.
pub(super) async fn machine_limits_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let _ = o;
    let limits = machine_limits(&ctx.store).await?;
    Ok(object([
        (
            "memory_share_pct",
            Value::Int(limits.memory_share_pct as i64),
        ),
        (
            "session_memory_gb",
            Value::Int(limits.session_memory_gb as i64),
        ),
        (
            "disk_free_floor_gb",
            Value::Int(limits.disk_free_floor_gb as i64),
        ),
        (
            "load_per_core_max",
            Value::Str(limits.load_per_core_max.to_string()),
        ),
        (
            "pressure_max",
            Value::Str(limits.pressure_max.as_str().into()),
        ),
    ]))
}

impl<R: anvil_core::Repo> Agents<R> {
    /// The count of the live session records of the store (RG-254-21: `running` = the live
    /// session records, each estimated at `session_memory_gb`).
    async fn running_count<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        all: &[Rec],
    ) -> Result<usize, ActionError> {
        let data = self.data()?;
        let (cfg, at, now) = (settings(&ctx.store).await?, read_at(&data), ctx.clock.now());
        Ok(all
            .iter()
            .filter(|r| !r.released && state_now(r.state, at, now, cfg.a_session_ms).live())
            .count())
    }

    /// The room verdict of RG-254-21 at a start path: `Some(reason)` when one more session
    /// does not fit — the facts of the machine (the adapter), the pilot's limits and the live
    /// session records of the store, through `room::fits`. A fact unknown never blocks.
    // Stub: `fits` is the stub, so every start fits today.
    pub(super) async fn room_verdict<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        all: &[Rec],
        one_more: bool,
    ) -> Result<Option<Reason>, ActionError> {
        let facts = self.machine.facts();
        let limits = machine_limits(&ctx.store).await?;
        let running = self.running_count(ctx, all).await?;
        Ok(anvil_agents::room::fits(&facts, &limits, running, one_more).err())
    }

    /// `agents.machine.show` (RG-254-25): the facts (each unknown marked), the limits, what
    /// they allow now — the verdict of `room::fits` for one more session, with the reason when
    /// no room — and what each held item waits for.
    // Stub: the items waiting for a start are not gathered yet, so none is held.
    pub(super) async fn machine_show<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let facts = self.machine.facts();
        let limits = machine_limits(&ctx.store).await?;
        let all = recs(&ctx.store).await?;
        let running = self.running_count(ctx, &all).await?;
        let shown = anvil_agents::room::shown(facts, limits, running, &[]);
        let gb = |v: Option<u64>| v.map_or_else(|| "unknown".to_string(), |n| n.to_string());
        Ok(object([
            (
                "facts",
                object([
                    ("total_memory_gb", Value::Str(gb(facts.total_memory_gb))),
                    ("disk_free_gb", Value::Str(gb(facts.disk_free_gb))),
                    (
                        "load_per_core",
                        Value::Str(
                            facts
                                .load_per_core
                                .map_or_else(|| "unknown".to_string(), |l| l.to_string()),
                        ),
                    ),
                    (
                        "pressure",
                        Value::Str(
                            facts
                                .pressure
                                .map_or_else(|| "unknown".to_string(), |p| p.as_str().to_string()),
                        ),
                    ),
                ]),
            ),
            (
                "limits",
                object([
                    (
                        "memory_share_pct",
                        Value::Int(limits.memory_share_pct as i64),
                    ),
                    (
                        "session_memory_gb",
                        Value::Int(limits.session_memory_gb as i64),
                    ),
                    (
                        "disk_free_floor_gb",
                        Value::Int(limits.disk_free_floor_gb as i64),
                    ),
                    (
                        "load_per_core_max",
                        Value::Str(limits.load_per_core_max.to_string()),
                    ),
                    (
                        "pressure_max",
                        Value::Str(limits.pressure_max.as_str().into()),
                    ),
                ]),
            ),
            (
                "verdict",
                Value::Str(
                    shown
                        .verdict
                        .map_or_else(|r| r.as_str().to_string(), |_| "fits".to_string()),
                ),
            ),
            (
                "held",
                Value::List(
                    shown
                        .held
                        .iter()
                        .map(|h| {
                            object([
                                ("item", Value::Str(h.item.clone())),
                                ("hold", Value::Str("machine".into())),
                                ("reason", Value::Str(h.reason.as_str().into())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]))
    }
}

/// The one adapter that reads the facts of the machine (RG-254-20, da A2), constructed only in
/// non-test builds (da A3). macOS reads `hw.memsize` (sysctl) for the total memory,
/// `vm.loadavg` with `hw.ncpu` for the load per core, `statvfs` on the data volume for the
/// free disk and the system's memory-pressure source for the level; Linux reads
/// `/proc/meminfo`, `/proc/loadavg`, `statvfs` and `/proc/pressure/memory`, normalized to
/// normal/high/critical with named thresholds (Linux offers no ready-made level). No daemon,
/// no new dependency: the existing reconciliation tick is the only poll.
// Stub: every fact reads unknown, and unknown never blocks.
#[cfg(not(test))]
pub struct SysMachine;

#[cfg(not(test))]
impl Machine for SysMachine {
    fn facts(&self) -> MachineFacts {
        MachineFacts::default()
    }
}

/// The machine of a test (da A3): the facts a test injects, shared so a test moves them
/// between ticks; the default reads every fact unknown, which never blocks.
#[cfg(test)]
#[derive(Clone, Default)]
pub struct StubMachine {
    pub facts: std::rc::Rc<std::cell::RefCell<MachineFacts>>,
}

#[cfg(test)]
impl Machine for StubMachine {
    fn facts(&self) -> MachineFacts {
        *self.facts.borrow()
    }
}
