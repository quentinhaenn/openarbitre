//! `anvil serve`: the local HTTP server (ST-35). Rules in `expose`, the route table in
//! `routes`, process lifetime here. Rationale: `docs/decisions/ST-35-serve.md`.

pub mod agent;
pub mod changes;
pub mod compute;
pub mod expose;
pub mod gate;
pub mod lock;
pub mod log;
pub mod presence;
pub mod refresh;
pub mod routes;
pub mod terminal;
mod terminal_route;
#[cfg(test)]
pub(crate) mod tests_go;
#[cfg(test)]
mod tests_terminal;
pub mod watch;
pub mod webauthn;

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

use anvil_core::ActionError;
use clap::{Arg, Command, value_parser};
use tiny_http::{Header, Request, Response, Server};

use crate::modules::{self, Modules};
use crate::{Done, call, clap_exit, finish, store};
use changes::{Answer, Changes};
use expose::Kind;
use log::RefusalLog;
use routes::{Ctx, Handled, Reply};

const DEFAULT_PORT: u16 = 8406;
const WORKERS: usize = 4;

/// What the workers share.
struct Shared {
    ctx: Ctx,
    changes: Arc<Mutex<Changes>>,
    log: Mutex<RefusalLog>,
    started: Instant,
    /// False when the watch could not be set up or has stopped: no `live` state for pages.
    watching: Arc<AtomicBool>,
    /// Analyses waiting and running, and the signal that one may start (ST-225).
    queue: Mutex<compute::Queue<Request>>,
    ready: Condvar,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn command() -> Command {
    Command::new("serve")
        .bin_name("anvil serve")
        .about("Serves the local interface on 127.0.0.1")
        .arg(
            Arg::new("port")
                .long("port")
                .global(true)
                .value_parser(value_parser!(u16))
                .help("Port to listen on (0: any free port)"),
        )
        .arg(
            Arg::new("store")
                .long("store")
                .global(true)
                .help("Store file"),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .global(true)
                .num_args(0)
                .help("Write one JSON result document on standard output"),
        )
        .subcommand(
            Command::new("install")
                .about("Installs the interface and the launchd agent that runs serve")
                .arg(
                    Arg::new("web")
                        .long("web")
                        .help("Built interface (default crates/web/dist)"),
                ),
        )
        .subcommand(Command::new("uninstall").about("Removes the launchd agent"))
}

/// Hooks for the tests of `install`: another `launchctl`, another system name.
fn host_settings() -> (String, String) {
    let var = |k: &str, d: &str| match std::env::var(k) {
        Ok(v) if cfg!(feature = "test-actions") => v,
        _ => d.into(),
    };
    (
        var("ANVIL_TEST_OS", std::env::consts::OS),
        var("ANVIL_LAUNCHCTL", "launchctl"),
    )
}

/// `serve install` and `serve uninstall` (RG-ST35-5.1, 5.2).
/// `store` counts for `install` only.
fn manage(
    sub: &str,
    m: &clap::ArgMatches,
    store: Result<PathBuf, ActionError>,
    json: bool,
) -> Done {
    let Some(home) = std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
    else {
        let e = ActionError::tool_error("no_home", "HOME is not set");
        return finish(Err(e), json);
    };
    let (os, launchctl) = host_settings();
    // SAFETY: `getuid` has no preconditions.
    let uid = unsafe { libc::getuid() };
    let host = agent::Host {
        os: &os,
        home: &home,
        uid,
        launchctl: &launchctl,
    };
    let r = if sub == "uninstall" {
        agent::uninstall(&host)
    } else {
        store.and_then(|p| install(&host, m, &p))
    };
    finish(r, json)
}

fn install(
    host: &agent::Host,
    m: &clap::ArgMatches,
    store: &std::path::Path,
) -> crate::cli::Outcome {
    // a copy gets the page only, never the service (`.ctdd/stories/ST-243/step-0.md` R-2)
    let is_copy = store::open_existing(store)?.is_some_and(|s| !s.at_place());
    let binary = std::env::current_exe()
        .and_then(|b| b.canonicalize())
        .map_err(|e| ActionError::tool_error("install_failed", format!("binary path: {e}")))?;
    let web_src = m
        .get_one::<String>("web")
        .map_or_else(|| PathBuf::from("crates/web/dist"), PathBuf::from);
    let web_dest = store
        .parent()
        .map_or_else(|| PathBuf::from("web"), |d| d.join("web"));
    // The store location is recorded only when it was chosen, not the platform default.
    let chosen = m.get_one::<String>("store").is_some()
        || std::env::var_os("ANVIL_STORE").is_some_and(|v| !v.is_empty());
    let store_env = chosen
        .then(|| std::path::absolute(store))
        .transpose()
        .map_err(|e| ActionError::tool_error("install_failed", format!("store path: {e}")))?;
    let port = m.get_one::<u16>("port").copied().unwrap_or(DEFAULT_PORT);
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    let alias = alias_hint(&binary, &path_var);
    let launch_path = agent::launch_path(std::env::var("PATH").ok().as_deref());
    let wanted = agent::Install {
        binary: &binary,
        web_src: &web_src,
        web_dest: &web_dest,
        port,
        store_env: store_env.as_deref(),
        path: &launch_path,
    };
    if is_copy {
        agent::install_page(host, &wanted)?;
        return Err(ActionError::refusal(
            store::STORE_IS_COPY,
            format!(
                "{} is a copy of a store and only reads: the page is installed, the service is not; start `anvil serve` on this store, take it over from the page, then run `anvil serve install` again",
                store.display()
            ),
        ));
    }
    let mut out = agent::install(host, &wanted)?;
    if let (Some(a), anvil_core::Value::Object(map)) = (alias, &mut out) {
        map.insert("alias".into(), anvil_core::Value::Str(a));
    }
    Ok(out)
}

/// The command that adds `anv`, when the first `anvil` of `path_var` is not `binary` (ST-187).
fn alias_hint(binary: &std::path::Path, path_var: &std::ffi::OsStr) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let quote =
        |p: &std::path::Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
    let first = std::env::split_paths(path_var)
        .map(|d| d.join("anvil"))
        .find(|p| {
            std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })?;
    if first.canonicalize().ok().as_deref() == Some(binary) {
        return None;
    }
    let dir = binary.parent()?;
    Some(format!(
        "ln -s {} {}",
        quote(binary),
        quote(&dir.join("anv"))
    ))
}

/// `args[0]` is the word `serve`.
pub fn run(args: &[std::ffi::OsString]) -> Done {
    let m = match command().try_get_matches_from(args) {
        Ok(m) => m,
        Err(e) => return clap_exit(e, args.iter().any(|a| a == "--json")),
    };
    let json = m.get_flag("json");
    let port = m.get_one::<u16>("port").copied().unwrap_or(DEFAULT_PORT);
    let flag = m.get_one::<String>("store").map(std::ffi::OsString::from);
    let path = store::selected(flag.as_deref());
    if let Some((sub, sm)) = m.subcommand() {
        return manage(sub, sm, path, json);
    }
    let path = match path {
        Ok(p) => p,
        Err(e) => return finish(Err(e), json),
    };
    // Never created by `serve` (P-12).
    match store::open_existing(&path) {
        Ok(Some(store)) => {
            // Daily copy (RG-197-14); a failure is printed, never fails the start.
            let now = anvil_core::Clock::now(&crate::clock::SystemClock);
            if let Err(e) = crate::backup::at_start(&store, now) {
                eprintln!("backup: {}", e.message());
            }
        }
        Ok(None) => {
            let msg = format!(
                "no store at {}: run any anvil command once to create it",
                path.display()
            );
            return finish(Err(ActionError::refusal("no_store", msg)), json);
        }
        Err(e) => return finish(Err(e), json),
    }
    let mask = signals::block();
    let server = match Server::http(("127.0.0.1", port)) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            let msg = format!("cannot listen on 127.0.0.1:{port}: {e}");
            return finish(Err(ActionError::refusal("port_unavailable", msg)), json);
        }
    };
    let port = server.server_addr().to_ip().map_or(port, |a| a.port());
    let web = path
        .parent()
        .map_or_else(|| PathBuf::from("web"), |d| d.join("web"));
    let shared = Arc::new(Shared {
        ctx: Ctx::new(port, path, web),
        changes: Arc::default(),
        log: Mutex::new(RefusalLog::new(0)),
        started: Instant::now(),
        watching: Arc::new(AtomicBool::new(false)),
        queue: Mutex::default(),
        ready: Condvar::new(),
    });
    match watch::spawn(
        &shared.ctx.store,
        Arc::clone(&shared.changes),
        Arc::clone(&shared.watching),
    ) {
        Ok(()) => shared.watching.store(true, Ordering::Relaxed),
        Err(e) => eprintln!("{e}; pages will not be told of changes"),
    }
    refresh::spawn(shared.ctx.store.clone());
    for _ in 0..WORKERS {
        let (server, shared) = (Arc::clone(&server), Arc::clone(&shared));
        let _ = std::thread::Builder::new()
            .name("worker".into())
            .spawn(move || worker(&server, &shared));
    }
    for _ in 0..compute::THREADS {
        let shared = Arc::clone(&shared);
        let _ = std::thread::Builder::new()
            .name("compute".into())
            .spawn(move || compute_thread(&shared));
    }
    let stopper = {
        let shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("signal".into())
            .spawn(move || {
                signals::wait(&mask);
                lock(&shared.changes).answer_all(Answer::Unavailable);
                std::process::exit(0);
            })
    };
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "listening: http://127.0.0.1:{port}").and_then(|()| out.flush());
    drop(out);
    // The main thread stays free of work (ST-36 may run a run loop on it).
    let _ = stopper.expect("signal thread").join();
    Done {
        out: String::new(),
        err: String::new(),
        code: 0,
    }
}

fn worker(server: &Server, shared: &Shared) {
    let modules = modules::all();
    while let Ok(request) = server.recv() {
        serve_one(shared, &modules, request);
    }
}

fn serve_one(shared: &Shared, modules: &Modules, mut rq: Request) {
    let header = |name: &str| -> Vec<String> {
        rq.headers()
            .iter()
            .filter(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
            .map(|h| h.value.as_str().to_string())
            .collect()
    };
    let req = routes::Req {
        method: rq.method().as_str().to_string(),
        url: rq.url().to_string(),
        hosts: header("Host"),
        origins: header("Origin"),
        fetch_sites: header("Sec-Fetch-Site"),
        presence: header(presence::HEADER),
        content_length: rq.body_length().map(|n| n as u64),
    };
    if compute::computes(&req.url) {
        return enqueue(shared, req, header("X-Anvil-Page").into_iter().next(), rq);
    }
    let handled = routes::handle(&shared.ctx, &req, rq.as_reader(), modules, call::call_as);
    match handled {
        Handled::Reply(r) => {
            log_refusal(shared, &req, &r);
            send(rq, r);
        }
        Handled::Park { .. } if !shared.watching.load(Ordering::Relaxed) => {
            send(rq, routes::changes_reply(Answer::Unavailable));
        }
        Handled::Wait { id, from, wait } => {
            let Some(term) = shared.ctx.terminals.get(&id) else {
                let e = ActionError::refusal("terminal_unknown", "this terminal has ended");
                send(rq, routes::document_reply(Kind::Write, 200, &Err(e)));
                return;
            };
            let terminals = shared.ctx.terminals.clone();
            let respond = Box::new(move |o| {
                let doc = terminal_route::out_document(&terminals, &id, o);
                send(rq, routes::document_reply(Kind::Write, 200, &Ok(doc)));
            });
            term.park(from, wait, respond);
        }
        Handled::Park { since } => {
            let respond = Box::new(move |a| send(rq, routes::changes_reply(a)));
            lock(&shared.changes).park(since, respond);
        }
    }
}

/// Hands a request over to the compute threads; one the HTTP rules refuse is answered here and never waits.
fn enqueue(shared: &Shared, req: routes::Req, page: Option<String>, mut rq: Request) {
    let mut body = Vec::new();
    let refused = routes::refusal(shared.ctx.port, &req).or_else(|| {
        if !expose::body_ok(req.content_length) {
            return Some(routes::too_large(&format!("{:?}", req.content_length)));
        }
        let read = rq
            .as_reader()
            .take(expose::MAX_BODY + 1)
            .read_to_end(&mut body);
        (read.is_err() || body.len() as u64 > expose::MAX_BODY)
            .then(|| routes::too_large("unbounded"))
    });
    if let Some(r) = refused {
        log_refusal(shared, &req, &r);
        return send(rq, r);
    }
    let pushed_out = lock(&shared.queue).push(compute::Key { req, body }, page, rq);
    shared.ready.notify_all();
    for old in pushed_out {
        let e = ActionError::tool_error(
            "superseded",
            "not started: newer requests took its place; ask again",
        );
        send(
            old,
            routes::document_reply(expose::Kind::Write, 503, &Err(e)),
        );
    }
}

/// Runs the waiting requests, one at a time (ST-225).
///
/// ponytail: a client that pipelines on one connection, or never reads its answer, can hold a thread in `send`;
/// answer from a short-lived thread if one ever does.
fn compute_thread(shared: &Shared) {
    let modules = modules::all();
    let mut queue = lock(&shared.queue);
    loop {
        let Some(key) = queue.take() else {
            queue = shared.ready.wait(queue).unwrap_or_else(|p| p.into_inner());
            continue;
        };
        drop(queue);
        let body = &mut &key.body[..];
        let reply = match routes::handle(&shared.ctx, &key.req, body, &modules, call::call_as) {
            Handled::Reply(r) => {
                log_refusal(shared, &key.req, &r);
                r
            }
            _ => routes::text(500, "unexpected"),
        };
        let waiters = lock(&shared.queue).finish(&key);
        // An identical request may start now.
        shared.ready.notify_all();
        for rq in waiters {
            send(rq, reply.clone());
        }
        queue = lock(&shared.queue);
    }
}

fn log_refusal(shared: &Shared, req: &routes::Req, r: &Reply) {
    let Some(x) = &r.refused else { return };
    let now = shared.started.elapsed().as_millis() as u64;
    let utc = jiff::Timestamp::now().to_string();
    let path = req.url.split('?').next().unwrap_or_default();
    let line = log::refusal_line(&utc, x.rule, &req.method, path, &x.value);
    if let Some(text) = lock(&shared.log).line(now, &line) {
        eprint!("{text}");
    }
}

fn send(rq: Request, r: Reply) {
    let mut resp = Response::from_data(r.body).with_status_code(r.status);
    for (k, v) in r.headers {
        if let Ok(h) = Header::from_bytes(k.as_bytes(), v.as_bytes()) {
            resp.add_header(h);
        }
    }
    let _ = rq.respond(resp);
}

#[cfg(unix)]
mod signals {
    pub type Mask = libc::sigset_t;

    /// Blocks SIGINT and SIGTERM in this thread, before any thread exists: all inherit it.
    pub fn block() -> Mask {
        // SAFETY: plain libc calls on a local, zero-initialised set.
        unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGINT);
            libc::sigaddset(&mut set, libc::SIGTERM);
            // Started from a script with `&`, SIGINT arrives ignored; an ignored signal never reaches `sigwait`.
            libc::signal(libc::SIGINT, libc::SIG_DFL);
            libc::signal(libc::SIGTERM, libc::SIG_DFL);
            libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
            set
        }
    }

    pub fn wait(set: &Mask) {
        let mut sig = 0;
        // SAFETY: `set` is the initialised mask built by `block`.
        unsafe { libc::sigwait(set, &mut sig) };
    }
}

#[cfg(not(unix))]
mod signals {
    pub type Mask = ();
    pub fn block() {}
    pub fn wait(_: &Mask) {
        std::thread::park();
    }
}

#[cfg(test)]
mod alias_tests {
    use super::alias_hint;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    fn exe(dir: &Path, mode: u32) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let p = dir.join("anvil");
        std::fs::write(&p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).unwrap();
        p
    }

    #[test]
    fn offered_only_when_another_anvil_comes_first() {
        let d = std::env::temp_dir().join(format!("anvil-alias-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let d = d.canonicalize().unwrap();
        let ours = exe(&d.join("ours"), 0o755);
        exe(&d.join("foundry"), 0o755);
        exe(&d.join("data"), 0o644);
        let path = |dirs: &[&str]| std::env::join_paths(dirs.iter().map(|n| d.join(n))).unwrap();

        let hint = format!(
            "ln -s '{}' '{}/anv'",
            ours.display(),
            d.join("ours").display()
        );
        assert_eq!(
            alias_hint(&ours, &path(&["foundry", "ours"])),
            Some(hint.clone())
        );
        assert_eq!(alias_hint(&ours, &path(&["foundry"])), Some(hint));
        assert_eq!(alias_hint(&ours, &path(&["ours", "foundry"])), None);
        assert_eq!(alias_hint(&ours, &path(&["empty", "data", "ours"])), None);
        assert_eq!(alias_hint(&ours, &path(&["empty"])), None);
    }
}
