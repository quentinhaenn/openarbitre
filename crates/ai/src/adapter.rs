//! The `Ai` port by one `curl` process per call (ST-30 RG-ST30-4, 7; `.ctdd/stories/ST-30/02_specs.md`).

use crate::consent::{create_private, permitted, read_consent, read_settings};
use crate::provider::{DEFAULT_PORT, Provider};
use crate::wire::{answer, body, config, exit, status, valid_key};
use arbitre_core::{Ai, AiError, LocalBoxFuture, Value};
use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Variables the child may see (RG-ST30-7); the other vendors' keys are not among them.
pub const ENV_ALLOW: &[&str] = &[
    "PATH",
    "HOME",
    "LANG",
    "HTTP_PROXY",
    "http_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "CURL_CA_BUNDLE",
];
const MAX_OUT: usize = 1 << 20;
const MAX_MS: u64 = 300_000;
const GRACE: Duration = Duration::from_secs(2);

/// Settings and consent are read from `dir` at every call; `None` means no device directory.
pub struct Adapter {
    dir: Option<PathBuf>,
    curl: OsString,
    base_override: Option<String>,
}

impl Adapter {
    /// `/usr/bin/curl` if it exists, else `curl` from `PATH` (F-23).
    pub fn new(dir: Option<PathBuf>) -> Adapter {
        let fixed = Path::new("/usr/bin/curl");
        Adapter {
            dir,
            curl: if fixed.exists() {
                fixed.into()
            } else {
                "curl".into()
            },
            base_override: None,
        }
    }

    /// Another program in place of `curl` (tests only: the caller gates it on `test-actions`).
    pub fn with_curl(mut self, curl: impl Into<OsString>) -> Adapter {
        self.curl = curl.into();
        self
    }

    /// Another base (`https://host`) for the remote providers (tests only, as `with_curl`).
    pub fn with_base(mut self, base: impl Into<String>) -> Adapter {
        self.base_override = Some(base.into());
        self
    }

    /// The program that will be run, for `ai use` to print.
    pub fn curl(&self) -> &OsStr {
        &self.curl
    }

    fn call(&self, req: &Value, timeout_ms: u64) -> Result<Value, AiError> {
        let dir = self.dir.as_deref().ok_or(AiError::NotConfigured)?;
        let settings = read_settings(dir);
        let provider = permitted(settings.as_ref(), read_consent(dir).as_ref())?;
        let settings = settings.ok_or(AiError::NotConfigured)?;
        let payload = body(provider, &settings.model, req)?;
        let key = provider
            .key_var()
            .map(|v| {
                std::env::var(v)
                    .ok()
                    .filter(|k| valid_key(k))
                    .ok_or(AiError::NotConfigured)
            })
            .transpose()?;
        let url = match (&self.base_override, provider.remote()) {
            (Some(b), true) => format!("{b}{}", provider.path()),
            _ => provider.url(settings.port.unwrap_or(DEFAULT_PORT)),
        };
        // Whole seconds, at least 1: curl's `--max-time 0` means no limit.
        let secs = timeout_ms.clamp(1, MAX_MS).div_ceil(1000);
        let file = BodyFile::create(dir, &payload)?;
        let cfg = config(provider, &url, key.as_deref(), &file.path_str()?)?;
        let raw = self.run(provider, secs, cfg)?;
        let (text, code) = raw.rsplit_once('\n').ok_or(AiError::Unreachable)?;
        status(code.trim().parse().map_err(|_| AiError::Unreachable)?)?;
        answer(provider, text)
    }

    // ponytail: secret transport through a child process, `curl` found at /usr/bin then PATH;
    // ureq via a foundation amendment if ST-19 needs a client (docs/decisions/ST-30-ai.md).
    fn run(&self, provider: Provider, secs: u64, cfg: String) -> Result<String, AiError> {
        let mut cmd = Command::new(&self.curl);
        cmd.args(["-q", "--silent", "--write-out", "\n%{http_code}"])
            .arg("--max-time")
            .arg(secs.to_string());
        if provider.remote() {
            cmd.args(["--proto", "=https", "--proto-redir", "=https"]);
        } else {
            cmd.args([
                "--proto",
                "=http",
                "--proto-redir",
                "=http",
                "--noproxy",
                "*",
            ]);
        }
        cmd.args(["--config", "-"]).env_clear();
        for name in ENV_ALLOW {
            if let Some(v) = std::env::var_os(name) {
                cmd.env(name, v);
            }
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let start = Instant::now();
        let mut child = cmd.spawn().map_err(|_| AiError::Unreachable)?;
        let mut stdin = child.stdin.take().ok_or(AiError::Unreachable)?;
        let mut stdout = child.stdout.take().ok_or(AiError::Unreachable)?;
        let writer = std::thread::spawn(move || stdin.write_all(cfg.as_bytes()));
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let r = (&mut stdout).take(MAX_OUT as u64 + 1).read_to_end(&mut buf);
            let _ = tx.send(r.map(|_| buf));
        });
        let deadline = start + Duration::from_secs(secs) + GRACE;
        let left = |now: Instant| deadline.saturating_duration_since(now);
        let out = match rx.recv_timeout(left(Instant::now())) {
            Ok(Ok(b)) if b.len() <= MAX_OUT => b,
            Err(mpsc::RecvTimeoutError::Timeout) => return Err(kill(&mut child, AiError::Timeout)),
            _ => return Err(kill(&mut child, AiError::Unreachable)),
        };
        let code = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s.code(),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(5))
                }
                Ok(None) => return Err(kill(&mut child, AiError::Timeout)),
                Err(_) => return Err(kill(&mut child, AiError::Unreachable)),
            }
        };
        match code {
            Some(0) => {}
            Some(c) => return Err(exit(c)),
            None => return Err(AiError::Unreachable),
        }
        if !matches!(writer.join(), Ok(Ok(()))) {
            return Err(AiError::Unreachable);
        }
        String::from_utf8(out).map_err(|_| AiError::Unreachable)
    }
}

fn kill(child: &mut Child, e: AiError) -> AiError {
    let _ = child.kill();
    let _ = child.wait();
    e
}

impl Ai for Adapter {
    /// Blocks inside the future: it is complete on its first poll, as the `Forge` adapter's are.
    fn complete<'a>(
        &'a self,
        request: &'a Value,
        timeout_ms: u64,
    ) -> LocalBoxFuture<'a, Result<Value, AiError>> {
        Box::pin(async move { self.call(request, timeout_ms) })
    }
}

/// The request body on disk (0600, `O_EXCL`), removed when dropped: every exit path.
struct BodyFile(PathBuf);

impl BodyFile {
    fn create(dir: &Path, payload: &str) -> Result<BodyFile, AiError> {
        static N: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!(
            ".body-{:x}-{:x}-{:x}.json",
            std::process::id(),
            nanos,
            N.fetch_add(1, Ordering::Relaxed)
        );
        let path = dir.join(name);
        let mut f = create_private(&path).map_err(|_| AiError::Unreachable)?;
        let file = BodyFile(path);
        f.write_all(payload.as_bytes())
            .map_err(|_| AiError::Unreachable)?;
        Ok(file)
    }

    fn path_str(&self) -> Result<String, AiError> {
        self.0
            .to_str()
            .map(str::to_string)
            .ok_or(AiError::Unreachable)
    }
}

impl Drop for BodyFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
