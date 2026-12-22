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

The new cases were seen failing on the code before these answers. The answers themselves were not reviewed a third time.

Found while repeating the suites: Escape, then Next source at once, closed the source just opened. Closing now applies only to the source it was asked for (`closeInspect`), with a test in `render/reading.mjs` seen failing first.

Third look, by the orchestrator's reviewer: a source shown once still counted after the report was read again with another text under the same head. The id the marks hang on now changes with the text (`readingId`), with a unit test seen failing first.

**Paused 2026-12-22 for the cutover, not ready to merge.** Browser cases 10 (another text) and 11 (same link twice) are not green yet: 10 stops on its last line, the words of the lock, and 11 has not run to its end, neither on the fix nor on the code before it. The browser suites have not run since main was merged.
