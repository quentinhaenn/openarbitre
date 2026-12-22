//! Tasks of a story (ST-197 PR 1, RG-197-5, 6, 17; law `laws/task.law`). Pure: no store, no clock
//! (`now` is an argument). Times are ms; `started` 0 = not started.

use crate::refusal::Refusal;

pub const MAX_TASKS: usize = 60;
pub const TEXT_MAX: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
    Blocked,
    /// Law only (`laws/task.law` TR-01): replan drops the task; never stored, never a status word.
    Removed,
}

impl TaskStatus {
    /// `todo`, `in_progress`, `done`, `blocked`; anything else is `None`.
    pub fn parse(_s: &str) -> Option<Self> {
        todo!("ST-197 T-1")
    }

    pub fn word(self) -> &'static str {
        todo!("ST-197 T-1")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkTask {
    pub id: String,
    pub status: TaskStatus,
    pub note: String,
    pub at: u64,
    pub started: u64,
    pub pr: Option<u32>,
}

/// One `T-n=<note>[|pr=<k>]` of `plan.set`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskInput {
    pub id: String,
    pub note: String,
    pub pr: Option<u32>,
}

/// A requested move (law entity `task_move`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskMove {
    pub from: TaskStatus,
    pub to: TaskStatus,
}

/// REF-04: a move that skips a step (`todo` straight to `done`).
pub fn skips_a_step(_mv: TaskMove) -> bool {
    todo!("ST-197 T-1")
}

/// Result of a legal move: the new `at` and `started`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    pub at: u64,
    pub started: u64,
}

/// The table of "State machine of a task": same state = note update; `task_transition_refused` otherwise.
pub fn move_task(_mv: TaskMove, _now: u64, _started: u64) -> Result<Moved, Refusal> {
    todo!("ST-197 T-1")
}

/// RG-197-5: ids `T-<digits>` unique, 1..=60 tasks, notes <= 200 chars (`task_invalid`);
/// effort, delivery, watch <= 200 chars each (`plan_invalid`).
pub fn validate_plan(
    _tasks: &[TaskInput],
    _effort: &str,
    _delivery: &str,
    _watch: &str,
) -> Result<(), Refusal> {
    todo!("ST-197 T-1")
}

/// Replan (DA-7): the new list in order; a kept id keeps status, `started`, `at` (note and `pr`
/// update); a new id is `todo` with `at` = `now`; an absent id is dropped, from any state.
pub fn replan(_old: &[WorkTask], _new: &[TaskInput], _now: u64) -> Vec<WorkTask> {
    todo!("ST-197 T-1")
}
