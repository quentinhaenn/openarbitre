# Implementation plan: ST-13, Arbitrate the day (v1)

Traceability: `01_story.md` (AC-1.1 to 4.3), `02_specs.md` (RG-ST13-1 to 8, cases 1 to 54), `03_archi.md`. Mutation testing is suspended (sprint v4.1): catch-up on `arbitrate.rs`, `question.rs`, `dayarb.rs`, `arbitre_pilot.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried"). Task status goes in `state.json` `tasks` as each starts and ends.

**Do not start code before PR #216 (ST-12 week plan: `week.rs`, `weekplan.rs`) is merged**: `arbitrate.rs` shares its urgent rule and the week plan's candidate filter. PR 3 waits for PR #219 (`week.ts`, `Today.tsx`).

## Cycle
Full (Core, zone Full, touches the item stack and the pilot-only answer). Not light: it is size L and the answer is an authorization-adjacent path.

## PR split
- **PR 1, `st-13/day`: the day's proposal** (T-1 to T-3). `plan.arbitrate`, `plan.arbitrate.apply` for moves only; questions appear in the answer as `new` (computed, not stored), with no persistence. Useful alone from the terminal.
- **PR 2, `st-13/questions`: questions and answers** (T-4 to T-7). Question items (create, retire, pinned, invalid), `arbitre.item.answer`, the guard. After PR 1 merges.
- **PR 3, `st-13/ui`: Today shows the day** (T-8 to T-10). `crates/web/ui` only, after PR 2 merges. Gen zone.

## Tasks

| Task | PR | Content | Files | Cases |
|---|---|---|---|---|
| T-1 | 1 | `arbitrate_day`: room, pinned, urgent first, prefix with the lone-first-task rule, pushes to first fit in `W`, no-room handling (question seeds with two options or warning), before/after/free, changes; unit tests on literals. Factor `due_late` out of `week.rs` (ST-12 tests stay green) | `arbitrate.rs`, `week.rs` | 1-21, 23-25 (pinned input), 31, 34, 36-40 |
| T-2 | 1 | Actions `plan.arbitrate`, `plan.arbitrate.apply`: one agenda read for 14 days, `first_sight`, subset guard (`proposal_changed`), one write; descriptors, output schemas; `plan.day`/`overflow`/`push` untouched | `dayarb.rs`, `lib.rs` | 26-30, 32, 33, 35 |
| T-3 | 1 | Module tests with `SimAgenda`, `SimStore`: idempotence, device independence (two insertion orders), refusals, `plan.overflow` equivalence (case 3), properties (no later item moves; `after` equals the sum of what remains; no pushed item over a day's `rem`); wrong cases tried; reviewer and ponytail-review (`07_review.md`); PR | `tests/arbitrate.rs` | 3, 26, 37 |
| T-4 | 2 | `question.rs`: ids, titles, option labels, the invalid scan (`core::valid`), `derive` of create, retire, pinned, closed against existing question items **of every stored status** (a `Create` on a taken id refuses the whole atomic write); unit tests | `question.rs` | 13, 15, 19, 22-25, 43-45, 51, 52, 54 |
| T-5 | 2 | `Pile::is_plan_question` and its use in `day_list`, week candidates, `arbitrate`; `plan.arbitrate.apply` creates and retires in the same write; invalid items out of the list; `questions`/`retire` in the answer | `lib.rs`, `dayplan.rs`, `weekplan.rs`, `dayarb.rs` | 41-45, 52, 54 |
| T-6 | 2 | `arbitre.item.answer` in `arbitre_pilot.rs` (`pilot_only`, descriptor, input and output schema, `NAMES`), refusals, one apply as the pilot; `guard`; a catalogue test building the real catalogue with the `plan` module (the command-word collision); the `CONTRIBUTING.md` Frozen contract line (`ci-change` label) | `arbitre_pilot.rs`, `CONTRIBUTING.md` | 46-49, 53 |
| T-7 | 2 | Tests: two stores computing the same situation then exchanging writes (one question, case 42); simulated merge makes an item invalid (case 50); answer atomicity (one write); retire; closed never recreated; `07_review.md`; PR | `tests/arbitrate.rs`, `arbitre_pilot.rs` tests | 42, 43, 46-50 |
| T-8 | 3 | `day.ts`: parse `plan.arbitrate`, reason words, per-move toggles, payload of the checked `changes`, question options; unit tests | `crates/web/ui/src/day.ts`, `day.test.ts` | AC-4.1, 4.2 |
| T-9 | 3 | Today: proposal panel (before/after, moves with checkboxes, Accept, warnings, `free`), questions with option buttons, `proposal_changed` reloads; `greyed.ts` availability for the three actions; logic lives in `day.ts` | `screens/Today.tsx`, `greyed.ts`, `day.ts` | AC-4.1 to 4.3 |
| T-10 | 3 | `npm test`, `tsc`, `vite build`, commit `dist`; review; PR | | |

Order: T-1, T-2, T-3 (PR 1); T-4 to T-7 (PR 2; T-4 is pure and can run beside T-1 in a second subagent); T-8 to T-10 (PR 3).

## Wrong cases to try (T-3, T-7, T-10)
check existing questions among active ones only; key the guard on the id prefix; take the rest before the urgent; take the first fit instead of the prefix; keep the first task on a closed day; let a later item move; compare `changes` as a list, or require equality instead of the subset; make pinned items lose room last; create the question without the existence check (two items); retire nothing; retire on an agenda failure; push an item past its due date without marking it urgent; recreate a closed question; put the date out of the id; apply `plan:<date>` without the staleness test; answer without `Choose` (question stays open); leave `guard` out (generic choose closes a question with no effect); count a question item in the load; let `revalidate`-style scan keep invalid items in the list.

## Reserve
A second, independent devil's advocate pass is advisable before PR 1's code (ST-12 did one: it found a blocking issue the self-review missed).

## Risks
- Conformance replays every action: new output fields are declared in the descriptors; the new action is added to the catalogue count tests if there are any (grep first).
- `Plan::default()` has no agenda: conformance exercises `agenda = none`; the agenda branch is covered by T-3.
- A question item enters the stack and takes a rank; the Needs-you and stack listings show it. Case 49 and the guard cover the generic routes; the screen is PR 3.
- The two sim-store exchange helpers for T-7 may not exist for the plan module: if not, T-7 builds the exchange from `Store::receive`/writes as the core merge tests do; if that costs more than one task, the case moves to a core-level test.
- Dependence on #216 and #219: if `Candidate` or `due_late` changes shape in review, T-1 adapts.
- `plan.overflow` and `plan.push` (ST-59) remain a second path to move the same items; they are not removed (A-7).
