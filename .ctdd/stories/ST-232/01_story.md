# ST-232 - Needs you: what is urgent, and why

Light cycle, size M, zone Gen (interface only, no action output changes). Asked by the pilot on 2026-12-22, from the first real use (P1): every entry looks alike, repeats the same two lines and says "No project"; nothing says what to do first.

## Diagnosis of the live page (2026-12-22, 13 entries)
None of the 13 asked for anything: no agent was waiting. All are story records that contradict themselves or cannot be read.

| Diagnosis | Entries | What clears it |
|---|---|---|
| A step still "to validate" although the work after it is done | ST-160, ST-161, ST-162 (story step; implementation validated), ST-196 (specs; skeleton validated, 5 of 5 tasks done), ST-200, ST-201 (plan; implementation validated, all tasks done), ST-217 (plan; implementation validated) | the step marked `validated` or `skipped` in the story's `state.json`, or the pilot's verdict |
| A finished story that still lists a blocked task (since R-7b: an intervention, not a record to tidy) | ST-10 (T-8, T-9: the calendar needs the pilot's OAuth client), ST-86 (T-10, cut), ST-169 (T-3, files kept) | the task marked `done`, or moved to a story of its own |
| A record that cannot be read | ST-215, ST-220, ST-225: valid JSON without a `phases` object | a `phases` object in the `state.json` |

"No project" comes from the engine: a story read from a file is served with an empty `repo`. ST-233 fixes the source; this story says why when it still happens. Cleaning the records themselves is not part of this story.

## Rules
- **R-1 three groups, in this order.** *Blocks work now*: a live agent is stopped on a question, or another item is stopped, until the pilot acts. *Waits for you*: every other decision or check, a postponed request included. *Records to tidy*: a record contradicts itself or cannot be read. Each group shows its count; an empty one is not shown, and when the first two are empty the page says that nothing waits for the pilot.
- **R-2 order inside a group, by rules and not by a score.** First what is critical or touches production; then what the most items wait for; then the nearest deadline; then what an agent or the engine waits on before what is only declared in a file; then the oldest. The page states these rules in one line.
- **R-3 every entry says why it is there**: reasons from served facts only (who is stopped, who waits for it, the deadline, no known session, what its session does, last progress). "No known session" is said only on a step that asks for a decision and that nothing but a file declares. A session is said ended, replaced, lost or not observable as far as that is known. The engine does not serve since when an asking agent is stopped, so no duration is shown for it. A fact that was not read is not invented.
- **R-4 importance is a mark, not a group**: "Critical" and "Production" are badges. Urgency is the group. Tidying is neither.
- **R-5 one entry per identical diagnosis**, listing its stories, each with its own detail and its link, and what clears it. The diagnosis title gives no number: the group heading counts. Nothing is hidden: every record of the group is in the list, and the group's count counts records, not diagnoses.
- **R-6 no generic line.** A validation that is only declared in a file drops "Your verdict is recorded…" and "It stays on this step.": its reasons say it better. "If you act" and "If you wait" remain where the engine guarantees something.
- **R-7 "No project" says why**: the record names no repository, or no declared project holds it.
- **R-7b a finished story with blocked tasks is one intervention** (pilot, 2026-12-22): one entry in *Waits for you* per story, with every blocked task and its note, never a record to tidy. ST-10's T-8 and T-9 wait for the same OAuth gesture.
- **R-8 the place of a note being typed** (ST-226): rows keep their place while the focus is in the list, and an entry that changes group keeps its typed note.
- **R-9 progress is seen at once**: while a source of the page (sessions, requests, stories, questions, projects) is being read the page says so, and neither "Nothing waits for you" nor an exact count is shown before all are read; a source that failed is named, and so is the number of active requests that are listed but cannot be shown; when deadlines could not be read it says that the order ignores them.

## A step already passed (R-1, tidy)
Only for a story read from a file. Every step to validate comes before the code (not skeleton, implementation or review), no step is in progress or unknown, no other item waits for it, no session holds it, the engine serves no blocking for it, and either a later implementation or review step is finished or validated, or every task (at least one) is `done` or `abandoned`. A skeleton alone proves nothing (rework), and neither does the devil's advocate. In doubt the entry stays in *Waits for you*.

## Why not the existing score of `plan`
`crates/plan/src/score.rs` ranks planning items by weighted factors (fits the slot, priority, short, unblocks, urgency) to fill a time slot. Needs you has no slot, its entries are not planning items (no size, no priority), and a weighted sum cannot be told in one sentence. What is reused: `unblocks` as a rule (R-2), the "production is high" rule of `roadmap.ts` (`urgency`), the deadlines of `agents.roadmap.left`, and the natures of ST-226.

## Out of scope
- `agents.progress.list` naming the repository (ST-233). - Cleaning the records above. - The forecast's `after` list: 3.6 s to read, and empty today; `launch_refused.after` is served and used.

## Tasks
- T-1: skeleton `urgency.ts`, red tests, fixture records, red browser check `render/needs.mjs`.
- T-2: `urgency.ts` and the declared validation of `needs.ts`.
- T-3: `Cockpit.tsx` and `Need.tsx`: groups, reasons, badges, diagnoses, order line, states.
- T-4: captures at 1440 and 390.
