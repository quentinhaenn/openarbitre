//! `Forge` by the GitHub CLI: read-only `gh api`, fixed argument vector, never a shell
//! (ST-34 RG-ST34-5.4, D-8).

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anvil_core::{Forge, ForgeKind, ForgeObject, ForgeState, LocalBoxFuture, PortError};
use serde_json::Value;

/// GitHub through `gh`.
pub struct Gh {
    bin: String,
    timeout: Duration,
}

impl Gh {
    /// `gh` from `PATH`, killed after `timeout_ms`.
    pub fn new(timeout_ms: u64) -> Self {
        Self::with_bin("gh", timeout_ms)
    }

    /// Another executable (tests).
    pub fn with_bin(bin: &str, timeout_ms: u64) -> Self {
        Self {
            bin: bin.into(),
            timeout: Duration::from_millis(timeout_ms),
        }
    }
}

fn failed<T>(why: impl Into<String>) -> Result<T, PortError> {
    Err(PortError::Failed(why.into()))
}

fn segment_ok(s: &str) -> bool {
    !matches!(s, "" | "." | "..")
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn number_ok(n: &str) -> bool {
    !n.starts_with('0') && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
}

/// `(owner, repo, number)` of an `owner/repo#n` locator; `None` outside the ST-33 grammar.
pub fn pr_locator(locator: &str) -> Option<(&str, &str, u64)> {
    let (repo, n) = locator.split_once('#')?;
    let (o, r) = repo.split_once('/')?;
    if !(segment_ok(o) && segment_ok(r) && number_ok(n)) {
        return None;
    }
    Some((o, r, n.parse().ok()?))
}

/// `owner/repo#n` of a GitHub pull request URL (its tabs, query and fragment dropped); `None` for
/// anything else.
pub fn locator_of_url(url: &str) -> Option<String> {
    let path = url.strip_prefix("https://github.com/")?;
    let path = path.split(['?', '#']).next()?;
    let mut parts = path.split('/');
    let (o, r) = (parts.next()?, parts.next()?);
    if parts.next()? != "pull" {
        return None;
    }
    let locator = format!("{o}/{r}#{}", parts.next()?);
    pr_locator(&locator).is_some().then_some(locator)
}

/// The `gh` arguments reading `locator`; refuses a locator outside the ST-33 grammar
/// (`..`, space, shell characters) before anything runs.
pub fn argv(kind: ForgeKind, locator: &str) -> Result<Vec<String>, PortError> {
    let path = match kind {
        ForgeKind::Review => {
            pr_locator(locator).map(|(o, r, n)| format!("repos/{o}/{r}/pulls/{n}"))
        }
        ForgeKind::CiRun => match locator.split('/').collect::<Vec<_>>()[..] {
            [o, r, "runs", n] if segment_ok(o) && segment_ok(r) && number_ok(n) => {
                Some(format!("repos/{o}/{r}/actions/runs/{n}"))
            }
            _ => None,
        },
    };
    match path {
        Some(p) => Ok(vec!["api".into(), p]),
        None => failed(format!("invalid locator {locator:?}")),
    }
}

/// FNV-1a of `updated_at`: changes whenever the object does.
fn version(v: &Value) -> u64 {
    let t = v["updated_at"].as_str().unwrap_or_default();
    t.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The object a `gh api` response describes.
pub fn parse(kind: ForgeKind, body: &str) -> Result<ForgeObject, PortError> {
    let v: Value = serde_json::from_str(body).or_else(|_| failed("unparsable answer"))?;
    let text = |p: &Value| p.as_str().map(String::from);
    match kind {
        ForgeKind::Review => {
            let state = match (v["state"].as_str(), v["merged"].as_bool()) {
                (Some("open"), _) => ForgeState::Open,
                (Some("closed"), Some(true)) => ForgeState::Merged,
                (Some("closed"), _) => ForgeState::Closed,
                _ => return failed("unparsable pull request"),
            };
            Ok(ForgeObject {
                state,
                version: version(&v),
                head: text(&v["head"]["sha"]),
                base: text(&v["base"]["ref"]).filter(|b| !b.is_empty()),
                passed: false,
            })
        }
        ForgeKind::CiRun => {
            let Some(status) = v["status"].as_str() else {
                return failed("unparsable run");
            };
            let done = status == "completed";
            Ok(ForgeObject {
                state: if done {
                    ForgeState::Closed
                } else {
                    ForgeState::Open
                },
                version: version(&v),
                head: text(&v["head_sha"]),
                base: None,
                passed: done && v["conclusion"].as_str() == Some("success"),
            })
        }
    }
}

fn drain(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut s = String::new();
        let _ = pipe.read_to_string(&mut s);
        s
    })
}

/// Maps a failed `gh` to a port error: 404 `NotFound`, quota `Failed("rate limit: ...")`.
pub(crate) fn exit_error(stderr: &str, code: Option<i32>) -> PortError {
    let msg = stderr.trim();
    let low = msg.to_lowercase();
    if low.contains("404") || low.contains("not found") {
        PortError::NotFound
    } else if low.contains("rate limit") || low.contains("429") {
        PortError::Failed(format!("rate limit: {msg}"))
    } else if msg.is_empty() {
        PortError::Failed(format!("gh exited with {code:?}"))
    } else {
        PortError::Failed(msg.into())
    }
}

/// Which account a `gh` child acts as (ST-53 RG-ST53-5.1).
pub enum Auth<'a> {
    /// The machine's own sign-in (ST-34 reads).
    Ambient,
    /// No token variable at all: for `gh auth token`.
    Bare,
    /// This token only, as `GH_TOKEN`; the other token variables are removed.
    Token(&'a str),
}

/// What tells `gh` another account or another host than the one Anvil chose.
pub const ACCOUNT_VARS: [&str; 5] = [
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GH_ENTERPRISE_TOKEN",
    "GITHUB_ENTERPRISE_TOKEN",
    "GH_HOST",
];

impl Gh {
    /// Stdout of `gh args`; the child lives only for the call and is killed at the timeout.
    fn run(&self, args: &[String]) -> Result<String, PortError> {
        self.run_as(args, &Auth::Ambient)
    }

    pub fn run_as(&self, args: &[String], auth: &Auth) -> Result<String, PortError> {
        let mut cmd = Command::new(&self.bin);
        cmd.args(args)
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1");
        if !matches!(auth, Auth::Ambient) {
            for v in ACCOUNT_VARS {
                cmd.env_remove(v);
            }
        }
        if let Auth::Token(t) = auth {
            cmd.env("GH_TOKEN", t);
        }
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| PortError::Unreachable)?;
        let out = drain(child.stdout.take().expect("piped"));
        let err = drain(child.stderr.take().expect("piped"));
        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return failed(format!("timeout after {} ms", self.timeout.as_millis()));
                }
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(e) => return failed(e.to_string()),
            }
        };
        let (out, err) = (
            out.join().unwrap_or_default(),
            err.join().unwrap_or_default(),
        );
        if status.success() {
            Ok(out)
        } else {
            Err(exit_error(&err, status.code()))
        }
    }
}

impl Forge for Gh {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        let r = argv(kind, locator)
            .and_then(|a| self.run(&a))
            .and_then(|body| parse(kind, &body));
        Box::pin(async move { r })
    }
}

/// GitHub through `gh`, reading as one account only (ST-148 RG-148-1).
pub struct AccountForge {
    gh: Gh,
    token: String,
}

impl AccountForge {
    /// `gh` from `PATH`, acting with `token`.
    pub fn new(timeout_ms: u64, token: &str) -> Self {
        Self::with_bin("gh", timeout_ms, token)
    }

    /// Another executable (tests).
    pub fn with_bin(bin: &str, timeout_ms: u64, token: &str) -> Self {
        Self {
            gh: Gh::with_bin(bin, timeout_ms),
            token: token.into(),
        }
    }
}

impl Forge for AccountForge {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        let r = argv(kind, locator)
            .and_then(|a| self.gh.run_as(&a, &Auth::Token(&self.token)))
            .and_then(|body| parse(kind, &body));
        Box::pin(async move { r })
    }
}
