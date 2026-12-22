# ST-211 / ST-210 — phase 8 review (PR #561, first increment)

Reviewer: one independent Sonnet pass over the diff against the pilot's note (honesty rules, normal wait vs urgency, no model call, inert fixtures). Plus one ponytail-review.

## Independent reviewer: 8 findings, all fixed except as noted

1. "New since your visit" wrong on first load (visit 0) and overwritten by Cockpit. Fixed: only Work writes the visit; a first visit marks nothing new. Tests: `on a first visit nothing is new`.
2. A finished session read as an urgency (stopped on purpose, helper beside a working agent, no work item). Fixed: it is an intervention only when its story exists, is not closed and no sibling works; rows with no story and only finished sessions are dropped. Test: `a finished helper beside a working agent...`.
3. `observedAt` may be older than shown (cached read). Not fixed: the store exposes no read timestamp; noted as a gap in the PR body.
4. Project filter ignored by rows. Fixed: `useWorkRows(save, proj)` filters sessions and stories.
5. "Waiting for pull request to be merged" claimed an unobserved fact. Fixed: "Declared complete with pull request #n; its merge is not observed."
6. `live` counted `you`/`trouble` as live. Fixed: `working` only.
7. Unobservable sessions in Needs you with the error colour: intended (not a normal wait).
8. Stray class on `<details>`. Fixed.

Wrong case tried: `every` to `some` on the merge-wait rule, caught by `a story with a task still open is not waiting for a merge`.

## ponytail-review

`SESSION_FILTERS` and `inFilter` unused after the Work rewrite: deleted with their two tests (boy-scout). Nothing else to cut (about 15 lines).

## Checks

`npm test`, `npx tsc --noEmit`, `vite build`. `npm run render` not run.

# Abandon gesture (PR for `agents.chantier.abandon`, C.5 follow-up)

Verified in the code before writing the confirmation: abandon runs `pilot_apply(Abandon)` then one release pass (`agents_end.rs` `end_run`, `pass`). The copy kind calls `git worktree remove` without force (a copy with changes is refused) and then `git branch -d` on the local branch (`crates/sources/src/git.rs`); `copy_verdict` keeps an unmerged copy (`NotProven`). Sessions: the private directory of a stopped session is removed. Compose: `docker compose down`, never volumes or images. No push, no forge write: the remote branch and the pull request are untouched.

Independent reviewer (one pass): the warning text was inexact in three places, all fixed: "private files" of stopped sessions (not "records"); the local branch is deleted with the copy only if fully merged; what is kept opens an end question that can later release a clean copy not proven merged; compose goes down even if a session still uses it. The `null` result wording said "window closed" although a busy guard also returns null: now "closed or another action is running". Risk noted and handled: the row can leave the list once ended, so the result line is also sent to the status line (`setSay`).

Wrong case tried: dropping `!s.end` from `canAbandon` failed `abandon is offered only on an open work item...`. Checks: `npm test` 795, `tsc`, vite build; the `ui_inputs_conform_to_the_catalogue` Rust test (feature `test-actions`) passes with the new case; no Rust change. Captures: `captures/abandon-confirm-*` and `abandon-result-*` (fixture: nothing is sent).

# Served view and gestures (ST-211 T-13..T-16, ST-210 T-11 and T-13)

Reviewer: one independent Opus pass on `f829315a`, given the contracts and the specs but not the author's reasoning, then a second pass by the same reviewer limited to the fixes. Plus one ponytail-review.

## First pass: changes required, 4 blockers

| # | Finding | Outcome |
|---|---|---|
| 1 | "Nothing was sent" said when the server stopped answering after the call left | Fixed: `unknownOutcome` (`api.ts`), used by `run` and `runInWindow`; `null` now means that no call left |
| 2 | An ended session of the current attempt put a normal wait in Needs you with a cause of its own | Fixed: once the engine describes the item, an ended session adds no cause |
| 3 | Needs you hid the other raised conditions, and `oneAsk` then dropped the plan review | Fixed: `until` and `also` always shown; a plan review is dropped only when the row asks for that decision |
| 4 | Two projects with one work item name: a live permission request was judged by the other project's attempt and disappeared | Fixed: sessions, stories and views join on (project, name); an unknown project gets its own row |
| 5 | "Done: Reconcile now." said on a refused launch; settle and declare-ended hid what was kept or not seen | Fixed: one result line per action |
| 6 | `agents.reconcile` ignores `project` and acts on every item of the name | Engine defect, reported, then fixed (ST-216 `07_review.md`, "The `project` input"). The page offers the gesture on a shared name when the item's project is registered |
| 7 | The confirmation could change target during a background refresh | Fixed: the opened gesture is kept, and refused once it is no longer the one served |
| 8 | A quiet session called unobservable while the engine observes it | Fixed: silence is a state only for a server without `lifecycle` |
| 9 | Filters dropped blocked items without a word | Fixed: one rule in `workScope.ts`, tested |
| 10 | Needs you silent when the sessions are not read | Fixed: the gap is said and the count reads "at least" |
| 11, 12 | Focus lost after sending; controls crushed at 390 px | Fixed; seen in Chrome at 390 px (`captures/served-*`) |
| 13 | Tests that locked in or missed the above | Fixed: 17 tests seen red before the fixes |

Found while fixing, not by the reviewer: a story read from a repository names no repository, so the new project filter would have hidden it. Fixed with its test.

ponytail-review: `brief`, the second `NOTE_MAX`, the second `obj`, `entries`, the repeated refusal and "nothing sent" lines removed. The `LIFECYCLE` map stays: an unknown word must not be shown as a known one.

Wrong cases tried: `waiting_external` in the pilot's band; `sendVerb` ignoring `enabled`; the join on the name only; `served` ignored. Each failed at least one test and was restored.

## Second pass, on the fixes (`21d8c44e`): no blocker left, five small corrections, all applied

- "Keep" answered "nothing kept": it now says that everything is kept. Test added.
- A note carried by a launch was said lost, and "the session that wrote the plan" was used for any phase. Tests added.
- The result line took the focus from wherever the pilot was typing: only when the button that had it is gone.
- `ofProject` ran before `scopeWork` and dropped store stories under "No project": removed from `workSource.tsx`.
- Blocking view not read, a permission request first: the plan review keeps its own line. Test added.

The reviewer asked for no third full pass once these were in. Not covered by a test: the rendering of `VerbBar.tsx` and the filter that shows a session's gestures on its own row (seen in Chrome on the fixture only).

# Uncertain deliveries, authority, context kept (after PR #577)

Reviewer: one independent Opus pass on `673ea032`, given the contract, the specs and what the change claims, then a second pass by the same reviewer limited to the fixes (`a1d20155`). The ponytail pass was part of the first.

## First pass: changes required, 1 blocker

1. **Blocker.** The usual uncertain delivery reached no screen: the engine leaves the session stopped, so it is served `ended`, and the page excluded ended and lost sessions. Fixed: only a released session, or a finished work item, is quiet. The test that asserted the wrong rule is rewritten.
2. A row that moved while a note was typed in it took the keyboard away. Fixed: `steady`, the order is held while focus is in the list.
3. A permission request could sit below decisions that can wait. Fixed in Needs you.
4. One failed read after a gesture left every gesture disabled. Fixed: `refreshed` in `store.tsx` restarts the read loop.
5. The authority line could deny a session the engine names. Fixed: no line then; a served `fenced: true` is read.
6. A kept project that no longer exists hid everything behind a select that did not show it. Fixed: `offeredProject`.
7. Missing tests: added for the kept project and the paused gestures.

Nits applied: reading and empty states, no invented date, the window button only when presence is what is missing, buttons gone after success, sessions on no work item that ask something are in Needs you.

Ponytail: `lastKnownLine` is now called once, in `useWorkRows`. Not taken: one confirm panel shared by `VerbBar` and `Settle` (theirs differ by the note and the moved state), one function for the two session orders (they do not agree without an attempt).

## Second pass: approved, no blocker

Applied after it, not read again by the reviewer: sessions that only owe a settlement come after the permission requests; the scroll is restored when the blocking view is refused or not offered; a project from the route keeps filtering; `settleTime` moved, which removes the import cycle it created.

Accepted: while focus is in the list, a new row goes last until focus leaves.

Wrong cases tried, each caught by its own test, in a copy where the unbroken code passes: an ended session not to settle, a finished item ignored, `fenced` ignored, permission not first, order not held, any push to settle, a kept project always applied, gestures never paused.

No test covers the hooks (`useKeptScroll`, `useSteady`), `refreshed`, or the rendering of `Unsettled.tsx`.
