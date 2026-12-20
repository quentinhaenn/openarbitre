//! `diff.excerpt` (ST-206 PR 1, RG-ST206-10, 11): lines of a file at a commit with context.
//! The declared-repository check is shared (`repo::declared`).

use std::path::Path;

use anvil_core::{ActionDescriptor, ActionError, Output, Schema, Value};
use anvil_diff::reads::{self, Content, ReadError};

use crate::modules::foundation::{action, list, object, prop, string, text};
use crate::modules::repo::refused;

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

pub(super) fn excerpt(input: &Value) -> Result<Output, ActionError> {
    let n = |k: &str| match input {
        Value::Object(o) => match o.get(k) {
            Some(Value::Int(i)) => u64::try_from(*i).unwrap_or(0),
            _ => 0,
        },
        _ => 0,
    };
    let txt = |k| text(input, k).unwrap_or_default();
    let (start, end, context) = (n("start"), n("end"), n("context"));
    let f = reads::read_file(Path::new(txt("repo")), txt("ref"), txt("path")).map_err(refused)?;
    let Content::Text(body) = f.content else {
        return Err(refused(ReadError::NotText));
    };
    let e = reads::excerpt(&body, start, end, context).map_err(refused)?;
    let int = |v: u64| Value::Int(i64::try_from(v).unwrap_or(i64::MAX));
    let span = |a, b| object([("start", int(a)), ("end", int(b))]);
    let lines = e
        .lines
        .iter()
        .map(|l| {
            object([
                ("line", int(l.line)),
                ("text", Value::Str(l.text.clone())),
                ("in_range", Value::Bool(l.in_range)),
            ])
        })
        .collect();
    Ok(object([
        ("ref", Value::Str(f.rev)),
        ("path", Value::Str(f.path)),
        ("side", Value::Str(txt("side").into())),
        ("range", span(start, end)),
        ("window", span(e.window.0, e.window.1)),
        ("lines", Value::List(lines)),
    ]))
}
