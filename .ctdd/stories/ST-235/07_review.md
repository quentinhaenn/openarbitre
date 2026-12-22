# ST-235 - Phase 8 review (independent)

## First pass: changes requested

Reviewed at `62b01c94` (tree `2f0c6c53`), read only, with two browser probes on the fixtures' service.

| Finding | Answer (`18e04cda`) |
|---|---|
| 1, high: with a decision summary made on another base, or two decisions of the same text, a decision was left apart with no source, and Accept was available on it. Older than this story, but against the pilot's rule. | `unlinkedLock`: Accept is locked and says to compute the summary again. Refuse stays available. |
| 2, high: from 901 to 1279 px the focus went under the open source, down to Merge. | The page under the panel is `inert` below 1280 px, the phone included. Closing the panel gives the focus back to the source row. |
| 3, medium: an open prepared refusal kept "source unreadable" after a Retry that worked, and stayed empty when the failure came later. | The prepared text follows the sources until the pilot edits it. |
| 4, medium: Retry under "Unexplained changes" lost the focus. | The focus goes to the block. |
| 5, low: Retry looked dead when the list of repositories is what failed. | "Reading" until the list answers again, or 20 s. |
| 6, low: a row said "shown" while its source was unreadable. | It says "not readable". |
| 7, low: two texts still said that Refuse waits for the sources. | Only Accept is said to wait. |
| 8, low: R-8 named a function that does not exist; a stale task note; a check of the outline that could not fail on its style. | Fixed. |
| Could be deleted: `proofs.retry`. | Deleted: a failure stays until the text is shown. |

Tests 1 to 7 were seen failing on the code before the fixes.

Checked and sound: a failed read never counts, a late answer unlocks nothing, no shortcut accepts, the 13 captures come from fixtures.

The old list (`Review.tsx`) had an Accept that waited for no source: removed here, on the pilot's word (2026-12-22).

## Second pass: changes requested, then answered

Reviewed at `18e04cda`. The focus, the prepared refusal, Retry and `flushSync` hold; 11 broken copies of the page were each caught by the expected test.

| Finding | Answer |
|---|---|
| A, high: a reworded report left its decision apart, on the same base, with Accept available and the source unread. | No condition any more: a decision left apart never opens Accept (`unlinkedLock`). It can only be refused until the report and the summary can be matched another way. |
| B, low: "Compute the decision summary again" cannot help on the same base. | Said for another base only. |
| C, low: "1 source could not be read" was wider than its pill from 1000 to 1200 px. | The width limits are for the button only. |
| D, nit: the names of the browser cases were dropped. | Printed. |
| Use: below 1280 px the source cannot be compared with its decision. | The panel repeats the decision's sentence there. |

The new cases were seen failing on the code before these answers.

Found while repeating the suites: Escape, then Next source at once, closed the source just opened. Closing now applies only to the source it was asked for (`closeInspect`), with a test in `render/reading.mjs` seen failing first.

## Third pass, by the orchestrator's reviewer (Opus), at `b476465f`: go, with one finding to fix

The old list without Accept, the decisions left apart and the Escape fix are accepted.

| Finding | Answer |
|---|---|
| A source shown once still counted after the report was read again with another text under the same head (another base, for instance). | The id the marks hang on changes with what the report shows (`readingId` in `src/live.ts`); a verdict or a new run changes no text and keeps them. Unit test and browser case 10, seen failing first. |
| Minor: the same link followed twice does not move the focus again. | Forgotten when the address no longer names a decision. Browser case 11, seen failing without the fix. |
| Minor: the link drops `m=live`. | Kept so: `m=live` opens the old list, not this page. |

## Fourth pass, by the independent reviewer (Opus), on those answers and the merge of #630, at `4be6e7d3`: go

| Finding | Answer |
|---|---|
| Low: marks were lost when only the tip of the default branch had moved. | The id takes from the comparison only what places and shows a text: head, base read, blocks, observations. |
| Low: no test covered the comparison's part of the id. | Covered; each of the base and the blocks, taken out, turns the test red. |
| Low: no test that a summary read again leaves the focus alone. | In case 11: the summary fails, comes back, the focus stays. Red without the guard. |

## Fifth pass, short, on those three answers and the merge of main with #510, at `d7bc7037`: go

No path found by which a shown text changes under the same id. Nothing of #510 meets Review.

| Finding | Answer |
|---|---|
| Low: the observations' part of the id was not covered. | Covered; taken out, the test turns red. |

Found while running the suites again: `reading` failed now and then on the running head. The page kept the oldest of two crossings delivered together, so the head stayed wrong until the next scroll. It keeps the last one now (`useGone`, `ReviewG3.tsx`); `render/reading.mjs` delivers two at once, seen failing on the old line.

## Sixth pass, short, on that last fix at `3710d060`: go

| Finding | Answer |
|---|---|
| Low: the new case held the crossings with a timer, so a stalled machine could split them; its reload was not needed. | The case releases them itself; no timer, no reload. Seen failing again on the old line. |

## After the pilot's decision of 2026-12-22 on a decision without any source

Accept is locked when the report gives no source; Refuse stays (`acceptWaits`, sheet R-3). Unit test and browser case 12, both seen failing first.

Seventh pass, short, on that commit: go for the code; no other path sends an acceptance. Its three small points are answered, not reviewed again: case 12 waits for the buttons, the scroll case has a limit, and the old list says "Read the sources and decide", since some decisions have none. The lock is in the interface only: the engine records what the pilot's window sends.
