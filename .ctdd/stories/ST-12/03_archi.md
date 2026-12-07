# Architecture: ST-12, Plan the week

Zone: **Full** for the rules (`week.rs`, `block.rs`, `blockact.rs`, `weekplan.rs`, `dayplan.rs`, `lib.rs` of `arbitre-plan`); **Gen** for the interface (second PR). No new crate, no new dependency (`jiff` already). Frozen contract untouched: no change to `Context`, `Module`, `Clock`, `Store`; new record category `plan/block/<name>` is the module's own namespace; new error ids are add-only (`week_window_invalid`, `changes_required`, `block_invalid`, `block_not_found`, problem id `bad_block`). Builds on ST-09 (`Agenda`, `calendar_day`, `read_days`, `Plan::with_agenda`) and ST-08 (stored durations): **the code starts after PRs #204 and #199 merge**.

| File | Role | Change |
|---|---|---|
| `crates/plan/src/week.rs` | pure `plan_week`: window, placement, kept items, modes, warnings; types `Candidate`, `DayCap`, `WeekPlan` | new |
| `crates/plan/src/block.rs` | `Recurring` (decode, encode, validate), weekday set, `taken(blocks, date, cal)` | new |
| `crates/plan/src/dayplan.rs` | one `capacity_of(date)` (setting, agenda, blocks) used by `plan.day`, `overflow`, `push`; `plan.day.blocks` | extend |
| `crates/plan/src/blockact.rs` | actions `plan.block.set/list/remove` (remove declared `logged_as: delete`) | new |
| `crates/plan/src/weekplan.rs` | actions `plan.week`, `plan.week.apply`: read the pile, call the pure functions, write | new |
| `crates/plan/src/lib.rs` | descriptors, dispatch, `revalidate` for blocks | extend |
| `crates/plan/tests/{blocks,week}.rs` | module-level tests with `SimAgenda`, properties | new |
| `crates/web/ui/src/screens/Today.tsx`, `week.ts`, `greyed.ts` | week view, blocks form (PR 2) | extend, new |

Decisions
1. **One pure function** `plan_week(window caps, kept load, candidates, mode) -> WeekPlan`, no I/O and no clock: testable on literals, identical on every device (AC-1.5). The action layer only loads and writes.
2. **The week plan is the planned day of each item**, nothing else stored (as the pilot's framing asks): "Arbitrate the day" amends the same field. No week record, no "planned at" marker (YAGNI).
3. **Show, then apply, with a set guard** reusing ST-59's pattern: `plan.week` proposes, `plan.week.apply` recomputes and refuses (`proposal_changed`) when the pilot's `changes` differ. `changes` are `id@day` strings, so the CLI and the interface pass the same text.
4. **One capacity function** for a date, `capacity_of(date, weekend_closed)`: calendar (ST-09) then blocks. The only difference between `plan.day` and the week plan is the weekend flag (A-10). Today's `effective` in `dayplan.rs` (ST-09) grows the block term; no other call site.
5. **Calendar read once per call** through `read_days` (a week is one read); a port error falls back to the setting with the weekend closed and the id in the answer.
6. **Blocks are records, not items**: a recurring routine is a capacity reduction, not a task in the stack; it has no rank, no done state, no id generator (the pilot's `name` is the id, so a re-declaration is an overwrite and two devices converge by the merge rules).
7. **Interface in a second PR**: server rules reviewed and merged first (Full zone, mutation catch-up later), then a Gen-zone screen that only calls catalogued actions (`greyed.ts` `availability`).
8. Not done (YAGNI): times inside a day, a work-hours window, a cache of the calendar read, national holidays, recurring blocks with a date range or exceptions, an undo of an applied week (replan is the way back), a background run (ST-11).

Flow of `plan.week.apply`: `first_sight` (ranks) → read window days (one agenda call) → read blocks → `plan_week` → compare `changes` → one `write` of the planned-day changes.
