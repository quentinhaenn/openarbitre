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

## Independent review

Read: `week.ts`, `screens/Week.tsx`, `Today.tsx`, tests, frame 04, the server `weekplan.rs`. `reviewer` and `ponytail-review` applied by hand.

### Apply exercised end to end (closes R-1)
`arbitre serve --port 7788 --store <temp>` with the built `dist` as `<store dir>/web`, driven by headless Chrome over CDP (same-origin page, so the browser sends the `Origin` and `Sec-Fetch-Site` the write route checks). The earlier `forbidden` was that origin check (`routes.rs`, 3.2), not an authentication: `plan.week.apply` goes through `POST /api/<action>`, not `/api/pilot/`. A curl with those two headers also reaches the action. No code touched.
- Plan the week, Apply (3): "3 tasks planned.", `plan list` shows the three items on 2026-12-07, Apply back to disabled.
- Stack changed between show and Apply (the shown response pinned in the page, one item added from the CLI): Apply sent the shown `changes`, the server refused `proposal_changed`, the page said "Your list changed since this proposal...", re-read and showed the new proposal (new item, Apply count up), nothing written.

### Findings
- [MINOR, fixed] F-1: `applyOutcome().reload` was never read (the screen always re-reads after an action); the flag and its assertions were dead. Removed; the re-read is unconditional and was seen working above.
- [MINOR, fixed] F-2: a day over capacity was shown by colour only. Now says ", too much".
- [MINOR, fixed] F-3: the block form cleared its fields even when the server refused (`block_invalid`): the typed values were lost. It clears on success only.
- [MINOR, fixed] F-4: mutation `o.new !== false` survived (no item without `new` in the tests). Test added.
- [NOTE] F-5: on Saturday and Sunday the server's default window is next week, so "This week" and "Next week" show the same days. Harmless; a label change would need the server's `from`.
- [NOTE] F-6: switching week keeps the previous proposal on screen until the new one arrives (`useRead`); Apply still sends what is shown, so it stays correct.
- [NOTE] F-7: Apply is disabled with no changes and no reason shown; the title only explains the missing server action.

### Wrong case tried (on `week.ts`)
Killed: `span` fixed to 7, Friday `>= 17` to `> 17`, Saturday and Sunday dropped, Friday as Thursday, next-Monday offset, `changes` emptied, `proposal_changed` id, `over` `>` to `>=`, `agenda: read` as an error, `this` window. One survivor (F-4), now killed.

### Frame 04
Calendar card with the Day / Week toggle and the Day timeline still greyed: matches. Week columns have no frame of their own.
