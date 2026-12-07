//! Rules and real children of `serve/terminal.rs` (ST-51 matrix rows 7 to 10, 14 to 21, 31, 38 to 40,
//! 51 to 55): real `sh` children in real ptys, short `Timing`, an injected window.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use arbitre_core::Lock;

use super::*;
use crate::serve::webauthn::b64url_decode;

const FAST: Timing = Timing {
    idle: Duration::from_secs(60),
    heartbeat: Duration::from_millis(100),
    poll: Duration::from_millis(30),
    kill_grace: Duration::from_millis(300),
};

fn window() -> Presence {
    let p = Presence::new(Box::new(|| 1_000_000), Box::new(|| Lock::Unlocked));
    p.open(15);
    p
}

type Ends = Arc<Mutex<Vec<(String, String)>>>;

struct T {
    reg: Registry,
    term: Arc<Term>,
    id: String,
    ends: Ends,
    window: Presence,
}

fn sh(script: &str) -> Spawn {
    Spawn {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script.into()],
        cwd: "/tmp".into(),
        cols: 100,
        rows: 30,
    }
}

fn open_with(reg: &Registry, window: &Presence, session: &str, sp: Spawn) -> T {
    let ends: Ends = Ends::default();
    let e = Arc::clone(&ends);
    let end: Ender = Arc::new(move |id, why| e.lock().unwrap().push((id.into(), why.into())));
    let ticket = reg.reserve(session).expect("a place");
    let id = format!("{ticket:032x}");
    reg.start(ticket, &id, &sp, window.clone(), end)
        .expect("starts");
    T {
        reg: reg.clone(),
        term: reg.get(&id).expect("registered"),
        id,
        ends,
        window: window.clone(),
    }
}

fn open(script: &str) -> T {
    open_with(&Registry::with_timing(FAST), &window(), "s-1", sh(script))
}

fn wait(what: &str, f: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !f() {
        assert!(Instant::now() < until, "timeout: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn gone(pid: i32) -> bool {
    // SAFETY: signal 0 only tests that the process exists.
    unsafe { libc::kill(pid, 0) != 0 }
}

impl T {
    fn ended(&self) -> Vec<(String, String)> {
        self.ends.lock().unwrap().clone()
    }

    fn reason(&self) -> String {
        wait("end written", || !self.ended().is_empty());
        let e = self.ended();
        assert_eq!(e.len(), 1, "one end only: {e:?}");
        assert_eq!(e[0].0, self.id);
        e[0].1.clone()
    }
}

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The whole stream of a terminal that ends by itself: `(decoded bytes, last id, raw text)`.
fn whole(term: &Term, last: Option<u64>) -> (Vec<u8>, u64, String) {
    let buf = Buf::default();
    stream(term, last, buf.clone(), FAST);
    let raw = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    let (mut data, mut id) = (Vec::new(), 0);
    let mut event = "";
    for line in raw.lines() {
        if let Some(n) = line.strip_prefix("id: ") {
            id = n.parse().unwrap();
        } else if let Some(d) = line.strip_prefix("data: ")
            && event.is_empty()
        {
            data.extend(b64url_decode(d).unwrap());
        } else if let Some(e) = line.strip_prefix("event: ") {
            event = Box::leak(e.to_string().into_boxed_str());
            continue;
        }
        if line.is_empty() {
            event = "";
        }
    }
    (data, id, raw)
}

// ---- pure rules --------------------------------------------------------------------------------

#[test]
fn sizes_are_checked_at_their_bounds() {
    for (c, r, ok) in [
        (19, 5, false),
        (20, 5, true),
        (400, 200, true),
        (401, 200, false),
        (100, 4, false),
        (100, 201, false),
        (-1, 30, false),
    ] {
        assert_eq!(validate_size(c, r).is_ok(), ok, "{c}x{r}");
    }
    assert_eq!(validate_size(120, 40), Ok((120, 40)));
}

#[test]
fn caps_are_one_per_session_and_two_in_all() {
    assert_eq!(check_caps(&[], "a"), Ok(()));
    assert_eq!(check_caps(&["b"], "a"), Ok(()));
    assert!(
        check_caps(&["a"], "a")
            .unwrap_err()
            .contains("this session")
    );
    assert!(
        check_caps(&["b", "c"], "a")
            .unwrap_err()
            .contains("2 terminals")
    );
}

#[test]
fn the_ring_keeps_exactly_the_last_bytes_with_absolute_offsets() {
    let mut r = Ring::default();
    r.push(&[1]);
    assert_eq!((r.start(), r.end()), (0, 1));
    r.push(&vec![2; RING_MAX - 2]);
    assert_eq!((r.start(), r.end()), (0, RING_MAX as u64 - 1));
    r.push(&[3, 4]);
    assert_eq!((r.start(), r.end()), (1, RING_MAX as u64 + 1));
    let all = r.bytes_from(1, RING_MAX);
    assert_eq!(
        (all.len(), all[RING_MAX - 1], all[RING_MAX - 2]),
        (RING_MAX, 4, 3)
    );
    assert_eq!(r.bytes_from(RING_MAX as u64, 10), [4]);
    r.push(&vec![9; RING_MAX * 2]);
    assert_eq!((r.start(), r.end()), (524_289, 786_433));
}

#[test]
fn a_stream_resumes_inside_below_at_and_beyond_the_ring() {
    let mut r = Ring::default();
    assert_eq!(r.resume(None), (0, false));
    r.push(&vec![0; RING_MAX + 10]);
    assert_eq!(r.resume(None), (10, false));
    assert_eq!(r.resume(Some(9)), (10, true));
    assert_eq!(r.resume(Some(10)), (10, false));
    assert_eq!(r.resume(Some(500)), (500, false));
    let end = r.end();
    assert_eq!(r.resume(Some(end)), (end, false));
    assert_eq!(r.resume(Some(end + 7)), (end, false));
}

// ---- real children -----------------------------------------------------------------------------

#[test]
fn the_child_sees_a_pty_of_the_asked_size_and_the_resized_one() {
    let t = open("stty size; sleep 0.4; stty size");
    wait("first size", || t.term.st.lock().unwrap().ring.end() > 3);
    resize(&t.term, 120, 40).unwrap();
    assert_eq!(t.reason(), "exited");
    let (data, _, _) = whole(&t.term, None);
    assert_eq!(String::from_utf8(data).unwrap(), "30 100\r\n40 120\r\n");
}

#[test]
fn the_child_has_a_terminal_and_no_arbitre_variable() {
    // SAFETY: a name no other test reads.
    unsafe { std::env::set_var("ARBITRE_TEST_TERMINAL_ENV", "secret") };
    let t = open("env");
    assert_eq!(t.reason(), "exited");
    let (data, _, _) = whole(&t.term, None);
    let env = String::from_utf8(data).unwrap();
    assert!(env.contains("TERM=xterm-256color"), "{env}");
    assert!(!env.contains("ARBITRE_"), "{env}");
}

#[test]
fn output_is_streamed_with_ids_after_their_bytes_and_a_closed_event() {
    let t = open("printf 0123456789");
    assert_eq!(t.reason(), "exited");
    let (data, id, raw) = whole(&t.term, None);
    assert_eq!((data.as_slice(), id), (&b"0123456789"[..], 10));
    assert!(raw.starts_with("id: 10\ndata: MDEyMzQ1Njc4OQ\n\n"), "{raw}");
    assert!(raw.ends_with("event: closed\ndata: exited\n\n"), "{raw}");
}

#[test]
fn a_stream_resumed_at_an_id_loses_and_repeats_nothing() {
    let t = open("printf 0123456789");
    t.reason();
    for (from, want) in [(0, "0123456789"), (4, "456789"), (10, ""), (99, "")] {
        let (data, _, _) = whole(&t.term, Some(from));
        assert_eq!(String::from_utf8(data).unwrap(), want, "from {from}");
    }
}

#[test]
fn a_stream_below_the_ring_is_reset_and_restarts_at_its_start() {
    let t = open("head -c 400000 /dev/zero | tr '\\000' x");
    t.reason();
    let (data, id, raw) = whole(&t.term, Some(0));
    assert!(
        raw.starts_with("event: reset\ndata: \n\n"),
        "{}",
        &raw[..40]
    );
    assert_eq!((data.len(), id), (RING_MAX, 400_000));
    assert!(
        data.iter()
            .all(|b| *b == b'x' || *b == b'\r' || *b == b'\n')
    );
}

#[test]
fn a_second_stream_replaces_the_first() {
    let t = open("sleep 30");
    let first = Buf::default();
    let (term, b) = (Arc::clone(&t.term), first.clone());
    let h = std::thread::spawn(move || stream(&term, None, b, FAST));
    wait("first attached", || t.term.st.lock().unwrap().stream == 1);
    let second = Buf::default();
    let (term, b) = (Arc::clone(&t.term), second.clone());
    let h2 = std::thread::spawn(move || stream(&term, None, b, FAST));
    h.join().unwrap();
    let raw = String::from_utf8(first.0.lock().unwrap().clone()).unwrap();
    assert!(raw.ends_with("event: closed\ndata: replaced\n\n"), "{raw}");
    close(&t.term);
    h2.join().unwrap();
    assert_eq!(t.reason(), "closed");
}

#[test]
fn an_idle_stream_gets_heartbeats_and_a_dead_client_ends_the_stream() {
    struct Dies(Arc<AtomicBool>);
    impl Write for Dies {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if self.0.load(Ordering::SeqCst) {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let t = open("sleep 30");
    let buf = Buf::default();
    let (term, b) = (Arc::clone(&t.term), buf.clone());
    let h = std::thread::spawn(move || stream(&term, None, b, FAST));
    wait("a heartbeat", || {
        String::from_utf8_lossy(&buf.0.lock().unwrap()).contains(": hb\n\n")
    });
    close(&t.term);
    h.join().unwrap();
    // A write error ends the stream thread and frees the owner flag.
    let dead = Arc::new(AtomicBool::new(true));
    let t2 = open("printf x; sleep 30");
    wait("output", || t2.term.st.lock().unwrap().ring.end() == 1);
    stream(&t2.term, None, Dies(dead), FAST);
    assert!(!t2.term.st.lock().unwrap().attached);
    close(&t2.term);
    t2.reason();
}

#[test]
fn close_ends_the_child_empties_the_registry_and_writes_the_end_once() {
    let t = open("sleep 60");
    let pid = t.term.pid;
    close(&t.term);
    assert_eq!(t.reason(), "closed");
    wait("registry empty", || t.reg.is_empty());
    assert!(gone(pid));
    assert!(t.reg.get(&t.id).is_none());
    close(&t.term);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(t.ended().len(), 1);
}

#[test]
fn a_child_that_exits_ends_with_exited() {
    let t = open("exit 3");
    assert_eq!(t.reason(), "exited");
    assert!(t.reg.is_empty());
}

#[test]
fn a_closed_window_ends_the_terminal_even_with_no_stream() {
    let t = open("sleep 60");
    let pid = t.term.pid;
    t.window.close();
    assert_eq!(t.reason(), "window");
    wait("child gone", || gone(pid));
}

#[test]
fn a_terminal_with_no_stream_for_the_idle_time_ends() {
    let timing = Timing {
        idle: Duration::from_millis(150),
        ..FAST
    };
    let t = open_with(
        &Registry::with_timing(timing),
        &window(),
        "s-1",
        sh("sleep 60"),
    );
    assert_eq!(t.reason(), "idle");
}

#[test]
fn a_terminal_with_a_stream_attached_is_not_idle() {
    let timing = Timing {
        idle: Duration::from_millis(150),
        ..FAST
    };
    let t = open_with(
        &Registry::with_timing(timing),
        &window(),
        "s-1",
        sh("sleep 60"),
    );
    let (term, b) = (Arc::clone(&t.term), Buf::default());
    let h = std::thread::spawn(move || stream(&term, None, b, FAST));
    std::thread::sleep(Duration::from_millis(500));
    assert!(t.ended().is_empty());
    close(&t.term);
    h.join().unwrap();
    assert_eq!(t.reason(), "closed");
}

#[test]
fn shutdown_ends_every_child_even_one_that_ignores_hangup() {
    let reg = Registry::with_timing(FAST);
    let w = window();
    let a = open_with(&reg, &w, "s-1", sh("trap '' HUP; sleep 60"));
    let b = open_with(&reg, &w, "s-2", sh("sleep 60"));
    let pids = [a.term.pid, b.term.pid];
    reg.shutdown();
    assert!(reg.is_empty());
    wait("children gone", || pids.iter().all(|p| gone(*p)));
    assert_eq!(
        (a.reason(), b.reason()),
        ("shutdown".into(), "shutdown".into())
    );
}

#[test]
fn a_third_terminal_and_a_second_on_one_session_are_refused_until_one_ends() {
    let reg = Registry::with_timing(FAST);
    let w = window();
    let a = open_with(&reg, &w, "s-1", sh("sleep 60"));
    assert!(reg.reserve("s-1").unwrap_err().contains("this session"));
    let b = open_with(&reg, &w, "s-2", sh("sleep 60"));
    assert!(reg.reserve("s-3").unwrap_err().contains("close one first"));
    close(&a.term);
    a.reason();
    wait("room", || reg.reserve("s-3").is_ok());
    close(&b.term);
    b.reason();
}

#[test]
fn a_release_gives_the_place_back_and_a_bad_program_does_not_start() {
    let reg = Registry::with_timing(FAST);
    let t = reg.reserve("s-1").unwrap();
    reg.release(t);
    let t = reg.reserve("s-1").unwrap();
    let bad = Spawn {
        program: "/nonexistent/claude".into(),
        ..sh("")
    };
    let end: Ender = Arc::new(|_, _| {});
    assert!(reg.start(t, &"a".repeat(32), &bad, window(), end).is_err());
    reg.release(t);
    assert!(reg.is_empty());
}

#[test]
fn a_late_close_after_the_reap_signals_nothing_and_a_stuck_end_is_not_a_panic() {
    let t = open("exit 0");
    t.reason();
    let pid = t.term.pid;
    wait("reaped", || reaped(&t.term));
    kill(&t.term, libc::SIGKILL);
    assert!(t.term.child.lock().unwrap().is_none());
    assert!(gone(pid));
}
