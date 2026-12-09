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
    (r.code, failure(&doc(&r)).2)
}

#[test]
fn cli_without_session_is_refused_pilot_only() {
    assert_eq!(refusal(None), (1, "pilot_only".into()));
}

#[test]
fn cli_with_session_is_refused_pilot_only() {
    assert_eq!(refusal(Some("s1")), (1, "pilot_only".into()));
}
