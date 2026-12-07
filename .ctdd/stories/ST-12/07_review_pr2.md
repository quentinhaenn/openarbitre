# Review, ST-12 PR 2 (week view on Today)

The `reviewer` and `ponytail:ponytail-review` skills returned instructions only; the review below applies them to the diff (`crates/web/ui/src`, `crates/web/dist`) by the implementing session.

## Verdict: APPROVED, with the follow-ups listed

## Conformity with the story
| Criterion | Status | Where |
|---|---|---|
| AC-4.1 days with capacity, blocks, load, items | covered | `week.ts` `column`, `screens/Week.tsx`; tests "a column shows ..." |
| AC-4.2 proposal, Apply, unplaced with reason | covered | `unplacedLine`, `applyInput`, `applyOutcome`; `suggest` shown on urgent lines |
| AC-4.3 calendar greyed for the day timeline only | covered | Day toggle keeps `NotYet part="calendar"`; Week is real when `plan.week` is offered |
| Arbitrations: no replan, no times in a day | respected | no replan control; no timeline |
| `proposal_changed` | covered | `applyOutcome` reloads and says the list changed |
| `agenda` error id | covered | `agendaNote` |

## Findings
- [MINOR] R-1: the Apply click itself was not exercised in a browser (the server refuses a bare `curl` POST with `forbidden`); its payload and outcome are unit-tested, and `post()` is the helper `plan.push` already uses.
- [MINOR] R-2: the page was looked at in headless Chrome (week view, blocks list, closed weekend, unplaced line "Longer than any open day"); Day view and the greyed catalogue case only by unit test.
- [MINOR] R-3 (follow-up): no `replan` control (A-3, deferred); no title field in the block form (the server defaults it to the name).

## Ponytail review
- `Block.title` was parsed and never shown: deleted.
- One new file (`Week.tsx`) to keep `Today.tsx` from growing; `WEEK_NEEDS` is one table, no wrapper component per action.
- Nothing else to cut. net: -2 lines done.
