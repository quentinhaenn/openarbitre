//! Action `plan.recompute` (ST-11 RG-ST11-1, `.ctdd/stories/ST-11/`): `plan.arbitrate.apply` minus
//! the moves, plus the closed-day skip and the port-failure rule. Stateless.

use alloc::vec::Vec;

use arbitre_core::{ActionDescriptor, ActionError, Context, Store, Value};

use crate::agenda::Agenda;
use crate::dayarb::{Day, propose, question_ops};
use crate::dayplan::count;
use crate::item::object;
use crate::weekplan::{date_prop, int_prop};
use crate::{action, prop, text_schema, write};

/// `plan.recompute`: stores the day's new questions and retires the gone ones; no planned day.
pub(crate) async fn recompute<S: Store>(
    ctx: &Context<'_, S>,
    agenda: Option<&dyn Agenda>,
) -> Result<Value, ActionError> {
    let Day {
        today,
        source,
        caps,
        plan,
        stored,
    } = propose(ctx, agenda).await?;
    let closed = caps.first().is_some_and(|c| c.closed);
    // A port failure is a different capacity: create nothing (`derive` already retires nothing).
    let read = matches!(source, "none" | "read");
    let (ops, asked) = if closed {
        (Vec::new(), 0)
    } else {
        question_ops(&plan, &stored, read)
    };
    write(&ctx.store, Vec::new(), &ops).await?;
    let skipped = if closed { "closed_day" } else { "" };
    Ok(object([
        ("agenda", Value::Str(source.into())),
        ("asked", count(asked)),
        ("day", Value::Str(today)),
        ("retired", count(ops.len() - asked)),
        ("skipped", Value::Str(skipped.into())),
    ]))
}

pub(crate) fn descriptors() -> Vec<ActionDescriptor> {
    vec![action(
        "plan.recompute",
        "Stores today's questions and retires the gone ones; plans no day.",
        vec![],
        vec![
            prop(
                "agenda",
                "`none`, `read`, or why the calendar was not read.",
                true,
                text_schema(0, None),
            ),
            int_prop("asked", "Questions created."),
            date_prop("day", "Today.", true),
            int_prop("retired", "Questions retired."),
            prop(
                "skipped",
                "`closed_day` when today is closed (nothing stored), else empty.",
                true,
                text_schema(0, None),
            ),
        ],
        true,
    )]
}
