# ST-235 - Review: legible, and honest about a source that cannot be read

Light cycle, size M, zone Gen (interface only, no action output changes). From the pilot's recording of a real review (2026-12-22), then his rules on unreadable sources (same day).

## Found in the page
- Opening a source moves the text from the centre to the left and hides the list of pull requests.
- A disabled Accept keeps the look of the main button; its reason is above, not beside it.
- Empty parts take as much room as full ones ("Before: Nothing before…", "Reason: unknown, No rationale…").
- A source is titled "after", not by its file and lines.
- **A source that could not be read counts as opened**: `proofs.count` adds the failed reads, so Accept unlocks on them. Refuse waits for every source too.

## Rules
- **R-1 nothing moves when a source opens.** The list of pull requests stays and the text keeps its place and its width. From 1280 px the source has its own column, always there once a report with sources is open; below, it opens over the page. On a phone nothing changes.
- **R-2 only a source that was really shown counts as opened.** A read that failed, or was given up, never does (pilot). It counts for the text that was shown: a report read again with another text, under the same head, asks for a new reading.
- **R-3 Accept needs every source opened** (R-2). Its reason is beside it: what is left to open, or which source could not be read.
  A decision for which the report gives no source is never accepted, only refused (pilot, 2026-12-22): no acceptance without evidence that can be consulted and was.
  A decision of the summary that could not be matched to the report has its sources nowhere on the page: Accept stays locked, Refuse does not. This holds whatever the reason (another base, the same sentence twice, a reworded report).
- **R-4 Refuse never waits for a source** (pilot). Ask does not either; it stays off today for its own reason, questions are not served yet (S-A6), and says so.
- **R-5 an unreadable source says so**: "source unreadable", the cause, and Retry. A read without an answer after 20 s is given up, with that cause; the page says at once that it is reading.
- **R-6 the refusal is prepared, never sent.** When a source could not be read, the reason field opens filled with `source unreadable: <path>, lines <a>-<b>`. The pilot edits it or not; nothing is recorded before "Record refusal" is pressed (pilot).
- **R-7 no automatic verdict** (pilot). A failed read sends nothing and changes no verdict.
- **R-8 a recorded refusal blocks whatever the importance of its decision** (pilot; `read_summary` in `crates/cli/src/serve/gate.rs`, the `rejected` arm, line 385). The engine does it; the page never softens it.
- **R-9 a disabled button does not look like the main one**: outlined, readable text, no fill.
- **R-10 what the report does not give is one quiet line**, "The report gives no earlier text and no reason.", and what it gives takes the room.
- **R-11 a source is titled by its file and lines**: `src/main.rs, lines 4 to 9`, with "before the change" when it is the old side.
- **R-12 the old list accepts nothing** (pilot). It links to the decision in this page, where Accept waits for the sources; Reject stays there.
- **R-13 under 1280 px the open source repeats the decision** it is about: the page under it cannot be read or reached.

## Out of scope
- The size of the bottom bar (ST-230). - Dormant repositories in the list (ST-234). - Questions to the session (S-A6).

## Tasks
- T-1: sheet, red tests. - T-2: `proofs.ts`, `gateReads.ts`, `sources.ts`. - T-3: `GateReads.tsx`, `ReviewG3.tsx`, `g3.css`. - T-4: browser journey, captures.
