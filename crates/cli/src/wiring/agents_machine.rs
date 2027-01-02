//! The machine of ST-254 RG-254-20..25: the one adapter that reads the facts of the machine,
//! the pilot-only action `agents.settings.machine-limits` and the read `agents.machine.show`.
//! The pure rules are in `anvil_agents::room`; the existing reconciliation tick is the only
//! poll — no daemon, no new dependency, no new loop. Why and ceilings: the sheet of st-2541
//! (store document st-2541.sheet.2) and its da (A2: the OS sources of each fact, A3: the
//! stub with unknown facts in test builds, see `default_machine`).

use std::path::Path;

use anvil_agents::room::Pressure;
use anvil_agents::room::{Machine, MachineFacts, MachineLimits, Reason};
use anvil_agents::session::State;
use anvil_core::{
    ActionDescriptor, ActionError, Context, ModuleStore, Output, Schema, Store, Value,
};

use super::chantier::load;
use super::session::{Rec, recs, refuse};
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
/// fields of the pilot settings record `settings/pilot`, in one apply; the values are served
/// read back, an invalid one reading as the default.
pub(super) async fn machine_limits_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let text = |k: &str| -> String {
        match o.get(k) {
            Some(Value::Int(n)) => n.to_string(),
            Some(Value::Str(s)) => s.clone(),
            _ => unreachable!("the schema requires {k}"),
        }
    };
    let w = record(
        "settings",
        "pilot",
        vec![
            ("memory_share_pct", text("memory_share_pct")),
            ("session_memory_gb", text("session_memory_gb")),
            ("disk_free_floor_gb", text("disk_free_floor_gb")),
            ("load_per_core_max", text("load_per_core_max")),
            ("pressure_max", text("pressure_max")),
        ],
    );
    ctx.store.apply(&w).await.map_err(map_apply)?;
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

/// RG-254-21: the `machine_full` refusal: the reason, then where to read and set the figures.
pub(super) fn no_room(reason: Reason) -> ActionError {
    refuse(
        anvil_agents::room::MACHINE_FULL,
        format!(
            "no room on the machine: {}; `{MACHINE_SHOW}` gives the figures, `{MACHINE_LIMITS_SET}` the pilot's limits",
            reason.as_str()
        ),
    )
}

/// RG-254-21: whether a session takes memory, from its last observation, however old: an ended
/// run does not age into an unknown one.
pub(super) fn takes_memory(r: &Rec) -> bool {
    !r.released && r.state.is_none_or(State::takes_memory)
}

/// The sessions that take memory: `running` of `room::fits`.
fn running_count(all: &[Rec]) -> usize {
    all.iter().filter(|r| takes_memory(r)).count()
}

impl<R: anvil_core::Repo> Agents<R> {
    /// The room verdict of RG-254-21 at a start path: `Some(reason)` when one more session
    /// does not fit — the facts of the machine (the adapter), the pilot's limits and the live
    /// session records of the store, through `room::fits`. A fact unknown never blocks.
    pub(super) async fn room_verdict<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        all: &[Rec],
        one_more: bool,
    ) -> Result<Option<Reason>, ActionError> {
        let data = self.data()?;
        let facts = self.machine.facts(&data);
        let limits = machine_limits(&ctx.store).await?;
        let running = running_count(all);
        Ok(anvil_agents::room::fits(&facts, &limits, running, one_more).err())
    }

    /// `agents.machine.show` (RG-254-25): the facts (each unknown marked), the limits, what
    /// they allow now — the verdict of `room::fits` for one more session, with the reason when
    /// no room — and what each held item waits for: the items of the caller's scope that wait
    /// for a start (RG-254-22).
    pub(super) async fn machine_show<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let data = self.data()?;
        let facts = self.machine.facts(&data);
        let limits = machine_limits(&ctx.store).await?;
        let all = recs(&ctx.store).await?;
        let running = running_count(&all);
        let reg = scope::Registry(ctx.projects);
        let who = scope::caller_project(ctx).await?;
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let mut waiting = Vec::new();
        for row in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), "chantier").await? {
            let Some(st) = load(&ctx.store, &row.key).await? else {
                continue;
            };
            let after = self
                .ended_of(ctx, &st, &all, &items)
                .await?
                .map(|e| e.after);
            if self.hold_of(ctx, &st, &all, after).await?.0 == Some("machine") {
                waiting.push(row.name.clone());
            }
        }
        let shown = anvil_agents::room::shown(facts, limits, running, &waiting);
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

/// The machine `Agents::new` reads (RG-254-20, da A3): the real adapter, except in builds with
/// `test-actions` or cfg(test), where the stub with unknown facts unless `ANVIL_TEST_MACHINE`
/// is `real`.
pub fn default_machine() -> Box<dyn Machine> {
    #[cfg(any(test, feature = "test-actions"))]
    {
        if std::env::var("ANVIL_TEST_MACHINE").as_deref() != Ok("real") {
            return Box::new(StubMachine::default());
        }
    }
    Box::new(SysMachine)
}

/// The one adapter that reads the facts of the machine (RG-254-20, da A2). macOS reads `hw.memsize`
/// (sysctl) for the total memory, `getloadavg` with `hw.ncpu` for the load per core, `statvfs` on
/// the data volume for the free disk and `kern.memorystatus_vm_pressure_level` for the memory
/// pressure; Linux reads `/proc/meminfo`, `getloadavg` with the processor count, `statvfs` and
/// `/proc/pressure/memory`, normalized to normal/high/critical with the named thresholds below
/// (Linux offers no ready-made level). A source that cannot be read yields an unknown fact, which
/// never blocks a start. No daemon, no new dependency: the existing reconciliation tick is the only
/// poll.
pub struct SysMachine;

impl Machine for SysMachine {
    fn facts(&self, data: &Path) -> MachineFacts {
        MachineFacts {
            total_memory_gb: total_memory_gb(),
            disk_free_gb: disk_free_gb(data),
            load_per_core: load_per_core(),
            pressure: pressure(),
        }
    }
}

/// The unit of the limits: the gibibyte (2^30 bytes), the machine's own word for its memory.
const GIB: u64 = 1 << 30;

/// A macOS sysctl read as text (`sysctl -n <name>`); an unreadable source reads None, which
/// never blocks a start.
#[cfg(target_os = "macos")]
fn sysctl(name: &str) -> Option<String> {
    let out = std::process::Command::new("sysctl")
        .args(["-n", name])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The total memory, GB: `hw.memsize` on macOS, `MemTotal` of `/proc/meminfo` on Linux.
fn total_memory_gb() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        sysctl("hw.memsize")?.parse::<u64>().ok().map(|b| b / GIB)
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb = text
            .lines()
            .find_map(|l| l.strip_prefix("MemTotal:"))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()?;
        Some(kb * 1024 / GIB)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

/// The free disk of the data volume, GB: `statvfs` on `data`, the blocks available to an
/// unprivileged user times the fragment size.
fn disk_free_gb(data: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let cpath = std::ffi::CString::new(data.as_os_str().as_bytes()).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let r = unsafe { libc::statvfs(cpath.as_ptr(), &mut st) };
    if r != 0 {
        return None;
    }
    let bytes = (st.f_bavail as u64).saturating_mul(st.f_frsize as u64);
    Some(bytes / GIB)
}

/// The processor load per core: the 1-minute load of `getloadavg` (POSIX, macOS and Linux
/// alike) over the core count.
fn load_per_core() -> Option<f64> {
    let mut load = [0.0f64; 1];
    // getloadavg: 1 when it wrote the requested entries, less when it could not
    let n = unsafe { libc::getloadavg(load.as_mut_ptr(), 1) };
    if n < 1 {
        return None;
    }
    let cores = core_count()?;
    (cores > 0).then_some(load[0] / cores as f64)
}

#[cfg(target_os = "macos")]
fn core_count() -> Option<u64> {
    sysctl("hw.ncpu")?.parse().ok()
}

#[cfg(target_os = "linux")]
fn core_count() -> Option<u64> {
    std::thread::available_parallelism()
        .ok()
        .map(|n| n.get() as u64)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn core_count() -> Option<u64> {
    None
}

/// The memory pressure normalized to a level. macOS reads `kern.memorystatus_vm_pressure_level`
/// (1 normal, 2 high, 4 critical; an unreadable source reads unknown, see `Pressure::of_macos`).
/// Linux reads the `some avg10` of `/proc/pressure/memory`, the percent of the time tasks
/// stalled on memory over 10 s, with the named thresholds: at least 20 critical, at least 5
/// high, else normal.
fn pressure() -> Option<Pressure> {
    #[cfg(target_os = "macos")]
    {
        Pressure::of_macos(
            sysctl("kern.memorystatus_vm_pressure_level")?
                .parse()
                .ok()?,
        )
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/pressure/memory").ok()?;
        let some = text.lines().find(|l| l.starts_with("some "))?;
        let avg10 = some
            .split_whitespace()
            .find_map(|f| f.strip_prefix("avg10="))?
            .parse::<f64>()
            .ok()?;
        Some(if avg10 >= 20.0 {
            Pressure::Critical
        } else if avg10 >= 5.0 {
            Pressure::High
        } else {
            Pressure::Normal
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

/// The machine of a test (da A3): the facts a test injects, shared so a test moves them
/// between ticks; the default reads every fact unknown, which never blocks.
#[cfg(any(test, feature = "test-actions"))]
#[derive(Clone, Default)]
pub struct StubMachine {
    pub facts: std::rc::Rc<std::cell::RefCell<MachineFacts>>,
}

#[cfg(any(test, feature = "test-actions"))]
impl Machine for StubMachine {
    fn facts(&self, _data: &Path) -> MachineFacts {
        *self.facts.borrow()
    }
}
