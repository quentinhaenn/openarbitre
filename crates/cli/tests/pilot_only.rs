//! ST-105 T-2 (CASE-105-5): the CLI refuses a `pilot_only` action with or without a session.

mod support;

use support::*;

/// `agents settings session-limit` is `pilot_only`; the refusal comes before any store access.
fn refusal(session: Option<&str>) -> (i32, String) {
    let home = tmp("pilot-only-cli");
    let mut c = cmd(
        &home,
        &[
            "agents",
            "settings",
            "session-limit",
            "--n-sessions",
            "2",
            "--json",
        ],
    );
    if let Some(s) = session {
        c.env("ARBITRE_SESSION", s);
    }
    let r = run(&mut c);
    assert!(
        !holds_db(&home),
        "a refused call created a store under {home:?}"
    );
    (r.code, failure(&doc(&r)).2)
}

/// True when an `arbitre.db` exists anywhere under `dir` (RG-STA1-9.3: store untouched).
fn holds_db(dir: &std::path::Path) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let p = e.path();
            p.file_name().is_some_and(|n| n == "arbitre.db") || (p.is_dir() && holds_db(&p))
        })
}

#[test]
fn cli_without_session_is_refused_pilot_only() {
    assert_eq!(refusal(None), (1, "pilot_only".into()));
}

#[test]
fn cli_with_session_is_refused_pilot_only() {
    assert_eq!(refusal(Some("s1")), (1, "pilot_only".into()));
}
