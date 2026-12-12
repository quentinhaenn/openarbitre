//! ST-10 acceptance through the binary, with a fake `curl`, a fake browser and the network
//! observer: the read and the hardened transport (RG-ST10-6, cases 45 to 49, 55) and `calendar
//! connect | status | disconnect` (RG-ST10-5, 7, cases 35 to 44, 51, 52, P-2).

mod support;

use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;

use arbitre_calendar::http::{Curl, Method, Request, Transport, TransportError};
use arbitre_calendar::oauth::b64url;
use serde_json::Value as Json;
use support::network::{Attempt, Mode, Observer};
use support::*;

/// 2026-01-15 23:30 UTC.
const NOW: &str = "1768519800000";
const REFRESH_A: &str = "RT-a-marker-5d1e";
const REFRESH_B: &str = "RT-b-marker-77c0";
const CLIENT_SECRET: &str = "CS-marker-42ab";

/// Fake curl: records argv, environment and stdin of each call under `rec/`, opens a CONNECT to
/// the proxy for the host named in its config (what the observer records), then answers like
/// Google. `FAKE_EXIT` makes it fail with that status and the secret on stderr.
const FAKE_CURL: &str = r#"#!/bin/bash
[ "$1" = probe ] && exit 0
d="$(dirname "$0")/rec"; mkdir -p "$d"
n=$(ls "$d" | grep -c '^argv\.')
cat > "$d/stdin.$n"
printf '%s\n' "$@" > "$d/argv.$n"
env > "$d/env.$n"
if [ -n "$FAKE_EXIT" ]; then echo "curl: (2) bad config: $(cat "$d/stdin.$n")" >&2; exit "$FAKE_EXIT"; fi
url=$(sed -n 's/^url = "\(.*\)"$/\1/p' "$d/stdin.$n")
host=${url#https://}; host=${host%%/*}
proxy=${HTTPS_PROXY#http://}
if [ -n "$proxy" ]; then
  exec 3<>/dev/tcp/${proxy%%:*}/${proxy##*:} || exit 7
  printf 'CONNECT %s:443 HTTP/1.1\r\nHost: %s:443\r\n\r\n' "$host" "$host" >&3
  read -t 5 -r line <&3 || exit 56
  case "$line" in *" 200"*) ;; *) [ -n "$FAKE_NEED_TUNNEL" ] && exit 56;; esac
fi
case "$host" in
  oauth2.googleapis.com) cat "$(dirname "$0")/token.json";;
  *) cat "$(dirname "$0")/events.json";;
esac
printf '\n200'
"#;

const SCRUBBED: [&str; 4] = [
    "CURL_HOME",
    "CURL_CA_BUNDLE",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
];

const TOKEN: &str = r#"{"access_token": "at-secret-marker-9e", "expires_in": 3599}"#;
/// A two-hour meeting on the 15th, 09:00 to 11:00 UTC.
const EVENTS: &str = r#"{"items": [{"id": "m1", "summary": "Dentist", "start": {"dateTime": "2026-01-15T09:00:00Z"},
  "end": {"dateTime": "2026-01-15T11:00:00Z"}}]}"#;

struct Rig {
    home: PathBuf,
    curl: PathBuf,
}

impl Rig {
    /// A home with a fake curl and the given accounts `(id, refresh token)` in the 0600 file store.
    fn new(tag: &str, accounts: &[(&str, &str)]) -> Rig {
        let home = tmp(tag);
        let curl = home.join("fake-curl");
        write_exec(&curl, FAKE_CURL, &[]);
        std::fs::write(home.join("token.json"), TOKEN).unwrap();
        std::fs::write(home.join("events.json"), EVENTS).unwrap();
        let cfg = home.join("cfg/openarbitre");
        std::fs::create_dir_all(&cfg).unwrap();
        let mut ids: Vec<&str> = accounts.iter().map(|a| a.0).collect();
        ids.sort_unstable();
        std::fs::write(
            cfg.join("calendar-accounts"),
            ids.iter().map(|i| format!("{i}\n")).collect::<String>(),
        )
        .unwrap();
        for (id, refresh) in accounts {
            let secret = format!(
                r#"{{"client_id": "cid.example", "client_secret": "{CLIENT_SECRET}", "refresh_token": "{refresh}"}}"#
            );
            std::fs::write(cfg.join(format!("calendar.google.{id}")), secret).unwrap();
        }
        Rig { home, curl }
    }

    /// The binding of `employer` the agenda reads at start (ST-84).
    fn bind_employer(&self, account: &str) {
        let v = format!(r#"{{"employer": {{"account": "{account}", "calendars": []}}}}"#);
        std::fs::write(
            self.home.join("cfg/openarbitre/calendar-environments.json"),
            v,
        )
        .unwrap();
    }

    fn plan_day(&self, observer: &Observer, extra: &[(&str, &str)]) -> (Run, Json) {
        self.plan(observer, extra, &["plan", "day", "--json"])
    }

    fn plan(&self, observer: &Observer, extra: &[(&str, &str)], args: &[&str]) -> (Run, Json) {
        let store = self.home.join("arbitre.db");
        let mut vars = observer.env();
        vars.push(("ARBITRE_TEST_NOW".into(), NOW.into()));
        vars.push(("ARBITRE_CURL".into(), self.curl.clone().into()));
        vars.push(("ARBITRE_CALENDAR_STORE".into(), "file".into()));
        vars.push(("XDG_CONFIG_HOME".into(), self.home.join("cfg").into()));
        vars.push(("TZ".into(), "UTC".into()));
        for (k, v) in extra {
            vars.push((k.into(), v.into()));
        }
        let r = run(&mut on(&store, &vars, args));
        assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
        let d = success(&doc(&r));
        (r, d)
    }

    /// Fills the snapshot; `plan day` only reads it (R-SNAP-1).
    fn refresh(&self, observer: &Observer, extra: &[(&str, &str)]) -> (Run, Json) {
        self.plan(observer, extra, &["plan", "calendar", "refresh", "--json"])
    }

    fn recorded(&self, kind: &str) -> Vec<String> {
        let mut n = 0;
        let mut out = Vec::new();
        while let Ok(s) = std::fs::read_to_string(self.home.join(format!("rec/{kind}.{n}"))) {
            out.push(s);
            n += 1;
        }
        out
    }
}

fn host(h: &str) -> Attempt {
    Attempt {
        host: h.into(),
        port: 443,
    }
}

#[test]
fn cases_45_55_a_read_goes_through_the_proxy_to_the_two_hosts_for_the_bound_account() {
    let rig = Rig::new(
        "cal-open",
        &[("b@example.com", REFRESH_B), ("a@example.com", REFRESH_A)],
    );
    rig.bind_employer("a@example.com");
    let o = Observer::start(Mode::Open);
    // variables curl would honour, set on the binary: the child must not see them
    let (r, f) = rig.refresh(&o, &SCRUBBED.map(|k| (k, "/tmp/evil")));
    assert_eq!(f["status"], "ok", "{f}");
    // no action output carries a token or a client secret (S8 (a))
    for lit in [REFRESH_A, CLIENT_SECRET, "at-secret-marker-9e"] {
        assert!(!r.stdout.contains(lit) && !r.stderr.contains(lit), "{lit}");
    }
    // one token request, then the events read; each is one attempt, on the declared hosts
    let seen = o.take();
    assert_eq!(seen[0], host("oauth2.googleapis.com"));
    assert!(
        seen[1..].iter().all(|a| *a == host("www.googleapis.com")),
        "{seen:?}"
    );
    assert_eq!(
        seen.len(),
        rig.recorded("argv").len(),
        "one attempt per curl call"
    );
    // the account bound to employer, not the other
    for env in rig.recorded("env") {
        for k in SCRUBBED {
            assert!(
                !env.lines().any(|l| l.starts_with(&format!("{k}="))),
                "{k} passed on"
            );
        }
        assert!(env.contains("HTTPS_PROXY="), "proxy variables stay");
    }
    let stdin = rig.recorded("stdin");
    assert!(
        stdin[0].contains(REFRESH_A) && !stdin[0].contains(REFRESH_B),
        "{}",
        stdin[0]
    );
    let (_, d) = rig.plan_day(&o, &[]);
    assert_eq!(d["agenda"], "read");
    assert!(d["capacity"].as_i64().unwrap() < 360, "{d}");
    assert!(o.take().is_empty(), "a day read never calls Google");
}

#[test]
fn a_title_of_the_calendar_reaches_the_timeline() {
    let rig = Rig::new("cal-title", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Open);
    rig.refresh(&o, &[]);
    let (_, d) = rig.plan(&o, &[], &["plan", "day", "timeline", "--json"]);
    assert_eq!(d["events"][0]["title"], "Dentist");
}

#[test]
fn two_accounts_and_no_binding_read_nothing() {
    let rig = Rig::new(
        "cal-unbound",
        &[("b@example.com", REFRESH_B), ("a@example.com", REFRESH_A)],
    );
    let o = Observer::start(Mode::Open);
    rig.refresh(&o, &[]);
    let (_, d) = rig.plan_day(&o, &[]);
    assert_eq!(d["agenda"], "read");
    assert_eq!(d["capacity"], 360);
    assert!(o.take().is_empty());
}

#[test]
fn case_46_cut_mode_fails_unreachable_without_data() {
    let rig = Rig::new("cal-cut", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Cut);
    let (_, d) = rig.refresh(&o, &[("FAKE_NEED_TUNNEL", "1")]);
    assert_eq!(d["status"], "failed:agenda_unreachable");
    assert_eq!(o.take(), [host("oauth2.googleapis.com")]);
    let (_, day) = rig.plan_day(&o, &[]);
    assert_eq!(day["agenda"], "empty");
    assert_eq!(day["capacity"], 360);
}

#[test]
fn case_49_without_curl_the_read_is_unreachable() {
    let rig = Rig::new("cal-nocurl", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Open);
    let (_, d) = rig.refresh(&o, &[("ARBITRE_CURL", "/nonexistent/curl")]);
    assert_eq!(d["status"], "failed:agenda_unreachable");
    assert!(o.take().is_empty());
}

#[test]
fn an_index_naming_an_account_without_credential_is_credentials_unavailable() {
    let rig = Rig::new("cal-ghost", &[("a@example.com", REFRESH_A)]);
    std::fs::remove_file(
        rig.home
            .join("cfg/openarbitre/calendar.google.a@example.com"),
    )
    .unwrap();
    let o = Observer::start(Mode::Open);
    let (_, d) = rig.refresh(&o, &[]);
    assert_eq!(d["status"], "failed:agenda_credentials");
    assert!(o.take().is_empty(), "no credential, no call");
}

#[test]
fn no_account_means_no_calendar() {
    let rig = Rig::new("cal-none", &[]);
    let o = Observer::start(Mode::Open);
    let (_, d) = rig.plan_day(&o, &[]);
    assert_eq!(d["agenda"], "none");
    assert!(o.take().is_empty());
}

#[test]
fn case_45c_curl_failing_with_the_secret_on_stderr_leaks_nothing() {
    let rig = Rig::new("cal-stderr", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Open);
    let (r, d) = rig.refresh(&o, &[("FAKE_EXIT", "2")]);
    assert_eq!(d["status"], "failed:agenda_unreachable");
    for lit in [REFRESH_A, CLIENT_SECRET] {
        assert!(
            !r.stdout.contains(lit) && !r.stderr.contains(lit),
            "{lit} surfaced"
        );
    }
}

// Curl by itself, with the same fake.

fn get<'a>(bearer: Option<&'a str>) -> Request<'a> {
    Request {
        url: "https://www.googleapis.com/calendar/v3/x".into(),
        bearer,
        form: vec![],
        timeout_ms: 5_000,
        ..Default::default()
    }
}

#[test]
fn cases_45b_47_argv_is_hardened_and_secrets_are_on_stdin_only() {
    let rig = Rig::new("cal-argv", &[]);
    let req = Request {
        url: "https://oauth2.googleapis.com/token".into(),
        bearer: Some("bearer-marker-1"),
        form: vec![
            ("refresh_token", REFRESH_A),
            ("client_secret", CLIENT_SECRET),
        ],
        timeout_ms: 5_000,
        ..Default::default()
    };
    let r = Curl::with_bin(&rig.curl).send(&req).expect("fake answers");
    assert_eq!(
        (r.status, r.body.contains("at-secret-marker-9e")),
        (200, true)
    );
    let argv = rig.recorded("argv").remove(0);
    let args: Vec<&str> = argv.lines().collect();
    assert_eq!(args[0], "-q", "{args:?}");
    for want in [
        "--proto",
        "=https",
        "--proto-redir",
        "--max-redirs",
        "0",
        "--tlsv1.2",
        "--config",
        "-",
    ] {
        assert!(args.contains(&want), "{want} in {args:?}");
    }
    for never in [
        "-L",
        "-k",
        "-v",
        "-x",
        "--noproxy",
        "--insecure",
        "--location",
        "--data",
        "-d",
    ] {
        assert!(!args.contains(&never), "{never} in {args:?}");
    }
    let env = rig.recorded("env").remove(0);
    let stdin = rig.recorded("stdin").remove(0);
    for lit in [REFRESH_A, CLIENT_SECRET, "bearer-marker-1"] {
        assert!(stdin.contains(lit), "{lit} must travel on stdin");
        assert!(
            !argv.contains(lit) && !env.contains(lit),
            "{lit} leaked to argv or env"
        );
    }
}

#[test]
fn a_patch_body_and_if_match_travel_on_stdin_only() {
    let rig = Rig::new("cal-patch", &[]);
    let req = Request {
        url: "https://www.googleapis.com/calendar/v3/calendars/primary/events/abc".into(),
        method: Method::Patch,
        bearer: Some("bearer-marker-2"),
        json: Some(r#"{"summary":"body-marker-3"}"#.into()),
        headers: vec![("If-Match", "etag-marker-4")],
        timeout_ms: 5_000,
        ..Default::default()
    };
    Curl::with_bin(&rig.curl).send(&req).expect("fake answers");
    let argv = rig.recorded("argv").remove(0);
    let stdin = rig.recorded("stdin").remove(0);
    assert!(stdin.contains("request = \"PATCH\""), "{stdin}");
    for lit in ["bearer-marker-2", "body-marker-3", "etag-marker-4"] {
        assert!(stdin.contains(lit), "{lit} must travel on stdin");
        assert!(!argv.contains(lit), "{lit} leaked to argv");
    }
    assert!(!argv.contains("PATCH") && !argv.contains("-X"), "{argv}");
}

#[test]
fn case_48_a_quote_is_escaped_and_a_newline_refused_so_no_option_can_be_injected() {
    let rig = Rig::new("cal-inject", &[]);
    let curl = Curl::with_bin(&rig.curl);
    curl.send(&get(Some("a\"b"))).expect("answers");
    let stdin = rig.recorded("stdin").remove(0);
    assert!(stdin.contains(r#"Bearer a\"b""#), "{stdin}");
    assert_eq!(stdin.lines().filter(|l| l.starts_with("url")).count(), 1);
    let before = rig.recorded("argv").len();
    let r = curl.send(&get(Some("x\"\nurl = \"https://evil.example/")));
    assert!(matches!(r, Err(TransportError::Refused)));
    assert_eq!(
        rig.recorded("argv").len(),
        before,
        "refused before curl runs"
    );
}

#[test]
fn a_missing_binary_is_unreachable_and_names_curl() {
    let r = Curl::with_bin("/nonexistent/curl").send(&get(None));
    match r {
        Err(TransportError::Unreachable(m)) => assert!(m.contains("curl"), "{m}"),
        _ => panic!("expected Unreachable"),
    }
}

#[test]
fn a_hung_curl_is_killed_at_the_deadline() {
    let d = tmp("cal-hang");
    let hang = d.join("hang");
    write_exec(
        &hang,
        "#!/bin/sh\n[ \"$1\" = probe ] && exit 0\nexec sleep 60\n",
        &[],
    );
    let t = std::time::Instant::now();
    let mut req = get(None);
    req.timeout_ms = 300;
    assert!(matches!(
        Curl::with_bin(&hang).send(&req),
        Err(TransportError::Unreachable(_))
    ));
    assert!(t.elapsed() < std::time::Duration::from_secs(10));
}
const CODE: &str = "code-marker-77aa";
const REFRESH_NEW: &str = "RT-new-marker-8a2f";
const ACCESS: &str = "at-secret-marker-9e";

/// Fake browser: given the consent URL, it calls the loopback back like a browser would: a stray
/// request first, then the code with the URL's own state (`FAKE_DENY`: a refusal instead).
const FAKE_OPEN: &str = r#"#!/bin/bash
[ "$1" = probe ] && exit 0
d="$(dirname "$0")"
printf '%s\n' "$1" > "$d/opened"
ru=$(printf '%s' "$1" | sed -n 's/.*redirect_uri=\([^&]*\).*/\1/p'); port=${ru##*%3A}
state=$(printf '%s' "$1" | sed -n 's/.*[?&]state=\([^&]*\).*/\1/p')
hit() { exec 3<>/dev/tcp/127.0.0.1/$port; printf 'GET %s HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n' "$1" >&3; cat <&3 >/dev/null; exec 3>&-; }
(
  sleep 0.2
  hit /favicon.ico
  if [ -n "$FAKE_DENY" ]; then hit "/?error=access_denied&state=$state"; else hit "/?code=CODE&state=$state"; fi
) >/dev/null 2>&1 &
"#;

fn id_token(email: &str) -> String {
    let payload = format!(
        r#"{{"aud":"cid.example","iss":"https://accounts.google.com","exp":4102444800,"email":"{email}"}}"#
    );
    format!("e30.{}.sig", b64url(payload.as_bytes()))
}

impl Rig {
    /// The fake browser, and a token endpoint that answers a consent for `email`.
    fn for_connect(tag: &str, email: &str) -> (Rig, String) {
        let rig = Rig::new(tag, &[]);
        write_exec(
            &rig.home.join("fake-open"),
            &FAKE_OPEN.replace("CODE", CODE),
            &[],
        );
        let jwt = id_token(email);
        std::fs::write(
            rig.home.join("token.json"),
            format!(
                r#"{{"access_token": "{ACCESS}", "expires_in": 3599, "refresh_token": "{REFRESH_NEW}", "id_token": "{jwt}"}}"#
            ),
        )
        .unwrap();
        (rig, jwt)
    }

    /// `arbitre calendar <args>` with `stdin`, through the observer; a minute at most.
    fn calendar(&self, o: &Observer, args: &[&str], stdin: &str, extra: &[(&str, &str)]) -> Run {
        let mut c = cmd(&self.home, &[&["calendar"], args].concat());
        c.envs(o.env())
            .env("ARBITRE_CURL", &self.curl)
            .env("ARBITRE_OPEN", self.home.join("fake-open"))
            .env("ARBITRE_CALENDAR_STORE", "file")
            .env("XDG_CONFIG_HOME", self.home.join("cfg"))
            .env("TZ", "UTC")
            .envs(extra.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().expect("spawn arbitre");
        let mut pipe = child.stdin.take().unwrap();
        pipe.write_all(stdin.as_bytes()).unwrap();
        drop(pipe);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(child.wait_with_output()));
        let out = rx
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("the command hung")
            .unwrap();
        Run {
            code: out.status.code().expect("exit code"),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn cfg(&self) -> PathBuf {
        self.home.join("cfg/openarbitre")
    }
}

#[test]
fn cases_35_41_44_52_p2_connect_status_disconnect_without_a_secret_in_any_output() {
    use std::os::unix::fs::PermissionsExt;
    let (rig, jwt) = Rig::for_connect("cal-connect", "pilot@example.com");
    let o = Observer::start(Mode::Open);
    let mut outputs = Vec::new();

    let args = ["connect", "--client-id", "cid.example", "--secret-stdin"];
    let r = rig.calendar(&o, &args, &format!("{CLIENT_SECRET}\n"), &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(
        r.stdout.ends_with("connected pilot@example.com\n"),
        "{}",
        r.stdout
    );
    outputs.push(r);
    assert_eq!(o.take(), [host("oauth2.googleapis.com")]);
    let (stdin, argv) = (
        rig.recorded("stdin").remove(0),
        rig.recorded("argv").remove(0),
    );
    let verifier = stdin
        .split("code_verifier=")
        .nth(1)
        .and_then(|v| v.split(['&', '"']).next())
        .unwrap()
        .to_string();
    assert_eq!(verifier.len(), 64, "{stdin}");
    for lit in [CODE, CLIENT_SECRET, verifier.as_str()] {
        assert!(stdin.contains(lit) && !argv.contains(lit), "{lit}");
    }
    let opened = std::fs::read_to_string(rig.home.join("opened")).unwrap();
    assert!(opened.contains("code_challenge=") && opened.contains("code_challenge_method=S256"));
    assert!(opened.contains(
        "scope=openid%20email%20https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fcalendar.events&"
    ));
    assert!(!opened.contains(&verifier));
    let index = rig.cfg().join("calendar-accounts");
    assert_eq!(
        std::fs::read_to_string(&index).unwrap(),
        "pilot@example.com\n"
    );
    let file = rig.cfg().join("calendar.google.pilot@example.com");
    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains(REFRESH_NEW)
    );

    // an all-day free event, and a declined block of the tool's own
    std::fs::write(
        rig.home.join("events.json"),
        r#"{"items": [
          {"id": "m1", "start": {"dateTime": "2026-01-15T09:00:00Z"}, "end": {"dateTime": "2026-01-15T11:00:00Z"}},
          {"id": "d1", "start": {"date": "2026-01-16"}, "end": {"date": "2026-01-17"}, "transparency": "transparent"},
          {"id": "o1", "start": {"dateTime": "2026-01-15T13:00:00Z"}, "end": {"dateTime": "2026-01-15T14:00:00Z"},
           "attendees": [{"self": true, "responseStatus": "declined"}],
           "extendedProperties": {"private": {"openarbitre.block": "1"}}}]}"#,
    )
    .unwrap();
    let r = rig.calendar(&o, &["status"], "", &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    for line in [
        "account: pilot@example.com (used)\n",
        "agenda: read\n",
        "events in the next 14 days: 3 (all-day 1, free 1, own 1, declined 1)\n",
    ] {
        assert!(r.stdout.contains(line), "{line:?} in {}", r.stdout);
    }
    outputs.push(r);
    o.take();

    let r = rig.calendar(&o, &["disconnect"], "", &[]);
    assert_eq!(
        (r.code, r.stdout.as_str()),
        (0, "disconnected pilot@example.com\n"),
        "{}",
        r.stderr
    );
    outputs.push(r);
    let revoke = rig.recorded("stdin").pop().unwrap();
    assert!(
        revoke.contains("/revoke") && revoke.contains(REFRESH_NEW),
        "{revoke}"
    );
    assert!(!file.exists());
    assert_eq!(std::fs::read_to_string(&index).unwrap(), "");

    for r in &outputs {
        for lit in [
            CODE,
            CLIENT_SECRET,
            REFRESH_NEW,
            ACCESS,
            verifier.as_str(),
            jwt.as_str(),
        ] {
            assert!(
                !r.stdout.contains(lit) && !r.stderr.contains(lit),
                "{lit} surfaced"
            );
        }
    }
}

#[test]
fn case_38_a_refusal_in_the_browser_stores_nothing_and_says_so() {
    let (rig, _) = Rig::for_connect("cal-deny", "pilot@example.com");
    let o = Observer::start(Mode::Open);
    let args = ["connect", "--client-id", "cid.example"];
    let r = rig.calendar(&o, &args, "", &[("FAKE_DENY", "1")]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("consent_denied"), "{}", r.stderr);
    assert!(o.take().is_empty(), "no token request after a refusal");
    assert!(!rig.cfg().join("calendar.google.pilot@example.com").exists());
}

#[test]
fn disconnect_deletes_locally_and_says_so_when_google_cannot_be_reached() {
    let rig = Rig::new("cal-disc-off", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Open);
    let args = ["disconnect", "--account", "a@example.com"];
    let r = rig.calendar(&o, &args, "", &[("FAKE_EXIT", "7")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("disconnected a@example.com"),
        "{}",
        r.stdout
    );
    assert!(r.stdout.contains("not revoked at Google"), "{}", r.stdout);
    assert!(!rig.cfg().join("calendar.google.a@example.com").exists());
    assert!(!r.stdout.contains(REFRESH_A) && !r.stderr.contains(REFRESH_A));
}

#[test]
fn bad_calendar_usage_is_exit_2_with_the_usage_line() {
    let rig = Rig::new("cal-usage", &[]);
    let o = Observer::start(Mode::Open);
    for args in [
        &[][..],
        &["connect"],
        &["connect", "--client-id"],
        &["frobnicate"],
    ] {
        let r = rig.calendar(&o, args, "", &[]);
        assert_eq!(r.code, 2, "{args:?}: {}", r.stderr);
        assert!(r.stderr.contains("usage: arbitre calendar"), "{}", r.stderr);
    }
}

#[test]
fn case_51_the_catalogue_has_only_the_snapshot_calendar_actions() {
    let store = tmp("cal-catalogue").join("arbitre.db");
    let mut c = support::surfaces::mcp::Client::spawn(&mut on(&store, &[], &["mcp"]));
    c.handshake();
    let r = c.rpc("tools/list", serde_json::json!({}));
    let names: Vec<&str> = r["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(names.iter().any(|n| n.starts_with("plan_")), "{names:?}");
    let mut calendar: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| n.contains("calendar"))
        .collect();
    calendar.sort_unstable();
    assert_eq!(calendar, ["plan_calendar_refresh", "plan_calendar_version"]);
    c.close();
    let help = run(&mut on(&store, &[], &["--help"]));
    for account_action in [
        "calendar connect",
        "calendar disconnect",
        "arbitre.calendar",
    ] {
        assert!(!help.stdout.contains(account_action), "{}", help.stdout);
    }
}

#[test]
fn status_names_the_account_the_planner_uses_and_reads_with_its_token() {
    let rig = Rig::new(
        "cal-two",
        &[("b@example.com", REFRESH_B), ("a@example.com", REFRESH_A)],
    );
    let o = Observer::start(Mode::Open);
    let r = rig.calendar(&o, &["status"], "", &[]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(
        r.stdout
            .contains("account: a@example.com (used)\naccount: b@example.com\n"),
        "{}",
        r.stdout
    );
    assert!(rig.recorded("stdin")[0].contains(REFRESH_A));
}

// ---- ST-146 RG-146-1: `show` writes the mirror of the store's bindings -----------------------

#[test]
fn show_rewrites_the_mirror_of_the_bindings() {
    use arbitre_core::{Author, Change, LocalChange, RecordId, Store};
    use arbitre_sqlite::{Options, SqliteStore};
    let rig = Rig::new("cal-mirror", &[("a@example.com", REFRESH_A)]);
    // Another device bound employer: the store has it, this machine's mirror does not.
    let store = SqliteStore::open(&rig.home.join("arbitre.db"), &Options::default()).unwrap();
    let record = RecordId {
        module: "arbitre".into(),
        category: "environment".into(),
        id: "employer".into(),
    };
    let change = |k: &str, v: &str| LocalChange {
        record: record.clone(),
        change: Change::field(k, v.as_bytes()),
        author: Author::UiUser,
    };
    arbitre_core::ready(store.apply_local(
        1,
        &[
            change("account", "a@example.com"),
            change("calendars", r#"["primary"]"#),
        ],
    ))
    .unwrap();
    drop(store);
    let mirror = rig.home.join("cfg/openarbitre/calendar-environments.json");
    assert!(!mirror.exists());
    let o = Observer::start(Mode::Open);
    rig.plan(&o, &[], &["environment", "show", "--json"]);
    let text = std::fs::read_to_string(&mirror).expect("show writes the mirror");
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["employer"]["account"], "a@example.com");
}
