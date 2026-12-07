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
