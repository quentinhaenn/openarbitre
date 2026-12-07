//! Terminals of `arbitre serve` (ST-51): a pty with one child, read-only. The child's output is
//! kept in a ring and streamed as server-sent events; nothing is ever written to the pty but its
//! size. Why read-only, why this transport: `docs/decisions/ST-51-terminals.md`.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::presence::Presence;
use super::webauthn::b64url_encode;

pub const TERMINALS_MAX: usize = 2;
/// Output kept for a stream that starts or resumes.
pub const RING_MAX: usize = 262_144;
/// Bytes of one stream event.
pub const EVENT_MAX: usize = 16_384;
const COLS: std::ops::RangeInclusive<i64> = 20..=400;
const ROWS: std::ops::RangeInclusive<i64> = 5..=200;

/// Every delay, so a test can shorten them.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// A terminal with no stream attached for this long ends.
    pub idle: Duration,
    pub heartbeat: Duration,
    /// Window, exit and idle checks.
    pub poll: Duration,
    /// Between `SIGHUP` and `SIGKILL`, and again before a child is named stuck.
    pub kill_grace: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            idle: Duration::from_secs(120),
            heartbeat: Duration::from_secs(15),
            poll: Duration::from_secs(1),
            kill_grace: Duration::from_secs(2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason {
    Closed,
    Exited,
    Window,
    Idle,
    Shutdown,
}

impl EndReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Exited => "exited",
            Self::Window => "window",
            Self::Idle => "idle",
            Self::Shutdown => "shutdown",
        }
    }
}

/// `(cols, rows)` within bounds, else the reason.
pub fn validate_size(cols: i64, rows: i64) -> Result<(u16, u16), String> {
    if !COLS.contains(&cols) || !ROWS.contains(&rows) {
        return Err("cols are 20 to 400 and rows 5 to 200".into());
    }
    Ok((cols as u16, rows as u16))
}

/// One terminal per session and `TERMINALS_MAX` in all.
pub fn check_caps(open_sessions: &[&str], session: &str) -> Result<(), String> {
    if open_sessions.contains(&session) {
        return Err("a terminal is open on this session already".into());
    }
    if open_sessions.len() >= TERMINALS_MAX {
        return Err(format!(
            "{TERMINALS_MAX} terminals are open: close one first"
        ));
    }
    Ok(())
}

/// The last `RING_MAX` bytes of the output, with absolute offsets.
#[derive(Default)]
pub struct Ring {
    buf: Vec<u8>,
    start: u64,
}

impl Ring {
    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
        if self.buf.len() > RING_MAX {
            let excess = self.buf.len() - RING_MAX;
            self.buf.drain(..excess);
            self.start += excess as u64;
        }
    }

    pub fn start(&self) -> u64 {
        self.start
    }

    pub fn end(&self) -> u64 {
        self.start + self.buf.len() as u64
    }

    /// Where a stream starts given the last event id it saw: `(cursor, reset)`. Below the ring is
    /// a reset at its start, beyond the output is its end, none is the start of the ring.
    pub fn resume(&self, last: Option<u64>) -> (u64, bool) {
        match last {
            None => (self.start, false),
            Some(o) if o < self.start => (self.start, true),
            Some(o) => (o.min(self.end()), false),
        }
    }

    /// Up to `max` bytes from `cursor` (inside the ring).
    pub fn bytes_from(&self, cursor: u64, max: usize) -> &[u8] {
        let from = (cursor - self.start) as usize;
        &self.buf[from..(from + max).min(self.buf.len())]
    }
}

struct St {
    ring: Ring,
    want: Option<EndReason>,
    ended: Option<EndReason>,
    /// Generation of the stream that owns the terminal; a newer one replaces it.
    stream: u64,
    attached: bool,
    /// When the last stream left (or the terminal opened).
    since: Instant,
}

pub struct Term {
    master: File,
    pid: i32,
    /// `None` once reaped: a signal is sent only while it is `Some`.
    child: Mutex<Option<Child>>,
    st: Mutex<St>,
    cv: Condvar,
}

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// What to run, from `agents.terminal.open`.
pub struct Spawn {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
}

/// Writes the end of a terminal (`agents.terminal.close`); `(id, reason)`.
pub type Ender = Arc<dyn Fn(&str, &str) + Send + Sync>;

struct Entry {
    ticket: u64,
    session: String,
    id: String,
    term: Option<Arc<Term>>,
}

#[derive(Default)]
struct Inner {
    entries: Mutex<Vec<Entry>>,
    next: Mutex<u64>,
}

/// The open terminals. The lock is held only to check, insert or remove: never across I/O.
#[derive(Clone, Default)]
pub struct Registry {
    inner: Arc<Inner>,
    timing: Option<Timing>,
}

impl Registry {
    #[cfg(test)]
    pub fn with_timing(timing: Timing) -> Self {
        Self {
            timing: Some(timing),
            ..Self::default()
        }
    }

    pub fn timing(&self) -> Timing {
        self.timing.unwrap_or_default()
    }

    /// A place for a terminal on `session`; the caps are checked and the place taken together.
    pub fn reserve(&self, session: &str) -> Result<u64, String> {
        let mut e = guard(&self.inner.entries);
        let open: Vec<&str> = e.iter().map(|x| x.session.as_str()).collect();
        check_caps(&open, session)?;
        let mut n = guard(&self.inner.next);
        *n += 1;
        e.push(Entry {
            ticket: *n,
            session: session.into(),
            id: String::new(),
            term: None,
        });
        Ok(*n)
    }

    /// Gives a place back (the open failed before or while starting).
    pub fn release(&self, ticket: u64) {
        guard(&self.inner.entries).retain(|e| e.ticket != ticket);
    }

    pub fn get(&self, id: &str) -> Option<Arc<Term>> {
        let e = guard(&self.inner.entries);
        e.iter().find(|x| x.id == id).and_then(|x| x.term.clone())
    }

    fn remove(&self, id: &str) {
        guard(&self.inner.entries).retain(|e| e.id != id);
    }

    pub fn is_empty(&self) -> bool {
        guard(&self.inner.entries).is_empty()
    }

    /// Starts the child in a new pty on the reserved place and the thread that supervises it.
    pub fn start(
        &self,
        ticket: u64,
        id: &str,
        spawn: &Spawn,
        window: Presence,
        end: Ender,
    ) -> Result<(), String> {
        let (master, child) = spawn_child(spawn).map_err(|e| e.to_string())?;
        let term = Arc::new(Term {
            pid: child.id() as i32,
            master,
            child: Mutex::new(Some(child)),
            st: Mutex::new(St {
                ring: Ring::default(),
                want: None,
                ended: None,
                stream: 0,
                attached: false,
                since: Instant::now(),
            }),
            cv: Condvar::new(),
        });
        {
            let mut e = guard(&self.inner.entries);
            let Some(slot) = e.iter_mut().find(|x| x.ticket == ticket) else {
                kill(&term, libc::SIGKILL);
                return Err("the place was released".into());
            };
            slot.id = id.into();
            slot.term = Some(Arc::clone(&term));
        }
        let (reg, t, timing) = (self.clone(), Arc::clone(&term), self.timing());
        let id = id.to_string();
        // ponytail: one thread per terminal (two at most); a poll set if more are ever wanted.
        let spawned = std::thread::Builder::new()
            .name("terminal".into())
            .spawn(move || supervise(&reg, &t, &id, &window, &end, timing));
        if spawned.is_err() {
            kill(&term, libc::SIGKILL);
            return Err("no thread for the terminal".into());
        }
        Ok(())
    }

    /// Asks every terminal to end and waits until they have (the signal thread, before exit).
    pub fn shutdown(&self) {
        let all: Vec<Arc<Term>> = guard(&self.inner.entries)
            .iter()
            .filter_map(|e| e.term.clone())
            .collect();
        for t in &all {
            request_end(t, EndReason::Shutdown);
        }
        let t = self.timing();
        let deadline = Instant::now() + t.kill_grace * 2 + Duration::from_secs(1);
        while !self.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// `TIOCSWINSZ`: the kernel signals the foreground group.
pub fn resize(term: &Term, cols: u16, rows: u16) -> io::Result<()> {
    let ws = libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: the master is a valid pty descriptor owned by `term`; `ws` outlives the call.
    let rc = unsafe { libc::ioctl(term.master.as_raw_fd(), libc::TIOCSWINSZ as _, &ws) };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The pilot closes it: the end is decided and written by the supervisor.
pub fn close(term: &Term) {
    request_end(term, EndReason::Closed);
}

fn request_end(term: &Term, reason: EndReason) {
    {
        let mut s = guard(&term.st);
        if s.ended.is_some() || s.want.is_some() {
            return;
        }
        s.want = Some(reason);
    }
    kill(term, libc::SIGHUP);
    term.cv.notify_all();
}

/// Signals the child's group while it is not reaped (never a recycled process id).
fn kill(term: &Term, sig: i32) {
    let mut c = guard(&term.child);
    let Some(child) = c.as_mut() else { return };
    match child.try_wait() {
        Ok(None) => {
            // SAFETY: `pid` is a child of this process that has not been reaped (the lock is held).
            unsafe { libc::kill(-term.pid, sig) };
        }
        _ => *c = None,
    }
}

fn reaped(term: &Term) -> bool {
    let mut c = guard(&term.child);
    if let Some(child) = c.as_mut()
        && !matches!(child.try_wait(), Ok(None))
    {
        *c = None;
    }
    c.is_none()
}

fn wait_reaped(term: &Term, within: Duration) -> bool {
    let until = Instant::now() + within;
    while !reaped(term) {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

fn set_cloexec(fd: &OwnedFd) {
    // SAFETY: `fd` is a valid descriptor; F_SETFD only changes its flags.
    unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
}

fn spawn_child(s: &Spawn) -> io::Result<(File, Child)> {
    let ws = libc::winsize {
        ws_row: s.rows,
        ws_col: s.cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let (mut m, mut sl) = (0, 0);
    // SAFETY: both out-pointers are valid locals, `ws` outlives the call, name and termios are null.
    let rc = unsafe {
        libc::openpty(
            &mut m,
            &mut sl,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &ws as *const libc::winsize as *mut libc::winsize,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `openpty` returned two new descriptors that nothing else owns.
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(m), OwnedFd::from_raw_fd(sl)) };
    set_cloexec(&master);
    set_cloexec(&slave);
    let mut cmd = Command::new(&s.program);
    cmd.args(&s.args).current_dir(&s.cwd).env_clear();
    // The child is the pilot's, not a session: no `ARBITRE_*` variable reaches it.
    for (k, v) in std::env::vars_os() {
        if !k.as_bytes().starts_with(b"ARBITRE_") {
            cmd.env(k, v);
        }
    }
    cmd.env("TERM", "xterm-256color");
    cmd.stdin(Stdio::from(slave.try_clone()?))
        .stdout(Stdio::from(slave.try_clone()?))
        .stderr(Stdio::from(slave));
    // SAFETY: only async-signal-safe calls (`setsid`, `ioctl`) run between fork and exec.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = cmd.spawn()?;
    // The parent's copies of the slave go with `cmd`: else the pty never reports the exit.
    drop(cmd);
    Ok((File::from(master), child))
}

/// Reads what the child wrote into the ring; `true` at end of output.
fn pump(term: &Term, wait: Duration) -> bool {
    let mut p = libc::pollfd {
        fd: term.master.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let ms = wait.as_millis().min(i32::MAX as u128) as i32;
    // SAFETY: one valid `pollfd` on the stack.
    let n = unsafe { libc::poll(&mut p, 1, ms) };
    if n <= 0 {
        return false;
    }
    let mut buf = [0u8; EVENT_MAX];
    match (&term.master).read(&mut buf) {
        Ok(k) if k > 0 => {
            guard(&term.st).ring.push(&buf[..k]);
            term.cv.notify_all();
            false
        }
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
            ) =>
        {
            false
        }
        _ => true,
    }
}

fn supervise(reg: &Registry, term: &Term, id: &str, window: &Presence, end: &Ender, t: Timing) {
    let reason = loop {
        let eof = pump(term, t.poll);
        if reaped(term) || eof {
            // Output the child wrote before it went is read before the end is final.
            while !pump(term, Duration::ZERO) && poll_ready(term) {}
            break guard(&term.st).want.unwrap_or(EndReason::Exited);
        }
        let (want, idle) = {
            let s = guard(&term.st);
            (s.want, !s.attached && s.since.elapsed() >= t.idle)
        };
        if let Some(w) = want {
            break w;
        }
        if !window.is_open() {
            break EndReason::Window;
        }
        if idle {
            break EndReason::Idle;
        }
    };
    reg.remove(id);
    {
        let mut s = guard(&term.st);
        s.ended = Some(reason);
    }
    term.cv.notify_all();
    kill(term, libc::SIGHUP);
    if !wait_reaped(term, t.kill_grace) {
        kill(term, libc::SIGKILL);
        if !wait_reaped(term, t.kill_grace) {
            eprintln!("terminal_stuck");
        }
    }
    end(id, reason.as_str());
}

fn poll_ready(term: &Term) -> bool {
    let mut p = libc::pollfd {
        fd: term.master.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one valid `pollfd` on the stack.
    unsafe { libc::poll(&mut p, 1, 0) > 0 }
}

fn write_event(out: &mut impl Write, id: u64, bytes: &[u8]) -> io::Result<()> {
    write!(out, "id: {id}\ndata: {}\n\n", b64url_encode(bytes))?;
    out.flush()
}

fn write_named(out: &mut impl Write, event: &str, data: &str) -> io::Result<()> {
    write!(out, "event: {event}\ndata: {data}\n\n")?;
    out.flush()
}

/// Streams the terminal to `out` from `last` (the `Last-Event-ID`): an event after its bytes are
/// in the ring, a heartbeat comment, a final `closed`. Never decides an end (RG-ST51-3.1).
// ponytail: a client that stops reading holds this thread in a blocked write; tiny_http gives no
// handle on the socket to interrupt it. The terminal still ends on time (the supervisor).
pub fn stream(term: &Term, last: Option<u64>, mut out: impl Write, t: Timing) {
    let _ = run_stream(term, last, &mut out, t);
}

fn run_stream(term: &Term, last: Option<u64>, out: &mut impl Write, t: Timing) -> io::Result<()> {
    let (mine, mut cursor) = {
        let mut s = guard(&term.st);
        s.stream += 1;
        s.attached = true;
        let (cursor, reset) = s.ring.resume(last);
        let mine = s.stream;
        drop(s);
        term.cv.notify_all();
        if reset {
            write_named(out, "reset", "")?;
        }
        (mine, cursor)
    };
    let result = loop {
        let mut s = guard(&term.st);
        let outcome = loop {
            if s.stream != mine {
                break Err("replaced");
            }
            if cursor < s.ring.start() {
                break Ok(None);
            }
            if cursor < s.ring.end() {
                let bytes = s.ring.bytes_from(cursor, EVENT_MAX).to_vec();
                break Ok(Some(bytes));
            }
            if let Some(r) = s.ended {
                break Err(r.as_str());
            }
            let (g, timeout) = term
                .cv
                .wait_timeout(s, t.heartbeat)
                .unwrap_or_else(|p| p.into_inner());
            s = g;
            if timeout.timed_out() {
                drop(s);
                if let Err(e) = write!(out, ": hb\n\n").and_then(|()| out.flush()) {
                    break_with(term, mine);
                    return Err(e);
                }
                s = guard(&term.st);
            }
        };
        let start = s.ring.start();
        drop(s);
        let step = match outcome {
            Ok(None) => {
                cursor = start;
                write_named(out, "reset", "")
            }
            Ok(Some(bytes)) => {
                cursor += bytes.len() as u64;
                write_event(out, cursor, &bytes)
            }
            Err(word) => break write_named(out, "closed", word),
        };
        if step.is_err() {
            break step;
        }
    };
    break_with(term, mine);
    result
}

/// The stream `mine` leaves: the idle clock starts if it was the owner.
fn break_with(term: &Term, mine: u64) {
    let mut s = guard(&term.st);
    if s.stream == mine {
        s.attached = false;
        s.since = Instant::now();
    }
}

#[cfg(test)]
#[path = "terminal_tests.rs"]
mod tests;
