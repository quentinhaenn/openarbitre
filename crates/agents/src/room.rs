//! The room on the machine (ST-254 RG-254-20..25): the pure rules, no I/O. The machine is
//! read by the one adapter of the `anvil` crate (wiring/agents_machine.rs, da A2: the OS
//! sources); the existing reconciliation tick is the only poll — no daemon, no new dependency,
//! no new loop. RG-254-26 lives in `session.rs` (the shared observation). Why and ceilings:
//! the sheet of st-2541 (store document st-2541.sheet.2) and its da (A1: the `owed_since`
//! derivation, A4: the build-dirs override, A6: `machine_full`'s class, A7: the flickering
//! hold). forecast.rs and pilot.rs stay unrelated.

use std::cmp::Ordering;
use std::path::Path;

use crate::chantier::Chantier;

/// The refusal id of RG-254-21: no room on the machine, the message naming the reason. Never
/// stored against the item (`store_refusal` excludes it), so the next tick plans the owed
/// launch, queues the continuation and delivers the pending push by itself once there is room.
pub const MACHINE_FULL: &str = "machine_full";

/// The memory pressure normalized to a level (RG-254-20), ordered normal < high < critical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pressure {
    Normal,
    High,
    Critical,
}

impl Pressure {
    pub fn as_str(self) -> &'static str {
        match self {
            Pressure::Normal => "normal",
            Pressure::High => "high",
            Pressure::Critical => "critical",
        }
    }

    /// The level of `kern.memorystatus_vm_pressure_level` (1 normal, 2 high, 4 critical); any
    /// other number, such as the percentage of `kern.memorystatus_level`, reads as no level.
    pub fn of_macos(level: i32) -> Option<Pressure> {
        match level {
            1 => Some(Pressure::Normal),
            2 => Some(Pressure::High),
            4 => Some(Pressure::Critical),
            _ => None,
        }
    }

    /// The level of a stored word; an absent or unknown word reads as no level.
    pub fn parse(s: &str) -> Option<Pressure> {
        [Pressure::Normal, Pressure::High, Pressure::Critical]
            .into_iter()
            .find(|p| p.as_str() == s)
    }
}

/// The facts of the machine (RG-254-20); a fact that cannot be read is `None` — unknown — and
/// never blocks a start.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MachineFacts {
    /// The total memory, GB.
    pub total_memory_gb: Option<u64>,
    /// The free disk of the data volume, GB.
    pub disk_free_gb: Option<u64>,
    /// The processor load per core.
    pub load_per_core: Option<f64>,
    /// The memory pressure, normalized to a level.
    pub pressure: Option<Pressure>,
}

/// The machine port (RG-254-20): one adapter reads the facts with what macOS and Linux already
/// offer; tests inject theirs, never the real machine. `data` is the data directory: the free
/// disk is read on its volume. In cfg(test) the default is a stub with unknown facts (da A3),
/// so no existing test reads the real machine.
pub trait Machine {
    fn facts(&self, data: &Path) -> MachineFacts;
}

/// The pilot's limits (RG-254-20), stored as text fields of the pilot settings record
/// `settings/pilot` by the pilot-only action `agents.settings.machine-limits`; `from_texts`
/// reads them (settings.rs, beside `RunLimits` and `TurnSettings`). An absent or invalid value
/// reads as the default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MachineLimits {
    /// The share of the machine's memory the sessions may take, percent (default 50).
    pub memory_share_pct: u64,
    /// The memory one session is estimated at, GB (default 4).
    pub session_memory_gb: u64,
    /// The floor of free disk of the data volume, GB (default 20).
    pub disk_free_floor_gb: u64,
    /// The ceiling of processor load per core (default 1.5).
    pub load_per_core_max: f64,
    /// The worst pressure level a start still fits under (default high).
    pub pressure_max: Pressure,
}

impl Default for MachineLimits {
    fn default() -> Self {
        Self {
            memory_share_pct: 50,
            session_memory_gb: 4,
            disk_free_floor_gb: 20,
            load_per_core_max: 1.5,
            pressure_max: Pressure::High,
        }
    }
}

/// The reason a start does not fit (RG-254-21): the first failing check, in the order memory,
/// disk, processor, pressure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Memory,
    Disk,
    Processor,
    Pressure,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Memory => "memory",
            Reason::Disk => "disk",
            Reason::Processor => "processor",
            Reason::Pressure => "pressure",
        }
    }
}

/// RG-254-21: whether one more session fits. `running` is the count of the live session
/// records of the store, each estimated at `limits.session_memory_gb`; `one_more` counts the
/// session about to start. The checks, the first failing wins: the memory of the running
/// sessions plus one more within `memory_share_pct` % of the total memory; the free disk at or
/// above the floor; the load per core at or under the ceiling; the pressure at or under
/// `pressure_max`. A fact unknown passes its check.
pub fn fits(
    facts: &MachineFacts,
    limits: &MachineLimits,
    running: usize,
    one_more: bool,
) -> Result<(), Reason> {
    // the memory, compared in integers so no rounding decides: the sessions' GB times 100
    // within the share of the total
    if let Some(total) = facts.total_memory_gb {
        let sessions = running as u64 + u64::from(one_more);
        let used = sessions.saturating_mul(limits.session_memory_gb);
        if used.saturating_mul(100) > total.saturating_mul(limits.memory_share_pct) {
            return Err(Reason::Memory);
        }
    }
    if let Some(free) = facts.disk_free_gb
        && free < limits.disk_free_floor_gb
    {
        return Err(Reason::Disk);
    }
    if let Some(load) = facts.load_per_core
        && load > limits.load_per_core_max
    {
        return Err(Reason::Processor);
    }
    if let Some(p) = facts.pressure
        && p > limits.pressure_max
    {
        return Err(Reason::Pressure);
    }
    Ok(())
}

/// RG-254-23: the wait order of the owed launches — ascending `owed_since` (the earliest owed
/// first, so the longest-waiting), ties by key; an absent `owed_since` sorts last. Compared on
/// `(key, owed_since)` pairs.
pub fn by_wait(a: (&str, Option<u64>), b: (&str, Option<u64>)) -> Ordering {
    match (a.1, b.1) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.0.cmp(b.0)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.0.cmp(b.0),
    }
}

/// RG-254-23 (da A1): when the current attempt's launch became owed, read from the record —
/// the `at` of the history entry that started the current attempt, that is the last entry
/// whose kind is one of `created`, `validated`, `resumed`, `reopened`, `amended` (the same
/// table `Chantier::attempt` reads; the table is duplicated here, chantier.rs is not one of
/// this story's files). `None` when no phase is current; absent sorts last in `by_wait`.
pub fn owed_since(c: &Chantier) -> Option<u64> {
    const STARTS: [&str; 5] = ["created", "validated", "resumed", "reopened", "amended"];
    c.current()?;
    c.history
        .iter()
        .rfind(|e| STARTS.contains(&e.kind.as_str()))
        .map(|e| e.at)
}

/// The per-session facts `freed_candidates` reads (RG-254-24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreedFacts {
    /// The copy of the session.
    pub copy: String,
    /// The session has handed its phase over.
    pub handed_over: bool,
    /// Its run has ended and it is stopped.
    pub run_ended_stopped: bool,
    /// Its run lease is free.
    pub lease_free: bool,
    /// A session of the same item is still running.
    pub item_running: bool,
    /// Git ignores `target` at the root of the copy.
    pub target_ignored: bool,
    /// The `target` folder exists at the root of the copy (da watch: the candidates are bound
    /// to copies whose target folder exists).
    pub target_exists: bool,
}

/// RG-254-24: the copies whose build folder may be deleted — the session has handed its phase
/// over, or its run has ended and it is stopped; its run lease is free; no session of the same
/// item is still running; git ignores `target` at the root of the copy, and the folder exists.
/// This overrides the "one mechanism" clause of docs/decisions/build-dirs.md for
/// `<copy>/target` of the copies Anvil created only (da A4): the folder only, never the copy,
/// its branch or any file git knows or would show, and nothing outside those copies.
pub fn freed_candidates(sessions: &[FreedFacts]) -> Vec<String> {
    sessions
        .iter()
        .filter(|f| {
            (f.handed_over || f.run_ended_stopped)
                && f.lease_free
                && !f.item_running
                && f.target_ignored
                && f.target_exists
        })
        .map(|f| f.copy.clone())
        .collect()
}

/// RG-254-22: the derived hold of an item that waits for a start — the word `machine` and the
/// reason of the gate. `waiting` = an owed launch, a queued continuation or a pending push;
/// `verdict` = the gate's answer for one more session. Derived at read time from the current
/// facts, never stored: the word flickers with the load between ticks (da A7), and unknown
/// facts serve no hold (unknown never blocks).
pub fn machine_hold(waiting: bool, verdict: Result<(), Reason>) -> Option<(&'static str, Reason)> {
    match (waiting, verdict) {
        (true, Err(reason)) => Some(("machine", reason)),
        _ => None,
    }
}

/// What each held item waits for (RG-254-25): the item, `hold` = `machine`, the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldWait {
    pub item: String,
    pub reason: Reason,
}

/// What `agents.machine.show` serves (RG-254-25), aggregated pure: the facts (the wiring marks
/// each unknown), the limits, what they allow now — the verdict of `fits` for one more
/// session, with the reason when no room — and what each held item waits for. `waiting` names
/// the items that wait for a start.
#[derive(Debug, Clone, PartialEq)]
pub struct MachineShown {
    pub facts: MachineFacts,
    pub limits: MachineLimits,
    pub verdict: Result<(), Reason>,
    pub held: Vec<HeldWait>,
}

/// The aggregation of `agents.machine.show` (RG-254-25); the wiring only reads records and the
/// adapter.
pub fn shown(
    facts: MachineFacts,
    limits: MachineLimits,
    running: usize,
    waiting: &[String],
) -> MachineShown {
    let verdict = fits(&facts, &limits, running, true);
    let held = waiting
        .iter()
        .filter_map(|item| {
            machine_hold(true, verdict).map(|(_, reason)| HeldWait {
                item: item.clone(),
                reason,
            })
        })
        .collect();
    MachineShown {
        facts,
        limits,
        verdict,
        held,
    }
}
