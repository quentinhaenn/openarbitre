//! The GUI as a surface and the raw HTTP client of the `serve` tests (ST-35 plan P-4, P-5).
//! No HTTP dependency: a `TcpStream` lets a test forge `Host` and `Origin`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, ChildStdout, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::Env;
use crate::support::on;

/// A running `arbitre serve` on `env.store`, killed on drop.
pub struct Server {
    pub child: Child,
    pub port: u16,
    stderr: Arc<Mutex<String>>,
    _stdout: BufReader<ChildStdout>,
}

impl Server {
    /// `serve --port 0 <extra>`; waits for the `listening:` line.
    pub fn start(env: &Env, extra: &[&str]) -> Server {
        let mut args = vec!["serve", "--port", "0"];
        args.extend(extra);
        let mut c = on(&env.store, &env.vars, &args);
        let mut child = c
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn arbitre serve");
        let stderr = Arc::new(Mutex::new(String::new()));
        let mut err = child.stderr.take().expect("piped");
        let sink = Arc::clone(&stderr);
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = err.read(&mut buf) {
                if n == 0 {
                    break;
                }
                sink.lock()
                    .unwrap()
                    .push_str(&String::from_utf8_lossy(&buf[..n]));
            }
        });
        let mut out = BufReader::new(child.stdout.take().expect("piped"));
        let mut line = String::new();
        out.read_line(&mut line).expect("listening line");
        let port = line
            .trim()
            .strip_prefix("listening: http://127.0.0.1:")
            .unwrap_or_else(|| panic!("no listening line: {line:?}; stderr {:?}", stderr.lock()))
            .parse()
            .expect("port");
        Server {
            child,
            port,
            stderr,
            _stdout: out,
        }
    }

    /// Everything written to standard error so far.
    pub fn stderr(&self) -> String {
        self.stderr.lock().unwrap().clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Debug)]
pub struct Resp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Resp {
    pub fn header(&self, name: &str) -> Option<&str> {
        let h = self.headers.iter();
        h.filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
            .next()
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_else(|e| panic!("{e}: {:?}", self.body))
    }
}

/// Sends `raw` as is and reads to the end of the connection.
pub fn raw(port: u16, raw: &str) -> Resp {
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let _ = s.write_all(raw.as_bytes());
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    parse(&buf)
}

fn parse(buf: &[u8]) -> Resp {
    let text = String::from_utf8_lossy(buf);
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let mut lines = head.lines();
    let status = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse().ok())
        .unwrap_or_else(|| panic!("bad status line in {text:?}"));
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect();
    let chunked = headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("transfer-encoding") && v.eq_ignore_ascii_case("chunked")
    });
    let body = if chunked {
        dechunk(body)
    } else {
        body.to_string()
    };
    Resp {
        status,
        headers,
        body,
    }
}

/// A `Transfer-Encoding: chunked` body joined back (the server chunks bodies of 32 KiB or more).
fn dechunk(mut rest: &str) -> String {
    let mut out = String::new();
    while let Some((size, tail)) = rest.split_once("\r\n") {
        let n = usize::from_str_radix(size.split(';').next().unwrap_or("").trim(), 16)
            .unwrap_or_else(|_| panic!("bad chunk size {size:?}"));
        if n == 0 {
            break;
        }
        out.push_str(&tail[..n]);
        rest = tail[n..].strip_prefix("\r\n").unwrap_or(&tail[n..]);
    }
    out
}

/// `method path` with exactly `headers` (a test forges `Host`/`Origin`) and `body`.
pub fn send(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Resp {
    let mut r = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    for (k, v) in headers {
        r.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body.is_empty() {
        r.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    r.push_str("\r\n");
    r.push_str(body);
    raw(port, &r)
}

/// The headers of the page itself: own `Host`, and own `Origin` when `write`.
pub fn own(port: u16, write: bool) -> Vec<(String, String)> {
    // A browser always sends `Sec-Fetch-Site`; without the window secret the page is `LocalCli` (ST-140).
    let mut h = vec![
        ("Host".to_string(), format!("localhost:{port}")),
        ("Sec-Fetch-Site".to_string(), "same-origin".to_string()),
    ];
    if write {
        h.push(("Origin".to_string(), format!("http://localhost:{port}")));
    }
    h
}

/// A request from the own page.
pub fn page(port: u16, method: &str, path: &str, body: &str) -> Resp {
    let h = own(port, method == "POST");
    let h: Vec<(&str, &str)> = h.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    send(port, method, path, &h, body)
}

/// The GUI surface: one `serve` per call (plan P-4). `ponytail:` one server per store path
/// if the conformance run outgrows its timeout.
pub struct Gui;

fn encode_query(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn catalogue(s: &Server) -> Vec<serde_json::Value> {
    let d = page(s.port, "GET", "/api/actions", "").json();
    d["data"]["actions"].as_array().expect("actions").clone()
}

impl super::Surface for Gui {
    fn name(&self) -> &str {
        "gui"
    }

    fn pilot(&self) -> bool {
        true
    }

    fn actions(&self, env: &Env) -> std::collections::BTreeSet<String> {
        let s = Server::start(env, &[]);
        let names = catalogue(&s)
            .into_iter()
            .map(|a| a["name"].as_str().expect("name").to_string());
        names.collect()
    }

    fn call(&self, env: &Env, action: &str, input: &serde_json::Value) -> super::Called {
        let s = Server::start(env, &[]);
        let mutating = catalogue(&s)
            .iter()
            .find(|a| a["name"] == action)
            .is_some_and(|a| a["mutating"] == true);
        let body = input.to_string();
        let r = if mutating {
            page(s.port, "POST", &format!("/api/{action}"), &body)
        } else {
            let q = encode_query(&body);
            page(s.port, "GET", &format!("/api/{action}?input={q}"), "")
        };
        let doc = r.json();
        let code = doc["error"]["code"].as_u64().unwrap_or(0);
        super::Called {
            code: u8::try_from(code).expect("exit code"),
            doc,
        }
    }
}
