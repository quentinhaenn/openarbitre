//! The assistant surface: `arbitre mcp` over a pipe (ST-07 T-7; plan P-13).

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value as Json, json};

use super::{Called, Env, Surface};
use crate::support::on;

/// A server child on a pipe; killed after `BOUND` whatever happens (a hang fails the test).
pub struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    out: BufReader<ChildStdout>,
    next: u64,
    _done: mpsc::Sender<()>,
}

const BOUND: Duration = Duration::from_secs(10);

impl Client {
    /// Spawns `arbitre mcp` on `c` (built by `support::on(.., &["mcp"])` or `cmd`).
    pub fn spawn(c: &mut Command) -> Client {
        let mut child = c
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn arbitre mcp");
        let (done, rx) = mpsc::channel::<()>();
        let pid = child.id().to_string();
        thread::spawn(move || {
            if rx.recv_timeout(BOUND) == Err(mpsc::RecvTimeoutError::Timeout) {
                let _ = Command::new("kill").args(["-9", &pid]).status();
            }
        });
        Client {
            stdin: child.stdin.take(),
            out: BufReader::new(child.stdout.take().expect("piped")),
            child,
            next: 1,
            _done: done,
        }
    }

    /// Spawns on `env` and completes the handshake.
    pub fn start(env: &Env) -> Client {
        let mut c = Client::spawn(&mut on(&env.store, &env.vars, &["mcp"]));
        c.handshake();
        c
    }

    pub fn handshake(&mut self) {
        let r = self.rpc("initialize", json!({"protocolVersion": "2025-06-18"}));
        assert_eq!(r["result"]["serverInfo"]["name"], "arbitre", "{r}");
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    }

    /// Writes one frame without waiting for the answer.
    pub fn send(&mut self, m: &Json) {
        self.send_raw(&m.to_string());
    }

    pub fn send_raw(&mut self, line: &str) {
        let w = self.stdin.as_mut().expect("stdin open");
        writeln!(w, "{line}")
            .and_then(|()| w.flush())
            .expect("write frame");
    }

    /// Next stdout line, parsed: every line is one JSON-RPC message (R-6).
    pub fn recv(&mut self) -> Json {
        let mut line = String::new();
        let n = self.out.read_line(&mut line).expect("read stdout");
        assert!(n > 0, "server closed stdout (hang or crash)");
        let m: Json = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line:?}"));
        assert_eq!(m["jsonrpc"], "2.0", "{line}");
        m
    }

    /// A request without waiting; returns its id.
    pub fn request(&mut self, method: &str, params: Json) -> u64 {
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        id
    }

    pub fn rpc(&mut self, method: &str, params: Json) -> Json {
        let id = self.request(method, params);
        let r = self.recv();
        assert_eq!(r["id"], id, "{r}");
        r
    }

    /// `tools/call` result (`isError`, `structuredContent` = result document).
    pub fn call(&mut self, tool: &str, args: Json) -> Json {
        let r = self.rpc("tools/call", json!({"name": tool, "arguments": args}));
        assert!(r.get("error").is_none(), "{r}");
        r["result"].clone()
    }

    /// Sorted tool names of `tools/list`.
    pub fn tools(&mut self) -> Vec<String> {
        let r = self.rpc("tools/list", json!({}));
        let mut v: Vec<String> = r["result"]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("{r}"))
            .iter()
            .map(|t| t["name"].as_str().expect("name").to_string())
            .collect();
        v.sort();
        v
    }

    /// Closes stdin, waits: `(exit code, rest of stdout, stderr)`.
    pub fn close(mut self) -> (i32, String, String) {
        drop(self.stdin.take());
        let mut rest = String::new();
        std::io::Read::read_to_string(&mut self.out, &mut rest).expect("stdout");
        let mut err = String::new();
        std::io::Read::read_to_string(&mut self.child.stderr.take().expect("piped"), &mut err)
            .expect("stderr");
        let code = self.child.wait().expect("wait").code().expect("exit code");
        (code, rest, err)
    }
}

pub struct Mcp;

impl Surface for Mcp {
    fn name(&self) -> &str {
        "mcp"
    }

    /// `tools/list`, names mapped back (`_` to `.`).
    fn actions(&self, env: &Env) -> BTreeSet<String> {
        let mut c = Client::start(env);
        let names = c.tools().into_iter().map(|t| t.replace('_', ".")).collect();
        let (code, rest, err) = c.close();
        assert_eq!((code, rest.as_str()), (0, ""), "{err}");
        names
    }

    fn call(&self, env: &Env, action: &str, input: &Json) -> Called {
        let mut c = Client::start(env);
        let r = c.call(&action.replace('.', "_"), input.clone());
        let (code, rest, err) = c.close();
        assert_eq!((code, rest.as_str()), (0, ""), "{err}");
        let doc = r["structuredContent"].clone();
        let code = doc["error"]["code"].as_u64().unwrap_or(0);
        Called {
            code: u8::try_from(code).expect("code"),
            doc,
        }
    }
}
