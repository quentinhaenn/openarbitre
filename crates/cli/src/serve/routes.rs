//! Route table of `arbitre serve`: the fixed order of checks, then the call (ST-35 T-4b).
//! No socket here: a request in, a reply out, so every row is testable. Decisions: P-13 to P-15,
//! P-18, P-21 (`docs/decisions/ST-35-serve.md`).

use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use arbitre_core::{
    ActionDescriptor, ActionError, Author, Catalog, Category, Forge, Value, conforms, decode,
    document, encode,
};
use arbitre_sqlite::SqliteStore;

use super::changes::Answer;
use super::expose::{self, Kind, MAX_BODY};
use super::gate::{self, Run};
use super::presence::{self, Presence};
use super::terminal::{self, Registry, Spawn};
use crate::cli::Outcome;
use crate::modules::{self, Modules, foundation};
use crate::store;

/// What `call::call` is, injected so a test double can record the author (P-21).
pub type CallFn = fn(&ActionDescriptor, Value, Author, &Modules, &SqliteStore) -> Outcome;

pub struct Ctx {
    pub port: u16,
    pub store: PathBuf,
    /// `<data>/web/`, the installed interface.
    pub web: PathBuf,
    /// Window, challenges, clock and lock reader (ST-36).
    pub presence: Presence,
    /// The forge the go reads (ST-36 RG-ST36-4.3).
    pub forge: Box<dyn Forge + Send + Sync>,
    /// The open terminals (ST-51).
    pub terminals: Registry,
}

impl Ctx {
    /// The real clock, lock reader and forge.
    pub fn new(port: u16, store: PathBuf, web: PathBuf) -> Self {
        let clock = || arbitre_core::Clock::now(&crate::clock::SystemClock);
        Self {
            port,
            store,
            web,
            presence: Presence::new(Box::new(clock), Box::new(super::lock::read)),
            forge: Box::new(arbitre_sources::forge::Gh::new(FORGE_TIMEOUT_MS)),
            terminals: Registry::default(),
        }
    }
}

/// A forge read made at the go (RG-ST36-4.3) ends after this; ST-34's reading has its own setting.
const FORGE_TIMEOUT_MS: u64 = 5_000;

/// The parts of a request the rules read.
pub struct Req {
    pub method: String,
    /// Path and query as sent.
    pub url: String,
    pub hosts: Vec<String>,
    pub origins: Vec<String>,
    pub fetch_sites: Vec<String>,
    pub content_length: Option<u64>,
    /// `Last-Event-ID`, sent by `EventSource` when it reconnects.
    pub last_event_ids: Vec<String>,
}

/// A refusal to log: rule id and the offending value.
pub struct Refusal {
    pub rule: &'static str,
    pub value: String,
}

pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub refused: Option<Refusal>,
}

pub enum Handled {
    Reply(Reply),
    /// `GET /api/changes?since=`: the shell parks the request.
    Park {
        since: u64,
    },
    /// `GET /api/terminal/<id>/out`: the shell hands the socket to a stream thread.
    Stream {
        term: std::sync::Arc<terminal::Term>,
        last: Option<u64>,
    },
}

fn reply(kind: Kind, status: u16, content_type: &str, body: Vec<u8>) -> Reply {
    let mut headers: Vec<(String, String)> = expose::security_headers(kind)
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
    headers.push(("Content-Type".into(), content_type.into()));
    Reply {
        status,
        headers,
        body,
        refused: None,
    }
}

fn text(status: u16, body: &str) -> Reply {
    reply(Kind::Page, status, "text/plain; charset=utf-8", body.into())
}

fn refused(mut r: Reply, rule: &'static str, value: &str) -> Reply {
    r.refused = Some(Refusal {
        rule,
        value: value.into(),
    });
    r
}

/// A result document, `Content-Type` JSON.
pub fn document_reply(kind: Kind, status: u16, r: &Outcome) -> Reply {
    let body = encode(&document(r)).into_bytes();
    reply(kind, status, "application/json", body)
}

/// A panic in `f` answers the `internal_error` document; the worker goes on (P-15).
pub fn contain(f: impl FnOnce() -> Reply) -> Reply {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        let e = ActionError::tool_error("internal_error", "crash; details on standard error");
        document_reply(Kind::Read, 500, &Err(e))
    })
}

/// Value of query parameter `name`, form-decoded: `Err` for a repeat or bad UTF-8 (P-23).
pub fn param(query: &str, name: &str) -> Result<Option<String>, ()> {
    let mut found = None;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if form_decode(k)? == name {
            if found.is_some() {
                return Err(());
            }
            found = Some(form_decode(v)?);
        }
    }
    Ok(found)
}

fn form_decode(s: &str) -> Result<String, ()> {
    pct_decode(&s.replace('+', " ")).ok_or(())
}

/// Percent-decoding; `None` for a bad escape or non-UTF-8 bytes.
pub fn pct_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn handle(
    ctx: &Ctx,
    req: &Req,
    body: &mut dyn Read,
    modules: &Modules,
    call: CallFn,
) -> Handled {
    let (path, query) = req.url.split_once('?').unwrap_or((&req.url, ""));
    let hosts: Vec<&str> = req.hosts.iter().map(String::as_str).collect();
    if !expose::host_ok(&hosts, ctx.port) {
        let v = req.hosts.join(",");
        return done(refused(text(421, "misdirected request"), "3.1", &v));
    }
    let sites: Vec<&str> = req.fetch_sites.iter().map(String::as_str).collect();
    if !expose::fetch_site_ok(&sites) {
        let r = refused(text(403, "forbidden"), "3.2", &req.fetch_sites.join(","));
        return done(r);
    }
    let method = req.method.as_str();
    if !matches!(method, "GET" | "HEAD" | "POST") {
        return done(text(405, "method not allowed"));
    }
    let origins: Vec<&str> = req.origins.iter().map(String::as_str).collect();
    if !expose::origin_ok(method, path, &origins, ctx.port) {
        let r = refused(text(403, "forbidden"), "3.2", &req.origins.join(","));
        return done(r);
    }
    let Some(name) = path.strip_prefix("/api/") else {
        let ok = expose::method_allowed(Kind::Page, method);
        return done(if ok {
            static_file(ctx, path)
        } else {
            text(405, "method not allowed")
        });
    };
    if name == "changes" {
        if !expose::method_allowed(Kind::Read, method) {
            return done(text(405, "method not allowed"));
        }
        return match param(query, "since").map(|v| v.map_or(Some(0), |s| s.parse().ok())) {
            Ok(Some(since)) => Handled::Park { since },
            _ => done(text(400, "bad since")),
        };
    }
    if let Some(rest) = name.strip_prefix("terminal/")
        && rest != "open"
    {
        return terminal_route(ctx, req, rest, query, body);
    }
    done(contain(|| api(ctx, req, name, query, body, modules, call)))
}

fn done(r: Reply) -> Handled {
    Handled::Reply(r)
}

/// `GET /api/actions` and `/api/<action>`: the catalogue is rebuilt from the store (P-13).
fn api(
    ctx: &Ctx,
    req: &Req,
    name: &str,
    query: &str,
    body: &mut dyn Read,
    modules: &Modules,
    call: CallFn,
) -> Reply {
    let method = req.method.as_str();
    let fail = |e: ActionError| document_reply(Kind::Read, 200, &Err(e));
    let Some(store) = (match store::open_existing(&ctx.store) {
        Ok(s) => s,
        Err(e) => return fail(e),
    }) else {
        let e = ActionError::tool_error("storage_unavailable", "the store no longer exists");
        return fail(e);
    };
    let enabled = match foundation::enabled(&store, modules) {
        Ok(e) => e,
        Err(e) => return fail(e),
    };
    let catalog = match modules::catalog(modules, |m| enabled.contains(m)) {
        Ok(c) => c,
        Err(e) => return fail(ActionError::tool_error("catalog_invalid", e.message)),
    };
    let run = Run {
        catalog: &catalog,
        modules,
        store: &store,
        call,
    };
    if name == "terminal/open" {
        return terminal_open(ctx, req, query, body, &run);
    }
    if name == "presence" || name.starts_with("presence/") {
        return presence_route(ctx, req, name, query, body, &run);
    }
    if let Some(action) = name.strip_prefix("pilot/") {
        return pilot_route(ctx, req, action, query, body, &run);
    }
    if name == "actions" {
        if !expose::method_allowed(Kind::Read, method) {
            return text(405, "method not allowed");
        }
        return document_reply(Kind::Read, 200, &Ok(action_list(&catalog)));
    }
    let Some(action) = catalog.actions().iter().find(|a| a.name == name) else {
        return match crate::not_enabled(name.split('.').next(), modules, &enabled) {
            Some(e) => fail(e),
            None => text(404, "unknown action"),
        };
    };
    let kind = if action.mutating {
        Kind::Write
    } else {
        Kind::Read
    };
    if !expose::method_allowed(kind, method) {
        return text(405, "method not allowed");
    }
    if action.pilot_only {
        let e = ActionError::refusal(
            "presence_required",
            "pilot actions run from the interface's own route",
        );
        let r = document_reply(kind, 200, &Err(e));
        return refused(r, "3.5", name);
    }
    let input = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    if let Err(m) = conforms(&action.input, &input) {
        return invalid(kind, &m);
    }
    let run = || call(action, input, Author::UiUser, modules, &store);
    let r = if name == "arbitre.source.refresh" {
        super::refresh::joined(run)
    } else {
        run()
    };
    document_reply(kind, 200, &r)
}

/// A result document; a refusal is also logged under `rule` with its id (never a proof).
fn outcome_reply(kind: Kind, rule: &'static str, r: Outcome) -> Reply {
    let status = match &r {
        Err(e) if e.category() == Category::Usage => 400,
        _ => 200,
    };
    let rep = document_reply(kind, status, &r);
    match r {
        Err(e) if e.category() == Category::Refusal => refused(rep, rule, e.id()),
        _ => rep,
    }
}

/// `GET /api/presence` and `POST /api/presence/<verb>` (RG-ST36-5.4).
fn presence_route(
    ctx: &Ctx,
    req: &Req,
    name: &str,
    query: &str,
    body: &mut dyn Read,
    run: &Run,
) -> Reply {
    let verb = name.strip_prefix("presence/");
    let kind = if verb.is_none() {
        Kind::Read
    } else {
        Kind::Write
    };
    if !expose::method_allowed(kind, &req.method) {
        return text(405, "method not allowed");
    }
    let Some(verb) = verb else {
        return outcome_reply(kind, "5.4", presence::state(ctx, run.store));
    };
    if !matches!(verb, "challenge" | "open" | "close" | "enrol" | "remove") {
        return text(404, "unknown action");
    }
    let b = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let r = match verb {
        "challenge" => presence::challenge(ctx, run, &b),
        "open" => presence::open(ctx, run.store, &b),
        "close" => presence::close(ctx, run.store),
        "enrol" => presence::enrol(ctx, run.store, &b),
        _ => presence::remove(ctx, run.store, &b),
    };
    outcome_reply(kind, "5.4", r)
}

/// `POST /api/pilot/<action>`: the one way a pilot action runs from the interface (RG-ST36-5.1).
fn pilot_route(
    ctx: &Ctx,
    req: &Req,
    action: &str,
    query: &str,
    body: &mut dyn Read,
    run: &Run,
) -> Reply {
    if !expose::method_allowed(Kind::Write, &req.method) {
        return text(405, "method not allowed");
    }
    let origins: Vec<&str> = req.origins.iter().map(String::as_str).collect();
    let sites: Vec<&str> = req.fetch_sites.iter().map(String::as_str).collect();
    if !expose::pilot_origin_ok(&origins, &sites, ctx.port) {
        let v = format!("{}|{}", req.origins.join(","), req.fetch_sites.join(","));
        return refused(text(403, "forbidden"), "5.1", &v);
    }
    let Some(a) = run.catalog.actions().iter().find(|a| a.name == action) else {
        return text(404, "unknown action");
    };
    let b = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    outcome_reply(Kind::Write, "4.1", gate::go(ctx, run, a, &b))
}

// ---- terminals (ST-51): origin rule, then window, then id, then the route's own checks ---------

fn refusal_doc(rule: &'static str, id: &'static str, msg: &str) -> Reply {
    let r = document_reply(Kind::Write, 200, &Err(ActionError::refusal(id, msg)));
    refused(r, rule, id)
}

/// The two rules every terminal route shares; `Some` is the refusal.
fn terminal_gate(ctx: &Ctx, req: &Req, stream: bool) -> Option<Reply> {
    let origins: Vec<&str> = req.origins.iter().map(String::as_str).collect();
    let sites: Vec<&str> = req.fetch_sites.iter().map(String::as_str).collect();
    let ok = if stream {
        expose::stream_origin_ok(&origins, &sites, ctx.port)
    } else {
        expose::pilot_origin_ok(&origins, &sites, ctx.port)
    };
    if !ok {
        let v = format!("{}|{}", origins.join(","), sites.join(","));
        return Some(refused(text(403, "forbidden"), "51.1", &v));
    }
    if !ctx.presence.is_open() {
        return Some(if stream {
            refused(text(403, "forbidden"), "51.2", "presence_required")
        } else {
            let msg = "open the presence window first (Touch ID)";
            refusal_doc("51.2", "presence_required", msg)
        });
    }
    None
}

fn ended_doc() -> Reply {
    refusal_doc("51.3", "terminal_unknown", "this terminal has ended")
}

fn size_of(b: &Value) -> Result<(u16, u16), Reply> {
    let n = |k: &str| match presence::get(b, k) {
        Some(Value::Int(n)) => *n,
        _ => -1,
    };
    terminal::validate_size(n("cols"), n("rows"))
        .map_err(|m| refusal_doc("51.4", "terminal_input_invalid", &m))
}

fn ok_doc(k: &str, v: &str) -> Reply {
    let ok = Ok(Value::Object(
        [(k.to_string(), Value::Str(v.into()))].into(),
    ));
    document_reply(Kind::Write, 200, &ok)
}

/// `resize`, `close` (`POST`) and `out` (`GET`) of `/api/terminal/<id>/`.
fn terminal_route(ctx: &Ctx, req: &Req, rest: &str, query: &str, body: &mut dyn Read) -> Handled {
    let Some((id, verb)) = rest.split_once('/') else {
        return done(text(404, "unknown action"));
    };
    let want = match verb {
        "out" => "GET",
        "resize" | "close" => "POST",
        _ => return done(text(404, "unknown action")),
    };
    if req.method != want {
        return done(text(405, "method not allowed"));
    }
    let stream = verb == "out";
    if let Some(r) = terminal_gate(ctx, req, stream) {
        return done(r);
    }
    let term = ctx.terminals.get(id);
    let Some(term) = term else {
        return done(if stream {
            refused(text(404, "not found"), "51.3", "terminal_unknown")
        } else {
            ended_doc()
        });
    };
    match verb {
        "out" => {
            let last = req.last_event_ids.first().and_then(|v| v.parse().ok());
            Handled::Stream { term, last }
        }
        "close" => {
            terminal::close(&term);
            done(ok_doc("result", "closing"))
        }
        _ => {
            let b = match input(req, query, body) {
                Ok(v) => v,
                Err(r) => return done(r),
            };
            let (cols, rows) = match size_of(&b) {
                Ok(v) => v,
                Err(r) => return done(r),
            };
            done(match terminal::resize(&term, cols, rows) {
                Ok(()) => ok_doc("result", "resized"),
                Err(_) => ended_doc(),
            })
        }
    }
}

/// Writes the end of a terminal through `agents.terminal.close`, as the pilot's action.
fn end_writer(ctx: &Ctx, call: CallFn) -> terminal::Ender {
    let path = ctx.store.clone();
    std::sync::Arc::new(move |id: &str, reason: &str| {
        let modules = modules::all();
        let Ok(Some(store)) = store::open_existing(&path) else {
            return;
        };
        let Ok(enabled) = foundation::enabled(&store, &modules) else {
            return;
        };
        let Ok(catalog) = modules::catalog(&modules, |m| enabled.contains(m)) else {
            return;
        };
        let name = "agents.terminal.close";
        let Some(a) = catalog.actions().iter().find(|a| a.name == name) else {
            return;
        };
        let s = |v: &str| Value::Str(v.into());
        let input = Value::Object(
            [
                ("terminal".to_string(), s(id)),
                ("reason".to_string(), s(reason)),
            ]
            .into(),
        );
        let _ = call(a, input, Author::UiUser, &modules, &store);
    })
}

/// `POST /api/terminal/open {session, cols, rows}`.
fn terminal_open(ctx: &Ctx, req: &Req, query: &str, body: &mut dyn Read, run: &Run) -> Reply {
    if req.method != "POST" {
        return text(405, "method not allowed");
    }
    if let Some(r) = terminal_gate(ctx, req, false) {
        return r;
    }
    let b = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let (cols, rows) = match size_of(&b) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let session = presence::text(&b, "session")
        .unwrap_or_default()
        .to_string();
    let ticket = match ctx.terminals.reserve(&session) {
        Ok(t) => t,
        Err(m) => return refusal_doc("51.5", "terminal_limit", &m),
    };
    let name = "agents.terminal.open";
    let Some(a) = run.catalog.actions().iter().find(|a| a.name == name) else {
        ctx.terminals.release(ticket);
        return text(404, "unknown action");
    };
    let input = Value::Object([("session".to_string(), Value::Str(session))].into());
    let v = match (run.call)(a, input, Author::UiUser, run.modules, run.store) {
        Ok(v) => v,
        Err(e) => {
            ctx.terminals.release(ticket);
            return outcome_reply(Kind::Write, "51.6", Err(e));
        }
    };
    let s = |k: &str| presence::text(&v, k).unwrap_or_default().to_string();
    let args = match presence::get(&v, "args") {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|x| match x {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let id = s("terminal");
    let spawn = Spawn {
        program: s("program"),
        args,
        cwd: s("cwd"),
        cols,
        rows,
    };
    let end = end_writer(ctx, run.call);
    let started = ctx
        .terminals
        .start(ticket, &id, &spawn, ctx.presence.clone(), end.clone());
    if let Err(e) = started {
        ctx.terminals.release(ticket);
        end(&id, "failed");
        let why = format!("could not start: {e}");
        return refusal_doc("51.6", "terminal_session_invalid", &why);
    }
    ok_doc("terminal", &id)
}

fn invalid(kind: Kind, message: &str) -> Reply {
    let e = ActionError::usage("input_invalid", message);
    document_reply(kind, 400, &Err(e))
}

/// The input object: `?input=` for a read, the body for a write.
fn input(req: &Req, query: &str, body: &mut dyn Read) -> Result<Value, Reply> {
    let kind = if req.method == "POST" {
        Kind::Write
    } else {
        Kind::Read
    };
    let raw = if kind == Kind::Write {
        if !expose::body_ok(req.content_length) {
            return Err(refused(
                text(413, "body too large"),
                "3.7",
                &format!("{:?}", req.content_length),
            ));
        }
        let mut buf = Vec::new();
        let read = body.take(MAX_BODY + 1).read_to_end(&mut buf);
        if read.is_err() || buf.len() as u64 > MAX_BODY {
            return Err(refused(text(413, "body too large"), "3.7", "unbounded"));
        }
        String::from_utf8(buf).map_err(|_| invalid(kind, "the body is not UTF-8"))?
    } else {
        match param(query, "input") {
            Ok(v) => v.unwrap_or_else(|| "{}".into()),
            Err(()) => {
                return Err(invalid(
                    kind,
                    "the input parameter is repeated or not UTF-8",
                ));
            }
        }
    };
    match decode(&raw) {
        Some(v @ Value::Object(_)) => Ok(v),
        _ => Err(invalid(kind, "the input is not a JSON object")),
    }
}

fn action_list(catalog: &Catalog) -> Value {
    let list = catalog
        .actions()
        .iter()
        .map(|a| {
            let s = |x: &str| Value::Str(x.into());
            Value::Object(
                [
                    ("name".to_string(), s(&a.name)),
                    ("summary".into(), s(&a.summary)),
                    ("mutating".into(), Value::Bool(a.mutating)),
                    ("pilot_only".into(), Value::Bool(a.pilot_only)),
                ]
                .into(),
            )
        })
        .collect();
    Value::Object([("actions".to_string(), Value::List(list))].into())
}

const NOT_INSTALLED: &str = "<!doctype html><meta charset=utf-8><title>arbitre</title>\
    <p>The interface is not installed. Run: <code>arbitre serve install</code>";

/// Files of `<data>/web/` only: no `..`, no symlink, canonical path inside (RG-ST35-1.4).
fn static_file(ctx: &Ctx, path: &str) -> Reply {
    let rel = if path == "/" {
        "index.html"
    } else {
        &path[1..]
    };
    let missing = || match path {
        "/" => reply(
            Kind::Page,
            200,
            "text/html; charset=utf-8",
            NOT_INSTALLED.into(),
        ),
        "/manifest.webmanifest" | "/favicon.ico" | "/apple-touch-icon.png" => {
            reply(Kind::Page, 204, "text/plain", Vec::new())
        }
        _ => text(404, "not found"),
    };
    let Some(rel) = pct_decode(rel) else {
        return text(404, "not found");
    };
    let bad = |c: &str| c == ".." || c == "." || c.contains(['\\', '\0']);
    if rel.split('/').any(bad) || rel.starts_with('/') {
        return text(404, "not found");
    }
    let Ok(root) = ctx.web.canonicalize() else {
        return missing();
    };
    let want = root.join(&rel);
    // Equal to its canonical form: no symlink on the way, nothing outside `root`.
    match want.canonicalize() {
        Ok(real) if real == want && real.is_file() => match std::fs::read(&real) {
            Ok(bytes) => reply(Kind::Page, 200, content_type(&real), bytes),
            Err(_) => text(404, "not found"),
        },
        _ => missing(),
    }
}

fn content_type(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css",
        Some("webmanifest") => "application/manifest+json",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

/// The answer to a parked `GET /api/changes` (RG-ST35-2.4).
pub fn changes_reply(answer: Answer) -> Reply {
    match answer {
        Answer::Generation(g) => {
            let data = Value::Object([("generation".to_string(), Value::Int(g as i64))].into());
            document_reply(Kind::Read, 200, &Ok(data))
        }
        Answer::NoContent => reply(Kind::Read, 204, "text/plain", Vec::new()),
        Answer::Unavailable => text(503, "stopping"),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use arbitre_sqlite::Options;

    use super::*;

    #[test]
    fn query_parameters() {
        assert_eq!(param("input=%7B%7D", "input"), Ok(Some("{}".into())));
        assert_eq!(param("a=1&input=x+y", "input"), Ok(Some("x y".into())));
        assert_eq!(param("a=1", "input"), Ok(None));
        assert_eq!(param("", "input"), Ok(None));
        assert_eq!(param("input=1&input=2", "input"), Err(()));
        assert_eq!(param("input=%FF", "input"), Err(()));
        assert_eq!(param("input=%zz", "input"), Err(()));
        assert_eq!(param("input=%4", "input"), Err(()));
        assert_eq!(param("%69nput=a", "input"), Ok(Some("a".into())));
    }

    #[test]
    fn a_panic_is_an_internal_error_reply() {
        let r = contain(|| panic!("boom"));
        assert_eq!(r.status, 500);
        let body = String::from_utf8(r.body).unwrap();
        assert!(body.contains("\"id\":\"internal_error\""), "{body}");
        assert_eq!(contain(|| text(200, "ok")).status, 200);
    }

    static SEEN: Mutex<Vec<(String, Author)>> = Mutex::new(Vec::new());

    fn spy(
        a: &ActionDescriptor,
        _: Value,
        author: Author,
        _: &Modules,
        _: &SqliteStore,
    ) -> Outcome {
        SEEN.lock().unwrap().push((a.name.clone(), author));
        Ok(Value::Object(
            [("keys".to_string(), Value::List(vec![]))].into(),
        ))
    }

    #[test]
    fn calls_carry_the_interface_user_for_a_read_and_a_write() {
        // INV-ST35-7 (P-21)
        let dir = std::env::temp_dir().join(format!("arbitre-routes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = dir.join("a.db");
        drop(SqliteStore::open(&store, &Options::default()).unwrap());
        let ctx = Ctx::new(1, store, dir.join("web"));
        let req = |method: &str, url: &str| Req {
            method: method.into(),
            url: url.into(),
            hosts: vec!["localhost:1".into()],
            origins: vec!["http://localhost:1".into()],
            fetch_sites: vec![],
            content_length: None,
            last_event_ids: vec![],
        };
        let modules = modules::all();
        for (m, url, body) in [
            ("GET", "/api/arbitre.test.read", ""),
            ("POST", "/api/arbitre.test.write", r#"{"key":"k"}"#),
        ] {
            let h = handle(&ctx, &req(m, url), &mut body.as_bytes(), &modules, spy);
            let Handled::Reply(r) = h else {
                panic!("parked")
            };
            assert_eq!(r.status, 200, "{url}");
        }
        let seen = SEEN.lock().unwrap().clone();
        assert_eq!(
            seen,
            vec![
                ("arbitre.test.read".to_string(), Author::UiUser),
                ("arbitre.test.write".to_string(), Author::UiUser)
            ]
        );
    }
}
