//! `arbitre serve`: the local HTTP server (ST-35). Rules in `expose`, the route table in
//! `routes`, process lifetime here. Rationale: `docs/decisions/ST-35-serve.md`.

pub mod changes;
pub mod expose;
pub mod log;
pub mod refresh;
pub mod routes;
pub mod watch;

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
                .value_parser(value_parser!(u16))
                .help("Port to listen on (0: any free port)"),
        )
        .arg(Arg::new("store").long("store").help("Store file"))
        .arg(Arg::new("json").long("json").num_args(0))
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
        ctx: Ctx {
            port,
            store: path,
            web,
        },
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
    };
    let handled = routes::handle(&shared.ctx, &req, rq.as_reader(), modules, call::call);
    match handled {
        Handled::Reply(r) => {
            log_refusal(shared, &req, &r);
            send(rq, r);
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
