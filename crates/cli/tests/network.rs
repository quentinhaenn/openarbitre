//! Observer self-test with a plain std client (ST-04 E-ST04-4; matrix US-4 rows 1-2).

mod support;

use std::io::{Read, Write};
use std::net::TcpStream;

use support::network::{Attempt, Mode, Observer};

/// Proxy address from the observer's `HTTPS_PROXY` (`http://host:port`).
fn proxy(o: &Observer) -> String {
    let (_, v) = o
        .env()
        .into_iter()
        .find(|(k, _)| k == "HTTPS_PROXY")
        .expect("HTTPS_PROXY set");
    v.into_string()
        .expect("UTF-8")
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_string()
}

/// Sends `CONNECT host:port`; returns the proxy's first reply line, empty if closed.
fn connect(o: &Observer, target: &str) -> String {
    let mut s = TcpStream::connect(proxy(o)).expect("proxy reachable");
    // One write: cut mode closes after the request line, so a later fragment would be reset.
    let request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n");
    s.write_all(request.as_bytes()).expect("send");
    let mut buf = [0u8; 64];
    let n = s.read(&mut buf).unwrap_or(0);
    String::from_utf8_lossy(&buf[..n])
        .lines()
        .next()
        .unwrap_or("")
        .to_string()
}

#[test]
fn env_points_every_client_at_the_proxy() {
    let o = Observer::start(Mode::Cut);
    let keys: Vec<_> = o.env().into_iter().map(|(k, _)| k).collect();
    for k in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
        "NO_PROXY",
        "no_proxy",
    ] {
        assert!(keys.iter().any(|x| x == k), "{k}");
    }
}

#[test]
fn cut_mode_records_and_refuses() {
    // Matrix US-4 row 2.
    let o = Observer::start(Mode::Cut);
    let reply = connect(&o, "relay.example:443");
    assert!(!reply.contains(" 200"), "refused: {reply:?}");
    assert_eq!(
        o.take(),
        [Attempt {
            host: "relay.example".into(),
            port: 443
        }]
    );
    assert!(o.take().is_empty(), "take drains");
}

#[test]
fn open_mode_records_and_forwards() {
    // Matrix US-4 row 1: a local listener stands for the destination.
    let dest = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = dest.local_addr().expect("addr").port();
    let o = Observer::start(Mode::Open);
    let reply = connect(&o, &format!("127.0.0.1:{port}"));
    assert!(reply.contains(" 200"), "forwarded: {reply:?}");
    assert_eq!(
        o.take(),
        [Attempt {
            host: "127.0.0.1".into(),
            port
        }]
    );
}

// ST-212: open mode stubs every outside target (RG-ST212-1..17). Red until the stub lands.

use std::io::ErrorKind;
use std::net::TcpListener;
use std::time::{Duration, Instant};

const STUB_200: &[u8] = b"HTTP/1.1 200 Connection Established\r\n\r\n";

fn request_to(o: &Observer, request: &str) -> TcpStream {
    let s = TcpStream::connect(proxy(o)).expect("proxy reachable");
    s.set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    (&s).write_all(request.as_bytes()).expect("send");
    s
}

fn connect_request(o: &Observer, target: &str) -> TcpStream {
    request_to(
        o,
        &format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n"),
    )
}

/// Reads to a clean EOF (`Ok(0)`); a timeout is a failure, never a pass (I-6).
fn read_until_eof(s: &mut TcpStream) -> Vec<u8> {
    let (mut all, mut buf) = (Vec::new(), [0u8; 256]);
    loop {
        match s.read(&mut buf) {
            Ok(0) => return all,
            Ok(n) => all.extend_from_slice(&buf[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                let why = if all.is_empty() {
                    "no reply within 2 s: the observer waits on an outside host"
                } else {
                    "stub kept the tunnel open"
                };
                panic!("{why} (read so far: {:?})", String::from_utf8_lossy(&all));
            }
            Err(e) => panic!("expected a clean EOF, got {e} (read so far: {all:?})"),
        }
    }
}

fn assert_stubbed(o: &Observer, target: &str, host: &str, port: u16) {
    let mut s = connect_request(o, target);
    assert_eq!(read_until_eof(&mut s), STUB_200, "stub reply for {target}");
    assert_eq!(
        o.take(),
        [Attempt {
            host: host.into(),
            port
        }],
        "{target}"
    );
}

fn accepted_within_2s(l: &TcpListener) -> bool {
    l.set_nonblocking(true).expect("nonblocking");
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(2) {
        if l.accept().is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn open_mode_stubs_a_name_that_cannot_resolve() {
    let o = Observer::start(Mode::Open);
    assert_stubbed(&o, "nowhere.invalid:443", "nowhere.invalid", 443);
}

#[test]
fn open_mode_stubs_an_unroutable_address() {
    let o = Observer::start(Mode::Open);
    assert_stubbed(&o, "192.0.2.1:443", "192.0.2.1", 443);
}

#[test]
fn open_mode_answers_plain_http_with_502() {
    let o = Observer::start(Mode::Open);
    let mut s = request_to(
        &o,
        "GET http://nowhere.invalid:8080/x HTTP/1.1\r\nHost: nowhere.invalid:8080\r\n\r\n",
    );
    let reply = String::from_utf8(read_until_eof(&mut s)).expect("UTF-8");
    assert_eq!(
        reply.lines().next(),
        Some("HTTP/1.1 502 Bad Gateway"),
        "{reply:?}"
    );
    assert!(reply.contains("Content-Length: 0"), "{reply:?}");
    assert!(reply.contains("Connection: close"), "{reply:?}");
    assert_eq!(
        o.take(),
        [Attempt {
            host: "nowhere.invalid".into(),
            port: 8080
        }]
    );
}

#[test]
fn open_mode_forwards_localhost() {
    for name in ["localhost", "LOCALHOST"] {
        let dest = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = dest.local_addr().expect("addr").port();
        let o = Observer::start(Mode::Open);
        let mut s = connect_request(&o, &format!("{name}:{port}"));
        let mut buf = [0u8; 39];
        s.read_exact(&mut buf)
            .expect("200 from the forwarding path");
        assert_eq!(&buf[..], STUB_200, "{name}");
        assert!(
            accepted_within_2s(&dest),
            "{name}: the local listener got no connection"
        );
        assert_eq!(
            o.take(),
            [Attempt {
                host: name.into(),
                port
            }]
        );
    }
}

#[test]
fn open_mode_loopback_forms() {
    let dest = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = dest.local_addr().expect("addr").port();
    let o = Observer::start(Mode::Open);
    let mut s = connect_request(&o, &format!("[::ffff:127.0.0.1]:{port}"));
    let mut buf = [0u8; 39];
    s.read_exact(&mut buf)
        .expect("200 from the forwarding path");
    assert!(
        accepted_within_2s(&dest),
        "mapped loopback must reach 127.0.0.1"
    );
    assert_eq!(
        o.take(),
        [Attempt {
            host: "::ffff:127.0.0.1".into(),
            port
        }]
    );
    for (target, host) in [
        ("[::ffff:8.8.8.8]:443", "::ffff:8.8.8.8"),
        ("0.0.0.0:443", "0.0.0.0"),
        ("2130706433:443", "2130706433"),
    ] {
        assert_stubbed(&o, target, host, 443);
    }
}

#[test]
fn stub_adds_no_attempt() {
    let o = Observer::start(Mode::Open);
    let mut a = connect_request(&o, "nowhere.invalid:443");
    assert_eq!(read_until_eof(&mut a), STUB_200);
    let mut b = connect_request(&o, "192.0.2.1:8443");
    assert_eq!(read_until_eof(&mut b), STUB_200);
    assert_eq!(
        o.take(),
        [
            Attempt {
                host: "nowhere.invalid".into(),
                port: 443
            },
            Attempt {
                host: "192.0.2.1".into(),
                port: 8443
            },
        ]
    );
}

#[test]
fn stub_closes_the_tunnel() {
    let o = Observer::start(Mode::Open);
    let mut s = TcpStream::connect(proxy(&o)).expect("proxy");
    s.set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    s.write_all(b"CONNECT nowhere.invalid:443 HTTP/1.1\r\nHost: nowhere.invalid:443\r\n\r\n")
        .expect("send");
    let mut head = [0u8; 39];
    s.read_exact(&mut head)
        .expect("a 200 first, else this passes on the old code");
    assert_eq!(&head[..], STUB_200);
    let _ = s.write_all(b"x");
    let mut buf = [0u8; 16];
    match s.read(&mut buf) {
        Ok(0) => {}
        Err(e) if matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::BrokenPipe) => {}
        other => panic!("stub kept the tunnel open or sent data: {other:?}"),
    }
}

#[test]
fn observer_api_is_unchanged() {
    let _: fn(Mode) -> Observer = Observer::start;
    let _: fn(&Observer) -> Vec<(std::ffi::OsString, std::ffi::OsString)> = Observer::env;
    let _: fn(&Observer) -> Vec<Attempt> = Observer::take;
    let a = Attempt {
        host: "h".into(),
        port: 1,
    };
    assert_eq!(a.clone(), a);
    let m = Mode::Open;
    let (c, d) = (m, m);
    assert!(c == d && Mode::Open != Mode::Cut, "{m:?}");
}

/// Any value but `1` stubs: re-runs the rule 1 test with the variable at `0` (no `set_var`, I-9).
#[test]
fn live_switch_other_values_stub() {
    let exe = std::env::current_exe().expect("test binary");
    for value in ["0", "true", "11", ""] {
        let out = std::process::Command::new(&exe)
            .args(["--exact", "open_mode_stubs_a_name_that_cannot_resolve"])
            .env("ANVIL_LIVE_NETWORK", value)
            .output()
            .expect("re-run");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && text.contains("1 passed"),
            "ANVIL_LIVE_NETWORK={value:?} must stub: {text}"
        );
    }
}

#[test]
#[ignore = "real network: needs ANVIL_LIVE_NETWORK=1 and internet (ST-212)"]
fn live_open_mode_reaches_the_real_network() {
    assert_eq!(
        std::env::var("ANVIL_LIVE_NETWORK").as_deref(),
        Ok("1"),
        "set ANVIL_LIVE_NETWORK=1 to run this test"
    );
    let o = Observer::start(Mode::Open);
    let mut s = connect_request(&o, "example.com:80");
    let mut head = [0u8; 39];
    s.read_exact(&mut head).expect("200");
    assert_eq!(&head[..], STUB_200);
    s.write_all(b"GET / HTTP/1.0\r\nHost: example.com\r\n\r\n")
        .expect("send");
    let mut buf = [0u8; 8];
    s.read_exact(&mut buf).expect("bytes from the real host");
    assert_eq!(&buf[..5], b"HTTP/");
}
