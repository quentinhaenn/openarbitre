//! Store-level tests of the limit hit events (ST-43 T-7; matrix rows 31 to 34, 39 to 44; PROP-ST43-4,
//! 5). A `SimLauncher` plays the transcript; sessions are planted. The real binary and a real
//! transcript are in `crates/cli/tests/agents_session.rs`.

use arbitre_agents::launcher::{LaunchSpec, Launcher, SimLauncher};
use arbitre_agents::limit::LimitFact;
use arbitre_core::{Author, SimForge, SimRepo};

use super::super::chantier::tests::{Fx, fx, val};
use super::*;
use crate::store::block_on;

const NOW: u64 = 1_738_414_800_000;
const LIFT_S: u64 = NOW / 1000 + 3600;

fn fact(kind: &str, lift_s: u64) -> Read<Option<LimitFact>> {
    Read::Seen(Some(LimitFact {
        kind: kind.into(),
        resets_at_s: lift_s,
        at_ms: NOW,
    }))
}

struct W {
    f: Fx,
    sim: SimLauncher,
}

fn w(tag: &str) -> W {
    let f = fx(tag);
    f.clock.set(NOW);
    W {
        f,
        sim: SimLauncher::new(),
    }
}

impl W {
    fn agents(&self) -> Agents<SimRepo> {
        Agents::new(SimRepo::default(), SimForge::default())
            .with_data(self.f.dir.clone())
            .with_launcher(self.sim.clone())
    }

    /// A started session the tool lists; `state` as the poll stored it, the conversation id set.
    fn session(&self, id: &str, state: &str) {
        let name = format!("oa-{id}");
        let spec = LaunchSpec {
            name: name.clone(),
            copy: "/c".into(),
            ..LaunchSpec::default()
        };
        let tool_ref = self.sim.launch(&spec).unwrap();
        let sid = self.sim.read(std::time::Duration::from_secs(1)).unwrap();
        let sid = sid.iter().find(|o| o.tool_ref == tool_ref).unwrap();
        let fields = vec![
            ("chantier", "alpha".into()),
            ("role", "story-writer".into()),
            ("state", state.into()),
            ("tool_ref", tool_ref),
            ("tool_session", sid.session_id.clone().unwrap()),
        ];
        let ctx = self.f.ctx(None);
        block_on(ctx.store.apply(&record("session", id, fields)))
            .unwrap()
            .unwrap();
    }

    fn says(&self, id: &str, answer: Read<Option<LimitFact>>) {
        self.sim.set_limit(&format!("oa-{id}"), answer);
    }

    fn scan(&self) -> i64 {
        let (agents, ctx) = (self.agents(), self.f.ctx(None));
        block_on(agents.limit_scan(&ctx)).unwrap().unwrap()
    }

    fn call(&self, name: &str) -> Value {
        let (agents, ctx) = (self.agents(), self.f.ctx(None));
        let run: LocalBoxFuture<'_, _> = agents.execute(name, val(&[], &[]), &ctx);
        block_on(run).unwrap().unwrap()
    }

    fn events(&self) -> Vec<(String, String)> {
        let ctx = self.f.ctx(None);
        let all = block_on(events(&ctx.store)).unwrap().unwrap();
        all.into_iter()
            .map(|e| (e.session, if e.open { "open" } else { "closed" }.into()))
            .collect()
    }

    fn alerts_of(&self, id: &str) -> String {
        self.f.field("session", id, "alerts")
    }
}

fn at<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(v, |v, k| match v {
        Value::Object(o) => o.get(*k).unwrap_or_else(|| panic!("no {k} in {v:?}")),
        other => panic!("{other:?}"),
    })
}

const LIFT_TEXT: &str = "limit hit until 2025-02-01 14:00 UTC";

#[test]
fn a_rejection_makes_one_open_event_and_one_alert_whatever_the_number_of_polls_rows_31_32() {
    let w = w("ev-once");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    assert_eq!(w.scan(), 1);
    for _ in 0..4 {
        assert_eq!(w.scan(), 0);
    }
    assert_eq!(w.events(), [("s-1".to_string(), "open".to_string())]);
    let alerts = w.alerts_of("s-1");
    assert_eq!(alerts.matches("limit hit until").count(), 1, "{alerts}");
    assert!(alerts.contains(LIFT_TEXT), "{alerts}");
    // the record, as the interface and BL-6 read it
    let key = event_key("s-1", "five_hour", LIFT_S);
    let field = |k: &str| w.f.field("limit", &key, k);
    assert_eq!(field("session"), "s-1");
    assert_eq!(field("provider"), "claude-code");
    assert_eq!(field("kind"), "five_hour");
    assert_eq!(field("resets_at"), (LIFT_S * 1000).to_string());
    assert_eq!(field("at"), NOW.to_string());
    assert_eq!(field("status"), "open");
    assert_eq!(field("alerted"), "1");
}

#[test]
fn a_conversation_that_moved_on_closes_the_event_and_an_unread_poll_never_does_rows_33_34() {
    let w = w("ev-close");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.scan();
    w.says("s-1", Read::Unread);
    for _ in 0..3 {
        w.scan();
    }
    assert_eq!(w.events()[0].1, "open");
    w.says("s-1", Read::Seen(None));
    assert_eq!(w.scan(), 0);
    assert_eq!(w.events()[0].1, "closed");
}

#[test]
fn a_closed_event_is_not_reopened_by_the_same_fact_and_a_new_lift_is_a_new_event_rows_40_41() {
    let w = w("ev-reopen");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.scan();
    w.says("s-1", Read::Seen(None));
    w.scan();
    w.says("s-1", fact("five_hour", LIFT_S));
    assert_eq!(w.scan(), 0);
    assert_eq!(w.events(), [("s-1".to_string(), "closed".to_string())]);
    // a new rejection with a new lift: the earlier event (reopened by nothing) stays closed
    w.says("s-1", fact("five_hour", LIFT_S + 5 * 3600));
    assert_eq!(w.scan(), 1);
    let mut got = w.events();
    got.sort();
    assert_eq!(got.len(), 2);
    assert_eq!(got.iter().filter(|e| e.1 == "open").count(), 1);
    assert_eq!(w.alerts_of("s-1").matches("limit hit until").count(), 2);
}

#[test]
fn a_new_lift_while_open_closes_the_old_event_row_41() {
    let w = w("ev-replace");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.scan();
    w.says("s-1", fact("seven_day", LIFT_S + 86_400));
    assert_eq!(w.scan(), 1);
    let open = block_on(open_limits(&w.f.ctx(None).store))
        .unwrap()
        .unwrap();
    assert_eq!(
        open.get("s-1"),
        Some(&("seven_day".to_string(), (LIFT_S + 86_400) * 1000))
    );
    assert_eq!(w.events().iter().filter(|e| e.1 == "open").count(), 1);
}

#[test]
fn a_lift_already_passed_is_an_open_event_without_an_alert_row_39() {
    let w = w("ev-passed");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", NOW / 1000 - 10));
    assert_eq!(w.scan(), 0);
    assert_eq!(w.events(), [("s-1".to_string(), "open".to_string())]);
    assert_eq!(w.alerts_of("s-1"), "");
    let key = event_key("s-1", "five_hour", NOW / 1000 - 10);
    assert_eq!(w.f.field("limit", &key, "alerted"), "");
}

#[test]
fn only_live_sessions_are_read() {
    let w = w("ev-live");
    w.session("s-1", "stopped");
    w.session("s-2", "not_found");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.says("s-2", fact("five_hour", LIFT_S));
    assert_eq!(w.scan(), 0);
    assert_eq!(w.events(), []);
}

#[test]
fn a_new_process_finds_the_event_and_raises_no_second_alert_row_43() {
    let w = w("ev-restart");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    assert_eq!(w.scan(), 1);
    // a second handle on the same file, as a rebuilt process has
    let store = crate::store::open(&w.f.dir.join("s.db")).expect("store");
    let ctx = Context {
        projects: &[],
        author: Author::UiUser,
        clock: &w.f.clock,
        store: ModuleStore::new(&store, "agents", Author::UiUser, &w.f.clock),
        ai: None,
        principal: arbitre_core::Principal::Pilot,
    };
    assert_eq!(block_on(w.agents().limit_scan(&ctx)).unwrap().unwrap(), 0);
    assert_eq!(w.events(), [("s-1".to_string(), "open".to_string())]);
}

#[test]
fn show_counts_the_blocked_live_sessions_and_lists_the_last_events_newest_first_row_44() {
    let w = w("ev-show");
    for (id, state) in [("s-1", "inactive"), ("s-2", "active"), ("s-3", "inactive")] {
        w.session(id, state);
        w.says(id, fact("five_hour", LIFT_S));
    }
    w.scan();
    // s-3 is stopped afterwards: its event stays open, but it no longer blocks anything
    w.f.put_field("session", "s-3", "state", "stopped");
    let shown = w.call(super::SHOW);
    assert_eq!(at(&shown, &["blocked"]), &Value::Int(2));
    let Value::List(events) = at(&shown, &["events"]) else {
        panic!()
    };
    assert_eq!(events.len(), 3);
    let key = event_key("s-1", "five_hour", LIFT_S);
    let mine = events
        .iter()
        .find(|e| at(e, &["session"]) == &Value::Str("s-1".into()))
        .unwrap();
    assert_eq!(
        encode(mine),
        format!(
            r#"{{"at":{NOW},"kind":"five_hour","resets_at":{},"session":"s-1","status":"open"}}"#,
            LIFT_S * 1000
        ),
        "{key}"
    );
}

#[test]
fn show_lists_at_most_ten_events_newest_first() {
    let w = w("ev-ten");
    for i in 0..12u64 {
        let fields = vec![
            ("session", "s-x".to_string()),
            ("kind", "five_hour".into()),
            ("at", (NOW + i).to_string()),
            ("resets_at", (NOW + 3_600_000).to_string()),
            ("status", "closed".into()),
        ];
        let ctx = w.f.ctx(None);
        block_on(
            ctx.store
                .apply(&record("limit", &format!("lim-{i:02}"), fields)),
        )
        .unwrap()
        .unwrap();
    }
    let shown = w.call(super::SHOW);
    let Value::List(events) = at(&shown, &["events"]) else {
        panic!()
    };
    let ats: Vec<_> = events.iter().map(|e| at(e, &["at"]).clone()).collect();
    let want: Vec<_> = (2..12u64)
        .rev()
        .map(|i| Value::Int((NOW + i) as i64))
        .collect();
    assert_eq!(ats, want);
}

#[test]
fn the_gauges_and_the_events_are_independent_sources_row_42() {
    let w = w("ev-indep");
    w.session("s-1", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.scan();
    let shown = w.call(super::SHOW);
    for window in ["five_hour", "seven_day"] {
        assert_eq!(
            at(&shown, &["gauges", window, "kind"]),
            &Value::Str("unavailable".into())
        );
    }
    assert_eq!(at(&shown, &["blocked"]), &Value::Int(1));
    // a report does not touch the events
    let report = format!(
        r#"{{"rate_limits":{{"five_hour":{{"used_percentage":10,"resets_at":{LIFT_S}}}}}}}"#
    );
    let ctx = w.f.ctx(None);
    block_on(ingest_as(&ctx.store, NOW, &report, ""))
        .unwrap()
        .unwrap();
    assert_eq!(w.events(), [("s-1".to_string(), "open".to_string())]);
    let shown = w.call(super::SHOW);
    assert_eq!(
        at(&shown, &["gauges", "five_hour", "kind"]),
        &Value::Str("value".into())
    );
}

#[test]
fn the_session_list_carries_the_open_event_as_a_limit_column() {
    let w = w("ev-list");
    w.session("s-1", "inactive");
    w.session("s-2", "inactive");
    w.says("s-1", fact("five_hour", LIFT_S));
    w.scan();
    let listed = w.call("agents.session.list");
    let Value::List(rows) = at(&listed, &["sessions"]) else {
        panic!()
    };
    let limit = |id: &str| {
        let row = rows
            .iter()
            .find(|r| at(r, &["id"]) == &Value::Str(id.into()))
            .unwrap();
        encode(at(row, &["limit"]))
    };
    assert_eq!(
        limit("s-1"),
        format!(r#"{{"kind":"five_hour","resets_at":{}}}"#, LIFT_S * 1000)
    );
    assert_eq!(limit("s-2"), "{}");
    w.says("s-1", Read::Seen(None));
    w.scan();
    let listed = w.call("agents.session.list");
    let Value::List(rows) = at(&listed, &["sessions"]) else {
        panic!()
    };
    let row = rows
        .iter()
        .find(|r| at(r, &["id"]) == &Value::Str("s-1".into()))
        .unwrap();
    assert_eq!(encode(at(row, &["limit"])), "{}");
}

#[test]
fn the_refresh_scans_after_its_poll_and_counts_the_alert() {
    let w = w("ev-refresh");
    // the poll stores the conversation id; the scan right after reads it in the same refresh
    let spec = LaunchSpec {
        name: "oa-s-1".into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    };
    let tool_ref = w.sim.launch(&spec).unwrap();
    w.sim.set_now(NOW);
    let fields = vec![
        ("chantier", "alpha".into()),
        ("role", "story-writer".into()),
        ("tool_ref", tool_ref),
    ];
    let ctx = w.f.ctx(None);
    block_on(ctx.store.apply(&record("session", "s-1", fields)))
        .unwrap()
        .unwrap();
    w.says("s-1", fact("five_hour", LIFT_S));
    let out = w.call("agents.session.refresh");
    assert_eq!(at(&out, &["alerts"]), &Value::Int(1), "{out:?}");
    assert_eq!(w.events(), [("s-1".to_string(), "open".to_string())]);
}

#[test]
fn the_cap_on_stored_alerts_keeps_the_newest() {
    let w = w("ev-cap");
    w.session("s-1", "inactive");
    for i in 0..(KEEP_ALERTS as u64 + 3) {
        w.says("s-1", fact("five_hour", LIFT_S + i * 100));
        w.scan();
    }
    let n = w.alerts_of("s-1").matches("limit hit until").count();
    assert_eq!(n, KEEP_ALERTS);
}
