//! Consent for a desktop client: PKCE, the loopback listener, the code exchange, the revoke
//! (RG-ST10-5). No function returns a secret to its caller; errors are ids, never text from Google.

use std::time::{Duration, Instant};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tiny_http::{Method, Response, Server};

use crate::credential::{Credential, Store, Unavailable, valid_account};
use crate::google::TOKEN_URL;
use crate::http::{Request, Transport, pct};

/// Events scope (ST-84), plus the identity scopes that give the account id (A-2).
pub const SCOPE: &str = "openid email https://www.googleapis.com/auth/calendar.events";
/// How long `connect` waits for the browser.
pub const WAIT: Duration = Duration::from_secs(180);

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
const CALL_MS: u64 = 15_000;
const UNRESERVED: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Why `connect` stored nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectError {
    ConsentDenied,
    NoCode,
    Timeout,
    StateMismatch,
    Listen,
    Random,
    TokenExchange,
    NoRefreshToken,
    /// No id_token, or one that does not decode.
    BadIdToken,
    IdAudience,
    IdIssuer,
    IdExpired,
    IdNoEmail,
    IdUnverified,
    IdAccount,
    Store,
    Rejected,
}

impl ConnectError {
    pub fn id(self) -> &'static str {
        match self {
            Self::ConsentDenied => "consent_denied",
            Self::NoCode => "no_code",
            Self::Timeout => "timeout",
            Self::StateMismatch => "state_mismatch",
            Self::Listen => "listen_failed",
            Self::Random => "random_unavailable",
            Self::TokenExchange => "token_exchange_failed",
            Self::NoRefreshToken => "no_refresh_token",
            Self::BadIdToken => "bad_id_token",
            Self::IdAudience => "id_token_audience",
            Self::IdIssuer => "id_token_issuer",
            Self::IdExpired => "id_token_expired",
            Self::IdNoEmail => "id_token_no_email",
            Self::IdUnverified => "id_token_unverified",
            Self::IdAccount => "id_token_account",
            Self::Store => "credential_not_stored",
            Self::Rejected => "account_rejected",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::ConsentDenied => "consent was refused in the browser",
            Self::NoCode => "the browser came back without a code",
            Self::Timeout => "no answer from the browser in time",
            Self::StateMismatch => "only requests with a wrong state arrived: nothing was stored",
            Self::Listen => "cannot listen on the local loopback",
            Self::Random => "the system gave no randomness",
            Self::TokenExchange => "Google did not accept the code or the client",
            Self::NoRefreshToken => {
                "Google sent no refresh token: revoke the app in your Google account and retry"
            }
            Self::BadIdToken => "Google sent no identity token, or one that cannot be read",
            Self::IdAudience => {
                "the identity token is for another client than the one configured: client_id must be the full id, ending in .apps.googleusercontent.com"
            }
            Self::IdIssuer => "the identity token does not come from Google",
            Self::IdExpired => "the identity token is expired: check the system clock",
            Self::IdNoEmail => "the identity token has no email: allow the email scope",
            Self::IdUnverified => "Google says this email is not verified",
            Self::IdAccount => "the email of the identity token is not a usable account id",
            Self::Store => "the keychain or the credential file refused the write",
            Self::Rejected => "this account may not be connected here: nothing was stored",
        }
    }
}

/// The OAuth client being connected.
pub struct Client<'a> {
    pub id: &'a str,
    pub secret: Option<&'a str>,
}

fn random<const N: usize>() -> Result<[u8; N], ConnectError> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| ConnectError::Random)?;
    Ok(b)
}

/// 64 characters of the unreserved set (RFC 7636 §4.1), drawn without modulo bias.
fn verifier() -> Result<String, ConnectError> {
    let mut out = String::new();
    while out.len() < 64 {
        for b in random::<64>()? {
            // 198 = 3 * 66: keeps the draw uniform over the 66 characters.
            if b < 198 && out.len() < 64 {
                out.push(UNRESERVED[usize::from(b) % UNRESERVED.len()] as char);
            }
        }
    }
    Ok(out)
}

/// Unpadded base64url.
pub fn b64url(bytes: &[u8]) -> String {
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
        for i in 0..=c.len() {
            out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

fn unb64url(s: &str) -> Option<Vec<u8>> {
    if s.len() % 4 == 1 {
        return None;
    }
    let (mut acc, mut bits, mut out) = (0u32, 0, Vec::new());
    for ch in s.bytes() {
        acc = acc << 6 | B64.iter().position(|b| *b == ch)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `base64url(sha256(verifier))`, the S256 challenge.
pub fn challenge(verifier: &str) -> String {
    b64url(&Sha256::digest(verifier.as_bytes()))
}

/// The consent URL; it holds the challenge, never the verifier.
pub fn auth_url(client_id: &str, redirect: &str, challenge: &str, state: &str) -> String {
    format!(
        "{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}\
         &code_challenge_method=S256&state={}&access_type=offline&prompt=consent",
        pct(client_id),
        pct(redirect),
        pct(SCOPE),
        pct(challenge),
        pct(state)
    )
}

fn unpct(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let hex = b
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match (b[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(v)) => {
                out.push(v);
                i += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                i += 1;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `(path, decoded query pairs)` of a request target.
pub fn query(target: &str) -> (&str, Vec<(String, String)>) {
    let (path, q) = target.split_once('?').unwrap_or((target, ""));
    let pairs = q
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (unpct(k), unpct(v))
        })
        .collect();
    (path, pairs)
}

#[derive(Debug, PartialEq, Eq)]
enum Hit {
    /// Not the callback: 404, the wait goes on.
    Stray,
    /// The callback with another `state`: 400, the wait goes on.
    Wrong,
    Denied,
    NoCode,
    Code(String),
}

fn classify(get: bool, target: &str, state: &str) -> Hit {
    let (path, q) = query(target);
    if !get || path != "/" {
        return Hit::Stray;
    }
    let find = |k: &str| q.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    // `state` first: a stray request must not be able to end the flow, even with `error`.
    if find("state").as_deref() != Some(state) {
        return Hit::Wrong;
    }
    if find("error").is_some() {
        return Hit::Denied;
    }
    find("code")
        .filter(|c| !c.is_empty())
        .map_or(Hit::NoCode, Hit::Code)
}

/// The arbitre page to return to after consent: `origin` must be `http://localhost:<port>` or
/// `http://127.0.0.1:<port>` (nothing else is ever put in the page).
pub fn back_url(origin: &str) -> Option<String> {
    let port = origin
        .strip_prefix("http://localhost:")
        .or_else(|| origin.strip_prefix("http://127.0.0.1:"))?;
    (!port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()))
        .then(|| format!("{origin}/#/settings"))
}

/// A callback answer: plain text, or with `back` a page that sends the user back to arbitre.
/// No redirect nor link: arbitre refuses a cross-site navigation (rule 3.2), its tab polls instead.
fn reply(status: u16, msg: &str, back: Option<&str>) -> Response<std::io::Cursor<Vec<u8>>> {
    let Some(back) = back.filter(|_| status == 200) else {
        return Response::from_string(msg).with_status_code(status);
    };
    let html = format!(
        "<!doctype html><meta charset=utf-8><p>{msg}.</p>\
         <p>Close this tab and go back to arbitre at {back}: it shows the connection.</p>"
    );
    let ct = tiny_http::Header::from_bytes("Content-Type", "text/html; charset=utf-8")
        .expect("static header");
    Response::from_string(html).with_header(ct)
}

/// A listener on `127.0.0.1`, port chosen by the system.
pub struct Listener {
    server: Server,
    pub port: u16,
}

impl Listener {
    pub fn bind() -> Result<Self, ConnectError> {
        let server = Server::http("127.0.0.1:0").map_err(|_| ConnectError::Listen)?;
        let port = server
            .server_addr()
            .to_ip()
            .ok_or(ConnectError::Listen)?
            .port();
        Ok(Self { server, port })
    }

    /// The code of the first request that carries `state`; the deadline gives `StateMismatch`
    /// when only wrong-state callbacks arrived, else `Timeout`.
    pub fn wait(
        &self,
        state: &str,
        wait: Duration,
        back: Option<&str>,
    ) -> Result<String, ConnectError> {
        let end = Instant::now() + wait;
        let mut mismatch = false;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(if mismatch {
                    ConnectError::StateMismatch
                } else {
                    ConnectError::Timeout
                });
            }
            let req = match self.server.recv_timeout(left) {
                Ok(Some(r)) => r,
                Ok(None) => continue,
                Err(_) => return Err(ConnectError::Listen),
            };
            let hit = classify(req.method() == &Method::Get, req.url(), state);
            let (status, page) = match &hit {
                Hit::Stray => (404, "not found"),
                Hit::Wrong => (400, "wrong state"),
                Hit::Denied | Hit::NoCode => {
                    (200, "arbitre was not connected: back to the terminal")
                }
                Hit::Code(_) => (200, "arbitre is connected: you can close this tab"),
            };
            let _ = req.respond(reply(status, page, back));
            match hit {
                Hit::Stray => {}
                Hit::Wrong => mismatch = true,
                Hit::Denied => return Err(ConnectError::ConsentDenied),
                Hit::NoCode => return Err(ConnectError::NoCode),
                Hit::Code(c) => return Ok(c),
            }
        }
    }
}

/// The account's email from an id_token received straight from the token endpoint over TLS:
/// decoded, not signature-verified (`ponytail:` verify against Google's keys if it ever gates
/// access; RG-ST10-5). Cheap checks refuse a token for another client or account.
pub fn id_token_email(jwt: &str, client_id: &str, now_s: u64) -> Result<String, ConnectError> {
    let payload = jwt
        .split('.')
        .nth(1)
        .and_then(unb64url)
        .and_then(|p| serde_json::from_slice::<Value>(&p).ok())
        .ok_or(ConnectError::BadIdToken)?;
    let aud = &payload["aud"];
    if !(aud == client_id
        || aud
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x == client_id)))
    {
        return Err(ConnectError::IdAudience);
    }
    if !["https://accounts.google.com", "accounts.google.com"]
        .contains(&payload["iss"].as_str().unwrap_or_default())
    {
        return Err(ConnectError::IdIssuer);
    }
    if !payload["exp"].as_u64().is_some_and(|e| e > now_s) {
        return Err(ConnectError::IdExpired);
    }
    // Google sends a boolean; a string "false" is read the same.
    if payload["email_verified"] == false || payload["email_verified"] == "false" {
        return Err(ConnectError::IdUnverified);
    }
    let email = payload["email"]
        .as_str()
        .filter(|e| !e.is_empty())
        .ok_or(ConnectError::IdNoEmail)?;
    if valid_account(email) {
        Ok(email.into())
    } else {
        Err(ConnectError::IdAccount)
    }
}

/// Runs the consent: `open` is given the URL (open the browser and show it, it holds no secret).
/// Returns the connected account id; on any error nothing is stored.
pub fn connect(
    transport: &dyn Transport,
    store: &Store,
    client: &Client<'_>,
    open: &dyn Fn(&str),
    wait: Duration,
    now_s: u64,
) -> Result<String, ConnectError> {
    connect_with(transport, store, client, open, wait, now_s, &|_| true, None)
}

/// `connect`, where `accept` sees the account before anything is saved (`Rejected` if false);
/// `back` (from `back_url`) is where the browser page returns to.
#[allow(clippy::too_many_arguments)] // ponytail: group into a struct at the next parameter
pub fn connect_with(
    transport: &dyn Transport,
    store: &Store,
    client: &Client<'_>,
    open: &dyn Fn(&str),
    wait: Duration,
    now_s: u64,
    accept: &dyn Fn(&str) -> bool,
    back: Option<&str>,
) -> Result<String, ConnectError> {
    let verifier = verifier()?;
    let state: String = random::<32>()?.iter().map(|b| format!("{b:02x}")).collect();
    let listener = Listener::bind()?;
    let redirect = format!("http://127.0.0.1:{}", listener.port);
    open(&auth_url(
        client.id,
        &redirect,
        &challenge(&verifier),
        &state,
    ));
    let code = listener.wait(&state, wait, back)?;
    drop(listener);

    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("code_verifier", verifier.as_str()),
        ("redirect_uri", redirect.as_str()),
        ("client_id", client.id),
    ];
    if let Some(s) = client.secret {
        form.push(("client_secret", s));
    }
    let req = Request {
        url: TOKEN_URL.into(),
        bearer: None,
        form,
        timeout_ms: CALL_MS,
        ..Default::default()
    };
    let r = transport
        .send(&req)
        .map_err(|_| ConnectError::TokenExchange)?;
    let body: Value = serde_json::from_str(&r.body).map_err(|_| ConnectError::TokenExchange)?;
    if !(200..300).contains(&r.status) {
        return Err(ConnectError::TokenExchange);
    }
    let refresh = body["refresh_token"]
        .as_str()
        .ok_or(ConnectError::NoRefreshToken)?;
    let jwt = body["id_token"].as_str().ok_or(ConnectError::BadIdToken)?;
    let account = id_token_email(jwt, client.id, now_s)?;
    if !accept(&account) {
        return Err(ConnectError::Rejected);
    }
    let cred = Credential {
        client_id: client.id.into(),
        client_secret: client.secret.map(String::from),
        refresh_token: refresh.into(),
    };
    store
        .save(&account, &cred)
        .map_err(|_| ConnectError::Store)?;
    Ok(account)
}

/// What `disconnect` did at Google; the local credential is gone either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disconnected {
    pub revoked: bool,
}

/// Revokes the refresh token at Google, then deletes the credential. A revoke that cannot be
/// made (offline, keychain unreadable) does not keep the credential: `revoked` says so.
pub fn disconnect(
    transport: &dyn Transport,
    store: &Store,
    account: &str,
) -> Result<Disconnected, Unavailable> {
    let revoked = match store.load(account) {
        Ok(Some(c)) => {
            let req = Request {
                url: REVOKE_URL.into(),
                bearer: None,
                form: vec![("token", c.refresh_token.as_str())],
                timeout_ms: CALL_MS,
                ..Default::default()
            };
            matches!(transport.send(&req), Ok(r) if (200..300).contains(&r.status))
        }
        _ => false,
    };
    store.delete(account)?;
    Ok(Disconnected { revoked })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::sync::Mutex;

    use super::*;
    use crate::http::{Response as Http, TransportError};

    const CODE: &str = "code-marker-3c9d";
    const SECRET: &str = "CS-marker-91bc";
    const FAR: u64 = 4_102_444_800;

    fn get(port: u16, target: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            s,
            "GET {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    fn jwt(payload: &str) -> String {
        format!("e30.{}.sig", b64url(payload.as_bytes()))
    }

    fn id_token(extra: &str) -> String {
        jwt(&format!(
            r#"{{"aud":"cid.example","iss":"https://accounts.google.com","exp":{FAR},"email":"pilot@example.com"{extra}}}"#
        ))
    }

    #[test]
    fn case_36_the_challenge_of_the_rfc_7636_vector() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn verifiers_are_64_unreserved_characters_and_differ() {
        let (a, b) = (verifier().unwrap(), verifier().unwrap());
        assert_eq!(a.len(), 64);
        assert!(a.bytes().all(|c| UNRESERVED.contains(&c)), "{a}");
        assert_ne!(a, b);
    }

    #[test]
    fn base64url_has_no_padding_and_round_trips() {
        assert_eq!(b64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(b64url(b"a"), "YQ");
        assert_eq!(b64url(b"abc"), "YWJj");
        assert_eq!(unb64url("-_8"), Some(vec![0xfb, 0xff]));
        assert_eq!(unb64url("YQ"), Some(b"a".to_vec()));
        assert_eq!(unb64url("Y"), None);
        assert_eq!(unb64url("Y+Q"), None);
    }

    #[test]
    fn case_35_the_authorization_url_has_the_exact_parameters() {
        let u = auth_url("cid.example", "http://127.0.0.1:4242", "CHAL", "ST");
        let (base, q) = u.split_once('?').unwrap();
        assert_eq!(base, "https://accounts.google.com/o/oauth2/v2/auth");
        let got = query(&format!("/?{q}")).1;
        let want = [
            ("client_id", "cid.example"),
            ("redirect_uri", "http://127.0.0.1:4242"),
            ("response_type", "code"),
            ("scope", SCOPE),
            ("code_challenge", "CHAL"),
            ("code_challenge_method", "S256"),
            ("state", "ST"),
            ("access_type", "offline"),
            ("prompt", "consent"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()));
        assert_eq!(got, want);
        assert_eq!(
            SCOPE,
            "openid email https://www.googleapis.com/auth/calendar.events"
        );
    }

    #[test]
    fn query_decodes_percent_and_plus() {
        let (path, q) = query("/cb?code=4%2F0A%2Bb&x=a+b&flag");
        assert_eq!(path, "/cb");
        assert_eq!(
            q,
            [("code", "4/0A+b"), ("x", "a b"), ("flag", "")].map(|(k, v)| (k.into(), v.into()))
        );
    }

    #[test]
    fn classify_needs_the_state_before_anything_else() {
        let c = |get, t| classify(get, t, "S");
        assert_eq!(c(true, "/?code=C&state=S"), Hit::Code("C".into()));
        assert_eq!(c(true, "/?code=C&state=X"), Hit::Wrong);
        assert_eq!(c(true, "/?code=C"), Hit::Wrong);
        assert_eq!(c(true, "/?error=access_denied"), Hit::Wrong);
        assert_eq!(c(true, "/?error=access_denied&state=S"), Hit::Denied);
        assert_eq!(c(true, "/?state=S"), Hit::NoCode);
        assert_eq!(c(true, "/?code=&state=S"), Hit::NoCode);
        assert_eq!(c(true, "/favicon.ico"), Hit::Stray);
        assert_eq!(c(false, "/?code=C&state=S"), Hit::Stray);
    }

    #[test]
    fn cases_37_42_a_stray_or_wrong_state_request_does_not_end_the_wait() {
        let l = Listener::bind().unwrap();
        let port = l.port;
        let t = std::thread::spawn(move || {
            let stray = get(port, "/favicon.ico");
            let wrong = get(port, "/?code=bad&state=other");
            let right = get(port, "/?code=good&state=S");
            (stray, wrong, right)
        });
        assert_eq!(l.wait("S", Duration::from_secs(5), None), Ok("good".into()));
        let (stray, wrong, right) = t.join().unwrap();
        assert!(stray.starts_with("HTTP/1.1 404"), "{stray}");
        assert!(wrong.starts_with("HTTP/1.1 400"), "{wrong}");
        assert!(right.starts_with("HTTP/1.1 200"), "{right}");
    }

    #[test]
    fn case_37_only_wrong_states_end_in_state_mismatch_at_the_deadline() {
        let l = Listener::bind().unwrap();
        let port = l.port;
        let t = std::thread::spawn(move || get(port, "/?code=bad&state=other"));
        assert_eq!(
            l.wait("S", Duration::from_millis(400), None),
            Err(ConnectError::StateMismatch)
        );
        t.join().unwrap();
    }

    #[test]
    fn case_39_no_callback_is_a_timeout() {
        let l = Listener::bind().unwrap();
        let t = Instant::now();
        assert_eq!(
            l.wait("S", Duration::from_millis(200), None),
            Err(ConnectError::Timeout)
        );
        assert!(t.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn case_38_a_refusal_in_the_browser_is_consent_denied() {
        let l = Listener::bind().unwrap();
        let port = l.port;
        let t = std::thread::spawn(move || get(port, "/?error=access_denied&state=S"));
        assert_eq!(
            l.wait("S", Duration::from_secs(5), None),
            Err(ConnectError::ConsentDenied)
        );
        t.join().unwrap();
    }

    #[test]
    fn case_37b_the_id_token_must_be_for_this_client_and_a_safe_account() {
        let now = 1_700_000_000;
        assert_eq!(
            id_token_email(&id_token(""), "cid.example", now).as_deref(),
            Ok("pilot@example.com")
        );
        assert_eq!(
            id_token_email(&id_token(r#","email_verified":true"#), "cid.example", now).as_deref(),
            Ok("pilot@example.com")
        );
        let bad = |t: String, now| id_token_email(&t, "cid.example", now);
        assert!(bad(id_token(r#","email_verified":false"#), now).is_err());
        assert!(bad(id_token(""), FAR).is_err(), "expired");
        assert!(id_token_email(&id_token(""), "another-client", now).is_err());
        let claims = |iss: &str, email: &str| {
            jwt(&format!(
                r#"{{"aud":"cid.example","iss":"{iss}","exp":{FAR}{email}}}"#
            ))
        };
        let mail = |m: &str| format!(r#","email":"{m}""#);
        assert_eq!(
            id_token_email(
                &claims("accounts.google.com", &mail("a@example.com")),
                "cid.example",
                now
            )
            .as_deref(),
            Ok("a@example.com")
        );
        for t in [
            claims("https://evil.example", &mail("a@example.com")),
            claims("accounts.google.com", &mail("a/b@example.com")),
            claims("accounts.google.com", &mail("a\\nb@example.com")),
            claims("accounts.google.com", ""),
            "not-a-jwt".into(),
        ] {
            assert!(bad(t.clone(), now).is_err(), "{t}");
        }
    }

    #[test]
    fn each_failed_check_has_its_own_error() {
        let now = 1_700_000_000;
        let tok = |aud: &str, iss: &str, exp: u64, rest: &str| {
            jwt(&format!(
                r#"{{"aud":{aud},"iss":"{iss}","exp":{exp}{rest}}}"#
            ))
        };
        let g = "https://accounts.google.com";
        let mail = r#","email":"a@example.com""#;
        let check = |t: String| id_token_email(&t, "cid.example", now);
        let cid = r#""cid.example""#;
        assert_eq!(
            check(tok(cid, g, FAR, mail)).as_deref(),
            Ok("a@example.com")
        );
        // aud as a list is valid when it holds the client
        assert_eq!(
            check(tok(r#"["x","cid.example"]"#, g, FAR, mail)).as_deref(),
            Ok("a@example.com")
        );
        for (t, want) in [
            (tok(r#""other""#, g, FAR, mail), ConnectError::IdAudience),
            (tok(r#"["x"]"#, g, FAR, mail), ConnectError::IdAudience),
            (
                tok(cid, "https://evil.example", FAR, mail),
                ConnectError::IdIssuer,
            ),
            (tok(cid, g, 5, mail), ConnectError::IdExpired),
            (tok(cid, g, FAR, ""), ConnectError::IdNoEmail),
            (tok(cid, g, FAR, r#","email":"""#), ConnectError::IdNoEmail),
            (
                tok(cid, g, FAR, &format!(r#"{mail},"email_verified":false"#)),
                ConnectError::IdUnverified,
            ),
            (
                tok(cid, g, FAR, &format!(r#"{mail},"email_verified":"false""#)),
                ConnectError::IdUnverified,
            ),
            (
                tok(cid, g, FAR, r#","email":"a/b@example.com""#),
                ConnectError::IdAccount,
            ),
            ("not-a-jwt".into(), ConnectError::BadIdToken),
        ] {
            assert_eq!(check(t.clone()), Err(want), "{t}");
        }
        let ids: Vec<_> = [
            ConnectError::BadIdToken,
            ConnectError::IdAudience,
            ConnectError::IdIssuer,
            ConnectError::IdExpired,
            ConnectError::IdNoEmail,
            ConnectError::IdUnverified,
            ConnectError::IdAccount,
        ]
        .map(ConnectError::id)
        .into();
        assert_eq!(
            ids,
            [
                "bad_id_token",
                "id_token_audience",
                "id_token_issuer",
                "id_token_expired",
                "id_token_no_email",
                "id_token_unverified",
                "id_token_account"
            ]
        );
    }

    #[test]
    fn back_url_accepts_only_a_local_origin() {
        assert_eq!(
            back_url("http://localhost:8406").as_deref(),
            Some("http://localhost:8406/#/settings")
        );
        assert!(back_url("http://127.0.0.1:18406").is_some());
        for o in [
            "http://evil.example:8406",
            "http://localhost:",
            "http://localhost:84a6",
            "http://localhost:8406/\"><script>",
            "https://localhost:8406",
            "",
        ] {
            assert_eq!(back_url(o), None, "{o}");
        }
    }

    #[test]
    fn the_callback_page_names_arbitre_without_redirecting_and_only_with_the_right_state() {
        let back = "http://localhost:8406/#/settings";
        let l = Listener::bind().unwrap();
        let port = l.port;
        let t = std::thread::spawn(move || {
            let wrong = get(port, "/?code=bad&state=other");
            let right = get(port, "/?code=good&state=S");
            (wrong, right)
        });
        assert_eq!(
            l.wait("S", Duration::from_secs(5), Some(back)),
            Ok("good".into())
        );
        let (wrong, right) = t.join().unwrap();
        assert!(!wrong.contains("localhost:8406"), "{wrong}");
        assert!(right.contains("text/html"), "{right}");
        assert!(
            right.contains(&format!("go back to arbitre at {back}")),
            "{right}"
        );
        assert!(
            !right.contains("http-equiv") && !right.contains("<a "),
            "{right}"
        );
    }

    type Seen = (String, Vec<(String, String)>);

    /// Records each form it is sent and answers a canned body.
    struct Fake {
        body: String,
        status: u16,
        seen: Mutex<Vec<Seen>>,
    }

    impl Fake {
        fn new(status: u16, body: &str) -> Self {
            Self {
                body: body.into(),
                status,
                seen: Mutex::default(),
            }
        }
    }

    impl Transport for Fake {
        fn send(&self, r: &Request<'_>) -> Result<Http, TransportError> {
            let form = r.form.iter().map(|(k, v)| (k.to_string(), v.to_string()));
            self.seen
                .lock()
                .unwrap()
                .push((r.url.clone(), form.collect()));
            Ok(Http {
                status: self.status,
                body: self.body.clone(),
            })
        }
    }

    fn token(extra: &str, id: &str) -> String {
        format!(r#"{{"access_token":"at-x","expires_in":3599,"id_token":"{id}"{extra}}}"#)
    }

    /// A browser that sends `code` back with the URL's own state.
    fn browser(code: &'static str, state_ok: bool) -> impl Fn(&str) {
        move |url: &str| {
            let q = query(&format!("/?{}", url.split_once('?').unwrap().1)).1;
            let find = |k: &str| q.iter().find(|(n, _)| n == k).unwrap().1.clone();
            let port: u16 = find("redirect_uri")
                .rsplit(':')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let state = if state_ok {
                find("state")
            } else {
                "other".into()
            };
            std::thread::spawn(move || get(port, &format!("/?code={code}&state={state}")));
        }
    }

    fn run(store: &Store, fake: &Fake, secret: Option<&str>) -> Result<String, ConnectError> {
        let client = Client {
            id: "cid.example",
            secret,
        };
        connect(
            fake,
            store,
            &client,
            &browser(CODE, true),
            Duration::from_secs(5),
            1_700_000_000,
        )
    }

    #[test]
    fn cases_41_44_connect_stores_under_the_email_and_replaces_on_a_second_run() {
        let store = Store::memory();
        let ok = token(r#","refresh_token":"RT-marker-1""#, &id_token(""));
        let fake = Fake::new(200, &ok);
        assert_eq!(
            run(&store, &fake, Some(SECRET)).as_deref(),
            Ok("pilot@example.com")
        );
        assert_eq!(store.list().unwrap(), ["pilot@example.com"]);
        let c = store.load("pilot@example.com").unwrap().unwrap();
        assert_eq!(
            (
                c.client_id.as_str(),
                c.client_secret.as_deref(),
                c.refresh_token.as_str()
            ),
            ("cid.example", Some(SECRET), "RT-marker-1")
        );
        let seen = fake.seen.lock().unwrap();
        let (url, form) = &seen[0];
        assert_eq!(url, "https://oauth2.googleapis.com/token");
        let f = |k: &str| form.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(f("grant_type"), Some("authorization_code"));
        assert_eq!(f("code"), Some(CODE));
        assert_eq!(f("client_secret"), Some(SECRET));
        assert!(f("redirect_uri").unwrap().starts_with("http://127.0.0.1:"));
        assert_eq!(f("code_verifier").unwrap().len(), 64);
        drop(seen);
        let again = Fake::new(
            200,
            &token(r#","refresh_token":"RT-marker-2""#, &id_token("")),
        );
        run(&store, &again, None).unwrap();
        assert_eq!(store.list().unwrap(), ["pilot@example.com"]);
        let c = store.load("pilot@example.com").unwrap().unwrap();
        assert_eq!(
            (c.refresh_token.as_str(), c.client_secret),
            ("RT-marker-2", None)
        );
    }

    #[test]
    fn case_40_a_token_without_refresh_token_stores_nothing() {
        let store = Store::memory();
        let fake = Fake::new(200, &token("", &id_token("")));
        assert_eq!(run(&store, &fake, None), Err(ConnectError::NoRefreshToken));
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn an_account_the_caller_refuses_is_never_stored() {
        let store = Store::memory();
        let ok = token(r#","refresh_token":"RT-marker-1""#, &id_token(""));
        let client = Client {
            id: "cid.example",
            secret: None,
        };
        let go = |accept: &dyn Fn(&str) -> bool| {
            connect_with(
                &Fake::new(200, &ok),
                &store,
                &client,
                &browser(CODE, true),
                Duration::from_secs(5),
                1_700_000_000,
                accept,
                None,
            )
        };
        let seen = Mutex::new(Vec::new());
        let no = |a: &str| {
            seen.lock().unwrap().push(a.to_string());
            false
        };
        assert_eq!(go(&no), Err(ConnectError::Rejected));
        assert_eq!(*seen.lock().unwrap(), ["pilot@example.com"]);
        assert!(store.list().unwrap().is_empty());
        assert_eq!(go(&|_| true).as_deref(), Ok("pilot@example.com"));
        assert_eq!(store.list().unwrap(), ["pilot@example.com"]);
    }

    #[test]
    fn a_wrong_audience_a_failed_exchange_or_a_missing_id_token_store_nothing() {
        let store = Store::memory();
        let rt = r#","refresh_token":"RT-marker-1""#;
        let other = jwt(&format!(
            r#"{{"aud":"another","iss":"accounts.google.com","exp":{FAR},"email":"a@example.com"}}"#
        ));
        for (fake, want) in [
            (Fake::new(200, &token(rt, &other)), ConnectError::IdAudience),
            (
                Fake::new(400, r#"{"error":"invalid_grant"}"#),
                ConnectError::TokenExchange,
            ),
            (Fake::new(200, "not json"), ConnectError::TokenExchange),
            (
                Fake::new(200, r#"{"refresh_token":"x"}"#),
                ConnectError::BadIdToken,
            ),
        ] {
            assert_eq!(run(&store, &fake, None), Err(want));
        }
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn a_callback_with_the_wrong_state_never_reaches_the_token_endpoint() {
        let store = Store::memory();
        let fake = Fake::new(
            200,
            &token(r#","refresh_token":"RT-marker-1""#, &id_token("")),
        );
        let client = Client {
            id: "cid.example",
            secret: None,
        };
        let r = connect(
            &fake,
            &store,
            &client,
            &browser(CODE, false),
            Duration::from_millis(500),
            1_700_000_000,
        );
        assert_eq!(r, Err(ConnectError::StateMismatch));
        assert!(fake.seen.lock().unwrap().is_empty());
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn disconnect_revokes_then_deletes_and_deletes_even_when_the_revoke_fails() {
        let store = Store::memory();
        let cred = Credential {
            client_id: "cid.example".into(),
            client_secret: None,
            refresh_token: "RT-marker-1".into(),
        };
        store.save("a@example.com", &cred).unwrap();
        let fake = Fake::new(200, "");
        assert_eq!(
            disconnect(&fake, &store, "a@example.com"),
            Ok(Disconnected { revoked: true })
        );
        let seen = fake.seen.lock().unwrap();
        assert_eq!(seen[0].0, "https://oauth2.googleapis.com/revoke");
        assert_eq!(
            seen[0].1,
            [("token".to_string(), "RT-marker-1".to_string())]
        );
        assert!(store.list().unwrap().is_empty());
        drop(seen);
        store.save("a@example.com", &cred).unwrap();
        let down = Fake::new(503, "");
        assert_eq!(
            disconnect(&down, &store, "a@example.com"),
            Ok(Disconnected { revoked: false })
        );
        assert!(store.list().unwrap().is_empty());
        assert_eq!(store.load("a@example.com"), Ok(None));
    }
}
