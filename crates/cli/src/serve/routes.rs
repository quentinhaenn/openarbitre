//! Route table of `anvil serve`: the fixed order of checks, then the call (ST-35 T-4b).
//! No socket here: a request in, a reply out, so every row is testable. Decisions: P-13 to P-15,
//! P-18, P-21 (`docs/decisions/ST-35-serve.md`).

use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use anvil_core::{
    ActionDescriptor, ActionError, Catalog, Category, Forge, Principal, Schema, Value, decode,
    document, encode,
};
use anvil_sqlite::SqliteStore;

use super::changes::Answer;
use super::expose::{self, Kind, MAX_BODY};
use super::gate::{self, Run};
use super::presence::{self, Presence};
use super::refresh::Flight;
use super::terminal::Registry;
use crate::cli::Outcome;
use crate::clock::SystemClock;
use crate::modules::{self, Modules, foundation};
use crate::store;

/// What `call::call_as` is, injected so a test double can record the principal (P-21, ST-140).
pub type CallFn = fn(&ActionDescriptor, Value, Principal, &Modules, &SqliteStore) -> Outcome;

/// `environment -> forge`: the account bound to it, never the ambient `gh` login (ST-148).
pub type ForgeFor = Box<dyn Fn(&str) -> Option<Box<dyn Forge>> + Send + Sync>;

pub struct Ctx {
    pub port: u16,
    pub store: PathBuf,
    /// `<data>/web/`, the installed interface.
    pub web: PathBuf,
    /// Window, challenges, clock and lock reader (ST-36).
    pub presence: Presence,
    /// The forge the go reads, as the account of an environment; `None` without one (ST-148).
    pub forge_for: ForgeFor,
    /// The open shells and the program they run (ST-51).
    pub terminals: Registry,
    pub shell: String,
    /// The served store carries the sandbox marker, read once at start (ST-167).
    pub sandbox: bool,
    /// The `law.verify` in progress: at most one (docs/contract/ST-238.md).
    pub verifying: Mutex<Option<Verifying>>,
}

/// What `law_verify_running` says of the run in progress.
pub struct Verifying {
    /// The top level that was checked, canonical.
    pub repo: String,
    /// Start, in ms.
    pub since: u64,
}

/// The mark of the run in progress, cleared on drop, a panic included (docs/contract/ST-238.md).
struct Mark<'a>(&'a Mutex<Option<Verifying>>);

impl<'a> Mark<'a> {
    /// Tests and marks under one lock; `law_verify_running` when a run is already marked.
    fn take(slot: &'a Mutex<Option<Verifying>>, repo: String) -> Result<Self, ActionError> {
        let mut held = slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = held.as_ref() {
            return Err(ActionError::refusal(
                "law_verify_running",
                format!(
                    "law.verify is already running on {} since {}. Nothing was started: try again when it ends.",
                    v.repo,
                    anvil_agents::limit::utc_text(v.since)
                ),
            ));
        }
        let since = anvil_core::Clock::now(&SystemClock);
        *held = Some(Verifying { repo, since });
        Ok(Self(slot))
    }
}

impl Drop for Mark<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

impl Ctx {
    /// The real clock, lock reader and forge.
    pub fn new(port: u16, store: PathBuf, web: PathBuf) -> Self {
        let clock = || anvil_core::Clock::now(&crate::clock::SystemClock);
        let forge_store = store.clone();
        let sandbox = crate::sandbox::is_sandbox(&store);
        Self {
            port,
            store,
            web,
            presence: Presence::new(Box::new(clock), Box::new(super::lock::reader(sandbox))),
            forge_for: {
                Box::new(move |env| {
                    let s = store::open_existing(&forge_store).ok()??;
                    modules::envforge::forge_for(&s, env, FORGE_TIMEOUT_MS)
                        .map(|f| Box::new(f) as Box<dyn Forge>)
                })
            },
            terminals: Registry::default(),
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()),
            sandbox,
            verifying: Mutex::new(None),
        }
    }
}

/// A forge read made at the go (RG-ST36-4.3) ends after this; ST-34's reading has its own setting.
const FORGE_TIMEOUT_MS: u64 = 5_000;

/// The parts of a request the rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Req {
    pub method: String,
    /// Path and query as sent.
    pub url: String,
    pub hosts: Vec<String>,
    pub origins: Vec<String>,
    pub fetch_sites: Vec<String>,
    /// `X-Anvil-Presence` header values (ST-85).
    pub presence: Vec<String>,
    pub content_length: Option<u64>,
}

/// A refusal to log: rule id and the offending value.
#[derive(Clone)]
pub struct Refusal {
    pub rule: &'static str,
    pub value: String,
}

#[derive(Clone)]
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
    /// `POST /api/terminal/<id>/out` with a `wait`: the shell parks the read on the terminal.
    Wait {
        id: String,
        from: u64,
        wait: Duration,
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

pub(super) fn text(status: u16, body: &str) -> Reply {
    reply(Kind::Page, status, "text/plain; charset=utf-8", body.into())
}

pub(super) fn refused(mut r: Reply, rule: &'static str, value: &str) -> Reply {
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

/// The answer to a request the HTTP rules refuse, whatever its action: host, fetch site, method, origin.
pub(super) fn refusal(port: u16, req: &Req) -> Option<Reply> {
    let path = req.url.split('?').next().unwrap_or_default();
    let hosts: Vec<&str> = req.hosts.iter().map(String::as_str).collect();
    if !expose::host_ok(&hosts, port) {
        let v = req.hosts.join(",");
        return Some(refused(text(421, "misdirected request"), "3.1", &v));
    }
    let sites: Vec<&str> = req.fetch_sites.iter().map(String::as_str).collect();
    if !expose::fetch_site_ok(&sites) {
        let v = req.fetch_sites.join(",");
        return Some(refused(text(403, "forbidden"), "3.2", &v));
    }
    let method = req.method.as_str();
    if !matches!(method, "GET" | "HEAD" | "POST") {
        return Some(text(405, "method not allowed"));
    }
    let origins: Vec<&str> = req.origins.iter().map(String::as_str).collect();
    if !expose::origin_ok(method, path, &origins, port) {
        let v = req.origins.join(",");
        return Some(refused(text(403, "forbidden"), "3.2", &v));
    }
    None
}

/// The answer to a body over the limit, or cut before its end.
pub(super) fn too_large(value: &str) -> Reply {
    refused(text(413, "body too large"), "3.7", value)
}

pub fn handle(
    ctx: &Ctx,
    req: &Req,
    body: &mut dyn Read,
    modules: &Modules,
    call: CallFn,
) -> Handled {
    let (path, query) = req.url.split_once('?').unwrap_or((&req.url, ""));
    if let Some(r) = refusal(ctx.port, req) {
        return done(r);
    }
    let method = req.method.as_str();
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
    // Polled every 80 ms: only `open` needs the catalogue.
    if let Some(rest) = name.strip_prefix("terminal/")
        && rest != "open"
    {
        let mut parked = None;
        let r = contain(
            || match super::terminal_route::route(ctx, req, rest, query, body, None) {
                Handled::Reply(r) => r,
                h => {
                    parked = Some(h);
                    text(200, "")
                }
            },
        );
        return parked.unwrap_or_else(|| done(r));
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
    if name == "presence" || name.starts_with("presence/") {
        return presence_route(ctx, req, name, query, body, &run);
    }
    if let Some(rest) = name.strip_prefix("terminal/") {
        return match super::terminal_route::route(ctx, req, rest, query, body, Some(&run)) {
            Handled::Reply(r) => r,
            _ => text(500, "unexpected"),
        };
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
    let personal = foundation::text(&input, "environment") == Some("personal");
    fn strs(v: &[String]) -> Vec<&str> {
        v.iter().map(String::as_str).collect()
    }
    let who = expose::principal_of_request(
        method,
        &strs(&req.origins),
        &strs(&req.fetch_sites),
        ctx.port,
        ctx.presence.secret_ok(&req.presence),
    );
    // RG-209-36: over HTTP these actions never get the command line's freedom
    let trusted = who != Principal::UntrustedClient;
    let verify = trusted && action.name == "law.verify";
    let input = if trusted && modules::repo::HELD.contains(&action.name.as_str()) {
        let held =
            modules::repo::declared(&action.name, input, &store, &Principal::Pilot, &SystemClock);
        match held {
            Ok(i) => i,
            Err(e) => return document_reply(kind, 200, &Err(e)),
        }
    } else {
        input
    };
    // a `repo` that is not text takes no mark: the call itself refuses it
    let verified = foundation::text(&input, "repo")
        .filter(|_| verify)
        .map(str::to_owned);
    let run = || call(action, input, who.clone(), modules, &store);
    let r = if name == "anvil.source.refresh" {
        super::refresh::joined(run)
    } else if name == "prs.list" {
        // One GitHub call per environment for the tabs polling together (ST-53 RG-ST53-1.7).
        static PRS: [Flight; 2] = [Flight::new(), Flight::new()];
        PRS[usize::from(personal)].joined(run)
    } else if let Some(repo) = verified {
        // one `law.verify` at a time (docs/contract/ST-238.md)
        match Mark::take(&ctx.verifying, repo) {
            Ok(_mark) => run(),
            Err(e) => Err(e),
        }
    } else {
        run()
    };
    document_reply(kind, status_of(&r), &r)
}

/// 400 for a usage error (the Dispatcher's `input_invalid` included), else 200.
fn status_of(r: &Outcome) -> u16 {
    match r {
        Err(e) if e.category() == Category::Usage => 400,
        _ => 200,
    }
}

/// A result document; a refusal is also logged under `rule` with its id (never a proof).
fn outcome_reply(kind: Kind, rule: &'static str, r: Outcome) -> Reply {
    let rep = document_reply(kind, status_of(&r), &r);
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
    if !matches!(
        verb,
        "challenge" | "open" | "open-simulated" | "close" | "enrol" | "remove"
    ) {
        return text(404, "unknown action");
    }
    // Simulated presence needs no prior secret (ST-167).
    if verb == "open-simulated" {
        return outcome_reply(kind, "5.4", presence::open_simulated(ctx, run.store));
    }
    // Once a key exists, enrolling and removing need the window's secret (D-9).
    let keyed = || presence::enrolled(run.store).is_ok_and(|k| !k.is_empty());
    if (verb == "remove" || (verb == "enrol" && keyed()))
        && let Some(r) = presence_refusal(ctx, req)
    {
        return r;
    }
    let b = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    if verb == "challenge"
        && presence::text(&b, "purpose") == Some("enrol")
        && keyed()
        && let Some(r) = presence_refusal(ctx, req)
    {
        return r;
    }
    let r = match verb {
        "challenge" => presence::challenge(ctx, run, &b),
        "open" => presence::open(ctx, run.store, &b),
        "close" => presence::close(ctx, run.store),
        "enrol" => presence::enrol(ctx, run.store, &b),
        _ => presence::remove(ctx, run.store, &b),
    };
    outcome_reply(kind, "5.4", r)
}

/// `None` only for the open window's secret (ST-85). Closed: the gate's `presence_required`
/// (rule 4.1), refused here so a window opened while the body is read lets nothing through (D-9).
/// Open, secret missing or wrong: `presence_secret` (rule 5.5).
pub(crate) fn presence_refusal(ctx: &Ctx, req: &Req) -> Option<Reply> {
    if ctx.presence.secret_ok(&req.presence) {
        return None;
    }
    let (rule, e) = match gate::window(ctx) {
        Err(e) => ("4.1", e),
        Ok(()) => (
            "5.5",
            ActionError::refusal(
                "presence_secret",
                "reload the page and open the presence window again",
            ),
        ),
    };
    let id = e.id().to_string();
    Some(refused(
        document_reply(Kind::Write, 200, &Err(e)),
        rule,
        &id,
    ))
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
    // A non-pilot action keeps the gate's `not_pilot_action` (ST-65 case 7).
    if a.pilot_only
        && let Some(r) = presence_refusal(ctx, req)
    {
        return r;
    }
    let b = match input(req, query, body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    // Read again: the window may have closed and reopened while the body was read.
    if a.pilot_only
        && let Some(r) = presence_refusal(ctx, req)
    {
        return r;
    }
    outcome_reply(Kind::Write, "4.1", gate::go(ctx, run, a, &b))
}

pub(super) fn invalid(kind: Kind, message: &str) -> Reply {
    let e = ActionError::usage("input_invalid", message);
    document_reply(kind, 400, &Err(e))
}

/// The input object: `?input=` for a read, the body for a write.
pub(super) fn input(req: &Req, query: &str, body: &mut dyn Read) -> Result<Value, Reply> {
    let kind = if req.method == "POST" {
        Kind::Write
    } else {
        Kind::Read
    };
    let raw = if kind == Kind::Write {
        if !expose::body_ok(req.content_length) {
            return Err(too_large(&format!("{:?}", req.content_length)));
        }
        let mut buf = Vec::new();
        let read = body.take(MAX_BODY + 1).read_to_end(&mut buf);
        if read.is_err() || buf.len() as u64 > MAX_BODY {
            return Err(too_large("unbounded"));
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
            let inputs = match &a.input {
                Schema::Object(props) => props.iter().map(|p| s(&p.name)).collect(),
                _ => vec![],
            };
            Value::Object(
                [
                    ("name".to_string(), s(&a.name)),
                    ("inputs".into(), Value::List(inputs)),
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

const NOT_INSTALLED: &str = "<!doctype html><meta charset=utf-8><title>anvil</title>\
    <p>The interface is not installed. Run: <code>anvil serve install</code>";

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
        Some("jpg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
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

    use anvil_sqlite::Options;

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

    static SEEN: Mutex<Vec<(String, Principal)>> = Mutex::new(Vec::new());

    fn spy(
        a: &ActionDescriptor,
        _: Value,
        principal: Principal,
        _: &Modules,
        _: &SqliteStore,
    ) -> Outcome {
        SEEN.lock().unwrap().push((a.name.clone(), principal));
        Ok(Value::Object(
            [("keys".to_string(), Value::List(vec![]))].into(),
        ))
    }

    #[test]
    fn a_page_call_without_the_window_secret_is_local_cli() {
        // ST-140: no secret, own page evidence: LocalCli (author cli), never Pilot
        let dir = std::env::temp_dir().join(format!("anvil-routes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = dir.join("a.db");
        drop(SqliteStore::open(&store, &Options::default()).unwrap());
        let ctx = Ctx::new(1, store, dir.join("web"));
        let req = |method: &str, url: &str| Req {
            method: method.into(),
            url: url.into(),
            hosts: vec!["localhost:1".into()],
            origins: vec!["http://localhost:1".into()],
            fetch_sites: vec!["same-origin".into()],
            presence: vec![],
            content_length: None,
        };
        let modules = modules::all();
        for (m, url, body) in [
            ("GET", "/api/anvil.test.read", ""),
            ("POST", "/api/anvil.test.write", r#"{"key":"k"}"#),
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
                ("anvil.test.read".to_string(), Principal::LocalCli),
                ("anvil.test.write".to_string(), Principal::LocalCli)
            ]
        );
    }

    /// Header `name` of the reply served for `file` under a fresh UI root (follow-up of ST-203).
    fn served_header(file: &str, name: &str) -> Option<String> {
        let dir =
            std::env::temp_dir().join(format!("anvil-static-{}-{}", std::process::id(), file));
        let web = dir.join("web");
        std::fs::create_dir_all(web.join("assets")).unwrap();
        std::fs::write(web.join("assets").join(file), b"x").unwrap();
        drop(SqliteStore::open(&dir.join("a.db"), &Options::default()).unwrap());
        let ctx = Ctx::new(1, dir.join("a.db"), web);
        let r = static_file(&ctx, &format!("/assets/{file}"));
        assert_eq!(r.status, 200, "{file}");
        r.headers
            .into_iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }

    #[test]
    fn a_woff2_file_is_served_as_font_woff2() {
        let h = |n: &str| served_header("f.woff2", n);
        assert_eq!(h("Content-Type").as_deref(), Some("font/woff2"));
        assert_eq!(h("X-Content-Type-Options").as_deref(), Some("nosniff"));
        assert!(
            h("Content-Security-Policy")
                .unwrap()
                .starts_with("default-src 'self';")
        );
    }

    #[test]
    fn an_unknown_extension_stays_octet_stream() {
        let h = |f: &str| served_header(f, "Content-Type");
        assert_eq!(h("f.xyz").as_deref(), Some("application/octet-stream"));
        assert_eq!(h("f.woff").as_deref(), Some("application/octet-stream"));
    }
}
