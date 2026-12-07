# Implementation plan: ST-14, Block plan and privacy preview (v2)

Traceability: `01_story.md` (AC-1.1 to 3.3), `02_specs.md` (RG-ST14-1 to 8, cases 1 to 40, P-1 to P-6), `03_archi.md`. Mutation testing is suspended (sprint v4.1): catch-up on `draw.rs`, `drawact.rs`, `item.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried"). Task status goes in `state.json` `tasks` as each starts and ends.

## Cycle
Full (zone Full, privacy rule). Size **M**: two PRs (plus a small third, Gen zone, added 2026-12-07: PR 3 below), about 2 to 2.5 h of pilot time (row 7 of the plan says about 2; the subject plumbing and the DST test are the margin).

Merge order with the sister story ST-15a (A-14): **ST-15a PR 1 (port: `Block.key`, `OwnBlock`, `own_blocks`, `update`) merges before this story's PR 1**, so `Block {key, ...}` is on `main`; T-1 can be written against it meanwhile and updated by merging `main`. ST-12, ST-13 and ST-10 are merged. Check `is_plan_question(&Item)` and `week::window` are on `main` when starting.

## PR split
- **PR 1, `st-14/draw`: the drawing and the preview** (T-1 to T-3). `draw.rs`, `drawact.rs`, `plan.blocks`. Subjects are all absent in this PR (every item block is the neutral `Focus`): useful alone, and the safest state to ship first.
- **PR 2, `st-14/subject`: the public subject** (T-4, T-5). Storage, `plan.edit --public`, fail-closed re-validation, `plan.show`/`list`. After PR 1 merges. The sensitive input is a small, separately reviewed change.
- **PR 3, `st-14/preview`: the preview on Today** (T-6). Gen zone, small: the day view of Today shows the drawn blocks (wireframe frame 04). After PR 1.

## Tasks

| Task | Size | PR | Content | Files | Cases |
|---|---|---|---|---|---|
| T-1 | S | 1 | `draw.rs` pure: constants, `title()`, `Drawn`/`Unplaced`/`Drawing`, `place` (first fit with consumption, grid), `draw_days` (large first, daily last, keys), `view()`; unit tests on literals including boundaries (29/30, grid, exact fit, interval split) | `draw.rs` | 1-9, 15, 21, 22, 26, 27, 34 |
| T-2 | M | 1 | `drawact.rs` + `lib.rs`: `plan.blocks` (window as `plan.week`, one agenda read, free intervals from `calendar_day`, work-hours and `now` clipping through `day_bounds`/`jiff`, items by planned day from `Pile`, output with `view` apart from `items`, RFC 3339 times, `writable`, `undrawn`), descriptor and dispatch; neutral subjects | `drawact.rs`, `lib.rs` | 16-20, 23-25, 28-31, 35-39 |
| T-3 | S | 1 | `tests/blocks.rs` with `SimAgenda`, `SimStore`: properties P-1 to P-6 on generated stacks/calendars/clocks; privacy test on the real answer (four keys, no title or id in `view`); idempotence and two insertion orders; DST days; agenda failure; wrong cases tried; `reviewer` and `ponytail-review` (`07_review_pr1.md`); PR | `tests/blocks.rs` | 32, 33, 35, 38-40, P-1 to P-6 |
| T-4 | S | 2 | `item.rs`: `valid_subject` (allowlist, 1 to 40, no edge spaces), `public_of`, `public_change`; `Pile::public`; `plan.edit` `public`/`remove_public` (exclusion, `public_invalid`), `plan.show`/`list` print it; `plan.blocks` uses it (re-validated, absent on invalid) | `item.rs`, `lib.rs`, `drawact.rs` | 10, 12-14 |
| T-5 | S | 2 | Tests: subject on a block, changed alone, invalid stored value written by hand into the record (merge simulation) gives `Focus`, daily block ignores subjects, privacy property rerun with subjects; wrong cases; `07_review_pr2.md`; PR | `tests/blocks.rs` | 10-15, P-4 |

| T-6 | S | 3 | Gen zone: show the block preview (`plan.blocks` `view`) in Today's existing day view, as in wireframe frame 04 (arbitration A-11, decided 2026-12-07); no new action | `crates/web/ui` | to specify in the PR (light cycle) |

Order: T-1, T-2, T-3 (PR 1); T-4, T-5 (PR 2); T-6 (PR 3, after PR 1, independent of PR 2). T-1 and the pure part of T-4 (`valid_subject`) share no file and can run in two subagents.

## Wrong cases to try (T-3, T-5)
let a block overlap a meeting by one minute; drop the grid rounding; place the daily block first; make a 30-minute item small (`<=` for `<`); use `sum` without the 30 floor; shorten an item block to fit a short slot; split instead of `no_slot`; ignore `now` on today; compute the work hours in UTC; count own events as busy; put the item title in the neutral title; derive the default title from the item; put the item id or key in `view`; build the key from the clear item id (a seed leaks); let a denylist replace the allowlist (accept U+202E); accept a 41-character subject; fall back to the title on an invalid stored subject; apply the subject to the daily block; sort by insertion order; let a closed day keep a block; set `writable` true on a port error; write something in the store.

## Reserve
The independent devil's advocate pass advised here was run (iteration 2 of `05_da_review.md`); its findings are applied.

## Risks
- Conformance replays every action: `plan.blocks` is declared with a full output schema (nested lists of objects, as `plan.week`); `plan.edit`'s new inputs are declared. Grep the catalogue count tests before adding.
- `Plan::default()` has no agenda: conformance exercises `agenda = none`; the read branch is covered by T-3.
- The clock in conformance is fixed (`ARBITRE_TEST_NOW`): `now` cutting today must not make the replay differ between surfaces; the answer depends on the clock only.
- DST: work hours as instants need a day where 09:00 or 18:00 is skipped or repeated; the zone's rule resolves it; the test pins the offsets.
- Google's real rendering (private property hidden, `transparency` opaque, title shown) is unverified until S3-V in ST-15b: this story's "exactly what a colleague sees" is exact for the fields it hands over, not for what Google adds.
- Output size: 14 days of blocks is small.
