//! HTTPS through the `curl` executable (RG-ST10-6, arbitration A-3). The decisions behind each
//! flag are in `.ctdd/stories/ST-10/02_specs.md`; the cases in `crates/cli/tests/calendar.rs`.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Method {
    #[default]
    Get,
    Post,
    Patch,
    Delete,
}

/// One HTTPS request. A secret (`bearer`, a form value, a body) travels on curl's stdin, never in argv.
#[derive(Default)]
pub struct Request<'a> {
    pub url: String,
    pub method: Method,
    pub bearer: Option<&'a str>,
    /// Form-encoded body (token endpoint).
    pub form: Vec<(&'a str, &'a str)>,
    /// JSON body with `Content-Type: application/json`; refused with `Get` or a `form`.
    pub json: Option<String>,
    /// Extra headers, e.g. `If-Match`.
    pub headers: Vec<(&'a str, &'a str)>,
    pub timeout_ms: u64,
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// No answer (the text never carries curl's own output).
    Unreachable(String),
    /// A value the config grammar cannot carry safely; nothing was sent.
    Refused,
}

pub trait Transport: Send + Sync {
    fn send(&self, r: &Request<'_>) -> Result<Response, TransportError>;
}

pub struct Curl {
    bin: OsString,
}

impl Curl {
    /// `/usr/bin/curl` on macOS (never a `PATH` lookup: it would receive the secrets), else
    /// `curl`; `ARBITRE_CURL` replaces it under `test-actions` only.
    pub fn system() -> Self {
        Self {
            bin: resolve(
                std::env::var_os("ARBITRE_CURL"),
                cfg!(feature = "test-actions"),
            ),
        }
    }

    pub fn with_bin(bin: impl Into<OsString>) -> Self {
        Self { bin: bin.into() }
    }
}

fn resolve(over: Option<OsString>, allowed: bool) -> OsString {
    match over {
        Some(b) if allowed => b,
        _ if cfg!(target_os = "macos") => "/usr/bin/curl".into(),
        _ => "curl".into(),
    }
}

/// Percent-encoding of everything but the unreserved characters.
pub fn pct(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Value of a config line: inside double quotes only `\` and `"` need an escape; a control
/// character (a newline would end the line and start another option) is refused.
fn quote(v: &str) -> Result<String, TransportError> {
    if v.chars().any(char::is_control) {
        return Err(TransportError::Refused);
    }
    Ok(v.replace('\\', "\\\\").replace('"', "\\\""))
}

/// curl config read from stdin: `url`, `request`, `header` and `data` lines.
fn config(r: &Request<'_>) -> Result<String, TransportError> {
    let mut c = format!("url = \"{}\"\n", quote(&r.url)?);
    match r.method {
        Method::Get => {}
        Method::Post => c += "request = \"POST\"\n",
        Method::Patch => c += "request = \"PATCH\"\n",
        Method::Delete => c += "request = \"DELETE\"\n",
    }
    if let Some(t) = r.bearer {
        c += &format!("header = \"Authorization: Bearer {}\"\n", quote(t)?);
    }
    for (k, v) in &r.headers {
        if k.is_empty() || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(TransportError::Refused);
        }
        c += &format!("header = \"{k}: {}\"\n", quote(v)?);
    }
    if let Some(j) = &r.json {
        if r.method == Method::Get || !r.form.is_empty() {
            return Err(TransportError::Refused);
        }
        // `data-raw`: a leading `@` is not read as a file name.
        c += "header = \"Content-Type: application/json\"\n";
        c += &format!("data-raw = \"{}\"\n", quote(j)?);
    }
    if !r.form.is_empty() {
        let mut pairs = Vec::new();
        for (k, v) in &r.form {
            quote(k)?;
            quote(v)?;
            pairs.push(format!("{}={}", pct(k), pct(v)));
        }
        c += &format!("data = \"{}\"\n", pairs.join("&"));
    }
    Ok(c)
}

impl Transport for Curl {
    fn send(&self, r: &Request<'_>) -> Result<Response, TransportError> {
        let config = config(r)?;
        let unreachable = |m: &str| TransportError::Unreachable(m.into());
        let mut cmd = Command::new(&self.bin);
        // `-q` first: otherwise `~/.curlrc` is read.
        cmd.args([
            "-q",
            "--silent",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
        ])
        .args(["--max-redirs", "0", "--tlsv1.2", "--connect-timeout", "5"])
        .args([
            "--max-time",
            &format!("{:.3}", r.timeout_ms as f64 / 1000.0),
        ])
        .args(["-w", "\n%{http_code}", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // curl echoes the offending config line in some errors: stderr is never read.
        .stderr(Stdio::null());
        for (k, _) in std::env::vars_os() {
            let k = k.to_string_lossy();
            if k.starts_with("CURL_") || k.starts_with("SSL_CERT_") {
                cmd.env_remove(&*k);
            }
        }
        let mut child = cmd.spawn().map_err(|e| {
            unreachable(&match e.kind() {
                std::io::ErrorKind::NotFound => {
                    format!("curl not found at {}", self.bin.to_string_lossy())
                }
                _ => "curl could not start".into(),
            })
        })?;
        // A write error means curl already exited; its status says why.
        let _ = child
            .stdin
            .take()
            .map(|mut i| i.write_all(config.as_bytes()));
        let mut out = child.stdout.take().expect("piped stdout");
        let reader = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = out.read_to_end(&mut buf);
            buf
        });
        let limit = Instant::now() + Duration::from_millis(r.timeout_ms) + Duration::from_secs(2);
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if Instant::now() < limit => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(unreachable("curl timed out"));
                }
            }
        };
        let stdout = reader.join().unwrap_or_default();
        match status.code() {
            Some(0) => {}
            Some(n) => return Err(TransportError::Unreachable(format!("curl exited with {n}"))),
            None => return Err(unreachable("curl was killed")),
        }
        let text = String::from_utf8_lossy(&stdout);
        let (body, code) = text
            .rsplit_once('\n')
            .ok_or_else(|| unreachable("curl output"))?;
        let status = code
            .trim()
            .parse()
            .map_err(|_| unreachable("curl status"))?;
        Ok(Response {
            status,
            body: body.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_45d_the_override_counts_only_in_a_test_build() {
        let fake = Some(OsString::from("/tmp/fake-curl"));
        assert_eq!(resolve(fake.clone(), true), "/tmp/fake-curl");
        let shipped = resolve(fake, false);
        assert_ne!(shipped, "/tmp/fake-curl");
        assert_eq!(
            shipped,
            if cfg!(target_os = "macos") {
                "/usr/bin/curl"
            } else {
                "curl"
            }
        );
        assert_eq!(resolve(None, true), shipped);
    }

    #[test]
    fn pct_keeps_unreserved_and_encodes_the_rest() {
        assert_eq!(pct("a-b_c.d~E9"), "a-b_c.d~E9");
        assert_eq!(pct("a b&c=d+/:\""), "a%20b%26c%3Dd%2B%2F%3A%22");
    }

    fn write<'a>(
        method: Method,
        json: Option<&str>,
        headers: Vec<(&'a str, &'a str)>,
    ) -> Request<'a> {
        Request {
            url: "https://www.googleapis.com/x".into(),
            method,
            bearer: Some("tok"),
            json: json.map(Into::into),
            headers,
            ..Default::default()
        }
    }

    #[test]
    fn a_patch_carries_verb_header_and_json_body() {
        let r = write(
            Method::Patch,
            Some(r#"{"summary":"a \"b\""}"#),
            vec![("If-Match", "\"etag1\"")],
        );
        assert_eq!(
            config(&r).unwrap(),
            "url = \"https://www.googleapis.com/x\"\nrequest = \"PATCH\"\n\
header = \"Authorization: Bearer tok\"\nheader = \"If-Match: \\\"etag1\\\"\"\n\
header = \"Content-Type: application/json\"\n\
data-raw = \"{\\\"summary\\\":\\\"a \\\\\\\"b\\\\\\\"\\\"}\"\n"
        );
    }

    #[test]
    fn a_delete_has_the_verb_and_no_body() {
        let c = config(&write(Method::Delete, None, vec![])).unwrap();
        assert!(c.contains("request = \"DELETE\"\n"), "{c}");
        assert!(!c.contains("data") && !c.contains("Content-Type"), "{c}");
        let c = config(&write(Method::Get, None, vec![])).unwrap();
        assert!(!c.contains("request"), "{c}");
    }

    #[test]
    fn a_body_or_header_the_grammar_cannot_carry_is_refused() {
        let bad = [
            write(Method::Patch, Some("{\"a\":\"x\ny\"}"), vec![]),
            write(Method::Get, Some("{}"), vec![]),
            write(Method::Patch, None, vec![("If-Match", "a\nurl = x")]),
            write(Method::Patch, None, vec![("X: y", "1")]),
            write(Method::Patch, None, vec![("", "1")]),
        ];
        for r in &bad {
            assert_eq!(config(r), Err(TransportError::Refused));
        }
        let mut both = write(Method::Post, Some("{}"), vec![]);
        both.form = vec![("a", "b")];
        assert_eq!(config(&both), Err(TransportError::Refused));
    }

    #[test]
    fn config_escapes_quotes_and_backslashes_and_refuses_control_characters() {
        let req = |bearer| Request {
            url: "https://www.googleapis.com/x".into(),
            bearer,
            form: vec![],
            timeout_ms: 1000,
            ..Default::default()
        };
        assert_eq!(
            config(&req(Some("a\"b\\c"))).unwrap(),
            "url = \"https://www.googleapis.com/x\"\nheader = \"Authorization: Bearer a\\\"b\\\\c\"\n"
        );
        for bad in ["a\nurl = \"https://evil.example\"", "a\rb", "a\tb", "a\0b"] {
            assert_eq!(
                config(&req(Some(bad))),
                Err(TransportError::Refused),
                "{bad:?}"
            );
        }
        let form = Request {
            url: "https://oauth2.googleapis.com/token".into(),
            bearer: None,
            form: vec![("refresh_token", "x\ny")],
            timeout_ms: 1000,
            ..Default::default()
        };
        assert_eq!(config(&form), Err(TransportError::Refused));
    }
}
