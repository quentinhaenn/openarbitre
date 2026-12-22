//! Tasks and plan meta of a work item in the store (ST-197 RG-197-1, 5, 6, 7, 19, 29).
//! Rules: `anvil_agents::work`. Specs: `.ctdd/stories/ST-197/01_story.md`.

use anvil_agents::work::WorkTask;

use super::chantier::rev_input;
use super::*;

pub const PLAN_SET: &str = "agents.story.plan.set";
pub const TASK_SET: &str = "agents.story.task.set";
pub const NAMES: [&str; 2] = [PLAN_SET, TASK_SET];

/// The pilot's inputs, absent from a session's call.
fn twin() -> [Property; 3] {
    [
        word("story", "Pilot only, required: the work item.", false),
        rev_input(),
        super::scope::project_input(),
    ]
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let plan = vec![
        prop(
            "task",
            "`T-n=<note>[|pr=<k>]`, 1 to 60, in plan order (repeatable).",
            true,
            list(string(None)),
        ),
        word("effort", "At most 200 characters.", false),
        word("delivery", "At most 200 characters.", false),
        word("watch", "At most 200 characters.", false),
    ];
    let task = vec![
        word("task", "Task id, `T-n`.", true),
        word("status", "todo, in_progress, done or blocked.", true),
        word("note", "At most 200 characters; absent: kept.", false),
        prop("pr", "Pull request number; absent: kept.", false, int()),
    ];
    let with_twin = |mut v: Vec<Property>| {
        v.extend(twin());
        v
    };
    vec![
        mutating(action(
            PLAN_SET,
            "Replaces the task list and plan meta of your work item (planner, phase sheet).",
            with_twin(plan),
            vec![
                word("story", "Work item.", true),
                prop("tasks", "Tasks in the plan.", true, int()),
            ],
        )),
        mutating(action(
            TASK_SET,
            "Moves a task of your work item (phase skeleton or code).",
            with_twin(task),
            vec![
                word("story", "Work item.", true),
                word("task", "Task id.", true),
                word("status", "Status written.", true),
            ],
        )),
    ]
}

/// The tasks of `story` in `project`, in plan order (`order`).
#[allow(dead_code)] // read by T-3, T-4
pub(super) async fn tasks_of<S: Store>(
    _view: &ModuleStore<'_, S>,
    _project: &str,
    _story: &str,
) -> Result<Vec<WorkTask>, ActionError> {
    todo!("ST-197 T-2")
}

impl<R: anvil_core::Repo> Agents<R> {
    // Contract (RG-197-19, tests): `self.seam("called")` after the caller read, just before `lock`.
    pub(super) async fn work_action<S: Store>(
        &self,
        _name: &str,
        _input: &Value,
        _ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-197 T-2")
    }
}

#[cfg(test)]
#[path = "agents_work_tests.rs"]
mod tests;
