//! The pty, the ring and the ends of a shell: real `/bin/sh` processes.

use std::sync::Arc;
use std::time::{Duration, Instant};

use arbitre_core::Lock;

use super::*;

fn window() -> Presence {
    let p = Presence::new(Box::new(|| 1_768_485_900_000), Box::new(|| Lock::Unlocked));
    p.open(15);
    p
}

fn shell(reg: &Registry, w: &Presence) -> Arc<Term> {
    let id = reg.open("/bin/sh", "/tmp", 80, 24, w.clone()).unwrap();
    reg.get(&id).unwrap()
}

/// Polls from offset 0 until `done` accepts the whole output so far and the end.
fn wait(t: &Term, done: impl Fn(&str, Option<&str>) -> bool) -> (String, Option<&'static str>) {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let o = t.out(0);
        let text = String::from_utf8_lossy(&o.data).into_owned();
        if done(&text, o.ended) {
            return (text, o.ended);
        }
        assert!(
            Instant::now() < until,
            "timeout, output so far: {text:?} ended: {:?}",
            o.ended
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn size_bounds() {
    assert_eq!(size(80, 24), Ok((80, 24)));
    assert_eq!(size(20, 5), Ok((20, 5)));
    assert_eq!(size(400, 200), Ok((400, 200)));
    for (c, r) in [(19, 24), (401, 24), (80, 4), (80, 201), (-1, 24)] {
        assert!(size(c, r).is_err(), "{c}x{r}");
    }
}

#[test]
fn the_ring_keeps_the_tail_and_says_when_a_reader_fell_behind() {
    let mut r = Ring::default();
    r.push(b"abc");
    assert_eq!(r.read(0), (&b"abc"[..], 3, false));
    assert_eq!(r.read(2), (&b"c"[..], 3, false));
    assert_eq!(r.read(9), (&b""[..], 3, false));
    r.push(&vec![b'x'; RING]);
    let (data, next, reset) = r.read(0);
    assert_eq!((data.len(), next, reset), (RING, RING as u64 + 3, true));
    assert_eq!(r.read(next), (&b""[..], next, false));
}

#[test]
fn a_command_typed_runs_in_the_directory_and_exit_ends_it() {
    let reg = Registry::default();
    let t = shell(&reg, &window());
    t.input(b"echo here-$((20+22)) $PWD\n").unwrap();
    wait(&t, |o, _| {
        o.contains("here-42 /tmp") || o.contains("here-42 /private/tmp")
    });
    t.input(b"exit\n").unwrap();
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("exited"));
}

#[test]
fn the_shell_has_no_arbitre_variable() {
    // SAFETY: set before the shell starts; no other test reads this name.
    unsafe { std::env::set_var("ARBITRE_TERMINAL_TEST", "leak") };
    let reg = Registry::default();
    let t = shell(&reg, &window());
    t.input(b"echo \"<${ARBITRE_TERMINAL_TEST}> <$TERM>\"\n")
        .unwrap();
    wait(&t, |o, _| o.contains("<> <xterm-256color>\r"));
    t.close();
}

#[test]
fn close_ends_it_as_closed() {
    let reg = Registry::default();
    let t = shell(&reg, &window());
    t.close();
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("closed"));
}

#[test]
fn a_closed_window_ends_it() {
    let reg = Registry::default();
    let w = window();
    let t = shell(&reg, &w);
    w.close();
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("window"));
}

#[test]
fn a_resize_reaches_the_shell() {
    let reg = Registry::default();
    let t = shell(&reg, &window());
    t.resize(100, 30).unwrap();
    t.input(b"stty size\n").unwrap();
    wait(&t, |o, _| o.contains("30 100"));
    t.close();
}

#[test]
fn the_number_of_shells_is_capped_and_an_ended_one_makes_room() {
    let reg = Registry::default();
    let w = window();
    let all: Vec<_> = (0..MAX).map(|_| shell(&reg, &w)).collect();
    assert!(reg.open("/bin/sh", "/tmp", 80, 24, w.clone()).is_err());
    all[0].close();
    wait(&all[0], |_, e| e.is_some());
    assert!(reg.open("/bin/sh", "/tmp", 80, 24, w.clone()).is_ok());
    all.iter().for_each(|t| t.close());
}

// ---- ST-144: long-poll, whole writes, reaping --------------------------------------------------

/// An executable script run as the terminal's shell; a fresh directory per test.
fn script(tag: &str, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let d = std::env::temp_dir().join(format!("arbitre-term-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("sh");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

fn run_script(reg: &Registry, w: &Presence, tag: &str, body: &str) -> Arc<Term> {
    let id = reg
        .open(&script(tag, body), "/tmp", 80, 24, w.clone())
        .unwrap();
    reg.get(&id).unwrap()
}

/// Parks a read of `from` for `wait`; returns what it was answered with and after how long.
fn park(t: &Term, from: u64, wait: Duration) -> (String, Option<&'static str>, Duration) {
    let (tx, rx) = std::sync::mpsc::channel();
    let start = Instant::now();
    t.park(
        from,
        wait,
        Box::new(move |o: Out| {
            let _ = tx.send(o);
        }),
    );
    let o = rx
        .recv_timeout(wait + Duration::from_secs(3))
        .expect("answered");
    (
        String::from_utf8_lossy(&o.data).into_owned(),
        o.ended,
        start.elapsed(),
    )
}

#[test]
fn a_parked_read_returns_when_output_arrives() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "arrive", "sleep 0.4; printf hi; sleep 5");
    let (data, ended, took) = park(&t, 0, Duration::from_millis(3000));
    assert_eq!((data.as_str(), ended), ("hi", None));
    assert!(took >= Duration::from_millis(300), "{took:?}");
    assert!(took <= Duration::from_millis(1500), "{took:?}");
    t.close();
}

#[test]
fn a_parked_read_expires_empty_when_silent() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "silent", "sleep 5");
    let (data, ended, took) = park(&t, 0, Duration::from_millis(300));
    assert_eq!((data.as_str(), ended), ("", None));
    assert!(took >= Duration::from_millis(250), "{took:?}");
    assert!(took <= Duration::from_millis(800), "{took:?}");
    t.close();
}

#[test]
fn a_parked_read_with_no_wait_returns_at_once() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "zero", "sleep 5");
    let (data, _, took) = park(&t, 0, Duration::ZERO);
    assert_eq!(data, "");
    assert!(took <= Duration::from_millis(100), "{took:?}");
    t.close();
}

#[test]
fn a_parked_read_with_output_pending_returns_at_once() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "pending", "printf ready; sleep 5");
    wait(&t, |o, _| o.contains("ready"));
    let (data, _, took) = park(&t, 0, Duration::from_millis(3000));
    assert_eq!(data, "ready");
    assert!(took <= Duration::from_millis(100), "{took:?}");
    t.close();
}

#[test]
fn a_parked_read_returns_at_the_end() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "end", "sleep 0.3");
    let (_, ended, took) = park(&t, 0, Duration::from_millis(3000));
    assert_eq!(ended, Some("exited"));
    assert!(took <= Duration::from_millis(1500), "{took:?}");
}

#[test]
fn a_second_park_answers_the_first_empty() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "second", "sleep 5");
    let (tx, rx) = std::sync::mpsc::channel();
    let start = Instant::now();
    t.park(
        0,
        Duration::from_secs(20),
        Box::new(move |o: Out| {
            let _ = tx.send(o.data);
        }),
    );
    let (_, _, _) = park(&t, 0, Duration::from_millis(200));
    let first = rx
        .recv_timeout(Duration::from_secs(1))
        .expect("first answered");
    assert_eq!(first, Vec::<u8>::new());
    assert!(start.elapsed() < Duration::from_secs(2));
    t.close();
}

#[test]
fn one_hundred_thousand_bytes_arrive_whole() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(
        &reg,
        &w,
        "whole",
        "stty raw -echo; printf ready; head -c 100000 | wc -c; sleep 5",
    );
    wait(&t, |o, _| o.contains("ready"));
    t.input(&vec![b'a'; 100_000]).unwrap();
    wait(&t, |o, _| o.contains("100000"));
    t.close();
}

#[test]
fn input_to_a_stalled_shell_fails_after_two_seconds() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(
        &reg,
        &w,
        "stalled",
        "stty raw -echo; printf ready; sleep 30",
    );
    wait(&t, |o, _| o.contains("ready"));
    let start = Instant::now();
    let e = t.input(&vec![b'a'; 1 << 20]).expect_err("never read");
    let took = start.elapsed();
    assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
    assert!(took >= Duration::from_millis(1800), "{took:?}");
    assert!(took <= Duration::from_millis(3000), "{took:?}");
    t.close();
}

/// True when `pid` is no child of this process any more (reaped). Looks without reaping
/// (`WNOWAIT`): a zombie stays a zombie and keeps this false.
fn reaped(pid: i32) -> bool {
    // SAFETY: an all-zero `siginfo_t` is valid; WNOHANG never blocks.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    // SAFETY: `info` is a valid local; `pid` names one process.
    let rc = unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, flags) };
    rc == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ECHILD)
}

fn reaped_within(pid: i32, d: Duration) -> bool {
    let until = Instant::now() + d;
    while Instant::now() < until {
        if reaped(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn a_shell_that_exits_on_its_own_is_reaped() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(&reg, &w, "exits", "printf bye");
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("exited"));
    assert!(
        reaped_within(t.pid, Duration::from_secs(2)),
        "zombie {}",
        t.pid
    );
}

#[test]
fn a_closed_shell_is_reaped() {
    let (reg, w) = (Registry::default(), window());
    let t = shell(&reg, &w);
    t.close();
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("closed"));
    assert!(
        reaped_within(t.pid, Duration::from_secs(2)),
        "zombie {}",
        t.pid
    );
}

#[test]
fn a_shell_that_ignores_hangup_is_killed_and_reaped() {
    let (reg, w) = (Registry::default(), window());
    let t = run_script(
        &reg,
        &w,
        "nohup",
        "trap '' HUP; printf ready; while :; do sleep 1; done",
    );
    wait(&t, |o, _| o.contains("ready"));
    t.close();
    assert_eq!(wait(&t, |_, e| e.is_some()).1, Some("closed"));
    assert!(
        reaped_within(t.pid, Duration::from_secs(2)),
        "zombie {}",
        t.pid
    );
}
