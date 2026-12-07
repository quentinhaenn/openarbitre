//! Pure day proposal: what stays today, what moves, what would be asked (ST-13 RG-ST13-2 to 4,
//! `.ctdd/stories/ST-13/`).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::day::valid_date;
use crate::dayplan::DayCap;
use crate::week::{Candidate, Reason, due_late};

/// The pushing window `P`: days `T+1` to `T+7` (A-12).
const PUSH: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Why {
    Urgent,
    Slipped,
    New,
    Planned,
}

impl Why {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::Slipped => "slipped",
            Self::New => "new",
            Self::Planned => "planned",
        }
    }
}

/// An item of today's list and the day it ends on (`to`); `from` is the day it had, when different.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placed {
    pub id: String,
    pub title: String,
    pub duration: u32,
    pub why: Why,
    pub from: Option<String>,
    pub to: String,
}

/// An item that stays on today's list with no change, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Warning {
    pub id: String,
    pub title: String,
    pub duration: u32,
    pub reason: Reason,
}

/// A question the tool would ask: `kind` is `urgent` or `overflow`; options are `(key, label)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Question {
    pub id: String,
    pub kind: &'static str,
    pub item: String,
    pub title: String,
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Load {
    pub load: u64,
    pub over: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Proposal {
    /// Kept on today, in stack order; those whose day is not today get a change.
    pub stay: Vec<Placed>,
    /// Sent to a later day, in stack order.
    pub moves: Vec<Placed>,
    pub questions: Vec<Question>,
    pub warnings: Vec<Warning>,
    /// `(item id, day)` per item whose day is set, in stack order.
    pub changes: Vec<(String, String)>,
    pub before: Load,
    pub after: Load,
    /// Minutes left today after the proposal.
    pub free: u64,
}

/// One placement round for a given urgent set (indices into the list).
struct Round {
    stay: Vec<usize>,
    unfit: Vec<usize>,
    moved: Vec<(usize, usize)>,
    noroom: Vec<usize>,
    rem: Vec<i64>,
}

/// The day's proposal. `caps` is the horizon from `today` (index 0), `later` the items planned after
/// today (load only), `list` today's list in stack order, `pinned` the ids answered "today anyway".
pub(crate) fn arbitrate_day(
    today: &str,
    caps: &[DayCap],
    later: &[Candidate],
    list: &[Candidate],
    pinned: &BTreeSet<String>,
) -> Proposal {
    let cap0 = caps.first().map_or(0, |c| i64::from(c.capacity));
    let mut base: Vec<i64> = caps.iter().map(|c| i64::from(c.capacity)).collect();
    for c in later {
        let at = caps
            .iter()
            .position(|x| Some(x.date.as_str()) == c.planned.as_deref());
        if let Some(i) = at {
            base[i] -= i64::from(c.duration);
        }
    }
    let dur = |i: usize| i64::from(list[i].duration);
    let is_pinned = |i: usize| pinned.contains(&list[i].id);
    let place = |urgent: &BTreeSet<usize>| {
        let (mut rem, mut room) = (base.clone(), cap0);
        let (mut stay, mut unfit, mut moved, mut noroom) = (vec![], vec![], vec![], vec![]);
        for i in (0..list.len()).filter(|&i| is_pinned(i)) {
            stay.push(i);
            room -= dur(i);
        }
        for i in (0..list.len()).filter(|i| urgent.contains(i) && !is_pinned(*i)) {
            if dur(i) <= room {
                stay.push(i);
                room -= dur(i);
            } else {
                unfit.push(i);
            }
        }
        let rest: Vec<usize> = (0..list.len())
            .filter(|i| !is_pinned(*i) && !urgent.contains(i))
            .collect();
        let mut sum = 0;
        let mut k = rest
            .iter()
            .take_while(|&&i| {
                sum += dur(i);
                sum <= room.max(0)
            })
            .count();
        // ST-59: a lone first task is kept, but never on a closed day or beside an urgent one.
        if cap0 > 0 && stay.is_empty() && unfit.is_empty() && !rest.is_empty() {
            k = k.max(1);
        }
        stay.extend(&rest[..k]);
        for &i in &rest[k..] {
            match (1..caps.len().min(PUSH + 1)).find(|&d| rem[d] >= dur(i)) {
                Some(d) => {
                    rem[d] -= dur(i);
                    moved.push((i, d));
                }
                None => noroom.push(i),
            }
        }
        Round {
            stay,
            unfit,
            moved,
            noroom,
            rem,
        }
    };
    let overdue = |c: &Candidate| c.due.as_deref().is_some_and(|d| valid_date(d) && d < today);
    let mut urgent: BTreeSet<usize> = (0..list.len())
        .filter(|&i| list[i].urgent || overdue(&list[i]))
        .collect();
    // Late by push (case 55): a pushed item that would miss its due date becomes urgent; U only grows.
    let round = loop {
        let r = place(&urgent);
        let late: Vec<usize> = (r.moved.iter())
            .filter(|(i, d)| due_late(list[*i].due.as_deref(), Some(&caps[*d].date)))
            .map(|(i, _)| *i)
            .chain(
                r.noroom
                    .iter()
                    .copied()
                    .filter(|&i| due_late(list[i].due.as_deref(), None)),
            )
            .collect();
        if late.is_empty() {
            break r;
        }
        urgent.extend(late);
    };

    let minutes = |ids: &mut dyn Iterator<Item = usize>| {
        ids.map(|i| u64::from(list[i].duration)).sum::<u64>()
    };
    let cap = u64::try_from(cap0).unwrap_or(0);
    let load = |load: u64| Load {
        load,
        over: load.saturating_sub(cap),
    };
    let before = load(minutes(&mut (0..list.len())));
    let after = load(minutes(
        &mut round
            .stay
            .iter()
            .chain(&round.unfit)
            .chain(&round.noroom)
            .copied(),
    ));

    let why = |i: usize| match list[i].planned.as_deref() {
        _ if urgent.contains(&i) => Why::Urgent,
        Some(p) if p < today => Why::Slipped,
        Some(_) => Why::Planned,
        None => Why::New,
    };
    let placed = |i: usize, to: &str| Placed {
        id: list[i].id.clone(),
        title: list[i].title.clone(),
        duration: list[i].duration,
        why: why(i),
        from: list[i].planned.clone().filter(|p| p != to),
        to: to.into(),
    };
    let mut kept = round.stay.clone();
    kept.sort_unstable();
    let stay: Vec<Placed> = kept.iter().map(|&i| placed(i, today)).collect();
    let moves: Vec<Placed> = (round.moved.iter())
        .map(|&(i, d)| placed(i, &caps[d].date))
        .collect();
    let mut changes: Vec<(usize, String)> = kept
        .iter()
        .filter(|&&i| list[i].planned.as_deref() != Some(today))
        .map(|&i| (i, today.into()))
        .chain(round.moved.iter().map(|&(i, d)| (i, caps[d].date.clone())))
        .collect();
    changes.sort_by_key(|(i, _)| *i);
    let changes = (changes.into_iter())
        .map(|(i, day)| (list[i].id.clone(), day))
        .collect();

    let widest = caps.iter().map(|c| c.capacity).max().unwrap_or(0);
    let first = |from: usize, i: usize| (from..caps.len()).find(|&d| round.rem[d] >= dur(i));
    let day_label = |d: usize, i: usize| {
        let used = i64::from(caps[d].capacity) - round.rem[d] + dur(i);
        format!("{}: {used} of {} min", caps[d].date, caps[d].capacity)
    };
    let today_label = format!(
        "today anyway: {} of {cap} min, {} over",
        after.load, after.over
    );
    let (mut questions, mut warnings) = (Vec::new(), Vec::new());
    let urgent_ones = round
        .unfit
        .iter()
        .map(|&i| (i, "urgent", "is urgent and does not fit today", 1));
    let pushed_ones =
        (round.noroom.iter()).map(|&i| (i, "overflow", "has no room in the next 7 days", PUSH + 1));
    for (i, kind, what, from) in urgent_ones.chain(pushed_ones) {
        match first(from, i) {
            Some(d) => questions.push(Question {
                id: format!("plan-q-{kind}-{today}-{}", list[i].id),
                kind,
                item: list[i].id.clone(),
                title: format!("{} ({} min) {what}", list[i].title, list[i].duration),
                options: vec![
                    (format!("plan:{today}"), today_label.clone()),
                    (format!("plan:{}", caps[d].date), day_label(d, i)),
                ],
            }),
            None => warnings.push((
                i,
                Warning {
                    id: list[i].id.clone(),
                    title: list[i].title.clone(),
                    duration: list[i].duration,
                    reason: if widest > 0 && list[i].duration > widest {
                        Reason::TooLong
                    } else {
                        Reason::NoRoom
                    },
                },
            )),
        }
    }
    questions.sort_by(|a, b| a.id.cmp(&b.id));
    warnings.sort_by_key(|(i, _)| *i);
    Proposal {
        stay,
        moves,
        questions,
        warnings: warnings.into_iter().map(|(_, w)| w).collect(),
        changes,
        before,
        free: cap.saturating_sub(after.load),
        after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    const MON: &str = "2026-01-12";
    /// Monday to Friday open, then a closed weekend, twice.
    const WEEKS: [u32; 14] = [360, 360, 360, 360, 360, 0, 0, 360, 360, 360, 360, 360, 0, 0];

    fn caps_on(start: &str, c: &[u32]) -> Vec<DayCap> {
        let d0: jiff::civil::Date = start.parse().unwrap();
        c.iter()
            .enumerate()
            .map(|(i, c)| DayCap {
                date: (d0 + jiff::Span::new().days(i as i64)).to_string(),
                closed: *c == 0,
                capacity: *c,
                blocks: 0,
            })
            .collect()
    }

    fn item(id: &str, duration: u32) -> Candidate {
        Candidate {
            id: id.into(),
            title: id.into(),
            duration,
            urgent: false,
            due: None,
            planned: None,
        }
    }

    fn on(mut c: Candidate, day: &str) -> Candidate {
        c.planned = Some(day.into());
        c
    }

    fn due(mut c: Candidate, day: &str) -> Candidate {
        c.due = Some(day.into());
        c
    }

    fn hot(mut c: Candidate) -> Candidate {
        c.urgent = true;
        c
    }

    fn day(caps: &[u32], later: &[Candidate], list: &[Candidate]) -> Proposal {
        arbitrate_day(MON, &caps_on(MON, caps), later, list, &BTreeSet::new())
    }

    fn week(later: &[Candidate], list: &[Candidate]) -> Proposal {
        day(&WEEKS, later, list)
    }

    fn changes(p: &Proposal) -> Vec<String> {
        p.changes.iter().map(|(i, d)| format!("{i}@{d}")).collect()
    }

    fn ids(v: &[Placed]) -> Vec<&str> {
        v.iter().map(|p| p.id.as_str()).collect()
    }

    #[test]
    fn case_1_a_day_that_fits_changes_nothing() {
        let list = [
            on(item("a", 120), MON),
            on(item("b", 120), MON),
            on(item("c", 120), MON),
        ];
        let p = week(&[], &list);
        assert!(p.changes.is_empty() && p.moves.is_empty());
        assert_eq!(ids(&p.stay), ["a", "b", "c"]);
        assert_eq!((p.after.load, p.after.over, p.free), (360, 0, 0));
    }

    #[test]
    fn case_2_the_tail_goes_to_the_next_day() {
        let list: Vec<Candidate> = ["a", "b", "c", "d"]
            .iter()
            .map(|i| on(item(i, 120), MON))
            .collect();
        let p = week(&[], &list);
        assert_eq!(changes(&p), ["d@2026-01-13"]);
        let m = &p.moves[0];
        assert_eq!(
            (m.to.as_str(), m.from.as_deref()),
            ("2026-01-13", Some(MON))
        );
        assert_eq!((p.before.load, p.before.over), (480, 120));
        assert_eq!((p.after.load, p.after.over), (360, 0));
    }

    #[test]
    fn case_3_the_day_keeps_a_prefix_not_a_first_fit() {
        let list = [
            on(item("a", 200), MON),
            on(item("b", 200), MON),
            on(item("c", 100), MON),
        ];
        let p = week(&[], &list);
        assert_eq!(
            ids(&p.stay),
            ["a"],
            "c would fit after a, but b is above it"
        );
        assert_eq!(changes(&p), ["b@2026-01-13", "c@2026-01-13"]);
    }

    #[test]
    fn cases_4_to_7_slipped_and_new_items_come_in_or_go_to_the_first_room() {
        let list = [
            on(item("s", 100), "2026-01-09"),
            item("n", 100),
            on(item("p", 160), MON),
        ];
        let p = week(&[], &list);
        assert_eq!(changes(&p), ["s@2026-01-12", "n@2026-01-12"]);
        let (s, n) = (&p.stay[0], &p.stay[1]);
        assert_eq!(
            (s.why, s.from.as_deref()),
            (Why::Slipped, Some("2026-01-09"))
        );
        assert_eq!((n.why, n.from.as_deref()), (Why::New, None));
        assert_eq!(p.stay[2].why, Why::Planned);
        let full = [
            on(item("k", 360), MON),
            on(item("s", 100), "2026-01-09"),
            item("n", 60),
        ];
        let p = week(&[], &full);
        assert_eq!(changes(&p), ["s@2026-01-13", "n@2026-01-13"]);
        assert_eq!((p.moves[0].why, p.moves[1].why), (Why::Slipped, Why::New));
    }

    #[test]
    fn case_9_a_later_item_never_moves_and_its_minutes_lower_the_room() {
        let later = [
            on(item("tue", 300), "2026-01-13"),
            on(item("wed", 360), "2026-01-14"),
        ];
        let list = [on(item("a", 360), MON), on(item("b", 100), MON)];
        let p = week(&later, &list);
        assert_eq!(changes(&p), ["b@2026-01-15"], "Tuesday has 60, Wednesday 0");
        assert!(p.changes.iter().all(|(i, _)| i != "tue" && i != "wed"));
    }

    #[test]
    fn cases_10_to_12_urgent_items_come_first_whatever_their_rank() {
        let list = [
            on(item("a", 180), MON),
            on(item("b", 180), MON),
            hot(on(item("u", 60), MON)),
        ];
        let p = week(&[], &list);
        assert_eq!(ids(&p.stay), ["a", "u"], "u first, then a; b is the tail");
        assert_eq!(changes(&p), ["b@2026-01-13"]);
        assert_eq!(p.stay[1].why, Why::Urgent);
        let overdue = [on(item("a", 360), MON), due(item("o", 60), "2026-01-11")];
        let p = week(&[], &overdue);
        assert_eq!(
            (ids(&p.stay), changes(&p)),
            (
                vec!["o"],
                vec!["a@2026-01-13".to_string(), "o@2026-01-12".into()]
            )
        );
    }

    #[test]
    fn an_overdue_item_that_fits_is_urgent_not_slipped() {
        let list = [on(due(item("o", 60), "2026-01-11"), "2026-01-09")];
        let p = week(&[], &list);
        assert_eq!(
            (p.stay[0].why, changes(&p)),
            (Why::Urgent, vec!["o@2026-01-12".to_string()])
        );
    }

    #[test]
    fn case_13_due_today_on_a_closed_day_asks() {
        let mut c = WEEKS;
        c[0] = 0;
        let list = [due(item("u", 60), MON)];
        let p = day(&c, &[], &list);
        assert!(p.changes.is_empty() && p.stay.is_empty());
        let q = &p.questions[0];
        assert_eq!(
            (q.id.as_str(), q.kind),
            ("plan-q-urgent-2026-01-12-u", "urgent")
        );
        assert_eq!(q.item, "u");
        assert_eq!(
            q.options,
            [
                (
                    "plan:2026-01-12".to_string(),
                    "today anyway: 60 of 0 min, 60 over".to_string()
                ),
                ("plan:2026-01-13".into(), "2026-01-13: 60 of 360 min".into()),
            ]
        );
        assert_eq!(p.after.load, 60, "an unfit item stays on the list");
    }

    #[test]
    fn case_14_an_urgent_item_longer_than_any_day_is_a_warning() {
        let list = [hot(item("u", 480))];
        let p = week(&[], &list);
        assert!(p.questions.is_empty() && p.changes.is_empty());
        assert_eq!(
            (p.warnings[0].id.as_str(), p.warnings[0].reason),
            ("u", Reason::TooLong)
        );
    }

    #[test]
    fn case_15_the_second_urgent_item_that_does_not_fit_asks() {
        let list = [hot(item("u1", 240)), hot(item("u2", 240))];
        let p = week(&[], &list);
        assert_eq!(ids(&p.stay), ["u1"]);
        let q = &p.questions[0];
        assert_eq!(q.item, "u2");
        assert_eq!(q.options[0].0, "plan:2026-01-12");
        assert_eq!(q.options[1].0, "plan:2026-01-13");
        assert_eq!(changes(&p), ["u1@2026-01-12"]);
    }

    #[test]
    fn case_16_a_closed_today_sends_the_list_away_and_the_urgent_item_asks() {
        let mut c = WEEKS;
        c[0] = 0;
        let list = [
            item("a", 100),
            item("b", 100),
            item("c", 100),
            hot(item("u", 100)),
        ];
        let p = day(&c, &[], &list);
        assert_eq!(
            changes(&p),
            ["a@2026-01-13", "b@2026-01-13", "c@2026-01-13"]
        );
        assert!(
            p.stay.is_empty(),
            "a closed day keeps nothing, not even a lone first task"
        );
        assert_eq!(p.questions[0].item, "u");
    }

    #[test]
    fn cases_17_and_18_a_lone_long_first_task_stays_unless_something_urgent_does() {
        let p = week(&[], &[on(item("big", 480), MON)]);
        assert_eq!(ids(&p.stay), ["big"]);
        assert!(p.changes.is_empty() && p.warnings.is_empty());
        let list = [on(item("big", 480), MON), hot(item("u", 60))];
        let p = week(&[], &list);
        assert_eq!(ids(&p.stay), ["u"]);
        assert_eq!(
            (p.warnings[0].id.as_str(), p.warnings[0].reason),
            ("big", Reason::TooLong)
        );
        assert_eq!(changes(&p), ["u@2026-01-12"]);
        assert_eq!((p.after.load, p.after.over), (540, 180));
    }

    #[test]
    fn case_19_on_a_friday_a_pushed_item_goes_to_monday() {
        let fri = "2026-01-16";
        let caps = caps_on(
            fri,
            &[360, 0, 0, 360, 360, 360, 360, 360, 0, 0, 360, 360, 360, 360],
        );
        let list = [on(item("a", 360), fri), on(item("b", 100), fri)];
        let p = arbitrate_day(fri, &caps, &[], &list, &BTreeSet::new());
        assert_eq!(changes(&p), ["b@2026-01-19"]);
        assert!(p.questions.is_empty());
    }

    #[test]
    fn case_19b_no_room_in_seven_days_but_one_on_t_plus_nine_asks() {
        let mut c = [0u32; 14];
        (c[0], c[9]) = (360, 360);
        let list = [on(item("a", 360), MON), on(item("b", 120), MON)];
        let p = day(&c, &[], &list);
        assert!(p.changes.is_empty());
        let q = &p.questions[0];
        assert_eq!(
            (q.id.as_str(), q.kind),
            ("plan-q-overflow-2026-01-12-b", "overflow")
        );
        let keys: Vec<&str> = q.options.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["plan:2026-01-12", "plan:2026-01-21"]);
        assert_eq!(q.options[1].1, "2026-01-21: 120 of 360 min");
        assert_eq!(q.options[0].1, "today anyway: 480 of 360 min, 120 over");
    }

    #[test]
    fn cases_20_and_21_no_room_anywhere_is_a_warning_too_long_when_no_day_could_hold_it() {
        let later: Vec<Candidate> = (1..14)
            .map(|d| on(item(&format!("l{d}"), 360), &caps_on(MON, &WEEKS)[d].date))
            .collect();
        let list = [on(item("a", 360), MON), on(item("b", 60), MON)];
        let p = week(&later, &list);
        assert_eq!(
            (p.warnings[0].id.as_str(), p.warnings[0].reason),
            ("b", Reason::NoRoom)
        );
        assert!(p.changes.is_empty() && p.questions.is_empty());
        let list = [on(item("a", 360), MON), on(item("b", 361), MON)];
        let p = week(&[], &list);
        assert_eq!(p.warnings[0].reason, Reason::TooLong);
    }

    #[test]
    fn cases_23_and_24_a_pinned_item_takes_room_first() {
        let list = [on(item("a", 200), MON), on(item("b", 200), MON)];
        let pinned: BTreeSet<String> = ["b".to_string()].into();
        let p = arbitrate_day(MON, &caps_on(MON, &WEEKS), &[], &list, &pinned);
        assert_eq!(ids(&p.stay), ["b"]);
        assert_eq!(changes(&p), ["a@2026-01-13"]);
        let mut c = WEEKS;
        c[0] = 100;
        let p = arbitrate_day(MON, &caps_on(MON, &c), &[], &list, &pinned);
        assert_eq!(ids(&p.stay), ["b"], "stays even over capacity");
        assert_eq!((p.after.load, p.after.over), (200, 100));
    }

    #[test]
    fn case_31_before_and_after_are_literal_minutes() {
        let list = [
            on(item("s", 100), "2026-01-09"),
            item("n", 100),
            on(item("p", 200), MON),
            hot(item("u", 120)),
        ];
        let p = week(&[], &list);
        assert_eq!((p.before.load, p.before.over), (520, 160));
        assert_eq!(ids(&p.stay), ["s", "n", "u"]);
        assert_eq!(
            changes(&p),
            [
                "s@2026-01-12",
                "n@2026-01-12",
                "p@2026-01-13",
                "u@2026-01-12"
            ]
        );
        assert_eq!((p.after.load, p.after.over, p.free), (320, 0, 40));
    }

    #[test]
    fn case_34_more_capacity_pulls_nothing_forward_and_shows_the_free_minutes() {
        let later = [on(item("tue", 200), "2026-01-13")];
        let p = week(&later, &[on(item("a", 100), MON)]);
        assert!(p.changes.is_empty() && p.moves.is_empty());
        assert_eq!(p.free, 260);
    }

    #[test]
    fn cases_36_and_38_an_empty_stack_is_quiet_and_an_undecoded_day_is_new() {
        let p = week(&[], &[]);
        assert!(p.changes.is_empty() && p.questions.is_empty() && p.warnings.is_empty());
        assert_eq!((p.before.load, p.after.load, p.free), (0, 0, 360));
        let p = week(&[], &[item("odd", 30)]);
        assert_eq!(
            (p.stay[0].why, changes(&p)),
            (Why::New, vec!["odd@2026-01-12".to_string()])
        );
    }

    #[test]
    fn case_39_capacity_that_dropped_pushes_the_tail() {
        let list: Vec<Candidate> = ["a", "b", "c"]
            .iter()
            .map(|i| on(item(i, 120), MON))
            .collect();
        let mut c = WEEKS;
        c[0] = 180;
        let p = day(&c, &[], &list);
        assert_eq!(ids(&p.stay), ["a"]);
        assert_eq!(changes(&p), ["b@2026-01-13", "c@2026-01-13"]);
    }

    #[test]
    fn case_40_on_a_saturday_everything_goes_to_monday_or_later() {
        let sat = "2026-01-17";
        let caps = caps_on(
            sat,
            &[0, 0, 360, 360, 360, 360, 360, 0, 0, 360, 360, 360, 360, 360],
        );
        let list = [item("a", 240), item("b", 240)];
        let p = arbitrate_day(sat, &caps, &[], &list, &BTreeSet::new());
        assert!(p.stay.is_empty());
        assert_eq!(changes(&p), ["a@2026-01-19", "b@2026-01-20"]);
    }

    #[test]
    fn case_55_an_item_pushed_past_its_due_date_becomes_urgent() {
        let later = [on(item("tue", 360), "2026-01-13")];
        let list = [on(item("p", 360), MON), due(item("t", 100), "2026-01-13")];
        let p = week(&later, &list);
        assert_eq!(ids(&p.stay), ["t"]);
        assert_eq!(p.stay[0].why, Why::Urgent);
        assert_eq!(changes(&p), ["p@2026-01-14", "t@2026-01-12"]);
        assert!(p.questions.is_empty() && p.warnings.is_empty());
    }

    #[test]
    fn a_pushed_item_that_still_meets_its_due_date_stays_pushed() {
        let list = [on(item("p", 360), MON), due(item("t", 100), "2026-01-13")];
        let p = week(&[], &list);
        assert_eq!(ids(&p.stay), ["p"]);
        assert_eq!(changes(&p), ["t@2026-01-13"]);
        assert_eq!(p.moves[0].why, Why::New);
    }

    #[test]
    fn the_pushing_window_ends_on_t_plus_7() {
        let list = [on(item("a", 360), MON), on(item("b", 100), MON)];
        let mut c = [0u32; 14];
        (c[0], c[7]) = (360, 360);
        let p = day(&c, &[], &list);
        assert_eq!(changes(&p), ["b@2026-01-19"]);
        assert!(p.questions.is_empty());
        let mut c = [0u32; 14];
        (c[0], c[8]) = (360, 360);
        let p = day(&c, &[], &list);
        assert!(p.changes.is_empty());
        assert_eq!(p.questions[0].options[1].0, "plan:2026-01-20");
    }

    #[test]
    fn a_due_item_with_no_room_in_the_window_comes_in_today() {
        let mut c = [0u32; 14];
        (c[0], c[9]) = (360, 360);
        let list = [on(item("a", 360), MON), due(item("b", 120), "2026-01-13")];
        let p = day(&c, &[], &list);
        assert_eq!((ids(&p.stay), p.stay[0].why), (vec!["b"], Why::Urgent));
        assert_eq!(p.questions[0].item, "a");
    }

    #[test]
    fn an_urgent_question_offers_the_room_left_after_the_pushes() {
        let list = [
            hot(on(item("u1", 240), MON)),
            hot(on(item("u2", 240), MON)),
            on(item("p", 300), MON),
        ];
        let p = week(&[], &list);
        assert_eq!(changes(&p), ["p@2026-01-13"]);
        assert_eq!(p.questions[0].options[1].0, "plan:2026-01-14");
    }
}
