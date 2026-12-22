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

## Second pass

Reviewed at `b951d77f`: fixes of `89c30ceb`, rule R-7b, the answers above, and the fit with ST-233 (`14260370`).

### Verdict: CHANGES REQUESTED, for S-1 only
F-1 to F-10 and R-7b are really fixed, F-8 and F-9 with small remainders (S-2, S-6). S-1 is one false "Nothing waits for you", and the fix is small. S-2 to S-6 can follow.

### First-pass findings, checked by running
- F-1: the three cases now stay out of tidy; the story with a waiter is in "Blocks work now". F-2, F-5, F-6, F-7: fixed.
- F-3: each source held or refused is named, with "at least" and no empty state (browser). Exception: S-1.
- F-4: "Its session is idle". Exception: S-3.
- R-7b: one intervention per story, each blocked task on its line, never tidied.
- R-8: the browser check now moves an entry between groups; note and focus are kept.

### New findings
- **S-1 (major) A request that fails to load is hidden, and the page says "Nothing waits for you".** `store.tsx:103-107` drops a refused `agents.gesture.show`, and also an answer `toCard` cannot read. Tried in the browser with one active request whose show is refused: "Waiting for you · 0", "Nothing waits for you", no status line. The dropping is older than this story, but `complete` (`Cockpit.tsx:148`, `:155`) now vouches for it. Fix: the page already reads the list; compare its active ids with `s.cards`, say "Not read: 1 request" and count it as not complete.
- **S-2 (medium, older than this story) Two stories of the same id in two projects make one row; the other vanishes.** `work.ts:160-165`: without a served view `keyOf` ignores the project, and `byStory` keeps the last. Tried with ST-12 in `/a` and `/b`: only one is shown. No case today (one repository has stories). ST-233 serves the repository that allows the fix: key by project when two stories share an id. Its own story.
- **S-3 (minor) `doing` can say something false** - `urgency.ts:61-64`. A replaced session that still runs reads "Its session has ended" (`urgency.test.ts` asserts it); say "was replaced". A session that cannot be observed reads "Its session is working" just above "Is session s-1 still working?"; say "cannot be observed".
- **S-4 (minor) The scroll place is not restored while any source is refused** - `Cockpit.tsx:156` passes `complete`, which stays false after a failure. Use `!reading`.
- **S-5 (minor) An unknown later step does not raise a doubt** - see ST-233 below.
- **S-6 (minor) Survivors**, of 20 mutations (16 killed): `blocking.since` ignored in `rankRow` (the fixture has both ages at 5 min), `Math.max` to `Math.min` in `passedBy`, the "lost" word and the choice of the linked session in `doing`.

### Opinions asked
- **Exact numbers in the diagnosis titles while loading:** drop the number from the title ("Records that cannot be read"); the group heading already counts. R-9 says no exact count before all is read. For this group "at least" is not certain either: a waiter found in `agents.chantier.list` takes a record out of it. Minor.
- **A single request that fails to load:** yes, something is hidden (S-1).
- **"No known session" on every row:** useful on a step to validate, where it says that no agent is stopped. Noise on a finished story with blocked tasks, on an unreadable record, and where the engine already says it ("Nobody works on it"). Show it only when `declared && asksDecision(row)`. Minor.

### ST-233 states
No line makes a `deferred`, `admin_closed`, `abandoned` or `done` step ask anything: only `to_validate` does. None of them, nor `unknown`, is read as passed (`urgency.ts:121` takes `validated` and `done` only). An `admin_closed` or `abandoned` implementation after a waiting plan leaves the plan in "Waits for you": right, in doubt.

Lines that would be wrong:

| Line here | What goes wrong | In ST-233's branch |
|---|---|---|
| `urgency.ts:125` | plan to validate, implementation `done`, review `unknown`: tidied, though the unknown word may mean work in progress. Refuse `unknown` like `in_progress` | not touched: to do here |
| `work.ts:118-119`, `needs.ts:108` | a blocked task of a story whose remaining steps are all `deferred` or `abandoned` still asks "What unblocks...". The step does not ask, its task does: R-7b does not settle it, the pilot decides | not changed |
| `work.ts:65-67` | a dead session on a finished, deferred or closed story still asks "Relaunch it or close it?" (`closed` looks at `story.end` only). Older than both stories | not changed |
| `progress.ts:59` | `ofProject` gives every file story to every project, so a plan review can name the wrong project | fixed |
| `progress.ts:81-85`, `:115`; `work.ts:147`, `:151` | the new words read "not started" or "All steps validated" (Work and Roadmap, not Needs you) | fixed |
| `work.ts:121`, `:146` | an `abandoned` task keeps "1 of 2 tasks done" and hides the wait for the merge | fixed |

`repo` on file stories: `deadlines`, `projectWords` and `projectOf` read it correctly. "Its record names no repository" then becomes rare, which is right. `git merge-tree` of the two branches reports no conflict. ST-233 adds a state `deferred` to `stateOf`; `urgency.ts` handles it with no change.

### Ran
On a scratch copy: `tsc` clean, build, `render/needs.mjs` pass, two extra browser cases on the stub (S-1, S-2), 20 mutations, the scenario script with the ST-233 states. In the worktree: `npm test` files, 989 of 990 pass; the RG-17 test failed once under load and passes alone. Two law tests failed only in the scratch copy and pass here.

### Not checked
cargo, any `anvil` command, the deployed interface or live data, the merged code of ST-232 and ST-233 (only that they merge), a screen reader, S-4 in the browser, the changes that came from ST-230 and `main`.

### Answers to the second pass

| Finding | What was done |
|---|---|
| S-1 | The active ids of the request list are compared with the cards read; the missing ones are said ("Not read: 1 request") and the page is incomplete. |
| S-2 | Not done: follow-up. |
| S-3 | "Its session was replaced" and "Its session cannot be observed"; the test that said "ended" is corrected. |
| S-4 | The scroll place waits for `!reading` only. |
| S-5 | An `unknown` step refuses the diagnosis, like `in_progress`. |
| S-6 | A test with an exact value per survivor. |
| Opinions | Diagnosis titles without a number; "No known session" only on a declared step that asks for a decision. |

Follow-ups, not done: blocked tasks of a story whose remaining steps are deferred or abandoned still ask; a dead session on a finished, deferred or closed story still asks to relaunch it.
