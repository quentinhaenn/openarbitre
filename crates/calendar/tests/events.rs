//! RG-ST10-1 (cases 1 to 19, P-1) on synthetic fixtures (arbitration A-4).

use arbitre_calendar::events::{FormatError, map_page};
use arbitre_calendar::{CalEvent, CalResponse};
use jiff::tz::TimeZone;
use proptest::prelude::*;
use serde_json::{Value, json};

fn fixture(name: &str) -> Value {
    let p = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(p).expect("fixture")).expect("JSON")
}

fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).expect("zone")
}

fn all(name: &str, tz: &str) -> Vec<CalEvent> {
    map_page(&fixture(name), &zone(tz)).expect("maps")
}

fn one(name: &str, tz: &str, id: &str) -> CalEvent {
    all(name, tz)
        .into_iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id} absent"))
}

#[test]
fn case_1_offset_instants_are_utc_epoch_ms() {
    let e = one("timed", "UTC", "meet-offset");
    assert_eq!(
        (e.start, e.end, e.all_day),
        (1_796_630_400_000, 1_796_634_000_000, false)
    );
}

#[test]
fn case_2_recurring_occurrences_have_their_own_ids_and_dates() {
    let ev = all("timed", "UTC");
    let got: Vec<_> = ev
        .iter()
        .filter(|e| e.id.starts_with("abc_"))
        .map(|e| (e.id.as_str(), e.start))
        .collect();
    assert_eq!(
        got,
        [
            ("abc_20261207T090000Z", 1_796_634_000_000),
            ("abc_20261214T090000Z", 1_797_238_800_000),
            ("abc_20261221T090000Z", 1_797_843_600_000),
        ]
    );
}

#[test]
fn case_3_moved_occurrence_is_at_its_new_time() {
    let e = one("timed", "UTC", "mov_20261207T150000Z");
    // 17:00Z, not the original 15:00Z.
    assert_eq!((e.start, e.end), (1_796_662_800_000, 1_796_665_500_000));
}

#[test]
fn case_4_all_day_is_local_midnight_in_paris() {
    let e = one("allday", "Europe/Paris", "day1");
    assert_eq!(
        (e.start, e.end, e.all_day),
        (1_796_684_400_000, 1_796_770_800_000, true)
    );
}

#[test]
fn case_5_all_day_follows_the_zone() {
    let e = one("allday", "America/Los_Angeles", "day1");
    assert_eq!((e.start, e.end), (1_796_716_800_000, 1_796_803_200_000));
}

#[test]
fn case_6_all_day_across_a_dst_change_is_not_24_hours() {
    let hours = |id: &str| {
        let e = one("allday", "Europe/Paris", id);
        (e.end - e.start) / 3_600_000
    };
    assert_eq!(hours("dst-fall"), 25);
    assert_eq!(hours("dst-spring"), 23);
}

#[test]
fn case_7_multi_day_all_day_is_one_event_to_the_third_midnight() {
    let ev = all("allday", "Europe/Paris");
    assert_eq!(ev.iter().filter(|e| e.id == "multi").count(), 1);
    let e = one("allday", "Europe/Paris", "multi");
    assert_eq!((e.start, e.end), (1_796_684_400_000, 1_796_943_600_000));
}

#[test]
fn cases_8_9_out_of_office_and_focus_time_are_busy() {
    let ooo = one("kinds", "UTC", "ooo");
    assert_eq!((ooo.free, ooo.response), (false, CalResponse::Accepted));
    assert!(!one("kinds", "UTC", "focus").free);
}

#[test]
fn case_10_working_location_is_free() {
    assert!(one("allday", "UTC", "wl").free);
}

#[test]
fn case_11_transparent_meeting_is_free_and_absent_field_is_busy() {
    assert!(one("kinds", "UTC", "transparent-meeting").free);
    assert!(!one("kinds", "UTC", "opaque-meeting").free);
}

#[test]
fn case_12_only_the_pilots_own_answer_counts() {
    assert_eq!(
        one("responses", "UTC", "declined-self").response,
        CalResponse::Declined
    );
    assert_eq!(
        one("responses", "UTC", "declined-other").response,
        CalResponse::Accepted
    );
}

#[test]
fn cases_13_14_response_statuses() {
    let r = |id: &str| one("responses", "UTC", id).response;
    assert_eq!(r("needs-action"), CalResponse::NoResponse);
    assert_eq!(r("tentative"), CalResponse::Tentative);
    assert_eq!(r("accepted"), CalResponse::Accepted);
    assert_eq!(r("no-attendees"), CalResponse::Accepted);
}

#[test]
fn case_15_cancelled_item_is_absent() {
    let ev = all("responses", "UTC");
    assert!(ev.iter().all(|e| e.id != "cancelled-occurrence"));
    assert_eq!(ev.len(), 8);
}

#[test]
fn cases_16_17_own_is_the_private_marker_only() {
    assert!(one("responses", "UTC", "block-1").own);
    assert!(!one("responses", "UTC", "lookalike").own);
    // The block moved by hand: same id, new times, still ours.
    let mut moved = fixture("responses");
    let item = &mut moved["items"][7];
    assert_eq!(item["id"], "block-1");
    item["start"]["dateTime"] = "2026-12-08T09:00:00Z".into();
    item["end"]["dateTime"] = "2026-12-08T10:00:00Z".into();
    let e = map_page(&moved, &zone("UTC"))
        .unwrap()
        .into_iter()
        .find(|e| e.id == "block-1")
        .unwrap();
    assert_eq!(
        (e.own, e.start, e.end),
        (true, 1_796_720_400_000, 1_796_724_000_000)
    );
}

#[test]
fn case_18_malformed_items_refuse_the_whole_read() {
    let tz = zone("UTC");
    let with = |item: Value| map_page(&json!({"items": [item]}), &tz);
    let t = |s: &str, e: &str| json!({"id": "x", "start": {"dateTime": s}, "end": {"dateTime": e}});
    let (a, b) = ("2026-12-07T10:00:00Z", "2026-12-07T11:00:00Z");
    assert_eq!(with(t(a, a)), Err(FormatError("end")));
    assert_eq!(with(t(b, a)), Err(FormatError("end")));
    assert_eq!(with(t("soon", b)), Err(FormatError("dateTime")));
    let mut bad = t(a, b);
    bad["attendees"] = json!([{"self": true, "responseStatus": "x"}]);
    assert_eq!(with(bad), Err(FormatError("responseStatus")));
    assert_eq!(
        with(json!({"id": "x", "end": {"dateTime": b}})),
        Err(FormatError("start"))
    );
    // one bad item among good ones: nothing is returned
    let mixed = json!({"items": [t(a, b), t(a, a)]});
    assert!(map_page(&mixed, &tz).is_err());
}

#[test]
fn case_19_empty_or_missing_items_is_empty() {
    let tz = zone("UTC");
    assert_eq!(map_page(&json!({"items": []}), &tz), Ok(vec![]));
    assert_eq!(
        map_page(&json!({"kind": "calendar#events"}), &tz),
        Ok(vec![])
    );
}

fn timed(i: usize, start_min: u32, len_min: u32) -> Value {
    let at = |m: u32| format!("2026-12-07T{:02}:{:02}:00Z", m / 60, m % 60);
    json!({"id": format!("e{i}"), "start": {"dateTime": at(start_min)}, "end": {"dateTime": at(start_min + len_min)}})
}

proptest! {
    /// P-1: every event has `start < end`; shuffling the items keeps the set.
    #[test]
    fn p1_mapped_events_are_ordered_and_order_independent(
        spans in prop::collection::vec((0u32..1000, 1u32..400), 0..12)
    ) {
        let tz = zone("UTC");
        let items: Vec<Value> = spans.iter().enumerate().map(|(i, (s, l))| timed(i, *s, *l)).collect();
        let fwd = map_page(&json!({"items": items}), &tz).unwrap();
        let mut rev_items = items.clone();
        rev_items.reverse();
        let mut rev = map_page(&json!({"items": rev_items}), &tz).unwrap();
        prop_assert!(fwd.iter().all(|e| e.start < e.end));
        rev.reverse();
        prop_assert_eq!(fwd, rev);
    }
}
