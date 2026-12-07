//! ST-10 PR 1 acceptance: a calendar read through the binary and the hardened `curl` transport,
//! with a fake `curl` and the network observer (RG-ST10-6, cases 45 to 49, 55).

mod support;

use std::path::PathBuf;

use arbitre_calendar::http::{Curl, Request, Transport, TransportError};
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
const EVENTS: &str = r#"{"items": [{"id": "m1", "start": {"dateTime": "2026-01-15T09:00:00Z"},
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

    fn plan_day(&self, observer: &Observer, extra: &[(&str, &str)]) -> (Run, Json) {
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
        let r = run(&mut on(&store, &vars, &["plan", "day", "--json"]));
        assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
        let d = success(&doc(&r));
        (r, d)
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
fn cases_45_55_a_read_goes_through_the_proxy_to_the_two_hosts_for_the_first_account() {
    let rig = Rig::new(
        "cal-open",
        &[("b@example.com", REFRESH_B), ("a@example.com", REFRESH_A)],
    );
    let o = Observer::start(Mode::Open);
    // variables curl would honour, set on the binary: the child must not see them
    let (_, d) = rig.plan_day(&o, &SCRUBBED.map(|k| (k, "/tmp/evil")));
    assert_eq!(d["agenda"], "read");
    assert!(d["capacity"].as_i64().unwrap() < 360, "{d}");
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
    // the first account in id order, not the second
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
}

#[test]
fn case_46_cut_mode_fails_unreachable_without_data() {
    let rig = Rig::new("cal-cut", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Cut);
    let (_, d) = rig.plan_day(&o, &[("FAKE_NEED_TUNNEL", "1")]);
    assert_eq!(d["agenda"], "agenda_unreachable");
    assert_eq!(d["capacity"], 360);
    assert_eq!(o.take(), [host("oauth2.googleapis.com")]);
}

#[test]
fn case_49_without_curl_the_read_is_unreachable() {
    let rig = Rig::new("cal-nocurl", &[("a@example.com", REFRESH_A)]);
    let o = Observer::start(Mode::Open);
    let (_, d) = rig.plan_day(&o, &[("ARBITRE_CURL", "/nonexistent/curl")]);
    assert_eq!(d["agenda"], "agenda_unreachable");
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
    let (_, d) = rig.plan_day(&o, &[]);
    assert_eq!(d["agenda"], "agenda_credentials");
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
    let (r, d) = rig.plan_day(&o, &[("FAKE_EXIT", "2")]);
    assert_eq!(d["agenda"], "agenda_unreachable");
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
