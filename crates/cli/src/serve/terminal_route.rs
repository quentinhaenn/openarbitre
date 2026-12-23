//! `POST /api/terminal/<verb>`: the interface's own route to a shell (ST-51). Not in the catalogue,
//! so no agent session reaches it. Order: ST-35 rules, the pilot origin rule, the open window, the id.

use std::io::Read;
use std::time::Duration;

use anvil_core::{ActionError, Principal, Value};

use super::expose::{self, Kind};
use super::gate::Run;
use super::presence::{get, text};
use super::routes::{Ctx, Handled, Req, document_reply, input, invalid, refused, text as plain};
use super::terminal::{Out, Registry, size};
use super::webauthn::b64url_encode;
use crate::cli::Outcome;

fn refuse(id: &'static str, why: &str) -> ActionError {
    ActionError::refusal(id, why)
}

fn int(v: &Value, k: &str) -> Option<i64> {
    match get(v, k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

/// The strings of list `k` of `v`: the items themselves, or their text `field`.
fn strings(v: &Value, k: &str, field: Option<&str>) -> Vec<String> {
    let Some(Value::List(items)) = get(v, k) else {
        return vec![];
    };
    items
        .iter()
        .filter_map(|i| match (i, field) {
            (Value::Str(s), None) => Some(s.clone()),
            (_, Some(f)) => text(i, f).map(String::from),
            _ => None,
        })
        .collect()
}

/// Repositories of the declared projects and copies of the sessions: the only places a shell opens.
fn allowed(run: &Run) -> Vec<String> {
    let read = |name: &str| {
        let a = run.catalog.actions().iter().find(|a| a.name == name)?;
        let none = Value::Object(Default::default());
        (run.call)(a, none, Principal::Pilot, run.modules, run.store).ok()
    };
    let mut dirs = Vec::new();
    if let Some(v) = read("anvil.project.list")
        && let Some(Value::List(ps)) = get(&v, "projects")
    {
        ps.iter()
            .for_each(|p| dirs.extend(strings(p, "repos", None)));
    }
    if let Some(v) = read("agents.session.list") {
        dirs.extend(strings(&v, "sessions", Some("copy")));
    }
    dirs.retain(|d| !d.is_empty());
    dirs
}

/// `wait` of an `out` body, in milliseconds: 0 when absent.
fn wait_of(b: &Value) -> Option<u64> {
    match get(b, "wait") {
        None => Some(0),
        Some(Value::Int(n)) if (0..=25_000).contains(n) => Some(*n as u64),
        _ => None,
    }
}

/// A terminal action; an `out` with a `wait` is handed back to be parked.
pub fn route(
    ctx: &Ctx,
    req: &Req,
    rest: &str,
    query: &str,
    body: &mut dyn Read,
    run: Option<&Run>,
) -> Handled {
    if !expose::method_allowed(Kind::Write, &req.method) {
        return Handled::Reply(plain(405, "method not allowed"));
    }
    let origins: Vec<&str> = req.origins.iter().map(String::as_str).collect();
    let sites: Vec<&str> = req.fetch_sites.iter().map(String::as_str).collect();
    if !expose::pilot_origin_ok(&origins, &sites, ctx.port) {
        let v = format!("{}|{}", req.origins.join(","), req.fetch_sites.join(","));
        return Handled::Reply(refused(plain(403, "forbidden"), "5.1", &v));
    }
    let (id, verb) = match rest.split_once('/') {
        None if rest == "open" => ("", "open"),
        Some((id, v @ ("in" | "out" | "size" | "close"))) => (id, v),
        _ => return Handled::Reply(plain(404, "unknown action")),
    };
    // The window's secret, once, before the body (ST-85); a closed window is refused too.
    if let Some(r) = super::routes::presence_refusal(ctx, req) {
        return Handled::Reply(r);
    }
    let b = if verb == "close" {
        Value::Object(Default::default())
    } else {
        match input(req, query, body) {
            Ok(v) => v,
            Err(r) => return Handled::Reply(r),
        }
    };
    if verb == "out" {
        let Some(ms) = wait_of(&b) else {
            return Handled::Reply(invalid(Kind::Write, "wait is 0 to 25000 milliseconds"));
        };
        if ms > 0 && ctx.terminals.get(id).is_some() {
            let from = int(&b, "from").unwrap_or(0).max(0) as u64;
            let wait = Duration::from_millis(ms);
            return Handled::Wait {
                id: id.to_string(),
                from,
                wait,
            };
        }
    }
    let r = match run {
        Some(run) if verb == "open" => open(ctx, run, &b),
        _ => with_term(ctx, id, verb, &b),
    };
    Handled::Reply(match r {
        Err(e) if e.id() == "input_invalid" => invalid(Kind::Write, e.message()),
        r => document_reply(Kind::Write, 200, &r),
    })
}

fn open(ctx: &Ctx, run: &Run, b: &Value) -> Outcome {
    // `.ctdd/stories/ST-243/step-0.md` R-2
    crate::store::at_place(run.store)?;
    let dir = text(b, "dir").unwrap_or_default();
    let (cols, rows) = size(int(b, "cols").unwrap_or(0), int(b, "rows").unwrap_or(0))
        .map_err(|m| ActionError::usage("input_invalid", m))?;
    if !allowed(run).iter().any(|d| d == dir) {
        return Err(refuse(
            "terminal_dir_invalid",
            "not a project repository or a session copy",
        ));
    }
    let id = ctx
        .terminals
        .open(&ctx.shell, dir, cols, rows, ctx.presence.clone())
        .map_err(|m| refuse("terminal_failed", &m))?;
    Ok(Value::Object(
        [("terminal".to_string(), Value::Str(id))].into(),
    ))
}

fn with_term(ctx: &Ctx, id: &str, verb: &str, b: &Value) -> Outcome {
    let Some(t) = ctx.terminals.get(id) else {
        return Err(refuse("terminal_unknown", "this terminal has ended"));
    };
    let bad = |m: &str| ActionError::usage("input_invalid", m);
    let failed = |e: std::io::Error| refuse("terminal_failed", &e.to_string());
    let done = || Ok(Value::Object(Default::default()));
    match verb {
        "in" => {
            let data = text(b, "data").ok_or_else(|| bad("data is a string"))?;
            t.input(data.as_bytes()).map_err(failed)?;
            done()
        }
        "size" => {
            let (c, r) = size(int(b, "cols").unwrap_or(0), int(b, "rows").unwrap_or(0))
                .map_err(|m| bad(&m))?;
            t.resize(c, r).map_err(failed)?;
            done()
        }
        "close" => {
            t.close();
            done()
        }
        _ => {
            let o = t.out(int(b, "from").unwrap_or(0).max(0) as u64);
            Ok(out_document(&ctx.terminals, id, o))
        }
    }
}

/// The `out` reply for `o`; a terminal whose end it reports is forgotten.
pub fn out_document(terminals: &Registry, id: &str, o: Out) -> Value {
    // The page has read everything up to the end: nothing is left to keep.
    if o.ended.is_some() && o.data.is_empty() {
        terminals.forget(id);
    }
    let ended = o.ended.unwrap_or_default().to_string();
    Value::Object(
        [
            ("data".to_string(), Value::Str(b64url_encode(&o.data))),
            ("next".into(), Value::Int(o.next as i64)),
            ("reset".into(), Value::Bool(o.reset)),
            ("ended".into(), Value::Str(ended)),
        ]
        .into(),
    )
}
