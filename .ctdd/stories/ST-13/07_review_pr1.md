# Review, PR 1: the morning proposal (T-1 to T-3)

Applied by the cycle itself, adversarially, with the axes of the `reviewer` skill and the format of `ponytail:ponytail-review` (both skills return instructions only). Inputs: the diff of `st-13/day`, `02_specs.md`, `04_plan.md` v4, `03_archi.md`, `05_da_review.md`.

## Verdict: APPROVED (two deviations recorded, both reversible)

## Specs

| Rule | Status | Where |
|---|---|---|
| RG-ST13-1 (one read, `T` once) | covered | `dayarb::propose`; cases 32, 33, 35 |
| RG-ST13-2 (room, pinned, urgent first, prefix, lone first task, pushes in `P`, late-by-push fixpoint) | covered | `arbitrate_day`; unit cases 1-21, 23, 24, 55; wrong cases below |
| RG-ST13-3 (before, after, free) | covered | case 31, 34 |
| RG-ST13-4 (questions: `urgent`, `overflow`; warnings) | covered as computed seeds, state `new` | cases 13-15, 19b, 20, 21; storage is PR 2 |
| RG-ST13-5, 6, 7 | PR 2 / deferred | none here (`retire` empty, `asked`/`retired` 0) |
| RG-ST13-8 (`plan.arbitrate`, `.apply`) | covered | cases 26-30; `proposal_changed`; descriptors conform to the output |
| INV: later items never move; idempotent; deterministic | covered | `properties_hold_over_generated_days` (60 seeds), case 37 (two insertion orders) |

## Findings

- [MINOR] R-1, deviation from the specs wording: the `urgent` question's first fit `d*` uses the room left after this proposal's pushes (`rem`), not `cap(d) - load(d)` alone. Same as the `overflow` kind; otherwise the answer could pick a day the proposal has just filled. One constant (`first(1, i)` reading `round.rem`); revert in `arbitrate.rs` if wanted. Same results on every spec case.
- [MINOR] R-2, `changes` input is comma-separated text only (as `plan.week.apply`): the schema type is one text, so a list could not pass the dispatcher. A list given to the module directly is refused as `proposal_changed`. The Today screen joins with commas.
- [MINOR] R-3: the `overdue` clause of the initial urgent set is redundant for placement (a pushed overdue item is late by push anyway) but not for `why` (an overdue item that fits shows `urgent`): kept, covered by `an_overdue_item_that_fits_is_urgent_not_slipped`.
- No blocking or major finding. `plan.overflow`/`plan.push` untouched (A-7). No frozen contract type touched; no dependency added.

## Ponytail review

- `weekplan.rs`: `candidates`, `date_prop`, `int_prop`, `text_prop`, `list_of` made `pub(crate)` and reused: no copy. `due_late` shared by `week.rs` and `arbitrate.rs`: no copy of the rule.
- `arbitrate.rs`: one function, one closure for a round, no trait, no builder. `Question` seeds are built here because PR 1 shows them; PR 2 may move id/title/labels into `question.rs` (planned, `03_archi.md`).
- `dayarb.rs`: `asked` and `retired` are constants 0 until PR 2 (kept so the answer shape is stable for the screen). Nothing else to cut.
- `net: -0 lines possible.` Lean already.

## Wrong cases tried (each fails a named test, then restored)

First fit instead of prefix (`case_3_the_day_keeps_a_prefix_not_a_first_fit`); lone first task on a closed day (cases 13, 40); lone task kept beside an urgent item (cases 10-12, 17-18, 55); urgent set ignored (cases 10-16, 31); overdue not urgent (`an_overdue_item_that_fits...`); no late-by-push fixpoint (cases 13, 55); late test `>=` (`a_pushed_item_that_still_meets...`); push window of 1 day (cases 9, 40, 55); later items' load ignored (cases 9, 20, 55); pinned items lose room last (case 23/24); urgent over capacity stays (cases 13-15); `changes` required equal instead of subset (cases 27, 30); no trim of the given changes (case 29); apply writes all despite a subset (cases 27, 30); no `changes` given means none (cases 8, 30, 38); pushed minutes not subtracted from the room (case 40); no `too_long` word (cases 14, 17-21); `after` without unfit and no-room items (cases 13, 17-19b); `why` urgent not first (cases 10-12, 55); changes out of stack order (cases 16, 31, 39); horizon of 2 days (case 26, property); undecoded day treated as later (many); `asked` lying (cases 15, 26).

## Mutation catch-up (suspended in sprint v4.1)

`crates/plan/src/arbitrate.rs`, `crates/plan/src/dayarb.rs`, `crates/plan/src/week.rs` (`due_late`), `crates/plan/src/weekplan.rs` (`candidates`).

## Independent review

Read adversarially (the `reviewer` and `ponytail-review` skills return instructions only). Specs, arbitrations, `arbitrate.rs`, `dayarb.rs`, the `week.rs`/`weekplan.rs` diff, ST-12 week tests (green, `due_late` is the same expression as before).

Verdict: APPROVED. Prefix rule, window `T+1..T+7`, overflow seed from `T+8`, fixpoint, amended-not-recomputed, apply guard and `proposal_changed` all match the specs.

- R-1 is right: an urgent question offering a day the same proposal just filled would be wrong at the next read. R-2 is right: the schema type is one text.
- [MINOR, fixed] Three survivors from wrong cases tried: window of 6 or 8 days (no test at the `T+7`/`T+8` boundary); late-by-push for an item with no room in the window (the `noroom` branch of the fixpoint); R-1 itself (urgent question reading the base room instead of the room after the pushes). Three tests added in `arbitrate.rs`; each mutation now fails.
- [MINOR, fixed] `.filter(|i| !urgent.contains(i))` in the fixpoint was dead: the pushed and no-room items come from the non-urgent rest. Removed.
