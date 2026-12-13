//! Store-level tests of the usage readings (ST-43 T-2; matrix rows 1 to 17, 22 to 30). The
//! `status-line` command and the launch settings are in `crates/cli/tests/status_line.rs`.

use anvil_core::{Author, Position, Store};
use serde_json::json;

use super::super::chantier::tests::{Fx, fx, fx_builtin, refused, val};
use super::*;
use crate::store::block_on;

/// Whole seconds, so that `resets_at` (s) and the clock (ms) meet exactly.
const NOW: u64 = 1_738_414_800_000;
const H: u64 = 3600;

fn rep(five: Option<(f64, u64)>, seven: Option<(f64, u64)>) -> String {
    let w = |x: Option<(f64, u64)>| x.map(|(p, r)| json!({"used_percentage": p, "resets_at": r}));
    json!({"rate_limits": {"five_hour": w(five), "seven_day": w(seven)}}).to_string()
}

/// A five-hour report: `pct` resetting `hours` after `NOW`.
fn five(pct: f64, hours: u64) -> String {
    rep(Some((pct, NOW / 1000 + hours * H)), None)
}

fn view(f: &Fx) -> ModuleStore<'_, anvil_sqlite::SqliteStore> {
    ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock)
}

fn ingest(f: &Fx, now: u64, report: &str, session: &str) -> Result<Value, ActionError> {
    block_on(ingest_as(&view(f), now, report, session)).expect("ready")
}

fn show_on(f: &Fx, store: &anvil_sqlite::SqliteStore, now: u64) -> Value {
    f.clock.set(now);
    let ctx = Context {
        projects: &[],
        author: Author::UiUser,
        clock: &f.clock,
        store: ModuleStore::new(store, "agents", Author::UiUser, &f.clock),
        ai: None,
        principal: anvil_core::Principal::Pilot,
    };
    block_on(f.agents.limits_show(&ctx))
        .expect("ready")
        .expect("shown")
}

fn show(f: &Fx, now: u64) -> Value {
    show_on(f, &f.store, now)
}

fn at<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(v, |v, k| match v {
        Value::Object(o) => o.get(*k).unwrap_or_else(|| panic!("no {k} in {v:?}")),
        other => panic!("{other:?}"),
    })
}

fn gauge_json(v: &Value, window: &str) -> String {
    encode(at(v, &["gauges", window]))
}

fn writes(f: &Fx) -> Vec<(String, String)> {
    let all = block_on(f.store.writes_since(Position::START))
        .expect("ready")
        .expect("writes");
    // the acceptance of the role cards is the fixture's, not a write of the action under test
    let ids = all
        .into_iter()
        .map(|(_, w)| (w.record.category, w.record.id))
        .filter(|(c, _)| c != "card");
    ids.collect()
}

fn alerts(f: &Fx) -> usize {
    let ids: std::collections::BTreeSet<_> =
        writes(f).into_iter().filter(|(c, _)| c == ALERT).collect();
    ids.len()
}

#[test]
fn both_windows_are_stored_and_shown_as_the_tool_gave_them_row_1() {
    let f = fx("usage-both");
    let report = rep(
        Some((23.5, NOW / 1000 + 3 * H)),
        Some((41.2, NOW / 1000 + 72 * H)),
    );
    let out = ingest(&f, NOW, &report, "").unwrap();
    assert_eq!(encode(&out), r#"{"five_hour":"23.5","seven_day":"41.2"}"#);
    let shown = show(&f, NOW + 1000);
    assert_eq!(
        gauge_json(&shown, "five_hour"),
        format!(
            r#"{{"kind":"value","old":false,"pct":"23.5","read_at":{NOW},"resets_at":{}}}"#,
            NOW + 3 * H * 1000
        )
    );
    assert_eq!(
        gauge_json(&shown, "seven_day"),
        format!(
            r#"{{"kind":"value","old":false,"pct":"41.2","read_at":{NOW},"resets_at":{}}}"#,
            NOW + 72 * H * 1000
        )
    );
    assert_eq!(encode(at(&shown, &["provider"])), r#""claude-code""#);
}

#[test]
fn an_empty_store_shows_unavailable_with_the_reason_and_the_watched_rule_row_10() {
    let f = fx("usage-empty");
    let shown = show(&f, NOW);
    let reason = "no session has reported yet; the tool may not run the status line of a background session, or the account may have no such limit";
    for w in ["five_hour", "seven_day"] {
        assert_eq!(
            gauge_json(&shown, w),
            format!(r#"{{"kind":"unavailable","reason":"{reason}"}}"#)
        );
    }
    assert_eq!(encode(at(&shown, &["alerts"])), "[]");
    assert_eq!(encode(at(&shown, &["events"])), "[]");
    assert_eq!(encode(at(&shown, &["blocked"])), "0");
    let Value::List(watched) = at(&shown, &["watched"]) else {
        panic!()
    };
    let usage = "usage readings: not shown to run for a background session yet: the usage gauge may stay unavailable; limit hits are still read from the transcript";
    assert!(watched.contains(&Value::Str(usage.into())), "{watched:?}");
}

#[test]
fn a_window_the_report_lacks_keeps_its_stored_value_and_survives_a_restart_rows_2_14_15() {
    let f = fx("usage-keep");
    let both = rep(
        Some((10.0, NOW / 1000 + 3 * H)),
        Some((41.2, NOW / 1000 + 72 * H)),
    );
    ingest(&f, NOW, &both, "").unwrap();
    let out = ingest(&f, NOW + 1000, &five(30.0, 3), "").unwrap();
    assert_eq!(encode(&out), r#"{"five_hour":"30","seven_day":"41.2"}"#);
    let again = crate::store::open(&f.dir.join("s.db")).expect("reopened");
    let shown = show_on(&f, &again, NOW + 2000);
    assert!(gauge_json(&shown, "five_hour").contains(r#""pct":"30""#));
    assert!(gauge_json(&shown, "seven_day").contains(r#""pct":"41.2""#));
}

#[test]
fn the_newest_report_wins_and_records_who_gave_it_rows_13_16() {
    let f = fx("usage-newest");
    ingest(&f, NOW, &five(20.0, 3), "s-a").unwrap();
    assert_eq!(f.field("usage", "claude-code", "session"), "s-a");
    ingest(&f, NOW + 1000, &five(25.0, 3), "s-b").unwrap();
    assert_eq!(f.field("usage", "claude-code", "five_hour_pct"), "25");
    assert_eq!(f.field("usage", "claude-code", "session"), "s-b");
    ingest(&f, NOW + 2000, &five(26.0, 3), "").unwrap();
    assert_eq!(f.field("usage", "claude-code", "session"), "");
}

#[test]
fn a_late_report_from_the_previous_window_is_ignored_row_16b() {
    let f = fx("usage-late");
    ingest(&f, NOW, &five(50.0, 4), "").unwrap();
    let out = ingest(&f, NOW + 1000, &five(90.0, 3), "").unwrap();
    assert_eq!(at(&out, &["five_hour"]), &Value::Str("50".into()));
    assert_eq!(f.field("usage", "claude-code", "five_hour_pct"), "50");
    assert_eq!(alerts(&f), 0, "the late 90 % raised nothing");
}

#[test]
fn an_unchanged_reading_is_not_written_under_60_s_and_is_from_61_s_row_16c() {
    let f = fx("usage-churn");
    ingest(&f, NOW, &five(40.0, 3), "").unwrap();
    let n = writes(&f).len();
    ingest(&f, NOW + 10_000, &five(40.0, 3), "").unwrap();
    assert_eq!(writes(&f).len(), n, "10 s later: nothing written");
    ingest(&f, NOW + 61_000, &five(40.0, 3), "").unwrap();
    assert!(writes(&f).len() > n, "61 s later: refreshed");
    assert_eq!(
        f.field("usage", "claude-code", "five_hour_at"),
        (NOW + 61_000).to_string()
    );
}

#[test]
fn a_refused_report_writes_nothing_row_8() {
    let f = fx_builtin("usage-bad");
    for bad in ["not json", "[1]", &" ".repeat(262_145)] {
        let e = ingest(&f, NOW, bad, "").unwrap_err();
        assert_eq!(e.id(), "usage_invalid");
    }
    assert!(writes(&f).is_empty());
}

#[test]
fn a_wrong_token_is_refused_and_a_missing_identity_is_the_pilot_rows_16_17() {
    let f = fx("usage-identity");
    f.session("s-1", "c", "r");
    f.clock.set(NOW);
    let call = |caller| f.run_as(caller, INGEST, val(&[("report", &five(10.0, 3))], &[]));
    // `s-1` is started and no token is presented: not its own
    assert_eq!(refused(call(Some("s-1"))), "identity_mismatch");
    assert!(writes(&f).iter().all(|(c, _)| c != USAGE));
    // no environment, or a name no session has: the pilot's call
    call(None).unwrap();
    assert_eq!(f.field("usage", "claude-code", "session"), "");
    call(Some("s-unknown")).unwrap();
    assert_eq!(f.field("usage", "claude-code", "five_hour_pct"), "10");
}

#[test]
fn the_alert_is_raised_at_80_inclusive_once_per_window_rows_23_to_27() {
    let f = fx("usage-alert");
    ingest(&f, NOW, &five(79.9, 3), "").unwrap();
    assert_eq!(alerts(&f), 0);
    ingest(&f, NOW + 1000, &five(80.0, 3), "").unwrap();
    assert_eq!(alerts(&f), 1);
    let key = format!("claude-code-five_hour-{}", NOW / 1000 + 3 * H);
    assert_eq!(f.field("usage-alert", &key, "pct"), "80");
    assert_eq!(
        f.field("usage-alert", &key, "resets_at"),
        (NOW + 3 * H * 1000).to_string()
    );
    // 90, 70, 90 in the same window: still the one record, never rewritten
    for (i, p) in [90.0, 70.0, 90.0].into_iter().enumerate() {
        ingest(&f, NOW + 2000 + i as u64 * 1000, &five(p, 3), "").unwrap();
    }
    assert_eq!(alerts(&f), 1);
    assert_eq!(f.field("usage-alert", &key, "pct"), "80");
    // the next window has its own
    ingest(&f, NOW + 10_000, &five(82.0, 8), "").unwrap();
    assert_eq!(alerts(&f), 2);
    // the same percentage 100 times (spread beyond 60 s so that each is written)
    for i in 0..100 {
        ingest(&f, NOW + 100_000 + i * 61_000, &five(82.0, 8), "").unwrap();
    }
    assert_eq!(alerts(&f), 2);
}

#[test]
fn a_first_reading_above_80_alerts_and_the_seven_day_window_never_does_rows_24_28() {
    let f = fx("usage-first");
    let seven = rep(None, Some((95.0, NOW / 1000 + 72 * H)));
    ingest(&f, NOW, &seven, "").unwrap();
    assert_eq!(alerts(&f), 0);
    ingest(&f, NOW + 1000, &five(85.0, 3), "").unwrap();
    assert_eq!(alerts(&f), 1);
}

#[test]
fn an_alert_is_listed_until_its_window_resets_row_29() {
    let f = fx("usage-live");
    ingest(&f, NOW, &five(90.0, 3), "").unwrap();
    let live = show(&f, NOW + 3 * H * 1000 - 1);
    assert_eq!(
        encode(at(&live, &["alerts"])),
        format!(
            r#"[{{"at":{NOW},"pct":"90","resets_at":{},"window":"five_hour"}}]"#,
            NOW + 3 * H * 1000
        )
    );
    let past = show(&f, NOW + 3 * H * 1000);
    assert_eq!(encode(at(&past, &["alerts"])), "[]");
    assert_eq!(
        gauge_json(&past, "five_hour"),
        format!(r#"{{"kind":"reset","resets_at":{}}}"#, NOW + 3 * H * 1000)
    );
    assert_eq!(alerts(&f), 1, "the record stays");
}

#[test]
fn a_window_already_past_its_reset_stores_nothing_and_alerts_nothing_row_30() {
    let f = fx_builtin("usage-past");
    let past = rep(Some((90.0, NOW / 1000 - 1)), None);
    ingest(&f, NOW, &past, "").unwrap();
    assert!(writes(&f).is_empty());
}

#[test]
fn the_age_of_a_reading_is_marked_old_after_15_minutes_row_12() {
    let f = fx("usage-old");
    ingest(&f, NOW, &five(10.0, 3), "").unwrap();
    assert!(gauge_json(&show(&f, NOW + 900_000), "five_hour").contains(r#""old":false"#));
    assert!(gauge_json(&show(&f, NOW + 900_001), "five_hour").contains(r#""old":true"#));
}

#[test]
fn a_stored_reading_that_no_longer_reads_is_unavailable_never_a_number() {
    let f = fx("usage-corrupt");
    for (k, v) in [
        ("five_hour_pct", "NaN"),
        ("five_hour_resets", "1"),
        ("five_hour_at", "1"),
        ("seven_day_pct", "101"),
        ("seven_day_resets", "9999999999999"),
        ("seven_day_at", "1"),
    ] {
        f.put_field("usage", "claude-code", k, v);
    }
    let shown = show(&f, NOW);
    for w in ["five_hour", "seven_day"] {
        assert!(
            gauge_json(&shown, w).contains(r#""kind":"unavailable""#),
            "{w}"
        );
    }
}

#[test]
fn no_report_writes_outside_the_two_record_families() {
    let f = fx_builtin("usage-families");
    let seven = rep(
        Some((85.0, NOW / 1000 + 3 * H)),
        Some((10.0, NOW / 1000 + 72 * H)),
    );
    let reports = [
        seven.as_str(),
        "garbage",
        "{}",
        &five(95.0, 3),
        &five(95.0, 9),
        r#"{"rate_limits":{"five_hour":{"used_percentage":-1,"resets_at":1}}}"#,
    ];
    for (i, r) in reports.iter().enumerate() {
        let _ = ingest(&f, NOW + i as u64 * 100_000, r, "s-x");
    }
    let mut categories: Vec<String> = writes(&f).into_iter().map(|(c, _)| c).collect();
    categories.sort();
    categories.dedup();
    assert_eq!(categories, [USAGE, ALERT]);
}

#[test]
fn one_alert_per_window_whatever_the_order_of_the_reports() {
    // every sequence of three readings from three values, one window
    let values = [79.9, 80.0, 95.0];
    for a in values {
        for b in values {
            for c in values {
                let f = fx(&format!("usage-seq-{a}-{b}-{c}"));
                for (i, p) in [a, b, c].into_iter().enumerate() {
                    ingest(&f, NOW + i as u64 * 1000, &five(p, 3), "").unwrap();
                }
                let want = usize::from([a, b, c].iter().any(|p| *p >= 80.0));
                assert_eq!(alerts(&f), want, "{a} {b} {c}");
            }
        }
    }
}

#[test]
fn the_ingest_is_open_to_proven_sessions_and_the_pilot_and_the_show_is_read_only() {
    let d = descriptors();
    let by = |n: &str| d.iter().find(|a| a.name == n).unwrap();
    assert!(by(INGEST).mutating && !by(INGEST).pilot_only);
    assert!(!by(SHOW).mutating && !by(SHOW).pilot_only);
}

#[test]
fn the_launch_settings_gain_the_status_line_and_nothing_else_row_18() {
    let dir = std::env::temp_dir().join(format!("anvil-wf-{}", std::process::id()));
    let store = std::path::Path::new("/st/s.db");
    let (_, file) =
        super::super::session::write_files(&dir, "s-1", "tok", store, true, &[], &[]).unwrap();
    let got: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let exe = std::env::current_exe().unwrap().display().to_string();
    let want = json!({
        "env": {"ANVIL_SESSION": "s-1", "ANVIL_SESSION_TOKEN": "tok"},
        "sandbox": {"enabled": true},
        "statusLine": {
            "type": "command",
            "command": format!("'{exe}' status-line --store '/st/s.db'"),
        },
    });
    assert_eq!(got, want);
}

#[test]
fn the_allow_rules_land_in_the_settings_and_match_the_mcp_tool_names() {
    let dir = std::env::temp_dir().join(format!("anvil-allow-{}", std::process::id()));
    let store = std::path::Path::new("/st/s.db");
    let card = anvil_agents::card::card_of("setup", "").unwrap();
    let rules = anvil_agents::card::allow_rules(card);
    let (mcp, file) =
        super::super::session::write_files(&dir, "s-1", "tok", store, false, &rules, &[]).unwrap();
    let read = |f| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap()
    };
    assert_eq!(read(file)["permissions"], json!({"allow": rules}));
    let mcp = read(mcp);
    let server = mcp["mcpServers"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    for a in card.actions {
        let want = format!("mcp__{server}__{}", crate::mcp::tools::tool_name(a));
        assert!(rules.contains(&want), "{want}");
    }
    assert_eq!(rules.len(), 5);
}

// CTDD: RG-192-3
#[test]
fn the_deny_rules_land_in_the_settings_beside_the_allow_rules_and_only_when_given() {
    let dir = std::env::temp_dir().join(format!("anvil-deny-{}", std::process::id()));
    let store = std::path::Path::new("/st/s.db");
    let allow = vec!["mcp__anvil__agents_report".to_string()];
    let deny = vec!["Bash(gh:*)".to_string(), "Bash(anvil:*)".to_string()];
    let read = |f: std::path::PathBuf| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap()
    };
    let (_, file) =
        super::super::session::write_files(&dir, "s-1", "tok", store, false, &allow, &deny)
            .unwrap();
    assert_eq!(
        read(file)["permissions"],
        json!({"allow": allow, "deny": ["Bash(gh:*)", "Bash(anvil:*)"]})
    );
    let (_, file) =
        super::super::session::write_files(&dir, "s-2", "tok", store, false, &allow, &[]).unwrap();
    assert_eq!(read(file)["permissions"], json!({"allow": allow}));
}

#[test]
fn a_kept_reading_at_its_reset_raises_no_alert_and_live_alerts_list_oldest_first() {
    let f = fx("usage-kept");
    let reset = NOW + 3 * H * 1000;
    for (k, v) in [
        ("five_hour_pct", "90".to_string()),
        ("five_hour_resets", reset.to_string()),
        ("five_hour_at", NOW.to_string()),
    ] {
        f.put_field("usage", "claude-code", k, &v);
    }
    // five_hour is kept (the report lacks it) and has just reset: nothing to alert
    let seven = rep(None, Some((10.0, reset / 1000 + H)));
    ingest(&f, reset, &seven, "").unwrap();
    assert_eq!(alerts(&f), 0);
    // two live alerts, the one raised first listed first
    ingest(&f, NOW, &five(90.0, 8), "").unwrap();
    ingest(&f, NOW + 5000, &five(95.0, 9), "").unwrap();
    let live = show(&f, NOW + 6000);
    let Value::List(rows) = at(&live, &["alerts"]) else {
        panic!()
    };
    let ats: Vec<_> = rows.iter().map(|r| encode(at(r, &["at"]))).collect();
    assert_eq!(ats, [NOW.to_string(), (NOW + 5000).to_string()]);
}

// ST-165 T-3 red tests: `mode` of `agents.limits.show`, the router's own function.

#[test]
fn limits_show_names_the_mode_the_router_reads_at_each_threshold() {
    let seven = |p: f64| rep(None, Some((p, NOW / 1000 + 72 * H)));
    let cases = [
        (five(74.9, 3), "normal"),
        (five(75.0, 3), "economy"),
        (five(89.9, 3), "economy"),
        (five(90.0, 3), "reserve"),
        (seven(80.0), "economy"),
        (seven(95.0), "reserve"),
    ];
    for (i, (report, want)) in cases.iter().enumerate() {
        let f = fx(&format!("mode-{i}"));
        ingest(&f, NOW, report, "").unwrap();
        let shown = show(&f, NOW + 1000);
        assert_eq!(
            encode(at(&shown, &["mode"])),
            format!("\"{want}\""),
            "{report}"
        );
    }
}

#[test]
fn limits_show_reads_normal_when_nothing_was_reported() {
    let f = fx("mode-empty");
    assert_eq!(encode(at(&show(&f, NOW), &["mode"])), "\"normal\"");
}
