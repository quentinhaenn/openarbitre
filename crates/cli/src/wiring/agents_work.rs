//! Tasks and plan meta of a work item in the store (ST-197 RG-197-1, 5, 6, 7, 19, 29).
//! Rules: `anvil_agents::work`. Specs: `.ctdd/stories/ST-197/01_story.md`.

use anvil_agents::chantier::State;
use anvil_agents::key::scoped;
use anvil_agents::refusal::{
    INPUT_INVALID, PHASE_TRANSITION_REFUSED, REV_STALE, TASK_INVALID, TASK_PHASE_REFUSED,
    TASK_UNKNOWN,
};
use anvil_agents::work::{
    TEXT_MAX, TaskInput, TaskMove, TaskStatus, WorkTask, move_task, replan, validate_plan,
};
use anvil_core::{RecordState, Status};

use super::chantier::{
    Stored, fence_under_lock, rev_input, rev_of, stale_error, story_of, unknown_chantier,
    write_stored,
};
use super::session::{Rec, caller, lock};
use super::*;

pub const PLAN_SET: &str = "agents.story.plan.set";
pub const TASK_SET: &str = "agents.story.task.set";
pub const NAMES: [&str; 2] = [PLAN_SET, TASK_SET];

const TASK_CAT: &str = "story_task";
const PLAN_CAT: &str = "story_plan";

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

/// `(order, task)` of a `story_task` record; `None` when a field does not decode.
pub(super) fn decode(st: &RecordState) -> Option<(u32, WorkTask)> {
    let t = |k: &str| st.text(k).unwrap_or_default();
    let pr = match t("pr").as_str() {
        "" => None,
        n => Some(n.parse().ok()?),
    };
    let task = WorkTask {
        id: t("task"),
        status: TaskStatus::parse(&t("status"))?,
        note: t("note"),
        at: t("at").parse().ok()?,
        started: t("started").parse().ok()?,
        pr,
    };
    Some((t("order").parse().ok()?, task))
}

/// The tasks of `story` in `project`, in plan order (`order`).
pub(super) async fn tasks_of<S: Store>(
    view: &ModuleStore<'_, S>,
    project: &str,
    story: &str,
) -> Result<Vec<WorkTask>, ActionError> {
    let prefix = scoped(project, &format!("{story}."));
    let mut out = Vec::new();
    for (key, st) in view.records(TASK_CAT).await.map_err(map_store)? {
        if st.status != Status::Present || !key.starts_with(&prefix) {
            continue;
        }
        let Some(row) = decode(&st) else {
            let why = format!("story_task {key}: a stored field does not decode");
            return Err(ActionError::tool_error("chantier_record_invalid", why));
        };
        out.push(row);
    }
    out.sort_by_key(|(order, _)| *order);
    Ok(out.into_iter().map(|(_, task)| task).collect())
}

fn refusal(id: &'static str, field: &str, why: &str) -> ActionError {
    Refusal::new(id, field, why).to_action_error()
}

fn task_writes(
    project: &str,
    story: &str,
    order: usize,
    t: &WorkTask,
) -> Vec<(String, String, Change)> {
    let fields = vec![
        ("story", story.to_string()),
        ("task", t.id.clone()),
        ("status", t.status.word().to_string()),
        ("note", t.note.clone()),
        ("at", t.at.to_string()),
        ("started", t.started.to_string()),
        ("pr", t.pr.map(|n| n.to_string()).unwrap_or_default()),
        ("order", order.to_string()),
        ("project", project.to_string()),
    ];
    let key = scoped(project, &format!("{story}.{}", t.id));
    record(TASK_CAT, &key, fields)
}

/// `T-n=<note>[|pr=<k>]`: only a trailing all-digit suffix is the pr.
fn task_input(entry: &str) -> Result<TaskInput, ActionError> {
    let bad = |field, why| refusal(TASK_INVALID, field, why);
    let (id, rest) = entry
        .split_once('=')
        .ok_or_else(|| bad("task", "`T-n=<note>`"))?;
    let digits = |k: &str| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
    let (note, pr) = match rest.rsplit_once("|pr=") {
        Some((note, k)) if digits(k) => (
            note,
            Some(k.parse().map_err(|_| bad("pr", "out of range"))?),
        ),
        _ => (rest, None),
    };
    Ok(TaskInput {
        id: id.into(),
        note: strip_control(note),
        pr,
    })
}

/// RG-197-19: a session is fenced, then needs its phase and role; the pilot needs the `rev`.
async fn guard<S: Store>(
    ctx: &Context<'_, S>,
    action: &str,
    st: &Stored,
    name: &str,
    by: Option<&Rec>,
    rev: u64,
) -> Result<(), ActionError> {
    let Some(by) = by else {
        st.rec.live().map_err(|r| r.to_action_error())?;
        if rev != st.rec.rev() {
            let why = format!("the work item is at rev {} (you sent {rev})", st.rec.rev());
            let stale = Refusal::new(REV_STALE, "rev", why);
            return Err(stale_error(name, st, stale));
        }
        return Ok(());
    };
    let by = fence_under_lock(ctx, st, by).await?;
    let allowed = st.rec.current().is_some_and(|i| {
        let p = &st.rec.phases[i];
        p.state == State::InProgress
            && match action {
                PLAN_SET => p.name == "sheet" && by.role == "planner",
                _ => matches!(p.name.as_str(), "skeleton" | "code") && p.roles.contains(&by.role),
            }
    });
    if allowed {
        Ok(())
    } else {
        let why = "not your phase or role";
        Err(refusal(TASK_PHASE_REFUSED, "phase", why))
    }
}

async fn plan_set<S: Store>(
    ctx: &Context<'_, S>,
    input: &Value,
    st: &Stored,
    name: &str,
) -> Result<Output, ActionError> {
    let new = strings(input, "task")
        .iter()
        .map(|e| task_input(e))
        .collect::<Result<Vec<_>, _>>()?;
    let [effort, delivery, watch] =
        ["effort", "delivery", "watch"].map(|k| strip_control(&s(input, k)));
    validate_plan(&new, &effort, &delivery, &watch).map_err(|r| r.to_action_error())?;
    let old = tasks_of(&ctx.store, &st.project, name).await?;
    let list = replan(&old, &new, ctx.clock.now());
    let mut w: Vec<_> = list
        .iter()
        .enumerate()
        .flat_map(|(i, t)| task_writes(&st.project, name, i, t))
        .collect();
    for gone in old.iter().filter(|o| !list.iter().any(|t| t.id == o.id)) {
        let key = scoped(&st.project, &format!("{name}.{}", gone.id));
        w.push((TASK_CAT.into(), key, Change::Delete));
    }
    // `zone` is not written: an existing one stays
    let meta = vec![
        ("effort", effort),
        ("delivery", delivery),
        ("watch", watch),
        ("project", st.project.clone()),
    ];
    w.extend(record(PLAN_CAT, &scoped(&st.project, name), meta));
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(object([
        ("story", Value::Str(name.into())),
        ("tasks", Value::Int(list.len() as i64)),
    ]))
}

async fn task_set<S: Store>(
    ctx: &Context<'_, S>,
    input: &Value,
    st: &Stored,
    name: &str,
) -> Result<Output, ActionError> {
    let bad = |field, why| refusal(TASK_INVALID, field, why);
    let Value::Object(o) = input else {
        return Err(bad("task", "an object"));
    };
    let to = TaskStatus::parse(&s(input, "status"))
        .ok_or_else(|| bad("status", "todo, in_progress, done or blocked"))?;
    let note = input_text(input, "note").map(strip_control);
    if note.as_ref().is_some_and(|n| n.chars().count() > TEXT_MAX) {
        return Err(bad("note", "over 200 characters"));
    }
    let pr = match o.get("pr") {
        None => None,
        Some(Value::Int(n)) => Some(u32::try_from(*n).map_err(|_| bad("pr", "out of range"))?),
        Some(_) => return Err(bad("pr", "a whole number")),
    };
    let id = s(input, "task");
    let tasks = tasks_of(&ctx.store, &st.project, name).await?;
    let (order, mut t) = tasks
        .into_iter()
        .enumerate()
        .find(|(_, t)| t.id == id)
        .ok_or_else(|| refusal(TASK_UNKNOWN, "task", "not in the plan"))?;
    let mv = TaskMove { from: t.status, to };
    let moved = move_task(mv, ctx.clock.now(), t.started).map_err(|r| r.to_action_error())?;
    t.status = to;
    t.at = moved.at;
    t.started = moved.started;
    t.note = note.unwrap_or(t.note);
    t.pr = pr.or(t.pr);
    let w = task_writes(&st.project, name, order, &t);
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(object([
        ("story", Value::Str(name.into())),
        ("task", Value::Str(id)),
        ("status", Value::Str(to.word().into())),
    ]))
}

impl<R: anvil_core::Repo> Agents<R> {
    /// `plan.set` and `task.set`: a proven session on its own work item, else the pilot.
    pub(super) async fn work_action<S: Store>(
        &self,
        action: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let (name, project, rev) = match &by {
            Some(b) => (b.chantier.clone(), String::new(), 0),
            None => {
                if !ctx.principal.is_pilot() {
                    let why = "a proven session or the pilot";
                    return Err(refusal(PHASE_TRANSITION_REFUSED, "chantier", why));
                }
                let story = s(input, "story");
                if story.is_empty() {
                    return Err(refusal(INPUT_INVALID, "story", "required"));
                }
                (story, s(input, "project"), rev_of(ctx, input)?)
            }
        };
        self.seam("called");
        let data = self.data()?;
        let _lock = lock(&data)?;
        let st = write_stored(ctx, &name, &project)
            .await?
            .ok_or_else(unknown_chantier)?;
        if story_of(&name).is_none() {
            let why = "only a work item named after a story has tasks";
            return Err(refusal(PHASE_TRANSITION_REFUSED, "chantier", why));
        }
        guard(ctx, action, &st, &name, by.as_ref(), rev).await?;
        match action {
            PLAN_SET => plan_set(ctx, input, &st, &name).await,
            _ => task_set(ctx, input, &st, &name).await,
        }
    }
}

#[cfg(test)]
#[path = "agents_work_tests.rs"]
pub(super) mod tests;
