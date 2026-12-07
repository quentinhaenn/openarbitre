//! ST-43 T-6: the limit hit read from a transcript, on real-shaped fixtures (specs RG-ST43-3.1,
//! 3.2 key; matrix rows 31, 35 to 37; INV-ST43-6). Numbers and structure only, no conversation.

use arbitre_agents::adapters::claude_code::limit_event_in;
use arbitre_agents::launcher::{LaunchSpec, Launcher, Read, SimLauncher};
use arbitre_agents::limit::*;
use serde_json::{Value, json};

const AT: u64 = 1_796_608_914_087;
const LIFT: u64 = 1_796_616_000;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn five() -> Option<LimitFact> {
    Some(LimitFact {
        kind: "five_hour".into(),
        resets_at_s: LIFT,
        at_ms: AT,
    })
}

/// A rejection line at 2026-12-07T02:01:54.087Z, then `edit` applied to it.
fn line(edit: impl FnOnce(&mut Value)) -> String {
    let mut v = json!({
        "isSidechain": false, "type": "assistant", "timestamp": "2026-12-07T02:01:54.087Z",
        "quotaLimits": {"status": "rejected", "resetsAt": LIFT, "rateLimitType": "five_hour"},
        "error": "rate_limit", "apiErrorStatus": 429
    });
    edit(&mut v);
    v.to_string()
}

#[test]
fn the_real_shaped_line_gives_the_window_the_lift_and_the_time_of_the_line_row_31() {
    let tail = fixture("rejected_five_hour.jsonl");
    assert_eq!(limit_in_tail(&tail), Read::Seen(five()));
    let weekly = limit_in_tail(&fixture("rejected_seven_day.jsonl"));
    let fact = LimitFact {
        kind: "seven_day".into(),
        resets_at_s: 1_796_558_400,
        at_ms: 1_796_489_520_000,
    };
    assert_eq!(weekly, Read::Seen(Some(fact)));
}

#[test]
fn a_later_line_or_no_rejection_gives_no_fact_and_a_sidechain_line_is_skipped_rows_33_35_37() {
    assert_eq!(
        limit_in_tail(&fixture("not_rejected_tail.jsonl")),
        Read::Seen(None)
    );
    // the sidechain line is last: the main line before it decides
    assert_eq!(
        limit_in_tail(&fixture("rejected_sidechain_last.jsonl")),
        Read::Seen(five())
    );
    // system and attachment lines after the rejection are not conversation
    let more = format!(
        "{}{{\"type\":\"attachment\"}}\n",
        fixture("rejected_five_hour.jsonl")
    );
    assert_eq!(limit_in_tail(&more), Read::Seen(five()));
}

#[test]
fn a_cut_or_empty_tail_is_unread_never_no_fact() {
    let tail = fixture("rejected_five_hour.jsonl");
    let cut = &tail[..tail.len() - 40];
    assert_eq!(limit_in_tail(cut), Read::Unread);
    assert_eq!(limit_in_tail(""), Read::Unread);
    assert_eq!(limit_in_tail("not json"), Read::Unread);
    // only a system line: nothing to say
    assert_eq!(limit_in_tail("{\"type\":\"system\"}\n"), Read::Unread);
}

#[test]
fn each_of_the_five_fields_removed_or_mistyped_gives_none_row_35_36() {
    assert_eq!(parse_limit(&line(|_| {})), five());
    type Edit = fn(&mut Value);
    let bad: [(&str, Edit); 14] = [
        ("no error", |v| {
            drop(v.as_object_mut().unwrap().remove("error"))
        }),
        ("other error", |v| v["error"] = json!("server_error")),
        ("no status code", |v| {
            drop(v.as_object_mut().unwrap().remove("apiErrorStatus"))
        }),
        ("other status code", |v| v["apiErrorStatus"] = json!(500)),
        ("no quota", |v| {
            drop(v.as_object_mut().unwrap().remove("quotaLimits"))
        }),
        ("allowed", |v| v["quotaLimits"]["status"] = json!("allowed")),
        ("no lift", |v| {
            drop(v["quotaLimits"].as_object_mut().unwrap().remove("resetsAt"))
        }),
        ("lift as text", |v| {
            v["quotaLimits"]["resetsAt"] = json!("1796616000")
        }),
        ("lift zero", |v| v["quotaLimits"]["resetsAt"] = json!(0)),
        ("lift as float", |v| {
            v["quotaLimits"]["resetsAt"] = json!(1796616000.5)
        }),
        ("no kind", |v| {
            drop(
                v["quotaLimits"]
                    .as_object_mut()
                    .unwrap()
                    .remove("rateLimitType"),
            )
        }),
        ("kind with a space", |v| {
            v["quotaLimits"]["rateLimitType"] = json!("Five Hour")
        }),
        ("kind with a newline", |v| {
            v["quotaLimits"]["rateLimitType"] = json!("five\nx")
        }),
        ("no time on the line", |v| {
            drop(v.as_object_mut().unwrap().remove("timestamp"))
        }),
    ];
    for (why, edit) in bad {
        assert_eq!(parse_limit(&line(edit)), None, "{why}");
    }
    assert_eq!(parse_limit("{"), None);
    assert_eq!(parse_limit("[]"), None);
}

#[test]
fn the_kind_is_one_to_thirty_two_lowercase_word_characters_row_36() {
    let kind = |k: &str| {
        let k = k.to_string();
        parse_limit(&line(|v| v["quotaLimits"]["rateLimitType"] = json!(k))).map(|f| f.kind)
    };
    assert_eq!(kind(&"a".repeat(32)), Some("a".repeat(32)));
    assert_eq!(kind(&"a".repeat(33)), None);
    assert_eq!(kind(""), None);
    assert_eq!(kind("seven_day_opus9"), Some("seven_day_opus9".into()));
    assert_eq!(kind("Five"), None);
    assert_eq!(kind("five-hour"), None);
}

#[test]
fn the_lift_is_within_an_hour_behind_and_eight_days_ahead_of_the_line_row_36() {
    // a whole-second line time, so that the bounds are met exactly
    let at_s = AT / 1000;
    let lift = |s: u64| {
        let set = |v: &mut Value| {
            v["timestamp"] = json!("2026-12-07T02:01:54Z");
            v["quotaLimits"]["resetsAt"] = json!(s);
        };
        parse_limit(&line(set)).is_some()
    };
    assert!(lift(at_s - 3600));
    assert!(!lift(at_s - 3601));
    assert!(lift(at_s + 8 * 86_400));
    assert!(!lift(at_s + 8 * 86_400 + 1));
}

#[test]
fn the_time_of_the_line_reads_with_or_without_a_fraction_and_nothing_else_does() {
    let at = |t: &str| parse_limit(&line(|v| v["timestamp"] = json!(t))).map(|f| f.at_ms);
    // a leap day, with the lift moved next to it
    let leap = |t: &str| {
        let set = |v: &mut Value| {
            v["timestamp"] = json!(t);
            v["quotaLimits"]["resetsAt"] = json!(1_709_254_800u64);
        };
        parse_limit(&line(set)).map(|f| f.at_ms)
    };
    assert_eq!(leap("2024-02-29T00:00:00Z"), Some(1_709_164_800_000));
    assert_eq!(leap("2024-02-29T00:00:00.5Z"), Some(1_709_164_800_500));
    assert_eq!(leap("2024-02-29T00:00:00.123456Z"), Some(1_709_164_800_123));
    assert_eq!(leap("2024-02-29T00:00:00.Z"), None);
    assert_eq!(leap("2024-02-29T00:00:00+01:00"), None);
    assert_eq!(leap("2024-13-29T00:00:00Z"), None);
    assert_eq!(leap("2024-02-29T24:00:00Z"), None);
    assert_eq!(leap("2024-02-29 00:00:00Z"), None);
    assert_eq!(leap("+024-02-29T00:00:00Z"), None);
    assert_eq!(at("2026-12-07T02:01:54.087Z"), Some(AT));
    assert_eq!(at("yesterday"), None);
    assert_eq!(at(""), None);
}

#[test]
fn the_event_key_is_stable_and_depends_on_the_session_the_window_and_the_lift() {
    assert_eq!(event_key("s-1", "five_hour", LIFT), "lim-f4a99a87d572b125");
    let base = event_key("s-1", "five_hour", LIFT);
    for other in [
        event_key("s-2", "five_hour", LIFT),
        event_key("s-1", "seven_day", LIFT),
        event_key("s-1", "five_hour", LIFT + 1),
    ] {
        assert_ne!(other, base);
    }
}

#[test]
fn the_lift_time_is_written_in_utc() {
    assert_eq!(utc_text(LIFT * 1000), "2026-12-07 04:00 UTC");
    assert_eq!(utc_text(0), "1970-01-01 00:00 UTC");
    assert_eq!(
        utc_text(1_709_164_800_000 + 86_340_000),
        "2024-02-29 23:59 UTC"
    );
    assert_eq!(
        utc_text(1_709_164_800_000 + 86_400_000),
        "2024-03-01 00:00 UTC"
    );
    assert_eq!(utc_text(1_735_689_599_000), "2024-12-31 23:59 UTC");
}

fn home_with(tag: &str, session: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("oa-limit-{tag}-{}", std::process::id()));
    let proj = dir.join("projects").join("-some-cwd");
    std::fs::create_dir_all(&proj).unwrap();
    std::fs::write(proj.join(format!("{session}.jsonl")), text).unwrap();
    dir
}

#[test]
fn the_adapter_reads_the_transcript_and_a_missing_or_odd_one_is_unread() {
    let home = home_with("a", "abc-1", &fixture("rejected_five_hour.jsonl"));
    assert_eq!(limit_event_in(&home, "abc-1"), Read::Seen(five()));
    assert_eq!(limit_event_in(&home, "missing"), Read::Unread);
    assert_eq!(limit_event_in(&home, ""), Read::Unread);
    std::fs::write(
        home.join("projects/escape.jsonl"),
        fixture("rejected_five_hour.jsonl"),
    )
    .unwrap();
    assert_eq!(limit_event_in(&home, "../escape"), Read::Unread);
    assert_eq!(limit_event_in(&home.join("nowhere"), "abc-1"), Read::Unread);
}

#[test]
fn only_the_last_sixty_four_kilobytes_are_read_and_the_cut_first_line_is_harmless() {
    let rejected = fixture("rejected_five_hour.jsonl");
    let filler = format!("{{\"type\":\"system\",\"x\":\"{}\"}}\n", "z".repeat(1000));
    // the rejection is the last conversation line but sits before 70 KB of other lines: not seen
    let old = format!("{rejected}{}", filler.repeat(70));
    assert_eq!(
        limit_event_in(&home_with("b", "t1", &old), "t1"),
        Read::Unread
    );
    // the same rejection after the filler: read, whatever the cut at the start
    let new = format!("{}{rejected}", filler.repeat(70));
    assert_eq!(
        limit_event_in(&home_with("c", "t2", &new), "t2"),
        Read::Seen(five())
    );
}

#[test]
fn the_simulator_answers_the_scripted_fact_and_no_limit_by_default() {
    let sim = SimLauncher::new();
    let spec = LaunchSpec {
        name: "oa-s-1".into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    };
    sim.launch(&spec).unwrap();
    let sid = sim.read(std::time::Duration::from_secs(1)).unwrap()[0]
        .session_id
        .clone()
        .unwrap();
    assert_eq!(sim.limit_event(&sid), Read::Seen(None));
    sim.set_limit("oa-s-1", Read::Seen(five()));
    assert_eq!(sim.limit_event(&sid), Read::Seen(five()));
    sim.set_limit("oa-s-1", Read::Unread);
    assert_eq!(sim.limit_event(&sid), Read::Unread);
    assert_eq!(sim.limit_event("other"), Read::Seen(None));
}
