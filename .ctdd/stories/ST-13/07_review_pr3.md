# Review, PR 3: the day on Today (T-8 to T-10)

The `reviewer` and `ponytail:ponytail-review` skills return instructions only; their axes were applied by the cycle itself to the diff of `st-13/ui` (Gen zone, `crates/web/ui` and `dist` only).

## Verdict: APPROVED (defaults A-1 and A-4 held)

## Specs

| Rule | Status | Where |
|---|---|---|
| AC-4.1 proposal, one control per change, Apply on the ticked ones, load before and after | covered | `screens/Day.tsx`, `day.ts` `rows`, `applyInput`, `controls`; browser check |
| AC-4.2 open questions as option buttons, answered through the pilot route | covered | `Day.tsx` `answer` calls `run('arbitre.item.answer', {id, option})` (`POST /api/pilot/...`) |
| AC-4.3 greyed per action, no calendar needed | covered | `DAY_NEEDS` in `greyed.ts`; one test per action; without `plan.arbitrate` the Day view falls back to the greyed calendar |
| A-1 days only | covered | no time anywhere in the screen |
| A-4 answering is pilot-only | covered | buttons disabled with the reason unless the window is open; never prompts; no bypass |
| `proposal_changed` | covered | re-read, plain sentence |

## Findings
- No blocking finding in this diff.
- **Server, not fixed here (out of scope)**: `plan.list` returns the question items, so the "In order" list of Today shows "<item> is urgent and does not fit today" as a task with a Done button (seen in the browser check). `day_list` and the week candidates filter `is_plan_question`; `plan.list` does not. Needs a one-line filter on the server side, in `st-13/questions` or a follow-up.
- Presence could not be satisfied in the test setup: `serve/lock.rs` reads the screen lock with `CGSessionCopyCurrentDictionary`, which has no value outside a logged-in GUI session, so the window refuses with `lock_unreadable` (enrolment with a Chrome virtual authenticator did work). The answer click was therefore not run end to end; it is covered by `answerOutcome` tests and by the server tests of PR 2. Nothing was weakened.

## Ponytail
- No dependency, no new abstraction: `day.ts` reuses `dayLabel`, `agendaNote` (week.ts), `outcomeLine` (card.ts), `run` and `presence` of the store, `needsWindow`-style wait sentence.
- Tick state is one `{key, off}` pair reset when the list of changes changes (no effect, no ref).
- Unused `kind` of a question dropped from the parser.

## Wrong cases tried (each broke one test, restored)
payload ignores unticked; row bound to its change by the first `@`; open questions not filtered by state; Apply enabled by ticks only (new questions ignored); `proposal_changed` without its sentence; slipped line without the old day; toggle never unticks; answer allowed without the window; overflow words always shown; tick count from `off.size` (survived first, test added); Apply needs only the view action in `greyed`; answer needs nothing in `greyed`; view needs the apply action (survived first, assertion added). 13 broken variants, all caught after the two additions.

## Browser check (headless Chrome, real server, temporary store)
Proposal shown with load before and after; subset applied (4 of 5 changes, the unticked one stayed proposed, "4 tasks planned, 1 question asked."); the question then shown with disabled buttons and the Touch ID sentence; `proposal_changed` caused by finishing a task from the terminal between the read and Apply, sentence shown and the new proposal read.

## Independent review

Read against the AC, A-1, A-4 and frame 04, after merging `st-13/questions` (ebb098f).

- Fixed: ticks reset only when the key differed from the stored one, so a proposal going A, B, A brought the old unticks back; the state is now reset during render whenever the key changes (`Day.tsx`). Not covered by a unit test (render logic, no component tests in this UI); checked by reading.
- Held: payload is the ticked changes, empty text for none (the server reads `""` as none, `dayarb.rs`); questions only when `state == "open"`; the answer goes through `s.run`, which keeps the presence handling, and the buttons are disabled with the reason when the window is closed; `proposal_changed` re-reads; the agenda notice reuses `agendaNote`; checkboxes carry a label, questions are groups with a name, outcomes go through the polite live toast.
- Frame 04 fidelity: the frame shows the greyed timeline in the Calendar card; the card now shows the proposal instead (disclosed in the file header). No time shown, as A-1.
- Wrong cases tried on `day.ts` (each failed a test, restored): ticked filter inverted, change matched on the first `@`, questions shown when not closed, Apply enabled by ticks only, toggle mutating its input.
- Browser check (headless Chrome, real server, temporary store, after ebb098f): with one stored question and 3 tasks, "In order" lists only the 3 tasks (Hot2, Hot1, Calm), no "does not fit today" row; the question shows only in the Day card, buttons disabled with the Touch ID sentence (no authenticator enrolled here, so the answer click was not run).
