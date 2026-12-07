//! The adapter through the real `curl` (loopback stub, hostile `~/.curlrc`) and through a shim
//! program (argv, environment, stdin): ST-30 cases 18, 27, 29, 34. Skips loudly without `curl`.

use arbitre_ai::consent::{CONSENT_FILE, SETTINGS_FILE, to_body, write};
use arbitre_ai::provider::{Provider, Settings};
use arbitre_ai::{Adapter, request};
use arbitre_core::{Ai, AiError, Value, ready};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-ai-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The spec list (RG-ST30-7), written here, not read from the code.
const SPEC_ENV: [&str; 14] = [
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

const SECRET: &str = "TOP-SECRET-MARKER";

/// Process environment shared by every test: a `HOME` holding a hostile `.curlrc`, the keys.
fn init() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let home = tmp("home");
        std::fs::write(
            home.join(".curlrc"),
            "header = \"x-evil: 1\"\nlocation\nfail\nproxy = \"http://127.0.0.1:1\"\n",
        )
        .unwrap();
        // SAFETY: runs once, before any test spawns a process; every test calls `init` first.
        unsafe {
            std::env::set_var("HOME", &home);
            std::env::set_var("ANTHROPIC_API_KEY", "sk-ant-test-key");
            std::env::set_var("OPENAI_API_KEY", "bad key");
            std::env::remove_var("MISTRAL_API_KEY");
            std::env::set_var("LANG", "C");
            std::env::set_var("ALL_PROXY", "http://127.0.0.1:1");
            std::env::set_var("SSL_CERT_FILE", "/canary/cert.pem");
            std::env::set_var("CURL_HOME", "/canary/curl-home");
            std::env::set_var("XDG_CONFIG_HOME", "/canary/xdg");
        }
    });
}

fn have_curl() -> bool {
    let ok = std::process::Command::new("curl")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !ok {
        eprintln!("SKIPPED (ST-30 F-19): curl is not installed; the real-curl tests did not run");
    }
    ok
}

/// A device directory with settings and, optionally, a consent.
fn device(provider: Provider, port: Option<u16>, consent: Option<Provider>) -> PathBuf {
    let d = tmp("dev");
    let s = Settings::new(provider, "m", port).unwrap();
    write(&d, SETTINGS_FILE, &s.to_body()).unwrap();
    if let Some(c) = consent {
        write(&d, CONSENT_FILE, &to_body(c, 1)).unwrap();
    }
    d
}

fn ask(a: &Adapter, prompt: &str, ms: u64) -> Result<Value, AiError> {
    ready(a.complete(&request(None, prompt, None), ms))
}

fn text(v: Value) -> String {
    match v {
        Value::Object(o) => match &o["text"] {
            Value::Str(s) => s.clone(),
            _ => panic!(),
        },
        _ => panic!(),
    }
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    v.sort();
    v
}

// ---- real curl against a loopback stub -------------------------------------------------------

struct Rec {
    headers: Vec<String>,
    body: Vec<u8>,
}

#[derive(Clone, Copy)]
enum Reply {
    Ok,
    Status(u16),
    Redirect,
    Sleep(u64),
}

struct Stub {
    port: u16,
    recs: Arc<Mutex<Vec<Rec>>>,
}

fn stub(reply: Reply) -> Stub {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let recs = Arc::new(Mutex::new(Vec::new()));
    let r2 = Arc::clone(&recs);
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let mut body = Vec::new();
            req.as_reader().read_to_end(&mut body).unwrap();
            let headers = req
                .headers()
                .iter()
                .map(|h| h.field.as_str().as_str().to_ascii_lowercase())
                .collect();
            r2.lock().unwrap().push(Rec { headers, body });
            std::thread::spawn(move || {
                let ok = r#"{"choices":[{"message":{"content":"ok"}}]}"#;
                match reply {
                    Reply::Ok => req.respond(tiny_http::Response::from_string(ok)),
                    Reply::Status(c) => {
                        req.respond(tiny_http::Response::from_string("{}").with_status_code(c))
                    }
                    Reply::Redirect => req.respond(
                        tiny_http::Response::from_string("")
                            .with_status_code(302)
                            .with_header(
                                tiny_http::Header::from_bytes("Location", "/again").unwrap(),
                            ),
                    ),
                    Reply::Sleep(s) => {
                        std::thread::sleep(Duration::from_secs(s));
                        req.respond(tiny_http::Response::from_string(ok))
                    }
                }
                .ok();
            });
        }
    });
    Stub { port, recs }
}

#[test]
fn case_18_hostile_prompts_reach_the_stub_as_exact_body_bytes() {
    init();
    if !have_curl() {
        return;
    }
    let secret_file = tmp("secret").join("s");
    std::fs::write(&secret_file, SECRET).unwrap();
    let at_file = format!("@{}", secret_file.display());
    let prompts = [
        "a\"b\\c".to_string(),
        "\\q".to_string(),
        "x\"\ndata = \"evil".to_string(),
        at_file,
        "del\u{7f}byte".to_string(),
        "é\u{1F600}\t\r\n".to_string(),
        "x".repeat(200_000),
    ];
    for p in prompts {
        let s = stub(Reply::Ok);
        let dir = device(Provider::Local, Some(s.port), None);
        let a = Adapter::new(Some(dir.clone()));
        assert_eq!(text(ask(&a, &p, 20_000).unwrap()), "ok");
        let recs = s.recs.lock().unwrap();
        assert_eq!(recs.len(), 1, "one request");
        let want = arbitre_ai::wire::body(Provider::Local, "m", &request(None, &p, None)).unwrap();
        assert!(recs[0].body == want.as_bytes(), "body bytes differ");
        for h in &recs[0].headers {
            assert!(
                [
                    "host",
                    "user-agent",
                    "accept",
                    "content-length",
                    "content-type"
                ]
                .contains(&h.as_str()),
                "extra header {h}"
            );
        }
        assert_eq!(
            files(&dir),
            vec![SETTINGS_FILE.to_string()],
            "body file left"
        );
    }
}

#[test]
fn case_18_the_secret_file_is_not_read_through_at() {
    init();
    if !have_curl() {
        return;
    }
    let secret_file = tmp("secret2").join("s");
    std::fs::write(&secret_file, SECRET).unwrap();
    let s = stub(Reply::Ok);
    let a = Adapter::new(Some(device(Provider::Local, Some(s.port), None)));
    ask(&a, &format!("@{}", secret_file.display()), 20_000).unwrap();
    // the prompt is the path, JSON-escaped inside the body; the file's content never appears
    let recs = s.recs.lock().unwrap();
    assert!(!String::from_utf8_lossy(&recs[0].body).contains(SECRET));
}

#[test]
fn case_27_failures_map_and_nothing_follows() {
    init();
    if !have_curl() {
        return;
    }
    let one = |reply: Reply, ms: u64| {
        let s = stub(reply);
        let dir = device(Provider::Local, Some(s.port), None);
        let t = Instant::now();
        let r = ask(&Adapter::new(Some(dir.clone())), "hi", ms);
        let n = s.recs.lock().unwrap().len();
        assert_eq!(files(&dir), vec![SETTINGS_FILE.to_string()]);
        (r, n, t.elapsed())
    };
    // a `.curlrc` with `fail` is ignored: a 401 is still the key's
    assert_eq!(one(Reply::Status(401), 20_000).0, Err(AiError::KeyRefused));
    assert_eq!(one(Reply::Status(403), 20_000).0, Err(AiError::KeyRefused));
    assert_eq!(one(Reply::Status(500), 20_000).0, Err(AiError::Unreachable));
    assert_eq!(one(Reply::Status(429), 20_000).0, Err(AiError::Unreachable));
    // a redirect is not followed (the local path: `--proto =http`, no `-L`)
    let (r, n, _) = one(Reply::Redirect, 20_000);
    assert_eq!((r, n), (Err(AiError::Unreachable), 1));
    // the delay
    let (r, _, took) = one(Reply::Sleep(20), 1_000);
    assert_eq!(r, Err(AiError::Timeout));
    assert!(took < Duration::from_secs(15), "{took:?}");
    // a closed port
    let closed = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let dir = device(Provider::Local, Some(closed), None);
    assert_eq!(
        ask(&Adapter::new(Some(dir)), "hi", 5_000),
        Err(AiError::Unreachable)
    );
}

// ---- a shim in place of curl ----------------------------------------------------------------

const RECORD: &str = r#"#!/bin/sh
d="$(dirname "$0")"
echo run >> "$d/runs"
printf '%s\0' "$@" > "$d/argv"
env > "$d/env"
"#;
const ANSWER: &str = r#"cat > "$d/stdin"
p="$(sed -n 's/^data-binary = "@\(.*\)"$/\1/p' "$d/stdin")"
ls -l "$p" > "$d/ls"
cp "$p" "$d/bodycopy"
printf '%s\n%s' '{"content":[{"type":"text","text":"hi"}]}' 200
"#;

/// A shim directory and the shim: it records, then runs `tail`.
fn shim(tail: &str) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("shim");
    let p = d.join("curl-shim");
    std::fs::write(&p, format!("{RECORD}{tail}")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    (d, p)
}

fn runs(shim_dir: &Path) -> usize {
    std::fs::read_to_string(shim_dir.join("runs")).map_or(0, |s| s.lines().count())
}

fn argv(shim_dir: &Path) -> Vec<String> {
    let raw = std::fs::read_to_string(shim_dir.join("argv")).unwrap();
    raw.split_terminator('\0').map(str::to_string).collect()
}

#[test]
fn case_29_remote_argv_environment_and_stdin() {
    init();
    let (sd, shim) = shim(ANSWER);
    let dir = device(Provider::Claude, None, Some(Provider::Claude));
    let a = Adapter::new(Some(dir.clone()))
        .with_curl(shim)
        .with_base("https://stub.invalid");
    let r = ask(&a, "hello", 60_000);
    assert_eq!(text(r.unwrap()), "hi");
    let want: Vec<&str> = vec![
        "-q",
        "--silent",
        "--write-out",
        "\n%{http_code}",
        "--max-time",
        "60",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--config",
        "-",
    ];
    assert_eq!(argv(&sd), want, "-q first, no -L, https only");
    let stdin = std::fs::read_to_string(sd.join("stdin")).unwrap();
    assert!(stdin.contains("url = \"https://stub.invalid/v1/messages\"\n"));
    assert!(stdin.contains("header = \"x-api-key: sk-ant-test-key\"\n"));
    // the key is only on stdin; the body is a file, not in the config
    let argv_raw = std::fs::read_to_string(sd.join("argv")).unwrap();
    assert!(!argv_raw.contains("sk-ant-test-key"));
    assert!(!stdin.contains("hello"));
    let copy = std::fs::read_to_string(sd.join("bodycopy")).unwrap();
    assert_eq!(
        copy,
        r#"{"max_tokens":1024,"messages":[{"content":"hello","role":"user"}],"model":"m"}"#
    );
    assert!(!copy.contains("sk-ant-test-key"));
    assert!(
        std::fs::read_to_string(sd.join("ls"))
            .unwrap()
            .starts_with("-rw-------")
    );
    // the environment is the allow-list: another vendor's key is absent
    let env = std::fs::read_to_string(sd.join("env")).unwrap();
    assert!(!env.contains("bad key") && !env.contains("OPENAI_API_KEY"));
    assert!(
        !env.contains("ANTHROPIC_API_KEY"),
        "the key is not in the environment either"
    );
    // exactly the spec's list (RG-ST30-7), written here, not read from the code
    assert_eq!(arbitre_ai::adapter::ENV_ALLOW, SPEC_ENV);
    let seen: std::collections::BTreeMap<&str, &str> = env
        .lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| !["PWD", "SHLVL", "_", "OLDPWD"].contains(k))
        .collect();
    // canaries set in `init`: the proxy and certificate ones pass, the others do not
    assert_eq!(seen["ALL_PROXY"], "http://127.0.0.1:1");
    assert_eq!(seen["SSL_CERT_FILE"], "/canary/cert.pem");
    assert_eq!(seen["LANG"], "C");
    for k in [
        "CURL_HOME",
        "XDG_CONFIG_HOME",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
    ] {
        assert!(!seen.contains_key(k), "{k} leaked");
    }
    for k in seen.keys() {
        assert!(SPEC_ENV.contains(k), "unexpected variable {k}");
    }
    assert_eq!(
        files(&dir),
        vec![CONSENT_FILE.to_string(), SETTINGS_FILE.to_string()]
    );
}

#[test]
fn local_argv_has_no_key_and_goes_direct() {
    init();
    let (sd, shim) = shim(ANSWER);
    let dir = device(Provider::Local, Some(4242), None);
    let a = Adapter::new(Some(dir));
    let a = a.with_curl(shim);
    // the shim answers in the Anthropic shape, the local wire is OpenAI's: unusable answer
    assert_eq!(ask(&a, "p", 1_000), Err(AiError::Unreachable));
    let want = [
        "-q",
        "--silent",
        "--write-out",
        "\n%{http_code}",
        "--max-time",
        "1",
        "--proto",
        "=http",
        "--proto-redir",
        "=http",
        "--noproxy",
        "*",
        "--config",
        "-",
    ];
    assert_eq!(argv(&sd), want);
    let stdin = std::fs::read_to_string(sd.join("stdin")).unwrap();
    assert!(stdin.contains("url = \"http://127.0.0.1:4242/v1/chat/completions\"\n"));
    assert!(!stdin.contains("x-api-key") && !stdin.contains("authorization"));
}

#[test]
fn no_process_unless_permitted_with_a_valid_key_and_request() {
    init();
    let (sd, shim) = shim(ANSWER);
    let with = |dir: Option<PathBuf>| Adapter::new(dir).with_curl(shim.clone());
    // no device directory, an absent one
    assert_eq!(ask(&with(None), "p", 1000), Err(AiError::NotConfigured));
    assert_eq!(
        ask(&with(Some(tmp("none").join("absent"))), "p", 1000),
        Err(AiError::NotConfigured)
    );
    // remote without consent, with another provider's consent
    let d = device(Provider::Claude, None, None);
    assert_eq!(ask(&with(Some(d)), "p", 1000), Err(AiError::NotConfigured));
    let d = device(Provider::Claude, None, Some(Provider::Gpt));
    assert_eq!(ask(&with(Some(d)), "p", 1000), Err(AiError::NotConfigured));
    // consented, but the key is invalid (a space) or missing
    let d = device(Provider::Gpt, None, Some(Provider::Gpt));
    assert_eq!(ask(&with(Some(d)), "p", 1000), Err(AiError::NotConfigured));
    let d = device(Provider::Mistral, None, Some(Provider::Mistral));
    assert_eq!(ask(&with(Some(d)), "p", 1000), Err(AiError::NotConfigured));
    // consented with a good key, but a request that does not fit
    let d = device(Provider::Claude, None, Some(Provider::Claude));
    let a = with(Some(d));
    assert_eq!(ask(&a, "", 1000), Err(AiError::Unreachable));
    assert_eq!(
        ask(&a, &"x".repeat(200_001), 1000),
        Err(AiError::Unreachable)
    );
    assert_eq!(runs(&sd), 0, "no process was started");
    // control: the same adapter does run once everything holds
    assert!(ask(&a, "p", 1000).is_ok());
    assert_eq!(runs(&sd), 1);
}

#[test]
fn case_34_plumbing_never_panics_and_ends() {
    init();
    let dir = device(Provider::Claude, None, Some(Provider::Claude));
    let a = |p: PathBuf| Adapter::new(Some(dir.clone())).with_curl(p);
    // timeout 0 is one second, u64::MAX is capped at 300
    let (sd, shim_ok) = shim(ANSWER);
    ask(&a(shim_ok.clone()), "p", 0).unwrap();
    assert_eq!(argv(&sd)[5], "1");
    ask(&a(shim_ok), "p", u64::MAX).unwrap();
    assert_eq!(argv(&sd)[5], "300");
    // a shim that exits at once without reading stdin
    let (_, quick) = shim("exit 0\n");
    assert_eq!(ask(&a(quick), "p", 1000), Err(AiError::Unreachable));
    // a shim that fails with curl's timeout code, and with another code
    let (_, t28) = shim("exit 28\n");
    assert_eq!(ask(&a(t28), "p", 1000), Err(AiError::Timeout));
    let (_, t7) = shim("exit 7\n");
    assert_eq!(ask(&a(t7), "p", 1000), Err(AiError::Unreachable));
    // a program that is not there
    assert_eq!(
        ask(&a(PathBuf::from("/nonexistent/curl")), "p", 1000),
        Err(AiError::Unreachable)
    );
    // stdout over 1 MiB
    let (_, big) = shim("head -c 1100000 /dev/zero\n");
    assert_eq!(ask(&a(big), "p", 5000), Err(AiError::Unreachable));
    // a valid answer padded past 1 MiB: only the cap refuses it
    let (_, padded) = shim(
        "printf '%s' '{\"content\":[{\"type\":\"text\",\"text\":\"'\n\
         head -c 1100000 /dev/zero | tr '\\0' a\n\
         printf '%s\\n%s' '\"}]}' 200\n",
    );
    assert_eq!(ask(&a(padded), "p", 5000), Err(AiError::Unreachable));
    // a shim that sleeps without reading: the parent deadline (t + 2 s) ends it, body file removed
    let (_, sleeper) = shim("exec sleep 30\n");
    let t = Instant::now();
    assert_eq!(ask(&a(sleeper), "p", 1000), Err(AiError::Timeout));
    let took = t.elapsed();
    assert!(
        took >= Duration::from_secs(2) && took < Duration::from_secs(20),
        "{took:?}"
    );
    let mut left = files(&dir);
    left.sort();
    assert_eq!(
        left,
        vec![CONSENT_FILE.to_string(), SETTINGS_FILE.to_string()]
    );
}

#[test]
fn case_18_a_device_directory_with_a_space_in_its_name() {
    init();
    if !have_curl() {
        return;
    }
    let s = stub(Reply::Ok);
    let dir = tmp("sp").join("Application Support").join("arbitre");
    let st = Settings::new(Provider::Local, "m", Some(s.port)).unwrap();
    write(&dir, SETTINGS_FILE, &st.to_body()).unwrap();
    let a = Adapter::new(Some(dir.clone()));
    assert_eq!(text(ask(&a, "hi", 20_000).unwrap()), "ok");
    assert_eq!(s.recs.lock().unwrap().len(), 1);
    assert_eq!(files(&dir), vec![SETTINGS_FILE.to_string()]);
}
