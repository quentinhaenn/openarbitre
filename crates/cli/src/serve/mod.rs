//! `arbitre serve`: the local HTTP server (ST-35). Rules in `expose`, the route table in
//! `routes`, process lifetime here. Rationale: `docs/decisions/ST-35-serve.md`.

pub mod agent;
pub mod changes;
pub mod expose;
pub mod gate;
pub mod lock;
pub mod log;
pub mod presence;
pub mod refresh;
pub mod routes;
pub mod terminal;
#[cfg(test)]
mod tests_go;
#[cfg(test)]
mod tests_terminal;
pub mod watch;
pub mod webauthn;

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use arbitre_core::ActionError;
use clap::{Arg, Command, value_parser};
use tiny_http::{Header, Request, Response, Server};

use crate::modules::{self, Modules};
use crate::{Done, call, clap_exit, finish, store};
use changes::{Answer, Changes};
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
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn command() -> Command {
    Command::new("serve")
        .bin_name("arbitre serve")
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
        var("ARBITRE_TEST_OS", std::env::consts::OS),
        var("ARBITRE_LAUNCHCTL", "launchctl"),
    )
}

/// `serve install` and `serve uninstall` (RG-ST35-5.1, 5.2).
fn manage(sub: &str, m: &clap::ArgMatches, path: PathBuf, json: bool) -> Done {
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
        install(&host, m, &path)
    };
    finish(r, json)
}

fn install(
    host: &agent::Host,
    m: &clap::ArgMatches,
    store: &std::path::Path,
) -> crate::cli::Outcome {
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
        || std::env::var_os("ARBITRE_STORE").is_some_and(|v| !v.is_empty());
    let store_env = chosen
        .then(|| std::path::absolute(store))
        .transpose()
        .map_err(|e| ActionError::tool_error("install_failed", format!("store path: {e}")))?;
    let port = m.get_one::<u16>("port").copied().unwrap_or(DEFAULT_PORT);
    agent::install(
        host,
        &agent::Install {
            binary: &binary,
            web_src: &web_src,
            web_dest: &web_dest,
            port,
            store_env: store_env.as_deref(),
        },
    )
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
    let path = match store::location(
        flag.as_deref(),
        |k| std::env::var_os(k),
        std::env::consts::OS,
    ) {
        Ok(p) => p,
        Err(e) => return finish(Err(e), json),
    };
    // The watcher needs the directory of the store: a bare file name has none.
    let path = std::path::absolute(&path).unwrap_or(path);
    if let Some((sub, sm)) = m.subcommand() {
        return manage(sub, sm, path, json);
    }
    // Never created by `serve` (P-12).
    match store::open_existing(&path) {
        Ok(Some(_)) => {}
        Ok(None) => {
            let msg = format!(
                "no store at {}: run any arbitre command once to create it",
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
    let stopper = {
        let shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("signal".into())
            .spawn(move || {
                signals::wait(&mask);
                lock(&shared.changes).answer_all(Answer::Unavailable);
                shared.ctx.terminals.shutdown();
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
        content_length: rq.body_length().map(|n| n as u64),
        last_event_ids: header("Last-Event-ID"),
    };
    let handled = routes::handle(&shared.ctx, &req, rq.as_reader(), modules, call::call);
    match handled {
        Handled::Reply(r) => {
            log_refusal(shared, &req, &r);
            send(rq, r);
        }
        Handled::Stream { term, last } => {
            let mut headers: Vec<Header> = expose::security_headers(expose::Kind::Read)
                .into_iter()
                .filter_map(|(k, v)| Header::from_bytes(k.as_bytes(), v.as_bytes()).ok())
                .collect();
            headers.extend(Header::from_bytes("Content-Type", "text/event-stream"));
            let code = tiny_http::StatusCode(200);
            let resp = Response::new(code, headers, std::io::empty(), None, None);
            let out = rq.upgrade("terminal-events", resp);
            let timing = shared.ctx.terminals.timing();
            let _ = std::thread::Builder::new()
                .name("terminal".into())
                .spawn(move || terminal::stream(&term, last, out, timing));
        }
        Handled::Park { .. } if !shared.watching.load(Ordering::Relaxed) => {
            send(rq, routes::changes_reply(Answer::Unavailable));
        }
        Handled::Park { since } => {
            let respond = Box::new(move |a| send(rq, routes::changes_reply(a)));
            lock(&shared.changes).park(since, respond);
        }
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
