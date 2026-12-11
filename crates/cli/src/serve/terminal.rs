//! Shells of `arbitre serve` (ST-51): the pilot's `$SHELL` in a pty, output kept in a ring and
//! read by polling. Not an action: only the interface's own route reaches it. Why: `.ctdd/stories/ST-51/01_story.md`.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::presence::Presence;

pub const MAX: usize = 6;
const RING: usize = 262_144;
const POLL: Duration = Duration::from_secs(1);
/// A shell nobody polls for this long ends.
const IDLE: Duration = Duration::from_secs(120);
const GRACE: Duration = Duration::from_secs(2);
const WRITE_LIMIT: Duration = Duration::from_secs(2);
/// How long a shell that closed its pty has to exit on its own.
const EXIT_WAIT: Duration = Duration::from_millis(500);

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// `(cols, rows)` within bounds.
pub fn size(cols: i64, rows: i64) -> Result<(u16, u16), String> {
    if !(20..=400).contains(&cols) || !(5..=200).contains(&rows) {
        return Err("cols are 20 to 400 and rows 5 to 200".into());
    }
    Ok((cols as u16, rows as u16))
}

/// The last `RING` bytes of the output, with the absolute offset of the first.
#[derive(Default)]
struct Ring {
    buf: Vec<u8>,
    start: u64,
}

impl Ring {
    fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
        if self.buf.len() > RING {
            let cut = self.buf.len() - RING;
            self.buf.drain(..cut);
            self.start += cut as u64;
        }
    }

    /// Bytes from offset `from`, the next offset, and whether `from` fell below the ring.
    fn read(&self, from: u64) -> (&[u8], u64, bool) {
        let reset = from < self.start;
        let at = from.max(self.start).min(self.start + self.buf.len() as u64);
        (
            &self.buf[(at - self.start) as usize..],
            self.start + self.buf.len() as u64,
            reset,
        )
    }
}

pub struct Term {
    master: File,
    pid: i32,
    child: Mutex<Child>,
    ring: Mutex<Ring>,
    /// Why it ended: closed, exited, window, idle.
    ended: Mutex<Option<&'static str>>,
    want_close: Mutex<bool>,
    seen: Mutex<Instant>,
    /// The one parked read, answered by the supervisor.
    waiter: Mutex<Option<Waiter>>,
    /// Self-pipe `(read, write)`: `park` wakes the supervisor's poll.
    wake: (OwnedFd, OwnedFd),
}

type Respond = Box<dyn FnOnce(Out) + Send>;

struct Waiter {
    from: u64,
    deadline: Instant,
    respond: Respond,
}

/// What a poll returns.
pub struct Out {
    pub data: Vec<u8>,
    pub next: u64,
    pub reset: bool,
    pub ended: Option<&'static str>,
}

impl Term {
    /// Output since `from`; counts as the page being there.
    pub fn out(&self, from: u64) -> Out {
        *guard(&self.seen) = Instant::now();
        let ended = *guard(&self.ended);
        let ring = guard(&self.ring);
        let (data, next, reset) = ring.read(from);
        Out {
            data: data.to_vec(),
            next,
            reset,
            ended,
        }
    }

    /// Answers `respond` with the output since `from`: at once if there is any, the shell ended or
    /// `wait` is zero; else when output comes, at the end or after `wait`. A newer park answers
    /// the older one empty.
    pub fn park(&self, from: u64, wait: Duration, respond: Respond) {
        *guard(&self.seen) = Instant::now();
        let (older, respond) = {
            let mut w = guard(&self.waiter);
            let ready = wait.is_zero()
                || guard(&self.ended).is_some()
                || !guard(&self.ring).read(from).0.is_empty();
            if ready {
                (None, Some(respond))
            } else {
                let deadline = Instant::now() + wait;
                let older = w.replace(Waiter {
                    from,
                    deadline,
                    respond,
                });
                (older, None)
            }
        };
        if respond.is_none() {
            unsafe { libc::write(self.wake.1.as_raw_fd(), [0u8].as_ptr().cast(), 1) };
        }
        if let Some(o) = older {
            (o.respond)(Out {
                data: Vec::new(),
                next: o.from,
                reset: false,
                ended: None,
            });
        }
        if let Some(r) = respond {
            r(self.out(from));
        }
    }

    /// Answers the parked read if output, the end or its deadline came.
    fn answer_waiter(&self) {
        let due = {
            let mut g = guard(&self.waiter);
            let ready = g.as_ref().is_some_and(|w| {
                Instant::now() >= w.deadline
                    || guard(&self.ended).is_some()
                    || !guard(&self.ring).read(w.from).0.is_empty()
            });
            if ready { g.take() } else { None }
        };
        if let Some(w) = due {
            (w.respond)(self.out(w.from));
        }
    }

    /// How long the supervisor may poll: up to `POLL`, less when a read is parked.
    fn poll_wait(&self) -> Duration {
        match &*guard(&self.waiter) {
            Some(w) => POLL.min(w.deadline.saturating_duration_since(Instant::now())),
            None => POLL,
        }
    }

    /// Writes the whole buffer; `TimedOut` after `WRITE_LIMIT`.
    pub fn input(&self, data: &[u8]) -> io::Result<()> {
        let end = Instant::now() + WRITE_LIMIT;
        let mut rest = data;
        while !rest.is_empty() {
            match (&self.master).write(rest) {
                Ok(n) => rest = &rest[n..],
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    let left = end.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Err(io::ErrorKind::TimedOut.into());
                    }
                    let mut p = libc::pollfd {
                        fd: self.master.as_raw_fd(),
                        events: libc::POLLOUT,
                        revents: 0,
                    };
                    unsafe { libc::poll(&mut p, 1, left.as_millis().clamp(1, 2000) as i32) };
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub fn resize(&self, cols: u16, rows: u16) -> io::Result<()> {
        let ws = libc::winsize {
            ws_row: rows,
            ws_col: cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: the master is a valid pty descriptor owned by `self`; `ws` outlives the call.
        let rc = unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ as _, &ws) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn close(&self) {
        *guard(&self.want_close) = true;
    }

    fn signal(&self, sig: i32) {
        // SAFETY: `pid` is a child of this process not yet reaped (`wait_gone` reaps it last).
        unsafe { libc::kill(-self.pid, sig) };
    }

    fn gone(&self) -> bool {
        !matches!(guard(&self.child).try_wait(), Ok(None))
    }
}

#[derive(Clone, Default)]
pub struct Registry(Arc<Mutex<Vec<Entry>>>);

type Entry = (String, Arc<Term>);

impl Registry {
    pub fn get(&self, id: &str) -> Option<Arc<Term>> {
        guard(&self.0)
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, t)| t.clone())
    }

    /// Forgets a terminal whose end a poll has reported.
    pub fn forget(&self, id: &str) {
        guard(&self.0).retain(|(i, _)| i != id);
    }

    /// Starts `shell` in `dir` in a new pty; returns its id.
    pub fn open(
        &self,
        shell: &str,
        dir: &str,
        cols: u16,
        rows: u16,
        window: Presence,
    ) -> Result<String, String> {
        let mut all = guard(&self.0);
        if all.len() >= MAX {
            all.retain(|(_, t)| guard(&t.ended).is_none());
        }
        if all.len() >= MAX {
            return Err(format!("{MAX} terminals are open: close one first"));
        }
        let mut raw = [0u8; 16];
        getrandom::fill(&mut raw).map_err(|e| e.to_string())?;
        let id: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        let (master, child) =
            spawn(shell, dir, cols, rows).map_err(|e| format!("cannot start {shell}: {e}"))?;
        let term = Arc::new(Term {
            master,
            pid: child.id() as i32,
            child: Mutex::new(child),
            ring: Mutex::default(),
            ended: Mutex::new(None),
            want_close: Mutex::new(false),
            seen: Mutex::new(Instant::now()),
            waiter: Mutex::new(None),
            wake: wake_pipe().map_err(|e| e.to_string())?,
        });
        let t = term.clone();
        let spawned = std::thread::Builder::new()
            .name("terminal".into())
            .spawn(move || supervise(&t, &window));
        if let Err(e) = spawned {
            term.signal(libc::SIGKILL);
            let _ = guard(&term.child).wait();
            return Err(e.to_string());
        }
        all.push((id.clone(), term));
        Ok(id)
    }
}

fn wake_pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [0; 2];
    if unsafe { libc::pipe(fds.as_mut_ptr()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    let (r, w) = unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) };
    for fd in [&r, &w] {
        unsafe {
            libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK);
            libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC);
        }
    }
    Ok((r, w))
}

fn spawn(shell: &str, dir: &str, cols: u16, rows: u16) -> io::Result<(File, Child)> {
    let ws = libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let (mut m, mut s) = (0, 0);
    // SAFETY: out-pointers are valid locals, `ws` outlives the call, name and termios are null.
    let rc = unsafe {
        libc::openpty(
            &mut m,
            &mut s,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &ws as *const _ as *mut _,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `openpty` returned two new descriptors that nothing else owns.
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(m), OwnedFd::from_raw_fd(s)) };
    // SAFETY: a valid descriptor; only its status flags change.
    unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) };
    for fd in [&master, &slave] {
        // SAFETY: a valid descriptor; F_SETFD only sets its flags.
        unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
    }
    let mut cmd = Command::new(shell);
    cmd.current_dir(dir)
        .env_clear()
        .env("TERM", "xterm-256color");
    // The shell is the pilot's, not a session's: no `ARBITRE_*` variable reaches it.
    for (k, v) in
        std::env::vars_os().filter(|(k, _)| !k.as_bytes().starts_with(b"ARBITRE_") && k != "TERM")
    {
        cmd.env(k, v);
    }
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

/// Waits up to `wait` for output and moves it into the ring: `None` when there was none, else
/// whether it was the end of output.
fn pump(t: &Term, wait: Duration) -> Option<bool> {
    let fd = |fd: i32| libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    let mut p = [fd(t.master.as_raw_fd()), fd(t.wake.0.as_raw_fd())];
    let ms = wait.as_micros().div_ceil(1000) as i32;
    // SAFETY: two valid `pollfd` on the stack.
    if unsafe { libc::poll(p.as_mut_ptr(), 2, ms) } <= 0 {
        return None;
    }
    if p[1].revents != 0 {
        let mut sink = [0u8; 64];
        // SAFETY: the wake pipe is owned by `t`; `sink` outlives the call.
        unsafe { libc::read(t.wake.0.as_raw_fd(), sink.as_mut_ptr().cast(), sink.len()) };
    }
    if p[0].revents == 0 {
        return None;
    }
    let mut buf = [0u8; 16_384];
    match (&t.master).read(&mut buf) {
        Ok(n) if n > 0 => {
            guard(&t.ring).push(&buf[..n]);
            Some(false)
        }
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
            ) =>
        {
            Some(false)
        }
        _ => Some(true),
    }
}

/// Reads output until the shell exits, the pilot closes it, the window closes or no page polls
/// any more; then hangs it up and kills the group.
fn supervise(t: &Arc<Term>, window: &Presence) {
    let reason = loop {
        // Output is read to its end before the exit is looked at.
        let got = pump(t, t.poll_wait());
        t.answer_waiter();
        match got {
            Some(true) => break "exited",
            None if t.gone() => break "exited",
            _ => {}
        }
        if *guard(&t.want_close) {
            break "closed";
        }
        if !window.is_open() {
            break "window";
        }
        if guard(&t.seen).elapsed() >= IDLE {
            break "idle";
        }
    };
    if reason == "exited" {
        // The group is not signalled (its pid may be reused); the shell itself is reaped.
        reap(t);
        *guard(&t.ended) = Some(reason);
        t.answer_waiter();
        return;
    }
    t.signal(libc::SIGHUP);
    // The output is still read: a shell that cannot flush its last bytes to the pty never exits (macOS).
    let (start, mut killed) = (Instant::now(), false);
    while !t.gone() && start.elapsed() < GRACE * 3 {
        pump(t, Duration::from_millis(10));
        t.answer_waiter();
        if !killed && start.elapsed() >= GRACE {
            t.signal(libc::SIGKILL);
            killed = true;
        }
    }
    if !t.gone() {
        t.signal(libc::SIGKILL);
        wait_detached(t);
    }
    *guard(&t.ended) = Some(reason);
    t.answer_waiter();
}

/// A thread waits for the child, so the end is not held up.
fn wait_detached(t: &Arc<Term>) {
    let t = t.clone();
    let _ = std::thread::Builder::new()
        .name("terminal-reap".into())
        .spawn(move || {
            let _ = guard(&t.child).wait();
        });
}

/// The shell closed its pty: waits for it to exit, kills the group if it lingers.
fn reap(t: &Arc<Term>) {
    let start = Instant::now();
    while !t.gone() {
        if start.elapsed() >= EXIT_WAIT {
            t.signal(libc::SIGKILL);
            wait_detached(t);
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
#[path = "terminal_tests.rs"]
mod tests;
