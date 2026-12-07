//! ST-43 T-1: the pure usage rules, with literal values (specs RG-ST43-1.1 to 1.3, 1.6, 2.1).

use arbitre_agents::launcher::Capability;
use arbitre_agents::limit::*;
use arbitre_agents::session::watched_rules;
use proptest::prelude::*;
use serde_json::json;

/// The fixtures carry the documentation's example epoch values; the clock is moved to them.
const FIVE: u64 = 1_738_425_600;
const SEVEN: u64 = 1_738_857_600;
const NOW: u64 = (FIVE - 3 * 3600) * 1000;
const DAY: u64 = 86_400_000;

fn both() -> &'static str {
    include_str!("fixtures/status_line_both.json")
}

fn win(pct: f64, resets_at_ms: u64) -> Reading {
    Reading { pct, resets_at_ms }
}

fn five(pct: serde_json::Value, resets: serde_json::Value) -> String {
    json!({"rate_limits": {"five_hour": {"used_percentage": pct, "resets_at": resets}}}).to_string()
}

fn five_only(r: &str) -> Option<Reading> {
    parse_usage(r, NOW).unwrap().five_hour
}

#[test]
fn both_windows_of_a_real_shaped_report_are_read_row_1() {
    let r = parse_usage(both(), NOW).unwrap();
    assert_eq!(r.five_hour, Some(win(23.5, FIVE * 1000)));
    assert_eq!(r.seven_day, Some(win(41.2, SEVEN * 1000)));
}

#[test]
fn a_report_without_a_window_gives_none_and_no_error_rows_2_9() {
    let only = json!({"rate_limits": {"five_hour": {"used_percentage": 5, "resets_at": FIVE}}});
    let r = parse_usage(&only.to_string(), NOW).unwrap();
    assert_eq!((r.five_hour.is_some(), r.seven_day), (true, None));
    assert_eq!(parse_usage("{}", NOW).unwrap(), Report::default());
    let spend = r#"{"rate_limits":{"spend_limit":{"used":3}},"context_window":{}}"#;
    assert_eq!(parse_usage(spend, NOW).unwrap(), Report::default());
}

#[test]
fn the_percentage_is_accepted_from_0_to_100_and_nothing_else_rows_3_4() {
    let pct = |v| five_only(&five(v, json!(FIVE))).map(|r| r.pct);
    assert_eq!(pct(json!(0)), Some(0.0));
    assert_eq!(pct(json!(100)), Some(100.0));
    assert_eq!(pct(json!(-0.0)).map(f64::is_sign_negative), Some(false));
    for bad in [json!(100.01), json!(-0.1), json!("23"), json!(null)] {
        assert_eq!(pct(bad.clone()), None, "{bad}");
    }
}

#[test]
fn the_reset_must_be_an_integer_in_the_next_eight_days_rows_5_6() {
    let at = |ms: u64| five_only(&five(json!(10), json!(ms / 1000))).map(|r| r.resets_at_ms);
    assert_eq!(at(NOW + 8 * DAY), Some(NOW + 8 * DAY));
    assert_eq!(at(NOW + 8 * DAY + 1000), None);
    assert_eq!(at(NOW + 1000), Some(NOW + 1000));
    assert_eq!(at(NOW), None);
    assert_eq!(at(NOW - 1000), None);
    assert_eq!(five_only(&five(json!(10), json!(1.5e9))), None);
    assert_eq!(five_only(&five(json!(10), json!(FIVE as f64))), None);
    assert_eq!(five_only(&five(json!(10), json!(FIVE.to_string()))), None);
    assert_eq!(five_only(&five(json!(10), json!(u64::MAX))), None);
}

#[test]
fn a_bad_window_does_not_spoil_the_other_row_7() {
    let r = parse_usage(include_str!("fixtures/status_line_bad_values.json"), NOW).unwrap();
    assert_eq!(r.five_hour, None);
    assert_eq!(r.seven_day, Some(win(10.0, SEVEN * 1000)));
}

#[test]
fn a_report_that_is_not_a_json_object_or_too_long_is_refused_row_8() {
    for bad in ["not json", "[1]", "\"x\"", "", "null"] {
        let e = parse_usage(bad, NOW).unwrap_err();
        assert_eq!(e.id, "usage_invalid", "{bad}");
    }
    let padded = |n: usize| {
        format!(
            "{}{}",
            both().trim_end(),
            " ".repeat(n - both().trim_end().len())
        )
    };
    assert!(parse_usage(&padded(262_144), NOW).is_ok());
    let e = parse_usage(&padded(262_145), NOW).unwrap_err();
    assert_eq!((e.id, e.field.as_str()), ("usage_invalid", "json"));
}

fn stored(pct: f64, resets: u64, at: u64) -> Option<Stored> {
    Some(Stored {
        reading: win(pct, resets),
        at_ms: at,
    })
}

#[test]
fn a_gauge_carries_a_percentage_only_with_a_reading_rows_10_11_12() {
    assert_eq!(gauge(None, NOW), Gauge::Unavailable);
    assert_eq!(
        gauge(stored(50.0, NOW, 0), NOW),
        Gauge::Reset { resets_at_ms: NOW }
    );
    assert_eq!(
        gauge(stored(50.0, NOW + 1, 0), NOW),
        Gauge::Value {
            pct: 50.0,
            resets_at_ms: NOW + 1,
            read_at_ms: 0,
            old: true
        }
    );
    let old = |read_at| match gauge(stored(50.0, NOW + 10, read_at), NOW) {
        Gauge::Value { old, .. } => old,
        g => panic!("{g:?}"),
    };
    assert!(!old(NOW - 900_000));
    assert!(old(NOW - 900_001));
    assert!(!old(NOW + 5), "a reading stamped after now is not old");
}

#[test]
fn the_alert_threshold_is_80_inclusive_row_23() {
    assert!(!high_usage(79.9));
    assert!(high_usage(80.0));
    assert!(high_usage(100.0));
}

#[test]
fn the_alert_key_names_the_window_by_its_reset_in_seconds() {
    assert_eq!(
        alert_key("claude-code", 1_738_425_600_999),
        "claude-code-five_hour-1738425600"
    );
}

#[test]
fn a_reading_is_stored_over_nothing_or_a_same_or_later_window_never_an_earlier_one_rows_16b_16c() {
    let old = stored(50.0, 5_000_000, 1_000_000);
    assert!(should_store(None, win(1.0, 5), 0));
    assert!(
        should_store(old, win(60.0, 5_000_000), 1_000_001),
        "changed value"
    );
    assert!(
        should_store(old, win(1.0, 5_000_001), 1_000_001),
        "later window"
    );
    assert!(
        !should_store(old, win(60.0, 4_999_999), 9_000_000),
        "earlier window"
    );
    // unchanged: no write under 60 s, a refresh from 60 s
    assert!(!should_store(old, win(50.0, 5_000_000), 1_059_999));
    assert!(should_store(old, win(50.0, 5_000_000), 1_060_000));
}

#[test]
fn a_launcher_without_the_usage_capability_shows_the_rule_and_its_reason_row_22() {
    let none = [Capability::Launch];
    let row = watched_rules(&none, false, false)
        .into_iter()
        .find(|w| w.rule == "usage readings")
        .unwrap();
    assert_eq!(
        row.reason,
        "not shown to run for a background session yet: the usage gauge may stay unavailable; limit hits are still read from the transcript"
    );
    let with = [Capability::UsageReport];
    let rules = watched_rules(&with, false, false);
    assert!(rules.iter().all(|w| w.rule != "usage readings"));
}

fn arbitrary_scalar() -> impl Strategy<Value = serde_json::Value> {
    prop_oneof![
        any::<f64>().prop_map(|f| json!(f)),
        any::<i64>().prop_map(|i| json!(i)),
        any::<u64>().prop_map(|i| json!(i)),
        ".{0,8}".prop_map(|s| json!(s)),
        Just(json!(null)),
        Just(json!(true)),
    ]
}

proptest! {
    #[test]
    fn no_window_is_out_of_bounds_for_any_numbers_and_strings(
        p5 in arbitrary_scalar(), r5 in arbitrary_scalar(),
        p7 in arbitrary_scalar(), r7 in arbitrary_scalar(),
        now in 0u64..4_000_000_000_000,
    ) {
        let doc = json!({"rate_limits": {
            "five_hour": {"used_percentage": p5, "resets_at": r5},
            "seven_day": {"used_percentage": p7, "resets_at": r7},
        }});
        let r = parse_usage(&doc.to_string(), now).unwrap();
        for w in [r.five_hour, r.seven_day].into_iter().flatten() {
            prop_assert!((0.0..=100.0).contains(&w.pct));
            prop_assert!(w.resets_at_ms > now && w.resets_at_ms <= now + 8 * DAY);
            prop_assert_eq!(w.resets_at_ms % 1000, 0);
        }
    }
}
