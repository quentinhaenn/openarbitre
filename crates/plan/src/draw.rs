//! The block plan: what the plan wants on the calendar and the title a colleague sees
//! (ST-14, `.ctdd/stories/ST-14/`). Pure arithmetic on epoch milliseconds.

use alloc::collections::BTreeMap;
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

/// One day: `free` is clipped to the work hours; `cut` is where unpinned placement starts (now on
/// today, else the day's start); `origin` is the local midnight, the grid anchor.
pub(crate) struct DayInput {
    pub date: String,
    pub origin: i64,
    pub free: Vec<Interval>,
    pub cut: i64,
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

/// `key` with `/<env>` when the item's environment is known (ST-146).
fn with_env(key: String, env: Option<&String>) -> String {
    env.map_or(key.clone(), |e| format!("{key}/{e}"))
}

fn draw_day(d: &DayInput, pins: &[(String, i64)], envs: &BTreeMap<String, String>) -> Drawing {
    let mut free = d.free.clone();
    let mut out = Drawing::default();
    let (large, small): (Vec<&DrawItem>, Vec<&DrawItem>) =
        d.items.iter().partition(|i| i.minutes >= MIN_BLOCK);
    let mut wanted: Vec<(String, Kind, u32, Vec<DrawItem>, String)> = large
        .into_iter()
        .map(|i| {
            let t = title(i.subject.as_deref());
            (
                with_env(item_key(&d.date, &i.id), envs.get(&i.id)),
                Kind::Item,
                i.minutes,
                vec![i.clone()],
                t,
            )
        })
        .collect();
    // One daily block per environment; items with none share the plain one.
    let mut groups: BTreeMap<Option<&String>, Vec<DrawItem>> = BTreeMap::new();
    for i in small {
        groups.entry(envs.get(&i.id)).or_default().push(i.clone());
    }
    for (env, items) in groups {
        let sum: u32 = items.iter().map(|i| i.minutes).sum();
        let key = with_env(format!("{}/daily", d.date), env);
        wanted.push((
            key,
            Kind::Daily,
            sum.max(MIN_BLOCK),
            items,
            DAILY_TITLE.into(),
        ));
    }
    // Pins first, on the free time before the cut (RG-ST15-8); the rest around them, after it.
    let mut at: Vec<Option<(i64, i64)>> = wanted
        .iter()
        .map(|w| {
            let start = pins.iter().find(|p| p.0 == w.0)?.1;
            let end = start + i64::from(w.2) * MIN;
            take(&mut free, start, end).then_some((start, end))
        })
        .collect();
    free = clip(&free, d.cut, i64::MAX);
    for (w, span) in wanted.iter().zip(&mut at) {
        if span.is_none() {
            *span = place(&mut free, d.origin, w.2);
        }
    }
    for ((key, kind, minutes, items, title), span) in wanted.into_iter().zip(at) {
        match span {
            Some((start, end)) => out.drawn.push(Drawn {
                kind,
                items,
                block: Block {
                    key,
                    title,
                    start,
                    end,
                    environment: None,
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

/// Removes `[start, end)` from `free` when it lies whole inside one interval.
fn take(free: &mut Vec<Interval>, start: i64, end: i64) -> bool {
    if start % MIN != 0 {
        return false;
    }
    let Some(i) = free.iter().position(|f| f.start <= start && end <= f.end) else {
        return false;
    };
    let f = free.remove(i);
    let parts = [(f.start, start), (end, f.end)];
    for (k, (a, z)) in parts.into_iter().filter(|(a, z)| a < z).enumerate() {
        free.insert(i + k, Interval { start: a, end: z });
    }
    true
}

/// Every day drawn independently, in the order given. `pins` are `(key, start)` of blocks the
/// calendar already holds: each is kept when it still fits, else the block is placed afresh.
pub(crate) fn draw_days(days: &[DayInput], pins: &[(String, i64)]) -> Vec<Drawing> {
    draw_days_in(days, pins, &BTreeMap::new())
}

/// As `draw_days`; `envs` maps item ids to their environment (block keys end with it).
pub(crate) fn draw_days_in(
    days: &[DayInput],
    pins: &[(String, i64)],
    envs: &BTreeMap<String, String>,
) -> Vec<Drawing> {
    days.iter().map(|d| draw_day(d, pins, envs)).collect()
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
        day_with(busy, items, &[], 0)
    }

    /// As `day`, with pins `(key, start minute)` and the unpinned placement starting at `cut`.
    fn day_with(
        busy: &[(i64, i64)],
        items: Vec<DrawItem>,
        pins: &[(String, i64)],
        cut: i64,
    ) -> Drawing {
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
            cut: cut * MIN,
            items,
        };
        let pins: Vec<_> = pins.iter().map(|(k, m)| (k.clone(), m * MIN)).collect();
        draw_days(&[d], &pins).pop().unwrap()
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
            environment: None,
        };
        let v = view(&b, &jiff::tz::TimeZone::UTC);
        let Value::Object(o) = &v else { panic!() };
        let keys: Vec<&str> = o.keys().map(String::as_str).collect();
        assert_eq!(keys, ["end", "start", "status", "title"]);
        assert_eq!(o["start"], Value::Str("1970-01-01T00:00:00+00:00".into()));
        assert_eq!(o["end"], Value::Str("1970-01-01T01:00:00+00:00".into()));
        assert_eq!(o["status"], Value::Str("busy".into()));
    }

    // --- pins (ST-15a RG-ST15-8, cases 37 to 43) ---

    use crate::agenda::OwnBlock;
    use crate::reconcile::{Op, reconcile};

    const WIN: (i64, i64) = (0, 1440 * MIN);

    /// What the calendar holds after the tool wrote `d`: id = key, `written` = the span.
    fn own_of(d: &Drawing) -> Vec<OwnBlock> {
        d.drawn
            .iter()
            .map(|b| OwnBlock {
                id: b.block.key.clone(),
                key: b.block.key.clone(),
                title: b.block.title.clone(),
                start: b.block.start,
                end: b.block.end,
                written: Some((b.block.start, b.block.end)),
                environment: None,
            })
            .collect()
    }

    /// Pins as the caller builds them: every own block, touched or not.
    fn pins_of(own: &[OwnBlock]) -> Vec<(String, i64)> {
        own.iter().map(|o| (o.key.clone(), o.start / MIN)).collect()
    }

    fn wanted(d: &Drawing) -> Vec<Block> {
        d.drawn.iter().map(|b| b.block.clone()).collect()
    }

    #[test]
    fn case_37_a_valid_pin_keeps_its_place_and_the_new_item_goes_around() {
        let before = day(&[], vec![it("a", 60), it("b", 60)]);
        let own = own_of(&before);
        let d = day_with(
            &[],
            vec![it("n", 60), it("a", 60), it("b", 60)],
            &pins_of(&own),
            0,
        );
        assert_eq!(spans(&d), [(660, 720), (540, 600), (600, 660)]);
        let ops = reconcile(WIN, &wanted(&d), &own).unwrap();
        assert_eq!(ops, [Op::Create(d.drawn[0].block.clone())]);
        // Without the pins the new item would take the top and push both.
        assert_eq!(
            spans(&day(&[], vec![it("n", 60), it("a", 60), it("b", 60)])),
            [(540, 600), (600, 660), (660, 720)]
        );
    }

    #[test]
    fn case_38_a_pin_that_a_meeting_now_covers_is_placed_again() {
        let own = own_of(&day(&[], vec![it("a", 60)]));
        let d = day_with(&[(540, 660)], vec![it("a", 60)], &pins_of(&own), 0);
        assert_eq!(spans(&d), [(660, 720)]);
        let ops = reconcile(WIN, &wanted(&d), &own).unwrap();
        assert_eq!(ops.len(), 1);
        assert!(
            matches!(&ops[0], Op::Update { patch, .. } if patch.span == Some((660 * MIN, 720 * MIN)))
        );
    }

    #[test]
    fn case_39_a_hand_placed_block_is_drawn_where_it_is_and_nothing_overlaps() {
        let mut own = own_of(&day(&[], vec![it("a", 60)]));
        own[0].start = 900 * MIN; // moved by hand, `written` stays at 540
        own[0].end = 960 * MIN;
        let d = day_with(&[], vec![it("b", 120), it("a", 60)], &pins_of(&own), 0);
        assert_eq!(spans(&d), [(540, 660), (900, 960)]);
        assert_eq!(reconcile(WIN, &wanted(&d)[1..], &own), Ok(vec![]));
    }

    #[test]
    fn case_40_the_clock_moving_on_does_not_move_pinned_blocks() {
        let first = day(&[], vec![it("a", 60), it("b", 60), it("c", 60)]);
        let own = own_of(&first);
        // 10:20: `a` is past, `b` straddles now, `c` lies ahead.
        let later = day_with(
            &[],
            vec![it("a", 60), it("b", 60), it("c", 60)],
            &pins_of(&own),
            620,
        );
        assert_eq!(spans(&later), spans(&first));
        assert_eq!(reconcile(WIN, &wanted(&later), &own), Ok(vec![]));
        // An unpinned block is placed after now.
        assert_eq!(
            spans(&day_with(&[], vec![it("a", 60)], &[], 620)),
            [(630, 690)]
        );
    }

    #[test]
    fn case_41_a_daily_block_that_shrinks_keeps_its_start() {
        let first = day(&[(540, 600)], vec![it("a", 20), it("b", 20)]);
        assert_eq!(spans(&first), [(600, 640)]);
        let own = own_of(&first);
        let d = day_with(
            &[(540, 600)],
            vec![it("a", 10), it("b", 20)],
            &pins_of(&own),
            0,
        );
        assert_eq!(spans(&d), [(600, 630)]);
        let ops = reconcile(WIN, &wanted(&d), &own).unwrap();
        assert!(
            matches!(&ops[..], [Op::Update { patch, .. }] if patch.span == Some((600 * MIN, 630 * MIN)))
        );
    }

    #[test]
    fn cases_42_43_no_pin_or_an_unknown_key_is_the_plain_draw() {
        let items = || vec![it("a", 90), it("b", 45), it("c", 10)];
        let plain = day(&[(600, 660)], items());
        let ghost = [("2026-01-12/nobody".to_string(), 700)];
        assert_eq!(
            spans(&day_with(&[(600, 660)], items(), &ghost, 0)),
            spans(&plain)
        );
    }

    #[test]
    fn a_pin_off_the_free_time_or_not_a_whole_minute_or_doubled_is_dropped() {
        let key = |d: &Drawing, i: usize| d.drawn[i].block.key.clone();
        let base = day(&[], vec![it("a", 60), it("b", 60)]);
        let (ka, kb) = (key(&base, 0), key(&base, 1));
        // Before work hours, and past the end of the day.
        let d = day_with(&[], vec![it("a", 60)], &[(ka.clone(), 480)], 0);
        assert_eq!(spans(&d), [(540, 600)]);
        let d = day_with(&[], vec![it("a", 60)], &[(ka.clone(), 1050)], 0);
        assert_eq!(spans(&d), [(540, 600)]);
        // Two blocks on the same start: the first in stack order keeps it, the other is placed afresh.
        let d = day_with(
            &[],
            vec![it("a", 60), it("b", 60)],
            &[(ka.clone(), 700), (kb.clone(), 700)],
            0,
        );
        assert_eq!(spans(&d), [(700, 760), (540, 600)]);
        // Not a whole minute: `take` refuses it.
        let mut free = vec![iv(540, 1080)];
        assert!(!take(&mut free, 541 * MIN + 1, 600 * MIN));
        assert_eq!(free, [iv(540, 1080)]);
        assert!(take(&mut free, 600 * MIN, 660 * MIN));
        assert_eq!(free, [iv(540, 600), iv(660, 1080)]);
    }

    struct Rng(u64);

    impl Rng {
        fn next(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
    }

    /// Applies `ops` to a model calendar: id = key, `written` = the span.
    fn apply(own: &mut Vec<OwnBlock>, ops: Vec<Op>) {
        for op in ops {
            match op {
                Op::Create(b) => own.push(OwnBlock {
                    id: b.key.clone(),
                    key: b.key,
                    title: b.title,
                    start: b.start,
                    end: b.end,
                    written: Some((b.start, b.end)),
                    environment: None,
                }),
                Op::Delete { id } => own.retain(|o| o.id != id),
                Op::Update { id, patch } => {
                    let o = own.iter_mut().find(|o| o.id == id).unwrap();
                    if let Some(t) = patch.title {
                        o.title = t;
                    }
                    if let Some((s, e)) = patch.span {
                        (o.start, o.end, o.written) = (s, e, Some((s, e)));
                    }
                }
            }
        }
    }

    #[test]
    fn p7_stable_as_the_clock_moves_and_nothing_overlaps() {
        for seed in 0..300 {
            let mut r = Rng(seed);
            let mut busy = Vec::new();
            let mut at = 540 + r.next(120) as i64;
            while at < 1000 && busy.len() < 3 {
                let len = 30 + r.next(90) as i64;
                busy.push((at, (at + len).min(1080)));
                at += len + 15 + r.next(120) as i64;
            }
            let sizes = [10, 20, 30, 45, 60, 90, 120, 200];
            let items: Vec<DrawItem> = (0..1 + r.next(6))
                .map(|i| it(&format!("i{i}"), sizes[r.next(8) as usize]))
                .collect();
            let mut own: Vec<OwnBlock> = Vec::new();
            for (n, cut) in [0, 570, 660, 700, 835, 1000, 1100].into_iter().enumerate() {
                let d = day_with(&busy, items.clone(), &pins_of(&own), cut);
                let w = wanted(&d);
                let ops = reconcile(WIN, &w, &own).unwrap();
                assert!(n == 0 || ops.is_empty(), "seed {seed} cut {cut}: {ops:?}");
                apply(&mut own, ops);
                let mut sorted: Vec<(i64, i64)> = w.iter().map(|b| (b.start, b.end)).collect();
                sorted.sort_unstable();
                for pair in sorted.windows(2) {
                    assert!(pair[0].1 <= pair[1].0, "seed {seed}: blocks overlap");
                }
                for &(a, z) in &busy {
                    assert!(
                        sorted.iter().all(|s| s.1 <= a * MIN || z * MIN <= s.0),
                        "seed {seed}: on a meeting"
                    );
                }
                // The same stack and meetings, the same clock: nothing more to write.
                let again = day_with(&busy, items.clone(), &pins_of(&own), cut);
                assert_eq!(
                    reconcile(WIN, &wanted(&again), &own),
                    Ok(vec![]),
                    "seed {seed} cut {cut}"
                );
            }
        }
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
