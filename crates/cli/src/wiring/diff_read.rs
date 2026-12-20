//! `diff.excerpt` (ST-206 PR 1, RG-ST206-10, 11): lines of a file at a commit with context.
//! Skeleton: the body refuses with `not_implemented`. The declared-repository check is shared (`repo::declared`).

use anvil_core::{ActionDescriptor, ActionError, Output, Schema, Value};

use crate::modules::foundation::{action, list, prop, string};

fn int(minimum: i64, maximum: Option<i64>) -> Schema {
    Schema::Integer {
        minimum: Some(minimum),
        maximum,
    }
}

pub(super) fn descriptor() -> ActionDescriptor {
    action(
        "diff.excerpt",
        "Reads lines of a file at a commit, with context lines, from git objects only; never fetches.",
        vec![
            prop(
                "repo",
                "Absolute path of a repository of a declared project.",
                true,
                string(None),
            ),
            prop(
                "ref",
                "The commit to read: 40 hex or a full refs/ name.",
                true,
                string(Some(200)),
            ),
            prop("path", "A file path of the tree.", true, string(Some(4096))),
            prop(
                "side",
                "old or new: a label echoed back.",
                true,
                Schema::Enum(vec!["old".into(), "new".into()]),
            ),
            prop(
                "start",
                "First line of the range, from 1.",
                true,
                int(1, None),
            ),
            prop("end", "Last line of the range, from 1.", true, int(1, None)),
            prop(
                "context",
                "Context lines each side, 0 to 200.",
                true,
                int(0, Some(200)),
            ),
        ],
        vec![
            prop("ref", "The commit read, 40 hex.", true, string(None)),
            prop("path", "The path read.", true, string(None)),
            prop("side", "The side asked.", true, string(None)),
            prop(
                "range",
                "The range asked: start, end.",
                true,
                Schema::Object(vec![
                    prop("start", "First line.", true, int(1, None)),
                    prop("end", "Last line.", true, int(1, None)),
                ]),
            ),
            prop(
                "window",
                "The lines returned: start, end.",
                true,
                Schema::Object(vec![
                    prop("start", "First line.", true, int(1, None)),
                    prop("end", "Last line.", true, int(1, None)),
                ]),
            ),
            prop(
                "lines",
                "One entry per window line: line, text, in_range.",
                true,
                list(Schema::Object(vec![
                    prop("line", "Line number.", true, int(1, None)),
                    prop("text", "The line without its newline.", true, string(None)),
                    prop("in_range", "Inside the asked range.", true, Schema::Boolean),
                ])),
            ),
        ],
    )
}

pub(super) fn excerpt(_input: &Value) -> Result<Output, ActionError> {
    Err(crate::modules::repo::skeleton("T-5"))
}
