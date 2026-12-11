//! Exposure rules of `arbitre serve`, pure (ST-35 RG-ST35-3.1 to 3.4, 3.7). No I/O.

/// Largest accepted request body (RG-ST35-3.7).
pub const MAX_BODY: u64 = 1 << 20;

/// What a route is, for the method and header rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Static file, plain page, manifest.
    Page,
    /// `GET /api/...`: a read, the action list, the change signal.
    Read,
    /// `POST /api/<write>`.
    Write,
}

/// `Host` values (all of them) name this server: exactly one, `localhost:p` or `127.0.0.1:p`.
pub fn host_ok(hosts: &[&str], port: u16) -> bool {
    let [h] = hosts else { return false };
    let h = h.to_ascii_lowercase();
    h == format!("localhost:{port}") || h == format!("127.0.0.1:{port}")
}

fn own_origin(o: &str, port: u16) -> bool {
    o == format!("http://localhost:{port}") || o == format!("http://127.0.0.1:{port}")
}

/// A write needs exactly one own `Origin`; any `/api/` request with a foreign `Origin` is refused.
pub fn origin_ok(method: &str, path: &str, origins: &[&str], port: u16) -> bool {
    if !matches!(method, "GET" | "HEAD") {
        return matches!(origins, [o] if own_origin(o, port));
    }
    !path.starts_with("/api/") || origins.iter().all(|o| own_origin(o, port))
}

/// The pilot route needs exactly one own `Origin` and `Sec-Fetch-Site: same-origin` (RG-ST36-5.1).
pub fn pilot_origin_ok(origins: &[&str], fetch_sites: &[&str], port: u16) -> bool {
    matches!(origins, [o] if own_origin(o, port)) && matches!(fetch_sites, ["same-origin"])
}

/// The principal of an `/api/` request (ST-140); `Host` has already passed.
pub fn principal_of_request(
    method: &str,
    origins: &[&str],
    fetch_sites: &[&str],
    port: u16,
    presence_ok: bool,
) -> arbitre_core::Principal {
    use arbitre_core::Principal;
    // ponytail: every header is free for a local process; Touch ID is the only real boundary for pilot actions.
    if presence_ok {
        return Principal::Pilot;
    }
    let page = if matches!(method, "GET" | "HEAD") {
        matches!(fetch_sites, ["same-origin"])
    } else {
        pilot_origin_ok(origins, fetch_sites, port)
    };
    if page {
        Principal::LocalCli
    } else {
        Principal::UntrustedClient
    }
}

/// `Sec-Fetch-Site`, when sent, is `same-origin` or `none` (P-18).
pub fn fetch_site_ok(values: &[&str]) -> bool {
    values.iter().all(|v| matches!(*v, "same-origin" | "none"))
}

pub fn method_allowed(kind: Kind, method: &str) -> bool {
    match kind {
        Kind::Page | Kind::Read => matches!(method, "GET" | "HEAD"),
        Kind::Write => method == "POST",
    }
}

/// Headers of every response; never any `Access-Control-*`.
pub fn security_headers(kind: Kind) -> Vec<(&'static str, &'static str)> {
    // Scripts and styles from the same origin only: the React build has no inline script (ST-46).
    let mut h = vec![
        (
            "Content-Security-Policy",
            "default-src 'self'; img-src 'self' data:; frame-ancestors 'none'",
        ),
        ("X-Content-Type-Options", "nosniff"),
    ];
    if kind != Kind::Page {
        h.push(("Cache-Control", "no-store"));
    }
    h
}

/// A declared `Content-Length` within the bound (an undeclared one is bounded while reading).
pub fn body_ok(content_length: Option<u64>) -> bool {
    content_length.is_none_or(|n| n <= MAX_BODY)
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: u16 = 8406;

    #[test]
    fn host_rows() {
        assert!(host_ok(&["localhost:8406"], P));
        assert!(host_ok(&["127.0.0.1:8406"], P));
        assert!(host_ok(&["LOCALHOST:8406"], P));
        assert!(!host_ok(&["evil.test:8406"], P));
        assert!(!host_ok(&["localhost.evil.test:8406"], P));
        assert!(!host_ok(&["evil.localhost:8406"], P));
        assert!(!host_ok(&["localhost:9999"], P));
        assert!(!host_ok(&["[::1]:8406"], P));
        assert!(!host_ok(&["0.0.0.0:8406"], P));
        assert!(!host_ok(&["localhost.:8406"], P));
        assert!(!host_ok(&["localhost"], P));
        assert!(!host_ok(&[], P));
        assert!(!host_ok(&["localhost:8406", "localhost:8406"], P));
    }

    #[test]
    fn origin_rows() {
        let w = |o: &[&str]| origin_ok("POST", "/api/x", o, P);
        assert!(w(&["http://localhost:8406"]));
        assert!(w(&["http://127.0.0.1:8406"]));
        assert!(!w(&["https://evil.test"]));
        assert!(!w(&["null"]));
        assert!(!w(&[]));
        assert!(!w(&["http://localhost:8406", "http://localhost:8406"]));
        assert!(!w(&["http://localhost:9999"]));
        assert!(origin_ok("GET", "/api/x", &[], P));
        assert!(origin_ok("GET", "/api/x", &["http://localhost:8406"], P));
        assert!(!origin_ok("GET", "/api/x", &["https://evil.test"], P));
        assert!(origin_ok("GET", "/", &["https://evil.test"], P));
        assert!(!origin_ok("DELETE", "/", &[], P));
    }

    #[test]
    fn fetch_site_rows() {
        assert!(fetch_site_ok(&[]));
        assert!(fetch_site_ok(&["same-origin"]));
        assert!(fetch_site_ok(&["none"]));
        assert!(!fetch_site_ok(&["cross-site"]));
        assert!(!fetch_site_ok(&["same-site"]));
        assert!(!fetch_site_ok(&["same-origin", "cross-site"]));
    }

    #[test]
    fn methods() {
        assert!(method_allowed(Kind::Read, "GET") && method_allowed(Kind::Page, "HEAD"));
        assert!(!method_allowed(Kind::Read, "POST") && !method_allowed(Kind::Page, "OPTIONS"));
        assert!(method_allowed(Kind::Write, "POST"));
        assert!(!method_allowed(Kind::Write, "GET") && !method_allowed(Kind::Write, "OPTIONS"));
    }

    #[test]
    fn headers() {
        for k in [Kind::Page, Kind::Read, Kind::Write] {
            let h = security_headers(k);
            let get = |n: &str| h.iter().find(|(k, _)| *k == n).map(|(_, v)| *v);
            let csp = get("Content-Security-Policy").unwrap();
            assert!(csp.contains("frame-ancestors 'none'"));
            assert!(csp.starts_with("default-src 'self';"));
            assert!(!csp.contains("unsafe"), "{csp}");
            assert_eq!(get("X-Content-Type-Options"), Some("nosniff"));
            assert_eq!(
                get("Cache-Control"),
                (k != Kind::Page).then_some("no-store")
            );
            assert!(h.iter().all(|(n, _)| !n.starts_with("Access-Control-")));
        }
    }

    #[test]
    fn body_bound() {
        assert!(body_ok(Some(1 << 20)));
        assert!(!body_ok(Some((1 << 20) + 1)));
        assert!(body_ok(None));
    }

    use arbitre_core::Principal;

    const OWN: &str = "http://localhost:8406";
    const SAME: &str = "same-origin";

    fn principal(method: &str, origins: &[&str], sites: &[&str], secret: bool) -> Principal {
        principal_of_request(method, origins, sites, P, secret)
    }

    #[test]
    fn the_window_secret_makes_a_pilot_whatever_the_headers() {
        for (m, o, s) in [
            ("GET", vec![], vec![SAME]),
            ("GET", vec![], vec![]),
            ("POST", vec![OWN], vec![SAME]),
            ("POST", vec![OWN], vec![]),
        ] {
            assert_eq!(
                principal(m, &o, &s, true),
                Principal::Pilot,
                "{m} {o:?} {s:?}"
            );
        }
    }

    #[test]
    fn page_evidence_without_the_secret_is_local_cli() {
        assert_eq!(principal("GET", &[], &[SAME], false), Principal::LocalCli);
        assert_eq!(
            principal("GET", &[OWN], &[SAME], false),
            Principal::LocalCli
        );
        assert_eq!(
            principal("POST", &[OWN], &[SAME], false),
            Principal::LocalCli
        );
        let ip = "http://127.0.0.1:8406";
        assert_eq!(
            principal("POST", &[ip], &[SAME], false),
            Principal::LocalCli
        );
    }

    #[test]
    fn no_page_evidence_and_no_secret_is_untrusted() {
        for (m, o, s) in [
            ("GET", vec![], vec![]),
            ("GET", vec![], vec!["none"]),
            ("POST", vec![OWN], vec![]),
            ("POST", vec![OWN], vec!["none"]),
            ("POST", vec![], vec![SAME]),
            ("POST", vec!["https://evil.test"], vec![SAME]),
            ("POST", vec![OWN, OWN], vec![SAME]),
            ("POST", vec![OWN], vec![SAME, SAME]),
        ] {
            let p = principal(m, &o, &s, false);
            assert_eq!(p, Principal::UntrustedClient, "{m} {o:?} {s:?}");
        }
    }
}
