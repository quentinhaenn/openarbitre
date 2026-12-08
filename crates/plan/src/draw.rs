//! The block plan: what the plan wants on the calendar and the title a colleague sees
//! (ST-14, `.ctdd/stories/ST-14/`). Pure arithmetic on epoch milliseconds.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use arbitre_core::Value;

use crate::agenda::Block;
use crate::day::Interval;
use crate::item::object;

pub(crate) const NEUTRAL: &str = "Focus";
const PREFIX: &str = "Focus — ";
pub(crate) const DAILY_TITLE: &str = "Focus — small tasks";
/// Shortest block, minutes: below it items share the daily block.
pub(crate) const MIN_BLOCK: u32 = 30;
/// Start grid, minutes after the local midnight.
const GRID: i64 = 15;
const MIN: i64 = 60_000;
/// Work hours, minutes after the local midnight (ST-14 A-3).
pub(crate) const WORK_START: i64 = 540;
pub(crate) const WORK_END: i64 = 1080;

/// An item to draw; `subject` is already validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DrawItem {
    pub id: String,
    pub title: String,
    pub minutes: u32,
    pub subject: Option<String>,
}

/// One day: `free` is already clipped to the work hours (and to now on today); `origin` is the
/// local midnight, the grid anchor.
pub(crate) struct DayInput {
    pub date: String,
    pub origin: i64,
    pub free: Vec<Interval>,
    /// In stack order.
    pub items: Vec<DrawItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Item,
    Daily,
}

/// A block to write; `items` is the pilot's side, never visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Drawn {
    pub kind: Kind,
    pub items: Vec<DrawItem>,
    pub block: Block,
}

/// An item (or the daily block) with no slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unplaced {
    pub key: String,
    pub kind: Kind,
    pub minutes: u32,
    pub items: Vec<DrawItem>,
}

#[derive(Debug, Default)]
pub(crate) struct Drawing {
    pub drawn: Vec<Drawn>,
    pub unplaced: Vec<Unplaced>,
}

/// The title a colleague reads: never derived from the item's title.
pub(crate) fn title(subject: Option<&str>) -> String {
    match subject {
        Some(s) => format!("{PREFIX}{s}"),
        None => NEUTRAL.to_string(),
    }
}

/// Opaque block identity: `<date>/<16 hex FNV-1a 64 of the item id>`.
// ponytail: second copy of core's `item_id` loop; a third calls for a shared helper in core.
fn item_key(date: &str, id: &str) -> String {
    let h = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{date}/{h:016x}")
}

/// `t` rounded up to the grid anchored at `origin`.
fn ceil(t: i64, origin: i64) -> i64 {
    let g = GRID * MIN;
    origin + (t - origin + g - 1).div_euclid(g) * g
}

/// `free` cut to `[lo, hi)`.
pub(crate) fn clip(free: &[Interval], lo: i64, hi: i64) -> Vec<Interval> {
    free.iter()
        .map(|f| Interval {
            start: f.start.max(lo),
            end: f.end.min(hi),
        })
        .filter(|f| f.start < f.end)
        .collect()
}

/// First fit with consumption: the block of `minutes` at the earliest grid start that fits whole.
fn place(free: &mut Vec<Interval>, origin: i64, minutes: u32) -> Option<(i64, i64)> {
    let len = i64::from(minutes) * MIN;
    let (i, start) = free.iter().enumerate().find_map(|(i, f)| {
        let s = ceil(f.start, origin);
        (s + len <= f.end).then_some((i, s))
    })?;
    let f = free.remove(i);
    let after = Interval {
        start: start + len,
        end: f.end,
    };
    if after.start < after.end {
        free.insert(i, after);
    }
    Some((start, start + len))
}

fn draw_day(d: &DayInput) -> Drawing {
    let mut free = d.free.clone();
    let mut out = Drawing::default();
    let (large, small): (Vec<&DrawItem>, Vec<&DrawItem>) =
        d.items.iter().partition(|i| i.minutes >= MIN_BLOCK);
    let mut wanted: Vec<(String, Kind, u32, Vec<DrawItem>, String)> = large
        .into_iter()
        .map(|i| {
            let t = title(i.subject.as_deref());
            (
                item_key(&d.date, &i.id),
                Kind::Item,
                i.minutes,
                vec![i.clone()],
                t,
            )
        })
        .collect();
    if !small.is_empty() {
        let sum: u32 = small.iter().map(|i| i.minutes).sum();
        let items = small.into_iter().cloned().collect();
        let key = format!("{}/daily", d.date);
        wanted.push((
            key,
            Kind::Daily,
            sum.max(MIN_BLOCK),
            items,
            DAILY_TITLE.into(),
        ));
    }
    for (key, kind, minutes, items, title) in wanted {
        match place(&mut free, d.origin, minutes) {
            Some((start, end)) => out.drawn.push(Drawn {
                kind,
                items,
                block: Block {
                    key,
                    title,
                    start,
                    end,
                },
            }),
            None => out.unplaced.push(Unplaced {
                key,
                kind,
                minutes,
                items,
            }),
        }
    }
    out
}

/// Every day drawn independently, in the order given.
pub(crate) fn draw_days(days: &[DayInput]) -> Vec<Drawing> {
    days.iter().map(draw_day).collect()
}

/// RFC 3339 with the zone's offset.
pub(crate) fn rfc3339(ms: i64, tz: &jiff::tz::TimeZone) -> String {
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| {
            t.to_zoned(tz.clone())
                .strftime("%Y-%m-%dT%H:%M:%S%:z")
                .to_string()
        })
        .unwrap_or_default()
}

/// The whole set a colleague sees of a block: the only constructor of the answer's `view`.
pub(crate) fn view(b: &Block, tz: &jiff::tz::TimeZone) -> Value {
    object([
        ("end", Value::Str(rfc3339(b.end, tz))),
        ("start", Value::Str(rfc3339(b.start, tz))),
        ("status", Value::Str("busy".into())),
        ("title", Value::Str(b.title.clone())),
    ])
}

/// The work hours of `date` as instants in `tz`; `None` when `date` is not a date.
pub(crate) fn work_window(date: &str, tz: &jiff::tz::TimeZone) -> Option<Interval> {
    let d: jiff::civil::Date = date.parse().ok()?;
    let at = |m: i64| {
        let (h, mi) = (i8::try_from(m / 60).ok()?, i8::try_from(m % 60).ok()?);
        let z = d.at(h, mi, 0, 0).to_zoned(tz.clone()).ok()?;
        Some(z.timestamp().as_millisecond())
    };
    Some(Interval {
        start: at(WORK_START)?,
        end: at(WORK_END)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: i64 = 3_600_000;

    fn iv(a: i64, b: i64) -> Interval {
        Interval {
            start: a * MIN,
            end: b * MIN,
        }
    }

    fn it(id: &str, minutes: u32) -> DrawItem {
        DrawItem {
            id: id.into(),
            title: format!("title of {id}"),
            minutes,
            subject: None,
        }
    }

    /// One day, origin 0, free from minute 540 to 1080 minus the `busy` spans.
    fn day(busy: &[(i64, i64)], items: Vec<DrawItem>) -> Drawing {
        let mut free = Vec::new();
        let mut from = 540;
        for &(a, b) in busy {
            free.push(iv(from, a));
            from = b;
        }
        free.push(iv(from, 1080));
        let d = DayInput {
            date: "2026-01-12".into(),
            origin: 0,
            free: free.into_iter().filter(|f| f.start < f.end).collect(),
            items,
        };
        draw_days(&[d]).pop().unwrap()
    }

    fn spans(d: &Drawing) -> Vec<(i64, i64)> {
        d.drawn
            .iter()
            .map(|b| (b.block.start / MIN, b.block.end / MIN))
            .collect()
    }

    #[test]
    fn stack_order_back_to_back() {
        let d = day(&[], vec![it("a", 120), it("b", 60)]);
        assert_eq!(spans(&d), [(540, 660), (660, 720)]);
    }

    #[test]
    fn item_that_does_not_fit_before_a_meeting_goes_after() {
        let d = day(&[(600, 660)], vec![it("a", 120)]);
        assert_eq!(spans(&d), [(660, 780)]);
    }

    #[test]
    fn a_later_item_takes_an_earlier_gap() {
        let d = day(&[(600, 660)], vec![it("a", 45), it("b", 30)]);
        assert_eq!(spans(&d), [(540, 585), (660, 690)]);
        assert_eq!(d.unplaced.len(), 0);
    }

    #[test]
    fn thirty_is_a_block_twenty_nine_is_small() {
        let d = day(&[], vec![it("a", 30), it("b", 29), it("c", 29)]);
        assert_eq!(d.drawn[0].kind, Kind::Item);
        assert_eq!(d.drawn[0].block.end - d.drawn[0].block.start, 30 * MIN);
        assert_eq!(d.drawn[1].kind, Kind::Daily);
        assert_eq!(d.drawn[1].block.end - d.drawn[1].block.start, 58 * MIN);
        assert_eq!(d.drawn[1].block.title, "Focus — small tasks");
        assert_eq!(d.drawn[1].items.len(), 2);
    }

    #[test]
    fn daily_block_has_a_floor_of_thirty_and_no_cap() {
        let d = day(&[], vec![it("a", 10), it("b", 10), it("c", 10)]);
        assert_eq!(spans(&d), [(540, 570)]);
        let d = day(&[], vec![it("a", 29), it("b", 29), it("c", 17)]);
        assert_eq!(spans(&d), [(540, 615)]);
        let d = day(&[], vec![it("a", 10)]);
        assert_eq!(spans(&d), [(540, 570)]);
    }

    #[test]
    fn no_small_item_no_daily_block() {
        assert!(
            day(&[], vec![it("a", 60)])
                .drawn
                .iter()
                .all(|b| b.kind == Kind::Item)
        );
    }

    #[test]
    fn exact_fit_is_placed_and_one_minute_more_is_not() {
        assert_eq!(spans(&day(&[], vec![it("a", 540)])), [(540, 1080)]);
        let d = day(&[], vec![it("a", 541)]);
        assert!(d.drawn.is_empty());
        assert_eq!(d.unplaced[0].minutes, 541);
    }

    #[test]
    fn fragmented_free_time_is_no_slot() {
        let d = day(
            &[(630, 660), (750, 780), (870, 900), (990, 1080)],
            vec![it("a", 120)],
        );
        assert!(d.drawn.is_empty());
        assert_eq!(d.unplaced.len(), 1);
    }

    #[test]
    fn starts_round_up_to_the_grid() {
        // Free from 09:00 but a meeting ends at 10:20: next block at 10:30.
        let d = day(&[(540, 620)], vec![it("a", 30)]);
        assert_eq!(spans(&d), [(630, 660)]);
    }

    #[test]
    fn grid_is_anchored_at_the_origin() {
        assert_eq!(ceil(10 * MIN + 1, 0), 15 * MIN);
        assert_eq!(ceil(15 * MIN, 0), 15 * MIN);
        assert_eq!(ceil(3 * MIN, 2 * MIN), 17 * MIN);
        assert_eq!(ceil(-1, 0), 0);
    }

    #[test]
    fn key_is_opaque_and_pinned() {
        // FNV-1a 64 of "abc".
        assert_eq!(item_key("2026-01-12", "abc"), "2026-01-12/e71fa2190541574b");
        let d = day(&[], vec![it("seed-secret-1", 60), it("b", 10)]);
        assert!(!d.drawn[0].block.key.contains("seed"));
        assert_eq!(d.drawn[1].block.key, "2026-01-12/daily");
    }

    #[test]
    fn title_is_neutral_or_the_subject_never_the_item_title() {
        assert_eq!(title(None), "Focus");
        assert_eq!(title(Some("HR")), "Focus — HR");
        let mut i = it("a", 60);
        i.subject = Some("HR".into());
        let d = day(&[], vec![i]);
        assert_eq!(d.drawn[0].block.title, "Focus — HR");
        let d = day(&[], vec![it("b", 60)]);
        assert_eq!(d.drawn[0].block.title, "Focus");
    }

    #[test]
    fn daily_title_ignores_subjects() {
        let mut i = it("a", 10);
        i.subject = Some("HR".into());
        assert_eq!(day(&[], vec![i]).drawn[0].block.title, DAILY_TITLE);
    }

    #[test]
    fn clip_cuts_both_ends_and_drops_empty() {
        let free = [iv(0, 100), iv(200, 300), iv(400, 500)];
        assert_eq!(
            clip(&free, 50 * MIN, 450 * MIN),
            [iv(50, 100), iv(200, 300), iv(400, 450)]
        );
        assert_eq!(clip(&free, 100 * MIN, 200 * MIN), []);
    }

    #[test]
    fn view_has_four_keys_and_no_key_of_the_block() {
        let b = Block {
            key: "2026-01-12/secret".into(),
            title: "Focus".into(),
            start: 0,
            end: H,
        };
        let v = view(&b, &jiff::tz::TimeZone::UTC);
        let Value::Object(o) = &v else { panic!() };
        let keys: Vec<&str> = o.keys().map(String::as_str).collect();
        assert_eq!(keys, ["end", "start", "status", "title"]);
        assert_eq!(o["start"], Value::Str("1970-01-01T00:00:00+00:00".into()));
        assert_eq!(o["end"], Value::Str("1970-01-01T01:00:00+00:00".into()));
        assert_eq!(o["status"], Value::Str("busy".into()));
    }

    #[test]
    fn work_window_follows_the_zone_on_dst_days() {
        let tz = jiff::tz::TimeZone::get("Europe/Paris").unwrap();
        let w = work_window("2026-03-29", &tz).unwrap(); // spring forward
        assert_eq!(rfc3339(w.start, &tz), "2026-03-29T09:00:00+02:00");
        assert_eq!(rfc3339(w.end, &tz), "2026-03-29T18:00:00+02:00");
        assert_eq!(w.end - w.start, 9 * H);
        let w = work_window("2026-10-25", &tz).unwrap(); // fall back
        assert_eq!(rfc3339(w.start, &tz), "2026-10-25T09:00:00+01:00");
        assert_eq!(rfc3339(w.end, &tz), "2026-10-25T18:00:00+01:00");
        assert_eq!(work_window("nope", &tz), None);
    }
}
