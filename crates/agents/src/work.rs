//! Tasks of a story (ST-197 PR 1, RG-197-5, 6, 17; law `laws/task.law`). Pure: no store, no clock
//! (`now` is an argument). Times are ms; `started` 0 = not started.

use std::collections::HashSet;

use crate::refusal::{PLAN_INVALID, Refusal, TASK_INVALID, TASK_TRANSITION_REFUSED};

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
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "todo" => Self::Todo,
            "in_progress" => Self::InProgress,
            "done" => Self::Done,
            "blocked" => Self::Blocked,
            _ => return None,
        })
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
            Self::Blocked => "blocked",
            Self::Removed => "removed",
        }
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
pub fn skips_a_step(mv: TaskMove) -> bool {
    (mv.from, mv.to) == (TaskStatus::Todo, TaskStatus::Done)
}

/// Result of a legal move: the new `at` and `started`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    pub at: u64,
    pub started: u64,
}

/// The table of "State machine of a task": same state = note update; `task_transition_refused` otherwise.
pub fn move_task(mv: TaskMove, now: u64, started: u64) -> Result<Moved, Refusal> {
    use TaskStatus::*;
    let (from, to) = (mv.from, mv.to);
    let legal = from != Removed
        && to != Removed
        && (from == to
            || matches!(
                (from, to),
                (Todo, InProgress)
                    | (Todo, Blocked)
                    | (InProgress, Done)
                    | (InProgress, Blocked)
                    | (Blocked, InProgress)
                    | (Done, InProgress)
            ));
    if !legal {
        let reason = format!("{} -> {}", from.word(), to.word());
        return Err(Refusal::new(TASK_TRANSITION_REFUSED, "status", reason));
    }
    // INV-04: in_progress or done always has a start time.
    let started = if started == 0 && matches!(to, InProgress | Done) {
        now
    } else {
        started
    };
    Ok(Moved { at: now, started })
}

/// RG-197-5: ids `T-<digits>` unique, 1..=60 tasks, notes <= 200 chars (`task_invalid`);
/// effort, delivery, watch <= 200 chars each (`plan_invalid`).
pub fn validate_plan(
    tasks: &[TaskInput],
    effort: &str,
    delivery: &str,
    watch: &str,
) -> Result<(), Refusal> {
    if tasks.is_empty() || tasks.len() > MAX_TASKS {
        let reason = format!("1 to {MAX_TASKS} tasks");
        return Err(Refusal::new(TASK_INVALID, "task", reason));
    }
    let mut seen = HashSet::new();
    for t in tasks {
        let digits =
            t.id.strip_prefix("T-")
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
        if !digits || !seen.insert(t.id.as_str()) {
            return Err(Refusal::new(TASK_INVALID, "task", format!("id {:?}", t.id)));
        }
        if t.note.chars().count() > TEXT_MAX {
            return Err(Refusal::new(
                TASK_INVALID,
                "note",
                format!("{} over 200 characters", t.id),
            ));
        }
    }
    for (field, value) in [("effort", effort), ("delivery", delivery), ("watch", watch)] {
        if value.chars().count() > TEXT_MAX {
            return Err(Refusal::new(PLAN_INVALID, field, "over 200 characters"));
        }
    }
    Ok(())
}

/// Replan (DA-7): the new list in order; a kept id keeps status, `started`, `at` (note and `pr`
/// update); a new id is `todo` with `at` = `now`; an absent id is dropped, from any state.
pub fn replan(old: &[WorkTask], new: &[TaskInput], now: u64) -> Vec<WorkTask> {
    new.iter()
        .map(|t| match old.iter().find(|o| o.id == t.id) {
            Some(o) => WorkTask {
                id: t.id.clone(),
                status: o.status,
                note: t.note.clone(),
                at: o.at,
                started: o.started,
                pr: t.pr,
            },
            None => WorkTask {
                id: t.id.clone(),
                status: TaskStatus::Todo,
                note: t.note.clone(),
                at: now,
                started: 0,
                pr: t.pr,
            },
        })
        .collect()
}
