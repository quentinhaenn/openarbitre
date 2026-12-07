# Architecture: ST-14, Block plan and privacy preview

Zone: **Full** for every Rust file touched (`draw.rs`, `drawact.rs`, `item.rs`, `lib.rs` of `arbitre-plan`; none is listed in a `zones.toml`, so Full by omission). No new crate, no new dependency. Frozen contract untouched: no `Context`, `Module`, `Clock`, `Store`, `ItemOp`, `Actor` change; no new record category (`public_subject` is one more field of the existing `plan/item/<id>` record, as `planned_day` was in ST-12); the `Agenda` port and `Event` are **not** changed. New error id `public_invalid` and the action `plan.blocks` are add-only; if CONTRIBUTING's frozen list names plan error ids (grep first), the line is added in PR 2. Builds on ST-09 (`calendar_day`, `read_days`), ST-12 (`week::window`, `candidates` pattern, `capacities`) and ST-13 (planned day as the arbitrated day, `Pile::is_plan_question`).

| File | Role | Change |
|---|---|---|
| `crates/plan/src/draw.rs` | pure: `draw_days(days: &[DayInput], now) -> Drawing` with `Drawn`, `Unplaced`; work hours, grid, free-time clipping, first-fit placement, daily block, keys, `title()`, `valid_subject()`; unit tests on literals | new |
| `crates/plan/src/drawact.rs` | action `plan.blocks`: window, agenda read, pile, call the pure function, output object and descriptor; no rule here | new |
| `crates/plan/src/item.rs` | `public_of`, `public_change`, `valid_subject` re-export; `plan.show`/`list` document `public` | extend (PR 2) |
| `crates/plan/src/lib.rs` | `mod draw; mod drawact;` descriptor and dispatch of `plan.blocks`; `Pile::public(id)`; `plan.edit` inputs `public`, `remove_public` (PR 2) | extend |
| `crates/plan/tests/blocks.rs` | module tests with `SimAgenda`, `SimStore`, properties P-1 to P-6 | new |

## Decisions
1. **The thing drawn is `agenda::Block`.** `Drawn { key, date, kind, items, block: Block }` wraps it; `Block` has exactly `{title, start, end}`, the visible set, so the privacy rule is true by the type: there is no field in which an item title could travel. `block.rs` (`Recurring`) is another concept and is not touched or renamed; the new module is `draw`, not `blocks`, to avoid the confusion.
2. **Pure core, thin action.** `draw_days` takes literals: per day the date, the free intervals already clipped by the caller (`free(d)` = `calendar_day.free`), the day's items in stack order with `{id, title, minutes, subject: Option<String>}`, and `now`. Window arithmetic (work hours as instants of the zone, the grid anchor `day_bounds.start`) is done in `drawact.rs` through `day::day_bounds` and `jiff`, so `draw.rs` stays arithmetic on milliseconds and tests need no zone. (If clipping needs `jiff` inside a pure function, it stays in a small `work_window(date, tz)` helper tested on a DST day.)
3. **Placement is `plan_week`'s rule applied to minutes**: first fit with consumption, stack order, daily block last (A-13). Not a new algorithm; a ~40-line function.
4. **Privacy in three places, each tested on the real output**: the type (decision 1), one constructor `view()` (the only way a `Drawn` becomes the answer's `view`), and fail-closed re-validation of the stored subject at draw time (`valid_subject` is the single predicate, used at set time in `plan.edit` and at draw time).
5. **Public subject = one field of the plan record**, written by `plan.edit` like `planned_day`; allowlist grammar (RG-ST14-5) because a denylist of dangerous characters is never complete. No new action (`plan.public.set` rejected: YAGNI, `plan.edit` already routes extension fields).
6. **Keys are `<date>/<item id>` and `<date>/daily`**: deterministic, no hash (no third FNV copy). They are not in `view`. The marker value is ST-15b's decision.
7. **Not mutating, no state**: the drawing is recomputed on each call; nothing is stored (no cache of the plan, no drawn-blocks record). ST-15a will read the calendar, not a stored plan, as truth for what exists.
8. **Interface**: none in this story (A-11). `plan.blocks` is a catalogue action, so CLI and MCP get it free. A screen would sit behind `greyed.ts` (frame 04's day calendar stays greyed).
9. **Not done (YAGNI)**: split items, recurring blocks drawn, work-hours setting, per-day hours, pins, a `plan.blocks.apply`, a daily-block cap, a title-echo guard, a stored plan.

## Interfaces for ST-15a and ST-15b (so nothing is redone)
- `draw_days` returns `Drawing { drawn: Vec<Drawn>, unplaced: Vec<Unplaced> }` per day; `Drawn.key` is the join key to calendar events (ST-15a adds the key to `Event` and to `Agenda::create`; both additive).
- ST-15a extends the signature of `draw_days` with `pins: &[(key, start)]` (existing own blocks that are still valid are placed first, the rest around them): an additive argument; with an empty slice the output is the one specified here (case 19 pins the "independent of own events" behaviour that makes the extension a pure addition).
- ST-15b receives `Drawn.block`, writes it with status busy and the marker; it reuses `Drawn::view()` for its own "what will be written" display, so the preview and the write cannot drift (one function).

## Flow of `plan.blocks`
`week::window` (before any read) -> `first_sight` (ranks) -> one agenda read for `W` (`read_days`) -> `Pile` members by planned day -> subject per item (`valid_subject` or none) -> free intervals clipped to work hours and to `[ceil(now), +inf)` on today -> `draw_days` -> output object.

## Sources checked
`crates/plan/src/agenda.rs` (`Block`, `Event.own`), `day.rs` (`calendar_day`: `free` is empty on a closed day; own events are not counted), `week.rs` (`window`, `plan_week` first fit), `weekplan.rs` (`window_props`, `list_of`, answer shape), `lib.rs` (`today`, `Pile::planned`, `member`, `is_plan_question`, `plan.edit`), `item.rs` (`planned_of`/`planned_change`), `crates/calendar/src/events.rs` (`OWN_MARK`, `own`), `crates/core/src/item.rs` (`item_id`: ids may embed a seed). Google's behaviour (private extended properties, `transparency`, `visibility`) is verified in ST-15b / S3-V, not assumed here.
