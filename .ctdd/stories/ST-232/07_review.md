# ST-232 - Phase 8 review (independent)

Reviewed: `story/g3-legibility...HEAD` at `e70e2385` (tree `19d8bc13`). ST-230 (sizes, top bar) not reviewed.

## Verdict: CHANGES REQUESTED

The groups, order and diagnoses do what the sheet says on its 13 entries. But a verdict that really waits can be filed under "Records to tidy", which says that nothing waits behind it, and the live page says "Nothing waits for you" before the stories are read. F-1 to F-4 before merge.

## Findings

### F-1 (blocking) A real wait can land in "Records to tidy" - `urgency.ts:116-123`, `:134-144`, `:16`
Rows run through `buildRows` + `needsRows` + `diagnose`; all of these give `TIDY passed` or `TIDY unreadable`:
- **Another item waits for it.** ST-1 (plan to validate, skeleton validated, or unreadable) while ST-2 is refused with `after: st-1`. R-1 puts that in "Blocks work now"; `diagnose` never looks at `waiters`.
- **A second step waits.** Plan and review both `to_validate`, implementation validated. Only the first waiting step is judged (`waitingStep`), so the review verdict, "the last word is the pilot's", is hidden.
- **A rework.** Plan back to `to_validate` after the skeleton, implementation `in_progress`, tasks still `todo`. The file cannot tell this from a stale record, but a step in progress is evidence against "passed".

Fix: keep in `rest` a row that has waiters, or any waiting step that `passedBy` does not cover; for `passed`, a validated skeleton alone is not enough (ask for implementation or review `validated`, or every task done) and no step is `in_progress`. The seven live records still pass that; "no open task" would not do (ST-160, 161, 162 and 217 have some). The sheet's rule changes with it. Soften the group's line (F-2).

### F-2 (major) "Nothing waits for you behind them" is stronger than the facts - `urgency.ts:16`
ST-10, in this group, says "needs the pilot's OAuth client": it does wait for the pilot. The rework above is another case, and `clears` itself offers "give your verdict on it". Fix: "No agent is stopped on them."

### F-3 (major) "Nothing waits for you" is said before the stories are read, and for ever if they cannot be (R-9) - `Cockpit.tsx:225`, `:233-235`; `workSource.tsx` (`settled`, `stories ?? []`)
`nothing`, `settled` and the count ignore `agents.progress.list`, the only source of all 14 live entries. Measured on the built page behind a GET-only proxy to the local service:
- normal: about 0.8 s of the full "Nothing waits for you" picture, no "Reading" line, then 1 entry and 13 records;
- progress read delayed 2.5 s: the same until the end of the 9 s watch;
- progress read refused: the same, and nothing ever says that stories are missing.

Knowledge questions (`qr`) and projects are ignored too. Fix: count the stories (with the projects' repositories) and questions in `reading`/`settled`; say "Not read: the stories" on a failure; no empty state and no exact count before that.

### F-4 (major) A step to validate whose session is idle gives no reason at all (R-3) - `urgency.ts:69-77`, `needs.ts:58-59`
Session `idle` + story `plan: to_validate`: `reasons` is `[]`, `fact`, `act` and `wait` are empty. The entry is only "Do you validate the plan?". This is the ordinary live case (an agent submits, then idles). "Last progress" is dropped as well, because it depends on `idle`. Fix: show the last progress whatever the sessions, and say what the session does ("Its session is idle"). Decide in the sheet whether this is R-1's "an agent stands idle".

### F-5 (medium) "Stopped for 5 min" cannot happen with the real engine, and the age order is wrong for asking agents - `urgency.ts:54`, `:78`, `:85`
`agents_session.rs:1692` serves `silent_secs` only when the word is `silent`, never with `waiting_permission` or `waiting_answer`. The fixture and the test at `urgency.test.ts:33-34` use a combination that is never served. Live: always "An agent is stopped on it"; a loose asking session has no `since` and sorts last; a row sorts by its last task, not by when the agent stopped. Fix: drop the duration and correct the fixture, or have the engine serve the time (its own story). R-3 promises "for how long": amend it.

### F-6 (medium) "Blocks work now" and "An agent asked" claim more than a request says - `urgency.ts:88-98`, `:15`
- `now` is given to any waiting request, even if its session is ended or lost; `rankCard` never sees the session, though `itemOf` finds it.
- A postponed or stale request falls under "No running agent is stopped on it": false when its agent still waits.
- `modified_at` is the last content change, and `agents_pilot.rs:461` moves it when the fingerprint changes: "asked 3 h ago" may be a later edit.

Fix: pass the session; word it "Last changed ... ago"; make the "Waits for you" line true for a postponed request.

### F-7 (medium) A store story can be told to edit a `state.json` it does not have; its typed note is then lost (R-8) - `urgency.ts:140-141`
If `agents.chantier.list` fails or is not in yet, a `source: 'store'` story with a passed step becomes a record to tidy. Browser trial on a modified copy: you -> now and now -> you keep the note and the focus; to tidy destroys the field and the note. Fix: diagnose `passed` and `blocked` only for `source === 'repo'` (those rows have no note field, so this closes both).

### F-8 (medium) Deadlines are matched by story id across repositories - `urgency.ts:25-40`, `:68`
`b.repo` is dropped: ST-12 of one repository takes the date of ST-12 of another. Not visible today (one block, no dates). `waiters` does check the project. Fix: key by repository or project when it is known.

### F-9 (medium) The tests miss the age rule and the held row
Survived: `since` of `rankRow` replaced by `undefined`; `since` of `rankSession` and `rankCard` likewise; `held` removed from the group of `rankRow`; `owesSettling` removed from `diagnose`; `band !== 'done'` narrowed to `'you'` there; `sessions.length === 0` removed from `idle`; `wait.band === 'you'` removed from `stopped`; local day replaced by the UTC day. So "the oldest" is tested only on hand-made ranks. `render/needs.mjs:44-59` is named for R-8 but no entry changes group in it.

### F-10 (minor)
- Deadlines: while they are being read (1.4 s live), or when the action is not offered, the page does not say that the order ignores them; the order then changes. `Cockpit.tsx:239`.
- "No session waits on it" means "no session linked to it": a session started outside Anvil is unknown. "No known session" is exact. `urgency.ts:75`.
- `Rank.idle` means "no agent waits" while the group text uses "idle" for the reverse; `declared` would read better.

## Checked and right
- Conditions of ST-217: with a passed step in the record, each one owned by the pilot, plus `rejection_unknown`, `delivery_failed` and `observation_unavailable`, stays in "Waits for you"; `launch_pending`, `limit_until`, `prerequisite_open`, `working` and `waiting_external` stay in Work. `merged_outside`, lost and silent sessions are never tidied.
- All tasks done with the review to validate stays in "Waits for you".
- No entry twice: `oneAsk` sees the rows before the diagnoses. Group counts equal what is listed.
- Day equal to today: "ends", not "was due"; local day; no offset in `dayWords`. A failed deadline read is said.
- A critical but postponed request stays first of its group.

## Over-engineering (ponytail)
- `Cockpit.tsx:169`: shrink: `declaredRank` spells out `plain` again. Export `plain` and spread it.
- net: -1 line possible.

## Specs
R-2 partial (F-5, F-8), R-1 not held (F-1), R-3 not held (F-4, F-5), R-8 partial (F-7), R-9 not held (F-3). R-4, R-5, R-6, R-7 held.

## Ran
`npx tsc --noEmit` clean; `npm test` 967 pass; `npm run build`; `node render/needs.mjs` pass; 23 mutations on a scratch copy (13 killed, 10 survived); a scenario script over the 19 live conditions; the live page through a GET-only proxy (normal, delayed, refused progress, refused deadlines); a group-change trial in the browser on a modified copy.

## Not run
cargo, any `anvil` command, a real asking session or a real dated epic (none live), the 390 capture by eye, screen reader.

## Answers

| Finding | What was done |
|---|---|
| F-1 | `diagnose` keeps a row that has waiters; `passedBy` asks for every waiting step before the code, no step in progress, and a later implementation or review step passed (`validated` or `done`) or every task `done` or `abandoned`. |
| R-7b | The `blocked` diagnosis is gone; several blocked tasks are one intervention that lists each with its note. |
| F-2 | Group lines reworded as the sheet now says. |
| F-3 | Sessions, requests, stories, questions, projects (and the blocking views) each say "Reading…" or "Not read: …"; no empty state nor exact count before all are read. |
| F-4 | Last progress is shown whatever the sessions; a step to validate says what its linked session does. `Rank.idle` is `declared`, "No known session". |
| F-5 | No duration for an asking session; fixture and test corrected. A silent session keeps its served age. |
| F-6 | `rankCard` takes the session: ended or lost waits for you. "Last changed … ago". |
| F-7 | Only a story read from a file is diagnosed `passed`. |
| F-8 | `deadlines(left, repo)` leaves out the blocks of another repository when both are known. |
| F-9 | A test per survivor; `render/needs.mjs` moves an entry between groups while a note is typed. |
| F-10 | A line while deadlines are read, the existing one when the action is not offered; `plain` exported. |
