//! `diff.verdict.set` and `.list` through `routes::handle` with the real dispatcher (ST-27 T-3;
//! cases 7, 10, 31, 33). The stored summary carries no `decisions` until ST-26 PR 4, so a set that
//! passes the gate ends in `decisions_unavailable`: the written path is covered at module level
//! (`wiring/diff_verdict_tests.rs`) and gets one end-to-end test when PR 4 lands.

use arbitre_core::{
    Author, Change, LocalChange, Position, RecordId, Store, Write, state_change, state_record,
};
use arbitre_diff::summary::Summary;
use arbitre_sqlite::{Options, SqliteStore};

use super::*;

const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SET: &str = "pilot/diff.verdict.set";
const INPUT: &str = r#"{"pr":"acme/app#7","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","decision":"dependency:Cargo.toml:serde","state":"accepted"}"#;

/// A store with `diff` enabled and the summary of `HEAD` stored without `decisions`.
fn with_summary(tag: &str, open: bool) -> Fx {
    let f = if open {
        Fx::enrolled_open(tag)
    } else {
        fx(tag)
    };
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let device = crate::store::wait(store.device()).unwrap();
    let summary = Summary {
        head: HEAD.into(),
        base: "c".repeat(40),
        rules: vec![],
        zones: vec![],
    };
    let local = |record, change| LocalChange {
        record,
        change,
        author: Author::System,
    };
    let record = RecordId {
        module: "diff".into(),
        category: "summary".into(),
        id: HEAD.into(),
    };
    let changes = [
        local(state_record(device), state_change("diff", true)),
        local(record, Change::field("body", &summary.to_body())),
    ];
    block_on(store.apply_local(NOW, &changes)).unwrap().unwrap();
    f
}

fn log(f: &Fx) -> Vec<Write> {
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let w = block_on(store.writes_since(Position::START))
        .unwrap()
        .unwrap();
    w.into_iter().map(|(_, w)| w).collect()
}

fn real(f: &Fx, method: &str, url: &str, body: &str) -> Resp {
    request_via(f, crate::call::call, method, url, body, |_| {})
}

fn body(input: &str) -> String {
    format!(r#"{{"input":{input}}}"#)
}

#[test]
fn case07_window_closed_is_presence_required_and_nothing_is_written() {
    let f = with_summary("v-closed", false);
    let before = log(&f);
    let r = real(&f, "POST", &format!("/api/{SET}"), &body(INPUT));
    assert_eq!(r.id(), "presence_required");
    assert_eq!(log(&f), before);
}

#[test]
fn case10_generic_route_refuses_the_pilot_action_even_with_the_window_open() {
    let f = with_summary("v-generic", true);
    let before = log(&f);
    let r = real(&f, "POST", "/api/diff.verdict.set", INPUT);
    assert_eq!(r.id(), "presence_required");
    assert_eq!(r.refused.as_ref().map(|x| x.0), Some("3.5"));
    let r = real(
        &f,
        "GET",
        &format!("/api/diff.verdict.set?input={INPUT}"),
        "",
    );
    assert_eq!(r.status, 405, "a write is never a GET");
    assert_eq!(log(&f), before);
}

#[test]
fn case33_a_gesture_id_is_never_read_from_a_verdict_input() {
    let f = with_summary("v-id", true);
    let before = log(&f);
    let with_id = INPUT.replace(r#""decision""#, r#""id":"g1","decision""#);
    let r = real(&f, "POST", &format!("/api/{SET}"), &body(&with_id));
    assert_eq!((r.status, r.id().as_str()), (400, "input_invalid"));
    // `decision` equal to a gesture id passes the gate: no card lookup, no `gesture_changed`
    let named = INPUT.replace("dependency:Cargo.toml:serde", "g1");
    let r = real(&f, "POST", &format!("/api/{SET}"), &body(&named));
    assert_eq!(r.id(), "decisions_unavailable", "the action ran as UiUser");
    assert_eq!(log(&f), before);
}

#[test]
fn case31_list_is_an_open_pure_read_on_get() {
    let f = with_summary("v-list", false);
    let before = log(&f);
    let q = r#"{"pr":"acme/app#7","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;
    let r = real(&f, "GET", &format!("/api/diff.verdict.list?input={q}"), "");
    assert_eq!(r.id(), "decisions_unavailable", "window closed, still read");
    let unknown = q.replace(HEAD, &"b".repeat(40));
    let r = real(
        &f,
        "GET",
        &format!("/api/diff.verdict.list?input={unknown}"),
        "",
    );
    assert_eq!(r.id(), "pr_not_local");
    let r = real(&f, "POST", "/api/diff.verdict.list", q);
    assert_eq!(r.status, 405, "a read is a GET");
    assert_eq!(log(&f), before, "INV-166");
}
