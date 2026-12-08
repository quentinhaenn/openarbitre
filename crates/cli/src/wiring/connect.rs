//! `gh auth login --web` as a child: its one-time code and URL, then the login obtained (ST-79).
//! Fixed argument vector, never a shell; no token read here (it stays in gh's store).

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use arbitre_prs::login_ok;
use serde_json::Value;

const LOGIN: [&str; 6] = [
    "auth",
    "login",
    "--hostname",
    "github.com",
    "--web",
    "--clipboard=false",
];
const STATUS: [&str; 4] = ["auth", "status", "--json", "hosts"];

/// A refusal id and its short reason.
pub type Why = (&'static str, String);

#[derive(Default)]
struct Inner {
    env: String,
    code: Option<String>,
    url: Option<String>,
    child: Option<Child>,
    result: Option<Result<String, Why>>,
}

/// What the UI polls.
pub struct Snapshot {
    pub env: String,
    pub code: Option<String>,
    pub url: Option<String>,
    pub running: bool,
    pub result: Option<Result<String, Why>>,
}

pub struct Connect {
    bin: String,
    run_ms: u64,
    code_ms: u64,
    inner: Arc<Mutex<Inner>>,
    /// The process-wide login (`new`): not killed when one module set is dropped.
    shared: bool,
}

/// One GitHub login per process: each server worker builds its own modules (serve/mod.rs).
static LOGIN_STATE: LazyLock<Arc<Mutex<Inner>>> = LazyLock::new(Arc::default);

impl Connect {
    /// `gh` from `PATH`: killed after 5 minutes, or 20 s without a code line.
    pub fn new() -> Self {
        Self {
            bin: "gh".into(),
            run_ms: 300_000,
            code_ms: 20_000,
            inner: LOGIN_STATE.clone(),
            shared: true,
        }
    }

    #[cfg(test)]
    pub fn with_bin(bin: &str, run_ms: u64, code_ms: u64) -> Self {
        Self {
            bin: bin.into(),
            run_ms,
            code_ms,
            inner: Arc::default(),
            shared: false,
        }
    }

    /// Launches the login for `env`; refuses while one runs.
    pub fn start(&self, env: &str) -> Result<(), Why> {
        let mut g = lock(&self.inner);
        if g.child.is_some() {
            return Err(("login_running", "a GitHub login is already running".into()));
        }
        let before = logins(&self.bin)?;
        let mut cmd = Command::new(&self.bin);
        cmd.args(LOGIN)
            .env("GH_PROMPT_DISABLED", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for v in ["GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN"] {
            cmd.env_remove(v);
        }
        let mut child = cmd.spawn().map_err(|_| gh_missing())?;
        let readers = vec![
            scan(child.stdout.take().expect("piped"), &self.inner),
            scan(child.stderr.take().expect("piped"), &self.inner),
        ];
        *g = Inner {
            env: env.into(),
            child: Some(child),
            ..Inner::default()
        };
        drop(g);
        let (inner, bin) = (self.inner.clone(), self.bin.clone());
        let (run, code) = (self.run_ms, self.code_ms);
        thread::spawn(move || watch(&inner, &bin, readers, &before, run, code));
        Ok(())
    }

    /// `(login, active)` of the github.com accounts gh holds on this machine.
    pub fn available(&self) -> Result<Vec<(String, bool)>, Why> {
        logins(&self.bin)
    }

    pub fn snapshot(&self) -> Snapshot {
        let g = lock(&self.inner);
        Snapshot {
            env: g.env.clone(),
            code: g.code.clone(),
            url: g.url.clone(),
            running: g.child.is_some(),
            result: g.result.clone(),
        }
    }
}

impl Drop for Connect {
    fn drop(&mut self) {
        // ponytail: the shared login outlives a module set; gh ends itself when its code expires.
        if self.shared {
            return;
        }
        if let Some(mut c) = lock(&self.inner).child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

fn lock(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn gh_missing() -> Why {
    ("login_gh_missing", "gh cannot be run".into())
}

/// `(login, active)` of every signed-in github.com account, from `gh auth status --json hosts`.
pub fn parse_logins(json: &str) -> Vec<(String, bool)> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    v["hosts"]["github.com"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|h| h["state"] == "success")
                .filter_map(|h| Some((h["login"].as_str()?.to_string(), h["active"] == true)))
                .collect()
        })
        .unwrap_or_default()
}

/// The account that appeared; on a re-login of a known account, the active one.
pub fn pick(before: &[(String, bool)], after: &[(String, bool)]) -> Option<String> {
    let new = after
        .iter()
        .find(|(l, _)| before.iter().all(|(b, _)| b != l));
    new.or_else(|| after.iter().find(|(_, active)| *active))
        .map(|(l, _)| l.clone())
}

/// The one-time code and the verification URL in one line of gh's output.
pub fn parse_line(line: &str) -> (Option<String>, Option<String>) {
    let mut code = None;
    let mut url = None;
    for t in line.split_whitespace() {
        if t.starts_with("https://github.com/") {
            url = Some(t.to_string());
        } else if t.len() == 9
            && t.as_bytes()[4] == b'-'
            && t.bytes()
                .enumerate()
                .all(|(i, b)| i == 4 || b.is_ascii_digit() || b.is_ascii_uppercase())
        {
            code = Some(t.to_string());
        }
    }
    (code, url)
}

fn logins(bin: &str) -> Result<Vec<(String, bool)>, Why> {
    let out = Command::new(bin)
        .args(STATUS)
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .output()
        .map_err(|_| gh_missing())?;
    Ok(parse_logins(&String::from_utf8_lossy(&out.stdout)))
}

fn scan(pipe: impl Read + Send + 'static, inner: &Arc<Mutex<Inner>>) -> JoinHandle<()> {
    let inner = inner.clone();
    thread::spawn(move || {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            let (code, url) = parse_line(&line);
            let mut g = lock(&inner);
            g.code = g.code.take().or(code);
            g.url = g.url.take().or(url);
        }
    })
}

fn watch(
    inner: &Mutex<Inner>,
    bin: &str,
    readers: Vec<JoinHandle<()>>,
    before: &[(String, bool)],
    run_ms: u64,
    code_ms: u64,
) {
    let t0 = Instant::now();
    let ok = loop {
        thread::sleep(Duration::from_millis(50));
        let mut g = lock(inner);
        let Some(child) = g.child.as_mut() else {
            return; // stopped with the server
        };
        if let Ok(Some(status)) = child.try_wait() {
            break status.success();
        }
        let spent = t0.elapsed();
        let why = if spent >= Duration::from_millis(run_ms) {
            Some(("login_timeout", "the login took too long".to_string()))
        } else if g.code.is_none() && spent >= Duration::from_millis(code_ms) {
            Some(("login_no_code", "gh printed no one-time code".to_string()))
        } else {
            None
        };
        if let Some(why) = why {
            if let Some(mut c) = g.child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            g.result = Some(Err(why));
            return;
        }
    };
    for r in readers {
        let _ = r.join();
    }
    let result = if ok {
        logins(bin).and_then(|after| match pick(before, &after) {
            Some(l) if login_ok(&l) => Ok(l),
            Some(_) => Err(("login_invalid", "gh reported an invalid login".into())),
            None => Err(("login_no_account", "no GitHub account appeared".into())),
        })
    } else {
        Err(("login_failed", "gh exited without signing in".into()))
    };
    if result.is_ok() {
        restore_active(bin, before);
    }
    let mut g = lock(inner);
    g.child = None;
    g.result = Some(result);
}

/// `gh auth login` makes the new account active machine-wide; puts the previous one back.
fn restore_active(bin: &str, before: &[(String, bool)]) {
    let Some((prev, _)) = before.iter().find(|(_, active)| *active) else {
        return;
    };
    let _ = Command::new(bin)
        .args(["auth", "switch", "--hostname", "github.com", "--user", prev])
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .output();
}

#[cfg(test)]
#[path = "connect_tests.rs"]
mod tests;
