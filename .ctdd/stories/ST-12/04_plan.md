# Implementation plan: ST-12, Plan the week (v2, after the devil's advocate pass)

Traceability: `01_story.md` (AC-1.1 to 4.3), `02_specs.md` (RG-ST12-1 to 8, cases 1 to 45), `03_archi.md`. Mutation testing is suspended (sprint v4.1): catch-up on `week.rs`, `block.rs`, `blockact.rs`, `weekplan.rs`, `dayplan.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried").

**Do not start the code before PR #204 (ST-09: `Agenda`, `read_days`, `Plan::with_agenda`) is merged** (PR #199, ST-08 durations, is on `main`): branch from `main` after it. Task status goes in `state.json` `tasks` as each starts and ends.

## PR split (DA F-4)
- **PR 1a, `st-12/blocks`: recurring blocks and net capacity** (T-1 to T-3). `plan.block.*`, `plan.day` net of blocks. Useful alone: the pilot can declare routines and see the Today header follow.
- **PR 1b, `st-12/week`: the week plan** (T-4 to T-6). Pure `plan_week`, `plan.week`, `plan.week.apply`. After 1a merges (it needs `capacity_of`).
- **PR 2, `st-12/ui`: week view** (T-7 to T-9). `crates/web/ui` only, after 1b merges. Gen zone, other reviewer concern.

## Tasks

| Task | PR | Content | Files | Cases |
|---|---|---|---|---|
| T-1 | 1a | `Recurring`: weekday set, `days` grammar (`weekdays`, `daily`, list), name and minutes checks, encode and decode, `taken(blocks, weekday, cal)`; unit tests | `block.rs` | 9-11, 31-34 (pure parts) |
| T-2 | 1a | Actions `plan.block.set/list/remove` (remove `logged_as: delete`), descriptors and output schemas, `revalidate` `bad_block`, error ids; module tests incl. read-back after remove | `blockact.rs`, `lib.rs`, `tests/blocks.rs` (`[[test]]` with `required-features`) | 31-34, 42 |
| T-3 | 1a | One `capacity_of(date)` (setting, agenda, blocks, weekend always closed: amends ST-09 A-5, `plan.day` shows 0 on a Saturday; ST-09 tests that expect a Saturday setting change with it); `plan.day.blocks`; `overflow` and `push` on it; undecodable blocks ignored. Grep for tests asserting the exact key set of `plan.day` | `dayplan.rs`, `lib.rs` | 8, 12, 35, 36, 46 |
| T-4 | 1b | `plan_week`: window arithmetic, kept versus placeable (malformed day), first fit, urgent and due-late with `suggest`, reasons, `changes`; unit tests on literals | `week.rs` | 1-5, 13-19, 37-39, 41, 43, 48-51 |
| T-5 | 1b | Actions `plan.week`, `plan.week.apply`: window check before ranking, one agenda read, guard by set, one write; descriptors | `weekplan.rs`, `lib.rs` | 6, 7, 24-28, 30, 40, 45 (tested in T-6) |
| T-6 | 1b | Module tests with `SimAgenda`, `SimStore`: idempotence, device independence (two insertion orders), refusals, properties (no kept item moves; no placed day over capacity; `no_room` means no day had room); checks, wrong cases tried, `07_review.md` (reviewer and ponytail-review), PR | `tests/week.rs` | 23, 29, 6, 7 |
| T-7 | 2 | `week.ts`: parse `plan.week`, reason words, apply payload; unit tests | `crates/web/ui/src/week.ts`, `week.test.ts` | 24, 25 (client side: the payload carries the shown `changes`; `proposal_changed` reloads) |
| T-8 | 2 | Today: week view (columns, unplaced list, Plan the week, Apply, `suggest` shown on urgent lines) and blocks form; `greyed.ts` availability for the new actions. Logic (columns, reason words, which controls show) lives in `week.ts` and is tested there; one `greyed` test per missing action | `screens/Today.tsx`, `greyed.ts`, `week.ts` | AC-4.1 to 4.3 |
| T-9 | 2 | `npm test`, `tsc`, `vite build`, commit `dist`; review; PR | | |

Order: T-1, T-2, T-3 (PR 1a); T-4, T-5, T-6 (PR 1b); T-7, T-8, T-9 (PR 2). T-1 and T-4 are pure and independent: they can run in parallel in two subagents before the PRs are cut.

## Wrong cases to try (T-3, T-6, T-9)
Invert `rem(d) ≥ duration` to `>`; let `too_long` fire when every cap is 0; put `suggest` inside `changes`; open Saturday in the week plan; take the last fitting day instead of the first; move kept items; skip `blocks` in `capacity_of`; count a closed day's capacity; compare `changes` as a list instead of a set (case 26); apply without the guard; declare `block.remove` with another `logged_as`.

## Risks
- Conformance replays every action: each new output field is declared in the descriptors; `plan.day` grows `blocks` (add-only).
- `Plan::default()` has no agenda: conformance exercises only `agenda = none`; the agenda branch is covered by T-6.
- The calendar read and the week write are not atomic: an event added between them is only caught on the next call.
- Dependence on two open PRs: if #199 changes `Pile::ext(..).duration`, T-4 and T-5 adapt.
- Urgent and overdue items stay unplaced until ST-13 (RG-ST12 "Known consequences").
